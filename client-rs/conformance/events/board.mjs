// The event board, its ground, notices and timers, the kill law and chapter events (crates/dfo-events board::*).
import { eventCases } from './cases.mjs';
import * as eb from '../../../src/systems/eventBoard.js';
import * as eg from '../../../src/systems/eventGround.js';
import * as kl from '../../../src/net/eventKillLaw.js';
import * as ce from '../../../src/net/chapterEvents.js';
import { gateHash } from '../../../src/net/gate/gateLaw.js';
import { chapterTitleKey, ROLL_FACTIONS } from '../../../src/net/npcChapterLaw.js';
import { EVENT_KINDS, EVENT_KIND_ORDER, eventKindPref } from '../../../src/systems/features.js';

const { add, write } = eventCases();
const clone = (o) => JSON.parse(JSON.stringify(o ?? null));

// ---- the kinds ----
add('kinds', [], EVENT_KIND_ORDER.map((k) => [k, EVENT_KINDS[k].label, EVENT_KINDS[k].row, EVENT_KINDS[k].single, eventKindPref(k), eb.EVENT_KIND_TEXT[k]()]));
add('boardKinds', [], [...eb.EVENT_BOARD_KINDS]);
add('singleKinds', [], [...eb.EVENT_SINGLE_KINDS]);
add('consts', [], [eb.EVENT_SOON_MS, eb.EVENT_BOARD_ROWS, eb.EVENT_BOARD_RAIDS, eb.EVENT_RAID_REACH_M, eb.EVENT_TOAST_MS, eb.EVENT_NOTE_MIN_MS, eb.EVENT_TOASTS_SHOWN, eb.EVENT_TOASTS_KEPT, eb.EVENT_TOAST_NOTES, eb.EVENT_NOTE_SAME_MS, eb.EVENT_SEED_GRACE_MS, eg.EVENT_GROUND_M]);
for (const p of ['orcs', 'bandits', 'knights', 'pirates', '']) add('party', [p], eb.EVENT_PARTY_TEXT[p]?.() ?? null);
for (const n of [0, 1, 2, 7, 1234, 1.5]) add('more', [n], eb.EVENT_BOARD_TEXT.more(n));
for (const [n, of] of [[0, 5], [3, 12], [1.5, 2]]) add('raidCount', [n, of], eb.EVENT_BOARD_TEXT.raidCount(n, of));

// ---- the way ----
let seed = 7;
const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const ways = [
  [{ x: 100, y: 100 }, { px: 100, py: 100 }],
  [{ x: 100, y: 100 }, { px: 101, py: 100 }],
  [{ x: 100, y: 100 }, { px: 100.0001, py: 100 }],
  [{ x: 100, y: 100 }, { px: 112, py: 100 }],
  [{ x: 100, y: 100 }, { px: 112.2, py: 100 }],
  [{ x: 0, y: 0 }, { px: 2900, py: 2100 }],
  [{ x: 3000, y: 2500 }, { px: 1200, py: 400 }],
  [{ x: 5, y: 5 }, { px: NaN, py: 1 }],
  [null, { px: 1, py: 1 }],
  [{ x: 1, y: 1 }, null],
];
for (let i = 0; i < 400; i++) {
  const f = { x: Math.floor(rnd() * 3000), y: Math.floor(rnd() * 2600) };
  const r = rnd() < 0.5 ? 20 : 3000;
  ways.push([f, { px: f.x + (rnd() - 0.5) * r, py: f.y + (rnd() - 0.5) * r }]);
}
for (const [from, to] of ways) add('eventWay', [from, to], eb.eventWay(from, to));

// ---- the announcements: a scripted run of reads ----
{
  const seen = new Map();
  const reads = [
    [[{ id: 'gate:1', kind: 'gate', live: false, since: 1000, announce: true }], null, ['gate']],
    [[{ id: 'gate:1', kind: 'gate', live: false, since: 1000, announce: true }, { id: 'raid:a', kind: 'raid', live: false, since: 900, announce: true }], 3000, ['gate', 'raid']],
    [[{ id: 'gate:1', kind: 'gate', live: true, since: 1000, announce: true }, { id: 'raid:a', kind: 'raid', live: true, since: 900, announce: true }, { id: 'star:1.2', kind: 'star', live: false, since: 8000, announce: true }], 3000, ['gate', 'star']],
    [[{ id: 'raid:b', kind: 'raid', live: true, since: NaN, announce: true }, { id: 'serpent:4', kind: 'serpent', live: true, since: -3000, announce: true }], 3000, ['raid', 'serpent']],
    [[{ id: 'raid:b', kind: 'raid', live: true, since: 99999, announce: false }, { id: 'super:2', kind: 'super', live: false, since: 99999, announce: true }], 3000, ['raid', 'super']],
    [[{ id: 'super:2', kind: 'super', live: true, since: 99999, announce: true }, { id: 'super:2', kind: 'super', live: false, since: 99999, announce: true }], 3000, ['super']],
  ];
  for (const [rows, watch, on] of reads) {
    const out = eb.eventAnnouncements(rows, seen, watch, (k) => on.includes(k));
    add('announce', [rows, watch, on], { out, seen: [...seen.entries()] });
  }
}

// ---- the cards: scripted runs ----
const toastScripts = [
  [['announce', 'gate:1', 'gate', 'soon'], ['note', 'gate', 'The omen burns', 0, null], ['step', 4000], ['note', 'gate', 'It opens', 4500, null], ['step', 8000], ['step', 3000]],
  [['note', 'star', 'A star falls', 0, 'star:1.1'], ['note', 'star', 'A star falls', 100, 'star:1.1'], ['note', 'star', 'A second star', 200, 'star:1.2'], ['announce', 'star:1.2', 'star', 'begun'], ['step', 9000], ['step', 1]],
  [['note', 'gate', '  ', 0, null], ['note', 'gate', 'x', 0, ''], ['announce', 'gate:3', 'gate', 'soon'], ['note', 'gate', 'y', 10, null], ['note', 'gate', 'x', 70000, null]],
  [...Array.from({ length: 9 }, (_, i) => (i % 3 ? ['announce', `raid:${i}`, 'raid', 'soon'] : ['note', 'raid', `line ${i}`, i, `raid:${i}`])), ['step', 100], ['take', 1], ['drop', 'raid'], ['step', -5], ['step', NaN]],
  [['note', 'serpent', 'a', 0, null], ['note', 'serpent', 'b', 1, null], ['note', 'serpent', 'c', 2, null], ['note', 'serpent', 'd', 3, null], ['step', 6000], ['note', 'serpent', 'e', 4, null], ['clear'], ['note', 'serpent', 'a', 5, null]],
];
for (const script of toastScripts) {
  const toasts = eb.createEventToasts();
  const out = [];
  for (const [op, ...a] of script) {
    let r = null;
    if (op === 'announce') r = toasts.announce({ id: a[0], kind: a[1], phase: a[2] })?.key ?? null;
    else if (op === 'note') r = toasts.note(a[0], a[1], a[2], a[3])?.key ?? null;
    else if (op === 'step') toasts.step(a[0]);
    else if (op === 'take') toasts.take(a[0]);
    else if (op === 'drop') toasts.drop(a[0]);
    else if (op === 'clear') toasts.clear();
    out.push({ r, cards: clone(toasts.cards()), waiting: toasts.waiting() });
  }
  add('toasts', clone([script]), out);
}

// ---- the ground ----
const feet = [[0, 5, 0], [100, 0, 100], [39.9, 0, 0.1]];
for (const p of [[0, 0, 0], [40, 99, 0], [41, 0, 0], [100, 0, 140], [100, 0, 141], [-30, 0, 26]])
  for (const r of [40, 10, 0]) add('groundNear', [feet, p, r], eg.groundNear(feet, p, r));
{
  eg.setEventGround('a', () => [[0, 0, 0]]);
  eg.setEventGround('b', () => [[100, 0, 0]]);
  eg.setEventGround('a', () => [[200, 0, 0]]);
  add('groundAt', [[[ 'a', [[200, 0, 0]]], ['b', [[100, 0, 0]]]], [190, 0, 0]], eg.eventGroundAt([190, 0, 0]));
  add('groundAt', [[[ 'a', [[200, 0, 0]]], ['b', [[100, 0, 0]]]], [110, 0, 0]], eg.eventGroundAt([110, 0, 0]));
  add('groundAt', [[[ 'a', [[200, 0, 0]]], ['b', [[100, 0, 0]]]], [150, 0, 0]], eg.eventGroundAt([150, 0, 0]));
}

// ---- the kill law ----
add('killConsts', [], [kl.EVENT_ROLES, kl.EVENT_ROOM_MAX, kl.EVENT_ACCOUNT_MAX, kl.EVENT_HEALTH_MAX, kl.EVENT_STRIKERS_MAX, kl.EVENT_STANDING_MAX, kl.EVENT_ASKS_PER_WINDOW, kl.EVENT_ASKS_WINDOW_MS]);
const tags = ['s.abc123', 'a', '', ':a', 'A'.repeat(40), 'A'.repeat(41), 'rt.1.2.3', 'x y', 'é', '62:-5:3', 'a_b-c.d:e', 7, null];
for (const tg of tags) add('tagOk', [tg], kl.eventTagOk(tg));
const good = { e: 's.abc123', r: 1, q: 'room', a: 'acct', h: 50, w: ['b', 'c'] };
const kills = [
  {}, { k: 'kill' }, { r: 0 }, good, { ...good, nb: 1 }, { ...good, nb: 2 }, { ...good, r: 3 }, { ...good, r: '1' }, { ...good, q: '' },
  { ...good, q: 'q'.repeat(96) }, { ...good, q: 'q'.repeat(97) }, { ...good, a: 'a'.repeat(128) }, { ...good, a: 'a'.repeat(129) },
  { ...good, h: 0 }, { ...good, h: 1.5 }, { ...good, h: 1e9 }, { ...good, h: 1e9 + 1 }, { ...good, w: [] }, { ...good, w: Array(9).fill('x') },
  { ...good, w: Array(8).fill('x') }, { ...good, w: [''] }, { ...good, w: 'b' }, { ...good, e: 'bad tag' }, { ...good, q: '😀'.repeat(48) }, { ...good, q: '😀'.repeat(49) },
];
for (const k of kills) add('killFieldsOk', [k], kl.eventKillFieldsOk(k));

// ---- chapter events ----
const names = new Map();
const noteNames = (season, faction, region) => {
  for (let i = 0; i < 3; i++) {
    const h = gateHash(ce.CHAPTER_CANDIDATE_SALT, season, chapterTitleKey(faction, region), i);
    names.set(`${h}:${region}:${(h >>> 16) & 1}`, ce.chapterCandidateName(season, faction, region, i));
  }
};
add('rollFactions', [], [...ROLL_FACTIONS]);
const seasons = [
  { event: 'calm', season: 3 }, { event: 'schism', season: 4, sides: ['training', 'writs'] }, { event: 'schism', season: 4 },
  { event: 'schism', season: 4, sides: ['training', 'nope'] }, { event: 'schism', sides: ['shelf', 'writs'] },
  { event: 'succession', season: 9 }, { event: 'succession', season: 9, heir: 2 }, { event: 'succession', season: 9, heir: 3 },
  { event: 'succession', heir: 1 }, { event: 'crackdown', season: 1, doctrine: 'shelf', shut: true },
  { event: 'rivalry', season: 2, rival: 42 }, { event: 'rivalry', season: 2, rival: 41 }, { event: 'rivalry', season: 2, rival: 7 },
  { event: 'rivalry', season: 2 }, { event: 'nope', season: 2, doctrine: 'writs' }, null, { season: -1, shut: 'yes' }, { season: 1.5 },
];
const places = [[41, 17], [40, 0], [22, 61], [411, 63], [108, 70]];
for (const c of seasons)
  for (const [f, r] of places) {
    if (Number.isSafeInteger(c?.season) && c.season >= 0) noteNames(c.season, f, r);
    add('seasonLines', [f, r, c], ce.chapterSeasonLines(f, r, c));
    add('backChoices', [f, r, c], ce.chapterBackChoices(f, r, c));
    for (const side of [0, 1, 2, 3]) add('backedLine', [f, r, c, side], ce.chapterBackedLine(f, r, c, side));
  }
add('names', [], [...names.entries()]);

console.log(`events board: ${write('board.json')} cases`);
