// @ts-check
// A realm character's owned copy: the values of its save the server keeps for itself, group by group, and the
// arithmetic that moves them. The character's home (server/src/characterHome.js) reads the copy off the record it
// checks out, applies each event the game server sends and each act the vault ran while the lease was lent, and
// compares the copy with every save the page sends. No game rule lives here: the game server decides what an event is
// worth, and this file only adds and lists.
import { possessedItemLists } from '../../systems/item/possessedItems.js';
import { ledgerKeyOf } from '../../systems/item/itemIds.js';
import { SEAT_EVENT_KINDS, useMarksValid, seatEventValid } from './ownSeats.js';
import { ownUsesOf } from './ownUses.js';
import { ownReadTakes } from './ownRead.js';
import { countGold } from './homeChange.js';
import { eventKillFieldsOk } from '../eventKillLaw.js';
import { wornListOk } from './sheetSlice.js';
import { PIECE_UID_RE } from './pieceBookShape.js';
import { seatNonceOk } from './ownSeats.js';
import { killRenownOk } from './killRenown.js';
import { lawCrimeOk } from './lawBook.js';
import { SERVED_PIECE_KINDS, servedPieceValid } from './servedPieceLaw.js';

/** The copy's shape; a stored copy of another is read again from the record. */
export const OWN_V = 2;
/** The value groups, in the order their differences are said. */
export const OWN_GROUPS = Object.freeze(['gold', 'items', 'skills', 'level', 'spells', 'standing']);
/** A group's modes: `page` commits the page's values, `measure` commits them too and logs each difference, and
 *  `server` commits the server's own values in a group that has them (OWN_SERVER_GROUPS). */
export const OWN_MODES = Object.freeze(['page', 'measure', 'server']);
/** The groups `server` may name, where the server's own count is the value: the skills (saveOwners.js holdAllSkills). */
export const OWN_SERVER_GROUPS = Object.freeze(['skills']);
/**
 * The groups the server holds whole on `group:server`, by the save's fields each holds: the fleet's ships and cargo,
 * and the guilds' memberships and the regard their ranks read (guildReps.js). They keep no count in the copy, and
 * `measure` names none of them. Any
 * other word leaves a group the page's.
 */
export const OWN_HELD_GROUPS = Object.freeze({
  fleet: Object.freeze(['yardShips', 'yardCargo']),
  guilds: Object.freeze(['guildMemberships', 'factionRep']),
  // the legal standing of every region, which the court's acts and the crimes the server saw move (lawBook.js)
  law: Object.freeze(['legalRep']),
  // every faction's regard beside the guilds' hold, which holds the field (standingReps.js): no field of its own
  standing: Object.freeze(/** @type {string[]} */ ([])),
});
/** The held groups the relay's setting names `server`, in OWN_HELD_GROUPS' order. @param {unknown} text @returns {string[]} */
export function heldGroupsOf(text) {
  const words = String(text ?? '')
    .split(',')
    .map((w) =>
      w
        .split(':')
        .map((x) => x.trim())
        .join(':'),
    );
  return Object.keys(OWN_HELD_GROUPS).filter((g) => words.includes(`${g}:server`));
}
/** Whether `w` is a held group's word: `group:server` or `group:page`. @param {string} w */
const heldWord = (w) => {
  const [g, m, ...rest] = w.split(':').map((x) => x.trim());
  return !rest.length && Object.hasOwn(OWN_HELD_GROUPS, g) && (m === 'server' || m === 'page');
};
/** The events the game server sends: a loot take, skill uses it saw, a kill it credited, a death it called, and who
 *  plays the character (ownSeats.js). A worn set it judged (`wear`) moves no value of the copy: its home lays it on the
 *  save it holds (server/src/characterHome.js). A dead seat raised by a Resurrect it heard (`raised`) gets back what
 *  its death took (deathToll.js). A mate's kill the seat stood in the fight of (`beside`) moves none either: it earns
 *  the bounty and the mark it holds (server/src/homeEarned.js). A piece's wear a big boss's cast spent (`spent`: its
 *  id, its record's wear and the wear left) moves none: its home holds it as told wear (pieceBook.js wearSpent). */
export const OWN_EVENT_KINDS = Object.freeze([
  'crime',
  'loot',
  'use',
  'kill',
  'death',
  ...SEAT_EVENT_KINDS,
  'wear',
  'raised',
  'beside',
  'spent',
]);
/** The most differences one comparison lists in a group; past it the group says how many more. */
export const OWN_DIFF_MAX = 64;
/**
 * The skills whose uses the measure leaves out, by id (skills.js SKILLS): Stealth, and the languages with Etiquette and
 * Streetwise, the tongues of class foes. In a served room only the game server counts them, since the page's puppets
 * run neither check, so the page's count and the server's differ there by construction.
 */
export const OWN_UNMEASURED_USES = Object.freeze([1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 16]);
const UNMEASURED = new Set(OWN_UNMEASURED_USES);
/** A save's skill slots (systems/skills.js SKILL_COUNT, pinned equal by the test). */
export const OWN_SKILL_SLOTS = 35;
/** The most uses one event may count for one skill: a second of a busy fight, many times over. */
export const OWN_USES_MAX = 10_000;

const STATS = Object.freeze([
  'strength',
  'intelligence',
  'willpower',
  'agility',
  'endurance',
  'personality',
  'speed',
  'luck',
]);

const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const int = (/** @type {unknown} */ v) => (Number.isSafeInteger(v) ? /** @type {number} */ (v) : 0);
const ints = (/** @type {unknown} */ a) => (Array.isArray(a) ? a.map(int) : []);
/** A save's mastered skills: the slots it names, each once, in order. @param {unknown} a */
const slotsOf = (a) =>
  Array.isArray(a)
    ? [...new Set(a.filter((s) => Number.isSafeInteger(s) && s >= 0 && s < OWN_SKILL_SLOTS))].sort((x, y) => x - y)
    : [];
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** FNV-1a over a string, as 8 hex digits. @param {string} s */
const fnv = (s) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193);
  return (h >>> 0).toString(16).padStart(8, '0');
};

/** A piece's name in the copy: its ledger key when it has one, else its template and material, so plain pieces of
 *  one kind count together. @param {any} it */
export function pieceKeyOf(it) {
  const k = ledgerKeyOf(it);
  if (k) return k;
  const t = Number.isSafeInteger(it?.templateIndex) ? it.templateIndex : '-';
  const m = Number.isSafeInteger(it?.material) ? it.material : '-';
  return `t${t}:${m}`;
}
/** How many a piece is: its stack, or one. @param {any} it */
export const pieceCountOf = (it) => (Number.isSafeInteger(it?.stackCount) && it.stackCount > 0 ? it.stackCount : 1);

/** @param {any} save @returns {Record<string, number>} */
function piecesOf(save) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const list of possessedItemLists(save))
    for (const it of list) {
      if (!it || typeof it !== 'object') continue;
      const k = pieceKeyOf(it);
      out[k] = (out[k] ?? 0) + pieceCountOf(it);
    }
  return out;
}

/** A spell's name in the copy: a book spell by its index, a made one by its whole record. @param {unknown} sp */
const spellKeyOf = (sp) => (Number.isSafeInteger(sp) ? `i${sp}` : record(sp) ? `c${fnv(JSON.stringify(sp))}` : null);

/** @param {any} save @returns {string[]} */
const spellsOf = (save) =>
  [...new Set((Array.isArray(save?.spells) ? save.spells : []).map(spellKeyOf).filter((k) => k != null))].sort();

/** Each faction's reputation, by its id. @param {any} save @returns {Record<string, number>} */
function standingOf(save) {
  const f = save?.factionRep;
  /** @type {Record<string, number>} */
  const out = {};
  if (!f || !Array.isArray(f.ids) || !Array.isArray(f.rep)) return out;
  for (let i = 0; i < f.ids.length; i++) if (Number.isSafeInteger(f.ids[i])) out[`f${f.ids[i]}`] = int(f.rep[i]);
  return out;
}

/** @param {any} save @returns {Record<string, number>} */
function statsOf(save) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const k of STATS) out[k] = int(save?.stats?.[k]);
  return out;
}

/**
 * The owned copy of a save: its gold, coin and paper apart (homeChange.js countGold), every piece it possesses with
 * its count, its skills, their uses and the ones mastered, its level, health and attributes, its spells, its
 * reputations. `seen` counts what the server credited that the save keeps nowhere: kills and deaths.
 * @param {any} save
 */
export function ownOf(save) {
  return {
    v: OWN_V,
    gold: countGold(save),
    items: piecesOf(save),
    skills: { val: ints(save?.skills), uses: ints(save?.skillUses), ma: slotsOf(save?.masteredSkills) },
    level: { level: int(save?.level), hp: int(save?.maxHealth), stats: statsOf(save) },
    spells: spellsOf(save),
    standing: standingOf(save),
    seen: { kills: 0, deaths: 0 },
  };
}
/** @typedef {ReturnType<typeof ownOf>} Owned */

/** Whether a stored copy is one this file reads. @param {any} own */
export const ownValid = (own) =>
  record(own) &&
  own.v === OWN_V &&
  OWN_GROUPS.every((g) => g in own) &&
  record(own.gold) &&
  record(own.items) &&
  record(own.skills) &&
  Array.isArray(own.skills.val) &&
  Array.isArray(own.skills.uses) &&
  record(own.level) &&
  Array.isArray(own.spells) &&
  record(own.standing) &&
  record(own.seen);

/**
 * Whether one event is one: a loot take (gold past 0, or a piece), skill uses (slot -> count, with their marks), a kill
 * (the foe's type and level), a death, or a seat's word (ownSeats.js). The relay's door and the game server's feed both
 * ask it.
 * @param {any} ev
 */
export function ownEventValid(ev) {
  // a soul the game server's roll took, laid by the home in a gem it holds (servedPieceLaw.js)
  if (record(ev) && SERVED_PIECE_KINDS.includes(ev.k)) return servedPieceValid(ev);
  if (!record(ev) || !OWN_EVENT_KINDS.includes(ev.k)) return false;
  if (ev.k === 'loot') return ev.item == null ? whole(ev.gold) && ev.gold > 0 : record(ev.item) && int(ev.gold) === 0;
  if (ev.k === 'use') {
    const u = Object.entries(record(ev.u) ? ev.u : {});
    return (
      u.length > 0 &&
      u.every(
        ([s, n]) => /^\d{1,2}$/.test(s) && Number(s) < OWN_SKILL_SLOTS && whole(n) && n > 0 && n <= OWN_USES_MAX,
      ) &&
      useMarksValid(ev)
    );
  }
  // a hunter's mark's kill says so, and nothing else (server/src/homeEarned.js)
  if (ev.k === 'kill' && ev.hm !== undefined && ev.hm !== 1) return false;
  // and a worn Tribute's gold on it, a whole number past 0 (game-server/src/seatTribute.js)
  if (ev.k === 'kill' && ev.tg !== undefined && !(Number.isSafeInteger(ev.tg) && ev.tg > 0)) return false;
  if (ev.k === 'kill' && !killRenownOk(ev)) return false;
  // a mate's kill the seat stood in the fight of: its kind, its level, and whether it was the seat's own mark
  if (ev.k === 'beside') return whole(ev.t) && whole(ev.l) && (ev.hm === undefined || ev.hm === 1);
  if (ev.k === 'kill') return whole(ev.t) && whole(ev.l) && eventKillFieldsOk(ev);
  if (SEAT_EVENT_KINDS.includes(ev.k)) return seatEventValid(ev);
  // the set the seat wears now, by its pieces' ids, and the seat that wore it
  if (ev.k === 'wear') return wornListOk(ev.worn) && seatNonceOk(ev.n);
  // a piece's wear a boss's cast spent: only ever a fall from its record's
  if (ev.k === 'spent')
    return typeof ev.u === 'string' && PIECE_UID_RE.test(ev.u) && whole(ev.c) && whole(ev.w) && ev.w < ev.c;
  // a crime the game server saw the seat do (lawBook.js), and 1 when a watchman fell to it
  if (ev.k === 'crime') return lawCrimeOk(ev.c) && (ev.w === undefined || ev.w === 1);
  return true;
}

/** A use event with only the skills weighed at what `read` held for them when it was sent (ownRead.js ownReadTakes). */
function weighedRight(/** @type {import('./ownRead.js').OwnRead} */ read, /** @type {any} */ ev) {
  if (!record(ev.w)) return ev;
  const u = Object.fromEntries(Object.entries(ev.u).filter(([s]) => ownReadTakes(read, Number(s), ev.w[s], ev.m)));
  return Object.keys(u).length === Object.keys(ev.u).length ? ev : { ...ev, u };
}

/**
 * One event applied to the copy, in place. Answers the groups it changed: a kill or a death changes none, since the
 * save keeps neither. An event that is none changes nothing. Uses go in as ownUses.js draws and weighs them on
 * `nowMs`, the home's clock. With the read of the save the home holds (`read`, ownRead.js), a skill's uses weighed at
 * another value or mastery than its skill held when they were sent are dropped.
 * @param {Owned} own @param {any} ev @param {import('./ownRead.js').OwnRead | null} [read] @returns {string[]}
 */
export function applyOwn(own, ev, nowMs = Date.now(), read = null) {
  if (!ownEventValid(ev)) return [];
  if (ev.k === 'loot') {
    if (ev.item == null) {
      own.gold.c += ev.gold;
      return ['gold'];
    }
    const k = pieceKeyOf(ev.item);
    own.items[k] = (own.items[k] ?? 0) + pieceCountOf(ev.item);
    return ['items'];
  }
  if (ev.k === 'use') {
    for (const [s, n] of Object.entries(ownUsesOf(own, read ? weighedRight(read, ev) : ev, nowMs))) {
      const i = Number(s);
      while (own.skills.uses.length <= i) own.skills.uses.push(0);
      own.skills.uses[i] += n;
    }
    return ['skills'];
  }
  // a foe the seat fought that another's blow felled pays its Renown alone, and is no kill of the character's
  if (ev.k === 'kill' && ev.as === 1) return [];
  // a death told for the seat that asked for the foe (`nb`) is no kill of the character's
  if (ev.k === 'kill') own.seen.kills += ev.nb === 1 ? 0 : 1;
  else if (ev.k === 'death') own.seen.deaths++;
  return [];
}

/** @param {Record<string, number>} to @param {Record<string, number>} a @param {Record<string, number>} b */
function shiftCounts(to, a, b) {
  for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) {
    const n = (to[k] ?? 0) + (a[k] ?? 0) - (b[k] ?? 0);
    if (n === 0) delete to[k];
    else to[k] = n;
  }
}
/** @param {number[]} to @param {number[]} a @param {number[]} b */
function shiftList(to, a, b) {
  const n = Math.max(to.length, a.length, b.length);
  for (let i = 0; i < n; i++) to[i] = (to[i] ?? 0) + (a[i] ?? 0) - (b[i] ?? 0);
}

/**
 * What an act changed, applied to the copy in place: the vault ran the act on the record while the lease was lent, so
 * the change is `after` (the record it answered) less `before` (the record the home committed before it lent).
 * Counts may go below 0: the vault took what the server never gave.
 * @param {Owned} own @param {Owned} before @param {Owned} after
 */
export function ownShift(own, before, after) {
  own.gold.c += after.gold.c - before.gold.c;
  own.gold.p += after.gold.p - before.gold.p;
  shiftCounts(own.items, after.items, before.items);
  shiftList(own.skills.val, after.skills.val, before.skills.val);
  shiftList(own.skills.uses, after.skills.uses, before.skills.uses);
  const ma = new Set(own.skills.ma ?? []);
  for (const s of after.skills.ma ?? []) if (!(before.skills.ma ?? []).includes(s)) ma.add(s);
  for (const s of before.skills.ma ?? []) if (!(after.skills.ma ?? []).includes(s)) ma.delete(s);
  own.skills.ma = [...ma].sort((x, y) => x - y);
  own.level.level += after.level.level - before.level.level;
  own.level.hp += after.level.hp - before.level.hp;
  shiftCounts(own.level.stats, after.level.stats, before.level.stats);
  const spells = new Set(own.spells);
  for (const k of after.spells) if (!before.spells.includes(k)) spells.add(k);
  for (const k of before.spells) if (!after.spells.includes(k)) spells.delete(k);
  own.spells = [...spells].sort();
  shiftCounts(own.standing, after.standing, before.standing);
}

/** @typedef {{ g: string, k: string, own: number, page: number }} OwnDiff */

/**
 * Where a save differs from the copy, group by group: each value the two hold differently, as the copy holds it and as
 * the page sent it. A spell is 1 where it is held and 0 where it is not. Each group lists OWN_DIFF_MAX at most, by
 * name, and `more` counts the rest.
 * @param {Owned} own @param {any} save
 * @returns {{ diffs: OwnDiff[], more: Record<string, number> }}
 */
export function ownDiff(own, save) {
  const page = ownOf(save);
  /** @type {OwnDiff[]} */
  const diffs = [];
  /** @type {Record<string, number>} */
  const more = {};
  /** @param {string} g @param {Record<string, number>} a @param {Record<string, number>} b */
  const counts = (g, a, b) => {
    const keys = [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((k) => (a[k] ?? 0) !== (b[k] ?? 0)).sort();
    for (const k of keys.slice(0, OWN_DIFF_MAX)) diffs.push({ g, k, own: a[k] ?? 0, page: b[k] ?? 0 });
    if (keys.length > OWN_DIFF_MAX) more[g] = keys.length - OWN_DIFF_MAX;
  };
  /** @param {number[]} list */
  const named = (/** @type {string} */ p, list) => Object.fromEntries(list.map((n, i) => [`${p}${i}`, n]));
  /** @param {number[]} list */
  const uses = (list) => Object.fromEntries(list.flatMap((n, i) => (UNMEASURED.has(i) ? [] : [[`u${i}`, n]])));
  counts('gold', own.gold, page.gold);
  counts('items', own.items, page.items);
  counts(
    'skills',
    { ...named('v', own.skills.val), ...uses(own.skills.uses) },
    { ...named('v', page.skills.val), ...uses(page.skills.uses) },
  );
  /** @param {Owned['level']} l */
  const level = (l) => ({
    level: l.level,
    hp: l.hp,
    ...Object.fromEntries(Object.entries(l.stats).map(([k, n]) => [`s.${k}`, n])),
  });
  counts('level', level(own.level), level(page.level));
  /** @param {string[]} list */
  const held = (list) => Object.fromEntries(list.map((k) => [k, 1]));
  counts('spells', held(own.spells), held(page.spells));
  counts('standing', own.standing, page.standing);
  return { diffs, more };
}

/**
 * The value groups in which two saves differ, in OWN_GROUPS' order: what a device's copy changes over the save a home
 * holds.
 * @param {any} held @param {any} copy @returns {string[]}
 */
export function ownGroupsApart(held, copy) {
  // a group past the cap lists its first keys too, so the listed ones name every group
  const apart = new Set(ownDiff(ownOf(held), copy).diffs.map((d) => d.g));
  return OWN_GROUPS.filter((g) => apart.has(g));
}

/**
 * Why a value is no setting of the modes, for the developer who said it at the hub, or null when it is one: `page` or
 * `measure`, or `group:mode` pairs between commas, each naming a group and a mode this file knows.
 * @param {unknown} text @returns {string|null}
 */
export function ownModeRefusal(text) {
  // a held group's words are read by heldGroupsOf, and the rest as the copy's groups
  const own = String(text ?? '')
    .split(',')
    .filter((w) => !heldWord(w));
  if (own.length < String(text ?? '').split(',').length) text = own.join(',') || 'page';
  const words = String(text ?? '')
    .split(',')
    .map((w) => w.split(':').map((x) => x.trim()));
  // `server` only where the server keeps a count of its own, and never for every group at once
  const unheld = words.some(([g, m]) =>
    m === undefined ? g === 'server' : m === 'server' && !OWN_SERVER_GROUPS.includes(g),
  );
  if (unheld) return `ownMode's server is for ${OWN_SERVER_GROUPS.join(', ')} alone, as group:server`;
  const known = words.every(([g, m, ...rest]) =>
    rest.length ? false : m === undefined ? OWN_MODES.includes(g) : OWN_GROUPS.includes(g) && OWN_MODES.includes(m),
  );
  return known
    ? null
    : `ownMode is ${OWN_MODES.join(' or ')}, or group:mode pairs between commas (${OWN_GROUPS.join(', ')})`;
}

/**
 * Each group's mode from the relay's setting: `measure` or `page` for every group, or `group:mode` pairs between
 * commas (`gold:measure,items:measure`), the groups unnamed in `page`. A word this file does not know is `page`.
 * @param {unknown} text @returns {Record<string, string>}
 */
export function ownModesOf(text) {
  /** @type {Record<string, string>} */
  const out = Object.fromEntries(OWN_GROUPS.map((g) => [g, 'page']));
  const words = String(text ?? '')
    .split(',')
    .map((w) => w.trim())
    .filter(Boolean);
  for (const w of words) {
    const [g, m] = w.includes(':') ? w.split(':', 2).map((x) => x.trim()) : ['*', w];
    if (m === 'server' && !OWN_SERVER_GROUPS.includes(g)) continue;
    if (!OWN_MODES.includes(m)) continue;
    if (g === '*') for (const k of OWN_GROUPS) out[k] = m;
    else if (OWN_GROUPS.includes(g)) out[g] = m;
  }
  return out;
}
