// The event board, its ground, notices and timers, the kill law and chapter events (crates/dfo-events board::*).
import { eventCases } from './cases.mjs';
import * as eb from '../../../src/systems/eventBoard.js';
import * as eg from '../../../src/systems/eventGround.js';
import * as kl from '../../../src/net/eventKillLaw.js';
import * as ce from '../../../src/net/chapterEvents.js';
import { gateHash } from '../../../src/net/gate/gateLaw.js';
import { chapterTitleKey, ROLL_FACTIONS } from '../../../src/net/npcChapterLaw.js';
import { EVENT_KINDS, EVENT_KIND_ORDER, eventKindPref } from '../../../src/systems/features.js';
import * as et from '../../../src/systems/eventTimers.js';
import { gateAt } from '../../../src/net/gate/gateLaw.js';
import { serpentAt } from '../../../src/net/serpent/serpentLaw.js';
import { starNightAt } from '../../../src/net/starfall/starfallLaw.js';
import { ONLINE_EPOCH_MS } from '../../../src/net/wire.js';
import { regionOfTheatre, REGION_NAMES } from '../../../src/formats/mapsTables.js';
import { getLocalizedRegionName } from '../../../src/systems/textManager.js';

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

// ---- the timers and the board's model ----
add('provinceNames', [], Array.from({ length: 10 }, (_, lane) => { const r = regionOfTheatre(lane); return getLocalizedRegionName(r, () => REGION_NAMES[r] ?? ''); }));
for (const ms of [0, 999, 1000, 59_000, 61_001, 3_600_000, 3_599_999, 86_400_000, 90_061_000, 1e10, -5, NaN, '12000'])
  add('timerText', [ms], et.timerText(ms));
for (const g of ['gate', 'serpent', 'elite', 'raid', 'seat', 'battle', 'reset', 'front', 'nope']) add('groupOf', [g], et.timerGroupOf(g));
const day = 86_400_000;
const nows = [];
for (let i = 0; i < 24; i++) nows.push(ONLINE_EPOCH_MS + 7 * day + i * 4_801_337 * 17);
for (let i = 0; i < 24; i++) nows.push(1_792_454_400_000 + i * 7_203_111);
for (let i = 0; i < 12; i++) nows.push(ONLINE_EPOCH_MS + 40 * day + i * 61_000);
const guild = { name: 'The Iron Hand', tag: 'IRN' };
for (const [i, now] of nows.entries()) {
  const v = i % 4;
  const g = gateAt(now);
  const gateFell = v === 1 ? { [g.day]: g.openAt + 60_000 } : {};
  const s = serpentAt(now);
  const serpentFell = v === 2 && s ? { [s.day]: s.riseAt + 30_000 } : {};
  const pixel = { x: 400 + (i * 37) % 900, y: 300 + (i * 53) % 700 };
  const n = starNightAt(now);
  const stars = v === 3 ? [] : [
    { id: `star:${n}.0`, kind: 'star', title: 'A star', where: 'Near X', detail: 'd', live: true, at: now + 120_000, until: now + 120_000, px: pixel.x + 3, py: pixel.y - 2 },
    { id: `star:${n}.1`, kind: 'star', title: 'A star', where: i % 2 ? null : 'Near Y', detail: null, live: false, at: now + 500_000, until: null, ...(i % 2 ? {} : { px: 10, py: 20 }) },
  ];
  const ph = ['found', 'risen', 'found', 'gone'][v];
  const rec = { s: 3 + v, ph, r: 1, at: now - 1000, until: now + 600_000 * (v + 1), next: now + 3_600_000, ...(v === 1 ? { fellAt: now - 60_000 } : {}), ...(v === 2 ? { foundAt: now - 200_000 } : {}) };
  const src = {
    now,
    pixel: v === 3 ? null : pixel,
    gate: { place: v ? 'Wayrest' : null, site: { px: pixel.x + 9, py: pixel.y + 1, day: g.day } },
    gates: [{ lane: 1, place: 'Solitude', site: { px: 2000, py: 400, day: gateAt(now, 1).day } }, { lane: 2, place: null }, { lane: 0, place: 'Bad' }],
    fronts: v !== 0,
    serpent: { place: 'Sentinel', site: { px: pixel.x - 40, py: pixel.y + 30 } },
    sd: { rec, name: v ? 'The Shattered Hour' : null, place: v === 2 ? null : 'Daggerfall', site: { cityName: 'Glenpoint', px: pixel.x, py: pixel.y },
      lanes: [
        { rec: { s: 100000001, ph: 'found', r: 1, at: now, until: now + 900_000, next: now + 2 * day, foundAt: now - 5000 }, lane: 1, province: 'Skyrim', mine: false, name: 'The Frost Hollow', site: { cityName: 'Windhelm', px: 2100, py: 300 } },
        { rec: { s: 200000004, ph: 'gone', r: 1, at: now, until: now - 1, next: now + 7_200_000 }, lane: 2, province: 'Morrowind', mine: true, name: null, site: null },
        { rec: { s: 300000002, ph: 'found', r: 1, at: now, until: now + 900_000, next: now, fellAt: now - 1000 }, lane: 3, province: 'Cyrodiil', mine: false },
      ] },
    stars,
    elite: [{ op: now - 30_000 }, { op: now - 200_000, rh: 1 }, { op: now - 1000, h: 2, until: now + 400_000 }, { op: now, end: 'won' }][v],
    seatsOpen: v % 2 === 0,
    zero: v === 0 ? 2 : v === 1 ? null : 0,
    region: v === 3 ? null : 'Daggerfall',
    seats: [
      { name: 'Daggerfall', key: 'df', tier: 'crown', battle: { state: 'scheduled', kind: 'siege', startsAt: Math.floor(now / 1000) + 600, guild, against: { name: 'Bloodfall', tag: 'BLD' } } },
      { key: 'wr', tier: 'palace', battle: { state: 'scheduled', kind: 'revolt', startsAt: Math.floor(now / 1000) - 600 }, holder: { guild, edict: 'royal-tourney' } },
      { name: 'Sentinel', battle: { state: 'scheduled', kind: 'tourney', startsAt: Math.floor(now / 1000) - 60_000, endsAt: Math.floor(now / 1000) - 10 } },
      { name: 'Anvil', battle: { state: 'done', kind: 'siege', startsAt: 1 }, holder: { guild: 'the Old Guard' } },
    ],
    raids: [
      { name: 'Ripwych', region: 'Daggerfall', type: 'orcs', startMs: now - 60_000, endMs: now + 1_800_000, key: '17:3:9', n: 4, tg: 10, px: pixel.x + 1, py: pixel.y },
      { name: 'Gothway', region: 'Daggerfall', type: 'bandits', startMs: now + 300_000, endMs: now + 2_000_000, px: pixel.x + 60, py: pixel.y },
      { name: 'Ebon', region: 'Wayrest', type: 'knights', startMs: now - 10, endMs: now + 100_000, obj: 'Save the mill', kind: 'Burning', n: 12, tg: 10, home: false },
      { name: 'Far', region: 'Skyrim', type: 'pirates', startMs: now + 600_000, endMs: now + 900_000, home: v === 2 },
      { name: 'Old', region: 'Wayrest', type: 'orcs', startMs: now - 900_000, endMs: now - 1, px: 1, py: 1 },
      { name: 'Later', region: 'Wayrest', startMs: now + 5_000_000, endMs: now + 6_000_000 },
      { name: 'Gone', region: 'Daggerfall', startMs: now, endMs: now + 1, done: true },
    ],
  };
  if (i % 5 === 4) {
    // odd shapes the JS reads strictly: no number in null, an empty city, an empty side, a lane record with no next
    src.pixel = { x: null, y: null };
    src.sd.place = null;
    src.sd.site.cityName = '';
    src.sd.lanes[0].site.cityName = '';
    src.sd.lanes[1].rec = { s: 200000004, ph: 'gone', until: now - 1, n: 'x' };
    src.elite = { op: null, h: 2, until: now + 1000 };
    src.seats[0].battle.against = '';
    src.raids[0].key = 17;
  }
  const host = { gateFell, serpentFell, door: v !== 3 };
  const full = { ...src, gate: { ...src.gate, fellAt: (d) => gateFell[d] ?? null }, serpent: { ...src.serpent, fellAt: (d) => serpentFell[d] ?? null }, doors: host.door ? { board: () => null } : null };
  const rows = et.eventTimerRows(full);
  add('timerRows', [src, host], rows);
  add('timerGroups', [src, host], et.timerGroups(rows));
  add('boardModel', [src, host, null], eb.eventBoardModel(full));
  const off = ['raid', 'star'];
  add('boardModel', [src, host, { off, soonMs: 3_600_000, max: 5, raids: 1 }], eb.eventBoardModel(full, { shown: (k) => !off.includes(k), soonMs: 3_600_000, max: 5, raids: 1 }));
}
for (const [w, t] of [[Date.UTC(2026, 9, 18, 18, 0), Date.UTC(2026, 9, 18, 9, 30)], [Date.UTC(2026, 9, 20, 7, 5), Date.UTC(2026, 9, 18, 23, 59)], [Date.UTC(2026, 10, 3, 0, 0), Date.UTC(2026, 9, 18)], [Date.UTC(2027, 0, 1, 0, 0), Date.UTC(2026, 11, 31, 23, 0)], [Date.UTC(2028, 1, 29, 12, 0), Date.UTC(2028, 1, 1)]])
  add('localWhen', [w, t, -new Date(w).getTimezoneOffset()], et.localWhenText(w, t));
for (const [w, t] of [[9e15, 0], [1e27, 0], [Date.UTC(2026, 9, 18), 9e15]]) add('localWhen', [w, t, 0], et.localWhenText(w, t));

console.log(`events board: ${write('board.json')} cases`);
