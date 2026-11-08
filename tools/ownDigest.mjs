#!/usr/bin/env node
// The homes' measure, read from the relay's journal: where each character's page differed from the copy its home owns
// (server/src/characterHome.js `_measure`), group by group and key by key, and what the game server told the homes.
// A key's state is the last line said of it: open while its last line is a difference, closed once it agrees again.
// The homes' door is counted too, from the relays' journal and the account service's (dfo-beta-accounts, on the VPS).
//
//   journalctl -u 'dfo-beta-relay@*' --since '-1h' -o cat | node tools/ownDigest.mjs
//   ... | node tools/ownDigest.mjs --json        the digest as JSON
//   ... | node tools/ownDigest.mjs --all         every key and every character, not the first few
import { OWN_GROUPS } from '../src/net/realm/ownedFields.js';
import { isMain } from './lib/isMain.mjs';

const USAGE = "usage: journalctl -u 'dfo-beta-relay@*' --since ... -o cat | node tools/ownDigest.mjs [--json] [--all]";
/** The keys a group lists and the characters the page lists, unless `--all`. */
const KEYS_SHOWN = 8;
const CHARACTERS_SHOWN = 20;

/** A measure line opens the line, or follows the journal's prefix: never a word that ends in "own". */
const OWN = /(?:^|\s)own: /;
const HOLDS = /(?:^|\s)own: (\S+) (\S+) (\S+): the server holds (-?\d+), the page (-?\d+)\s*$/;
const MORE = /(?:^|\s)own: (\S+) (\S+): (\d+) more differences\s*$/;
const AGREES = /(?:^|\s)own: (\S+) (\S+) (\S+): agrees again\s*$/;
const DOOR = /(?:^|\s)homes: /;
const JOINED = /(?:^|\s)homes: (\S+) joined by a tab(?:, its home's lease taken after (\d+) s)?\s*$/;
const SAVED = /(?:^|\s)homes: (\S+) saved by a tab at (\d+)\s*$/;
const JOIN_REFUSED = /(?:^|\s)homes: (\S+) join by a tab refused\s*$/;
const SAVE_REFUSED = /(?:^|\s)homes: (\S+) save by a tab refused at (\d+)\s*$/;
const COPY = /(?:^|\s)own: (\S+) device copy (played|set aside): (.+?)\s*$/;
const LEFT =
  /(?:^|\s)own: (\S+) left after (\d+) events from the game server \(loot (\d+), use (\d+), kill (\d+), death (\d+)\), (\d+) differences open\s*$/;

const groupOf = (/** @type {string} */ g) => (OWN_GROUPS.includes(g) ? g : 'other');

/**
 * The digest of a journal's lines: each character's keys in their last state, the groups' tallies, and the leave
 * lines' events. Lines that are not the homes' measure are skipped; an `own:` line no pattern reads is kept apart.
 * @param {string[]} lines
 */
export function ownDigestOf(lines) {
  /** @type {Map<string, any>} */
  const chars = new Map();
  const unread = [];
  let read = 0;
  const door = {
    joins: 0,
    took: 0,
    saves: 0,
    around: new Set(),
    joinsRefused: 0,
    savesRefused: 0,
    tried: new Set(),
    played: 0,
    aside: 0,
    changed: 0,
    groups: /** @type {Record<string, number>} */ ({}),
  };
  const char = (/** @type {string} */ id) => {
    let t = chars.get(id);
    if (!t) {
      t = { id, keys: new Map(), more: new Map(), said: 0, agreed: 0, leaves: [] };
      chars.set(id, t);
    }
    return t;
  };
  for (const line of lines) {
    if (!OWN.test(line) && !DOOR.test(line)) continue;
    let m;
    if ((m = HOLDS.exec(line))) {
      const t = char(m[1]);
      t.keys.set(`${m[2]} ${m[3]}`, { g: m[2], k: m[3], open: true, own: Number(m[4]), page: Number(m[5]) });
      t.said++;
    } else if ((m = MORE.exec(line))) {
      char(m[1]).more.set(m[2], Number(m[3]));
    } else if ((m = AGREES.exec(line))) {
      const t = char(m[1]);
      if (m[3] === '+') t.more.delete(m[2]);
      else {
        const was = t.keys.get(`${m[2]} ${m[3]}`);
        t.keys.set(`${m[2]} ${m[3]}`, { g: m[2], k: m[3], open: false, own: was?.own ?? null, page: was?.page ?? null });
      }
      t.agreed++;
    } else if ((m = JOINED.exec(line))) {
      door.joins++;
      if (m[2] != null) door.took++;
      door.around.add(m[1]);
    } else if ((m = SAVED.exec(line))) {
      door.saves++;
      door.around.add(m[1]);
    } else if ((m = JOIN_REFUSED.exec(line))) {
      door.joinsRefused++;
      door.tried.add(m[1]);
    } else if ((m = SAVE_REFUSED.exec(line))) {
      door.savesRefused++;
      door.tried.add(m[1]);
    } else if ((m = COPY.exec(line))) {
      if (m[2] === 'played') door.played++;
      else door.aside++;
      const gs = m[3] === 'no values' ? [] : m[3].split(', ');
      if (gs.length) door.changed++;
      for (const g of gs) door.groups[groupOf(g)] = (door.groups[groupOf(g)] ?? 0) + 1;
    } else if ((m = LEFT.exec(line))) {
      const [, id, n, loot, use, kill, death, open] = m;
      char(id).leaves.push({ events: +n, loot: +loot, use: +use, kill: +kill, death: +death, open: +open });
    } else {
      unread.push(line);
      continue;
    }
    read++;
  }
  /** @type {Record<string, any>} */
  const groups = {};
  for (const g of [...OWN_GROUPS, 'other'])
    groups[g] = { characters: 0, open: 0, agreed: 0, more: 0, keys: /** @type {Record<string, any>} */ ({}) };
  const characters = [];
  for (const t of chars.values()) {
    const open = [...t.keys.values()].filter((d) => d.open);
    const inGroup = new Set();
    for (const d of t.keys.values()) {
      const G = groups[groupOf(d.g)];
      const key = (G.keys[d.k] ??= { open: 0, above: 0, below: 0, most: 0, agreed: 0 });
      if (!d.open) {
        key.agreed++;
        G.agreed++;
        continue;
      }
      const delta = d.page - d.own;
      key.open++;
      if (delta > 0) key.above++;
      else key.below++;
      key.most = Math.max(key.most, Math.abs(delta));
      G.open++;
      inGroup.add(groupOf(d.g));
    }
    for (const [g, n] of t.more) {
      groups[groupOf(g)].more += n;
      inGroup.add(groupOf(g));
    }
    for (const g of inGroup) groups[g].characters++;
    const events = { events: 0, loot: 0, use: 0, kill: 0, death: 0 };
    for (const l of t.leaves) for (const k of Object.keys(events)) events[k] += l[k];
    characters.push({
      id: t.id,
      open: open.map((d) => ({ g: d.g, k: d.k, own: d.own, page: d.page })),
      more: Object.fromEntries(t.more),
      said: t.said,
      agreed: t.agreed,
      leaves: t.leaves.length,
      events,
    });
  }
  characters.sort((a, b) => b.open.length - a.open.length || a.id.localeCompare(b.id));
  const leaves = { leaves: 0, events: 0, loot: 0, use: 0, kill: 0, death: 0, open: 0 };
  for (const t of chars.values())
    for (const l of t.leaves) {
      leaves.leaves++;
      for (const k of ['events', 'loot', 'use', 'kill', 'death', 'open']) leaves[k] += l[k];
    }
  const { around, tried, ...counts } = door;
  return {
    lines: read,
    characters,
    groups,
    leaves,
    door: { ...counts, characters: around.size, refusedCharacters: tried.size },
    unread,
  };
}

const signed = (/** @type {number} */ n) => (n > 0 ? `+${n}` : `${n}`);

/** The digest as the page prints it. `all` lists every key and every character. */
export function ownDigestText(d, { all = false } = {}) {
  const out = [`own: ${d.characters.length} characters, ${d.lines} lines, ${d.unread.length} lines no pattern reads`];
  for (const [g, G] of Object.entries(d.groups)) {
    if (g === 'other' && !G.open && !G.agreed && !G.more) continue;
    if (!G.open && !G.agreed && !G.more) {
      out.push(`${g}: none`);
      continue;
    }
    const more = G.more ? `, ${G.more} more past the listed` : '';
    out.push(`${g}: ${G.characters} characters open, ${G.open} keys open, ${G.agreed} agreed again${more}`);
    const keys = Object.entries(G.keys)
      .filter(([, k]) => k.open)
      .sort((a, b) => b[1].open - a[1].open || b[1].most - a[1].most || a[0].localeCompare(b[0]));
    const shown = all ? keys : keys.slice(0, KEYS_SHOWN);
    for (const [k, v] of shown)
      out.push(`  ${k}: ${v.open} open (${v.above} the page above the server, ${v.below} below), the most ${v.most}`);
    if (shown.length < keys.length) out.push(`  and ${keys.length - shown.length} more keys (--all lists them)`);
  }
  const L = d.leaves;
  out.push(
    `Leaves: ${L.leaves}, after ${L.events} events from the game server ` +
      `(loot ${L.loot}, use ${L.use}, kill ${L.kill}, death ${L.death}), ${L.open} differences open`,
  );
  const D = d.door;
  const changed = [...OWN_GROUPS, 'other']
    .filter((g) => D.groups[g])
    .map((g) => `${g} ${D.groups[g]}`)
    .join(', ');
  out.push(
    `The door: ${D.joins} joins by a tab (${D.took} took a home's lease) and ${D.saves} saves by a tab, ` +
      `${D.characters} characters; device copies ${D.played} played, ${D.aside} set aside, ` +
      `${D.changed} changing values${changed ? ` (${changed})` : ''}`,
  );
  out.push(
    `The door refused: ${D.joinsRefused} joins and ${D.savesRefused} saves by a tab, ${D.refusedCharacters} characters`,
  );
  const open = d.characters.filter((t) => t.open.length || Object.keys(t.more).length);
  out.push(`Characters with a difference open: ${open.length}`);
  const shown = all ? open : open.slice(0, CHARACTERS_SHOWN);
  for (const t of shown) {
    const keys = t.open.map((x) => `${x.g} ${x.k} ${signed(x.page - x.own)}`);
    const list = all ? keys : keys.slice(0, KEYS_SHOWN);
    const rest = keys.length - list.length + Object.values(t.more).reduce((s, n) => s + n, 0);
    const said = [list.join(', '), rest ? `${rest} more` : ''].filter(Boolean).join(', and ');
    out.push(`  ${t.id}: ${t.open.length} open: ${said}; ${t.leaves} leaves`);
  }
  if (shown.length < open.length) out.push(`  and ${open.length - shown.length} more characters (--all lists them)`);
  for (const line of d.unread.slice(0, 5)) out.push(`  unread: ${line.slice(0, 160)}`);
  return out.join('\n');
}

async function main(argv) {
  if (argv.includes('--help')) return console.log(USAGE);
  let text = '';
  for await (const chunk of process.stdin) text += chunk;
  const d = ownDigestOf(text.split('\n'));
  console.log(argv.includes('--json') ? JSON.stringify(d, null, 2) : ownDigestText(d, { all: argv.includes('--all') }));
}

if (isMain(import.meta.url)) main(process.argv.slice(2));
