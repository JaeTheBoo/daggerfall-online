#!/usr/bin/env node
// The game server's journal as one page per character: what the server refused it, what it claimed past its record,
// its health past the server's count, its flags and the times its body was put back, and its leave lines' other
// counts. Bot characters are listed apart from the testers.
//
//   journalctl -u dfo-beta-gs --since '-1h' -o cat | node tools/gsDigest.mjs
//   ... | node tools/gsDigest.mjs --json            the digest as JSON
//   ... | node tools/gsDigest.mjs --bots names.txt  more bot names, one a line (a JSON line's `name` too)
import { readFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { digestOf, flagged } from './lib/gsJournal.mjs';

const USAGE = 'usage: journalctl -u dfo-beta-gs --since ... -o cat | node tools/gsDigest.mjs [--json] [--bots file]';

/** The bot names a file lists: a name a line, or a JSON line with `name`. */
export function botNamesOf(text) {
  const names = new Set();
  for (const line of String(text).split('\n')) {
    const s = line.trim();
    if (!s) continue;
    try {
      const rec = JSON.parse(s);
      if (typeof rec?.name === 'string') names.add(rec.name);
      continue;
    } catch {
      // a plain name
    }
    names.add(s);
  }
  return names;
}

const listed = (o, sep = ', ') =>
  Object.entries(o)
    .filter(([, v]) => v > 0)
    .map(([k, v]) => `${v} ${k}`)
    .join(sep);

/** One character's lines of the page. */
export function characterLines(t) {
  const out = [];
  const where = t.rooms.length ? ` in ${t.rooms.join(', ')}` : '';
  out.push(`${t.name}${where}: ${t.visits} visits${flagged(t) ? '' : ', nothing refused, flagged or past the count'}`);
  const r = t.refusals;
  const refused = [
    r.blows ? `${r.blows} blows${listed(r.blowReasons) ? ` (${listed(r.blowReasons)})` : ''}` : '',
    listed(r.allies) ? `companion blows (${listed(r.allies)})` : '',
    listed(r.shots) ? `shots (${listed(r.shots)})` : '',
    r.casts ? `${r.casts} casts` : '',
    r.itemUnheld ? `${r.itemUnheld} item casts` : '',
    r.reflections ? `${r.reflections} reflections` : '',
    listed(r.loot) ? `loot (${listed(r.loot)})` : '',
    r.restAsks ? `${r.restAsks} rest asks` : '',
    listed(r.whileOut) ? `while out of the fight (${listed(r.whileOut)})` : '',
  ].filter(Boolean);
  if (refused.length) out.push(`  refused: ${refused.join('; ')}`);
  const p = t.past;
  const past = [
    p.stats.length ? `stats (${p.stats[p.stats.length - 1]})` : '',
    p.door ? `${p.door} door claims (${p.doorHealth} health, ${p.savesDenied} saves)` : '',
    p.maxShown ? `shown maximum ${p.maxShown}` : '',
    p.potions ? `potions past the record` : '',
    p.book ? `${p.book} casts past the book` : '',
    p.condition ? `${p.condition} item uses past condition` : '',
    p.rounds ? `${p.rounds} shots past the rounds` : '',
    p.magicka ? `magicka ${p.magicka} past the count` : '',
    p.castsPastMagicka ? `${p.castsPastMagicka} casts past the magicka count` : '',
    p.fatigue ? `fatigue ${p.fatigue} past the count` : '',
  ].filter(Boolean);
  if (past.length) out.push(`  past the record: ${past.join('; ')}`);
  const h = t.health;
  if (h.rises || h.cuts || h.wouldDie || h.deaths) {
    const rises = h.rises
      ? `${h.rises} rises past the count (${h.risenHealth} health, ${h.riseMost} at most)`
      : '0 rises';
    out.push(
      `  health: ${rises}, ${h.cuts} cuts (${h.cutHealth} health), ${h.wouldDie} deaths it would have called, ${h.deaths} deaths`,
    );
  }
  if (listed(t.flags) || t.fixes) out.push(`  flags: ${listed(t.flags) || 'none'}; put back ${t.fixes} times`);
  const o = t.other;
  out.push(
    `  counts: ${o.judged} batches judged, ${o.free} free, ${o.anchored} anchored, ${o.blowsLanded} blows landed, ` +
      `${o.companionBlows} companion blows, ${o.shotsFlown} shots flown (${o.shotsLanded} landed), ${o.casts} casts (${o.castsLanded} landed)`,
  );
  return out;
}

/** The digest as the page prints it. */
export function digestText(d) {
  const testers = d.characters.filter((t) => !t.bot);
  const bots = d.characters.filter((t) => t.bot);
  const out = [`${d.characters.length} characters: ${testers.length} testers, ${bots.length} bots`, ''];
  out.push(`Testers (${testers.length})`);
  for (const t of testers) out.push(...characterLines(t));
  if (!testers.length) out.push('  none');
  out.push('', `Bots (${bots.length})`);
  for (const t of bots) out.push(...characterLines(t));
  if (!bots.length) out.push('  none');
  out.push('', 'Server');
  out.push('  grants: the journal names no grant by character; the grant feed sends them to the account service');
  for (const line of d.server.grantFeed) out.push(`  ${line}`);
  for (const line of [...d.server.thrown, ...d.server.faults]) out.push(`  ${line.slice(0, 200)}`);
  out.push(`  ${d.server.lines} server lines, ${d.server.unread.length} lines no pattern reads`);
  for (const line of d.server.unread.slice(0, 5)) out.push(`    unread: ${line.slice(0, 160)}`);
  return out.join('\n');
}

async function main(argv) {
  if (argv.includes('--help')) return console.log(USAGE);
  const at = argv.indexOf('--bots');
  const bots = at >= 0 ? botNamesOf(readFileSync(argv[at + 1], 'utf8')) : new Set();
  let text = '';
  for await (const chunk of process.stdin) text += chunk;
  const d = digestOf(text.split('\n'), { bots });
  console.log(argv.includes('--json') ? JSON.stringify(d, null, 2) : digestText(d));
}

if (isMain(import.meta.url)) main(process.argv.slice(2));
