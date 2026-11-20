// The staff tools' pure rules (crates/dfo-powers/src/staff): every exported rule run on the real JS, its answer recorded
// for crates/dfo-powers/tests/staff.rs. Deterministic: every draw comes from a seeded mulberry32.
import { powerCases } from './cases.mjs';
import * as cmd from '../../../src/net/staffCommands.js';
import { RELAY_CFG_KEYS } from '../../../src/net/relayCfg.js';
import * as glow from '../../../src/systems/staffGlow.js';
import * as restart from '../../../src/net/restartSoon.js';
import * as mod from '../../../src/net/moderation.js';
import * as law from '../../../src/net/reportLaw.js';
import * as follow from '../../../src/net/staffFollow.js';
import * as places from '../../../src/net/staffPlaces.js';
import * as tp from '../../../src/net/staffTeleport.js';
import * as hook from '../../../src/net/staffHook.js';
import * as pr from '../../../src/net/privateReport.js';
import * as pilot from '../../../src/systems/staffBossPilot.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { GLOW_SET_FIELD } from '../../../src/systems/weaponGlow.js';
import { accountRefusalText } from '../../../src/net/accountClient.js';

const { add, write } = powerCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261120);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
/** A JSON copy, undefined dropped (as the Rust side sees the answer). */
const j = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v, (_k, x) => (x instanceof Map ? Object.fromEntries(x) : x))));

add('relayCfgKeys', [], [...RELAY_CFG_KEYS]);
add('helpLines', [], [...cmd.STAFF_HELP_LINES, glow.GLOW_HELP_LINE]);

// ---- staffCommands
const glyphSets = [[], ['dev'], ['dm'], ['shadowfang'], ['mod'], ['mod', 'dm'], ['x', 'y'], ['DEV']];
for (const g of glyphSets) {
  add('isStaff', [g], cmd.isStaff(g));
  add('quietTeleportAllowed', [g], tp.quietTeleportAllowed(g));
  add('staffPullAllowed', [g], tp.staffPullAllowed(g));
}
const lines = [
  '', '/', 'tp', '/tp', '/TP', '/tp ', '/tp Daggerfall', '/tp  Daggerfall   City ', '/tp @', '/tp @ Bob', '/tp @Bob Smith',
  '/tp 12 34', '/tp 999 499', '/tp 1000 4', '/tp 4 500', '/tp 0012 0034', '/tp 1 2 3', '/tp -1 2', '/tp 1.5 2', '/tp x'.repeat(30),
  '/tp ١٢ ٣٤', '/tpa', '/tpa @', '/tpa @Ann', '/tpa  Ann  Lee ', '/god', '/god on', '/god OFF', '/god maybe', '/god on off',
  '/fly', '/Fly on', '/fly off', '/heal', '/heal now', '/pos', '/staff', '/STAFF x', '/relay', '/relay  ', '/relay bossbody 3',
  '/relay BOSSBODY -', '/relay nope 1', '/relay gateRole', '/relay claims ' + 'v'.repeat(513), '/relay claims ' + 'v'.repeat(512),
  '/relay ' + 'k'.repeat(40) + ' 1', '/mute bob', 'hello', '/tp Wayrest', '/tp Wayrest', '/tp\u0085Wayrest',
  '/tp﻿Wayrest', '﻿/heal﻿', '/tp 😀😀', '/tp ' + '😀'.repeat(40), '/tp5', '/heal\n', '/god\ton',
];
for (const l of lines)
  for (const now of [{}, { god: true, fly: true }]) add('parseStaffCommand', [l, !!now.god, !!now.fly], cmd.parseStaffCommand(l, now));
const placeNames = ['Daggerfall', 'Daggerfall Hollow', "Ruins of Cosh Hall", 'Wayrest', 'Sentinel', "Old Rock'Hold", 'Old Rock-Hold',
  'Gothway Garden', 'Glenpoint Foundry', 'The Hall of Sentinel', '', 'Cyrodiil City', 'Imperial City', 'Shornhelm', 'Gaer'];
const typed = ['daggerfall', 'DAGGER', 'hall', "rock'hold", 'rock hold', 'old  rock', 'sentinel', 'x', '', '  ', 'imperial',
  'Daggerfall Hollow', 'city', 'gaer', 'ga', '’'];
for (const t of typed) {
  add('findPlace', [placeNames, t], (() => { const p = cmd.findPlace(placeNames.map((name) => ({ name })), t); return p ? placeNames.indexOf(p.name) : null; })());
  add('findPlayer', [placeNames, t], (() => { const p = cmd.findPlayer(placeNames.map((name) => ({ name })), t); return p ? placeNames.indexOf(p.name) : null; })());
}

// ---- staffGlow
const glowLines = ['/glow', '/glow off', '/GLOW NONE', '/glow fire', '/glow frost 1', '/glow shock 2', '/glow shock 4', '/glow arcane',
  '/glow arcane 2', '/glow crimson', '/glow brand 3', '/glow edge', '/glow fire 0x2', '/glow fire 02', '/glow fire 2.0', '/glow fire 1 2',
  '/glow purple', '/glow  Fire   3 ', 'glow fire', '/glowfire', '/glow fire +3', '/glow fire 3e0', '/glow fire NaN', '/glow off now'];
for (const l of glowLines) add('parseGlowCommand', [l], glow.parseGlowCommand(l));
const items = [
  null,
  { group: 'Weapons', name: 'Longsword', shortName: 'Sword' },
  { group: 'Weapons', name: 'Hand Wraps' },
  { group: 'Armor', name: 'Shield' },
  { group: 'Weapons' },
];
for (const r of items)
  for (const l of items)
    for (const word of ['fire3', null]) {
      const right = r && { ...r, [GLOW_SET_FIELD]: 'edge2' }, left = l && { ...l };
      const slots = [];
      slots[EQUIP_SLOTS.RightHand] = right;
      slots[EQUIP_SLOTS.LeftHand] = left;
      let changed = 0;
      const line = glow.runGlowCommand({ equipTable: slots }, { word }, () => changed++);
      add('runGlowCommand', [r, l, word], { line, changed: changed > 0, right: right?.[GLOW_SET_FIELD] ?? null, left: left?.[GLOW_SET_FIELD] ?? null });
    }

// ---- restartSoon
for (const s of [0, 4, 5, 6, 29, 30, 59, 60, 89, 90, 91, 150, 899, 900, 901, 5.5, -5, NaN, Infinity, 2 ** 53])
  add('restart', [s], { ok: restart.restartSecondsOk(s), text: Number.isFinite(s) ? restart.restartSoonText(s) : null });

// ---- moderation
const modLines = ['/mute', '/mute ', '/mute bob', '/MUTE Bob Smith 15', '/mute Bob 0', '/mute Bob 10080', '/mute Bob 10081',
  '/mute Bob 99999999999999999999', '/mute 15', '/mute  Ann  Lee   7', '/unmute', '/unmute  Ann ', '/unmute Ann 5', 'mute bob',
  '/mute bob\n5', '/mute bob  5', '/mute bob 5\n', '/mutebob', '/mute bob 0005', '/mute bob 1.5', '/Unmute bob'];
for (const l of modLines) add('parseModCommand', [l], j(mod.parseModCommand(l)));
const peers = [
  { name: 'Bob', sub: 'acct-bob-1' }, { name: 'bob', sub: 'acct-bob-1' }, { name: 'Ann Lee', sub: 'acct-ann' },
  { name: 'Ghost', sub: null }, { name: 'Twin', sub: 'acct-t1' }, { name: 'Twin', sub: 'acct-t2' }, { name: 'Zed\u0007', sub: 'acct-zed' },
  { name: 'Late', sub: '' },
];
for (const n of ['Bob', 'BOB', 'ann lee', 'Ghost', 'Twin', 'Nobody', 'Zed', 'Late', '', 'Fuck']) {
  const session = { peers: new Map(peers.map((p, i) => [`k${i}`, p])) };
  add('resolveTarget', [peers, n], mod.resolveTarget(session, n));
}
for (const [until, now] of [[0, 100], [100, 100], [101, 100], [160, 100], [161, 100], [100 + 3600, 100], [NaN, 0]])
  add('mutedText', [until, now], mod.mutedText(until, now));
{
  const notices = mod.mutedNotices();
  const steps = [[5, 0], [5, 1000], [5, 1999], [5, 2000], [6, 2001], [5, 2002], [5, 9000]];
  add('mutedNotices', [steps], steps.map(([u, at]) => notices(u, at)));
}
const refusalWords = ['server', 'auth', 'bad-minutes', 'not-moderator', 'offline'];
add('refusals', [refusalWords], Object.fromEntries(refusalWords.map((w) => [w, accountRefusalText(w)])));
const muteAnswers = [
  { ok: false, error: 'not-moderator' }, { ok: false }, { ok: true, data: {} }, { ok: true, data: { order: 'sig.ord', name: 'Bobby' } },
  { ok: true, data: { order: '' } }, { ok: true, data: { order: 'o', name: 'X' } },
];
for (const a of muteAnswers)
  for (const minutes of [0, 1, 30])
    for (const links of [0, 2]) {
      const ls = Array.from({ length: links }, (_, i) => ({ sendMuteOrder: () => i === 0 }));
      let line;
      await mod.muteNamed({ sub: 'acct-bob-1', name: 'Bob' }, minutes, { links: ls, mute: async () => a, refusal: accountRefusalText }).then((l) => (line = l));
      const carried = typeof a.data?.order === 'string' && a.data.order ? Math.min(links, 1) : 0;
      add('muteNamed', [a, minutes, carried], line);
    }

// ---- reportLaw
const kinds = ['exploit', 'bug', 'security', 'Bug', '', null, 3];
const subjects = ['ab', 'abc', '  a  b  ', 'x'.repeat(80), 'x'.repeat(81), '😀'.repeat(80), 'line\none', 'tab\there', '​ab​c', null, 5];
const bodies = ['short', 'ten chars!', '\n\n  first line  \r\n\tsecond third  \n\n', 'x'.repeat(3000), 'x'.repeat(3001), '\u0000\u0001abcdefghijk', null];
for (const k of kinds) for (const s of subjects) for (const b of bodies) add('reportWordsOf', [k, s, b], law.reportWordsOf({ kind: k, subject: s, body: b }));
const contexts = [null, [], 'x', {}, { update: '1.2.3', build: 'abcdef0', app: 'desktop' }, { update: 'x'.repeat(25), build: 'ABCDEF0', app: 'web' },
  { update: '0.1.14487+r', build: 'a'.repeat(40) }, { build: 'a'.repeat(41), app: 'browser' }, { update: 7 }];
for (const c of contexts) add('reportContextOf', [c], law.reportContextOf(c));
const id = 'abcdefghijklmnop';
const heads = [null, {}, { id, kind: 'bug', state: 'open', subject: 'Hi', sentAt: 5 }, { id, kind: 'bug', state: 'open', subject: 'Hi', sentAt: 5, read: 1 },
  { id, kind: 'bug', state: 'shut', subject: 'Hi', sentAt: 5 }, { id: 'short', kind: 'bug', state: 'open', subject: 'Hi', sentAt: 5 },
  { id, kind: 'exploit', state: 'fixed', subject: '', sentAt: 5 }, { id, kind: 'exploit', state: 'fixed', subject: 'S', sentAt: 5.5, read: true },
  { id, kind: 'security', state: 'wontfix', subject: 'S'.repeat(81), sentAt: 5 }, { id, kind: 'bug', state: 'duplicate', subject: 'S', sentAt: 9, read: true, from: 'A'.repeat(50), body: 'words', context: { app: 'desktop' } },
  { id, kind: 'bug', state: 'open', subject: 'S', sentAt: 9, from: '', body: '' }, { id, kind: 'bug', state: 'open', subject: 'S', sentAt: 9, from: 7, body: 'b'.repeat(3001) },
  { id, kind: 'bug', state: 'open', subject: 'S', sentAt: 9, body: 'fine' }];
for (const h of heads) {
  add('reportHead', [h], law.reportHead(h));
  add('reportInboxHead', [h], law.reportInboxHead(h));
  add('reportWhole', [h], law.reportWhole(h));
}
for (const s of ['abcdefgh', 'abc', 'a'.repeat(41), 'abcd-efg_h']) add('reportIds', [s], { id: law.REPORT_ID_RE.test(s), rid: law.REPORT_RID_RE.test(s) });

// ---- privateReport's pure parts
for (let n = 0; n < 6; n++) {
  const bytes = Array.from({ length: 15 }, () => int(0, 255));
  add('mintReportRid', [bytes], pr.mintReportRid((b) => b.set(bytes)));
}
for (const s of ['open', 'fixed', 'wontfix', 'duplicate', 'other']) add('reportStateText', [s], pr.reportStateText(s));
for (const k of ['exploit', 'bug', 'security', 'other']) add('reportKindText', [k], pr.reportKindText(k));
for (const [u, b, d] of [['1.2', 'abcdef0', true], ['bad update!', 'zz', false]]) add('reportContext', [u, b, d], pr.reportContext({ update: u, build: b, desktop: d }));

// ---- staffFollow
for (const v of ['world247', 'world246', 'world1000', 'world', 'World300', 'world300x', null, 'world0247'])
  add('relaySupport', [v], { follow: follow.followSupported(v), tp: tp.staffTeleportSupported(v), pull: tp.staffPullSupported(v), abyss: tp.staffAbyssWorldSupported(v) });
for (const [now, last, ch] of [[5000, 0, true], [4999, 0, true], [59999, 0, false], [60000, 0, false], [0, -Infinity, false]])
  add('whereNoteDue', [now, last, ch], follow.whereNoteDue(now, last, ch));
const owner = 'a'.repeat(32), chr = 'b'.repeat(16), ins = `.i${'0'.repeat(16)}.${'f'.repeat(8)}`;
const rooms = ['world:12,30', 'world:-3,-70', 'world:1234,5', 'dungeon:m12', 'dungeon:m12.m', 'dungeon:m12.s.c3', `dungeon:m12${ins}`, 'dungeon:m0',
  'interior:m12.5', `interior:m12.5${ins}`, `owned:${owner}.${chr}:12.5`, `owned:${owner}.${chr}:12.0`, `owned:${owner}.${chr}:boat.77`,
  `caravan:${'c'.repeat(24)}`, 'chat:world', 'battle:x', '', null, 5];
for (const rk of rooms)
  for (const ly of [undefined, 0, 2, 2.5, -1]) add('noteRoom', [{ rk, ly }], follow.noteRoom({ rk, ly }));
const notes = [null, {}, { in: 0, rk: 'world:1,2', ly: 1 }, { in: 1, rk: 'dungeon:m5' }, { in: 2, rk: 'interior:m5.1', bk: 9, ins: 'x' }, { in: 2, px: 4, py: 5 },
  { in: 0, px: 4 }, { in: '2', bk: 7 }, { in: 2, bk: null }, { in: 0, rk: null, px: 1.5, py: -2 }, { rk: ['a', null, 3] }, { rk: { a: 1 }, in: true }];
for (const n of notes) add('noteWhere', [n], follow.noteWhere(n));
const says = [null, {}, { sub: 'acct1', k: 'in', room: 'world:1,2' }, { sub: 'acct1', k: 'out', room: 'dungeon:m5', ly: 3, id: 'sock1' },
  { sub: 'acct1', k: 'in', room: 'dungeon:m5', ly: 64, id: 'x' }, { sub: 'a', k: 'in', room: 'r' }, { sub: 'acct1', k: 'on', room: 'r' },
  { sub: 'acct1', k: 'in', room: 'bad room' }, { sub: 'acct1', k: 'in', room: 'r'.repeat(129) }, { sub: 'acct1', k: 'in', room: 'é' }];
for (const s of says) add('validFollowSay', [s], follow.validFollowSay(s));

// ---- staffPlaces: a fake MapsFile and world registry, past the Bay too
const regionRows = (r) => Array.from({ length: 8 + (r % 5) }, (_, k) => ({
  longitude: int(0, 128000), latitude: int(0, 64000), locationType: pick([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0xffff, 99]),
  name: pick(['', 'Daggerfall', 'Old Rock', 'apple Hall', 'Apple hall', "Zed's", 'zed', 'Cosh', 'cosh', 'Ruins of Cosh', '_Odd', 'Abc-Def']) + (k % 3 ? '' : ` ${k}`),
}));
const TABLES = new Map();
for (let r = 0; r < 71; r++) TABLES.set(r, regionRows(r));
const WORLD = new Map();
for (let t = 1; t <= 9; t++)
  WORLD.set(t, Array.from({ length: 6 }, (_, k) => ({ name: pick(['', 'Imperial City', 'Bravil', 'chorrol', 'Skingrad', 'Leyawiin']), type: pick([0, 1, 2, 5, 6, 12]),
    location: pick([undefined, -1, -2, -77, 4, 2.5]), px: int(-3000, 3000), py: int(-3000, 3000) + k })));
const maps = {
  getRegion: (r) => ({ mapTable: TABLES.get(r) ?? [], mapNames: (TABLES.get(r) ?? []).map((x) => x.name) }),
  baseLocationCount: (r) => (r % 2 ? 6 : 99),
  getRegionName: (r) => (r % 7 === 3 ? '' : `Region ${r} ${'n'.repeat(r)}`),
  getRegionIndexAt: (x, y) => (x < 0 ? -1 : (x + y) % 75),
};
const registry = { inTheatre: (t) => WORLD.get(t) ?? [] };
add('placesData', [], {
  tables: [...TABLES.entries()].map(([r, rows]) => [r, rows]),
  world: [...WORLD.entries()].map(([t, rows]) => [t, rows.map((p) => ({ ...p, location: p.location ?? null }))]),
});
for (const t of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0xffff, 99, -1]) add('placeKind', [t], places.placeKind(t));
for (const r of [0, 1, 3, 17, 61, 62, 63, 70, 71, -1, 2.5, NaN]) add('staffPlaces', [r], places.staffPlaces(maps, r, registry));
places.gamePlaces(registry);
for (const r of [61, 62, 70]) add('staffPlacesNoMaps', [r], places.staffPlaces(null, r, registry));
for (const r of [0, 62]) {
  const row = places.staffPlaces(maps, r, registry).list[0];
  if (row) add('staffHere', [row.px, row.py], places.staffHere(maps, { x: row.px, y: row.py }));
}
for (const [x, y] of [[-5, 4], [3, 4], [100, 100], [2.5, 4]]) add('staffHere', [x, y], places.staffHere(maps, { x, y }));
add('staffHereNone', [], places.staffHere(null, { x: 1, y: 1 }));

// ---- staffTeleport's pure parts
const tpNotes = [null, {}, { px: 10, py: 20, in: 0 }, { px: 10, py: 20, in: 0, wx: 1.5, wy: -2, wz: 3e8 }, { px: 10, py: 20, in: 0, wx: 1, wy: 2, wz: 2e9 },
  { px: -900, py: 4000, in: 0, wx: 1, wy: 2, wz: 3 }, { px: 9000, py: 1, in: 0 }, { px: 1.5, py: 1, in: 0 },
  { px: 3, py: 4, in: 1, rk: 'dungeon:m77' }, { px: 3, py: 4, in: 1, rk: 'dungeon:m77.s' }, { px: 3, py: 4, in: 1, rk: 'dungeon:m77.c2' },
  { px: 3, py: 4, in: 1, rk: `dungeon:m77${ins}` }, { px: 3, py: 4, in: 1, rk: 'dungeon:m0' }, { px: 3, py: 4, in: 1, rk: 'dungeon:m9999999999' },
  { px: 3, py: 4, in: 1, rk: 'interior:m5.1' }, { px: 3, py: 4, in: 2, rk: 'interior:m5.1', bk: 0x1234 }, { px: 3, py: 4, in: 2, rk: `interior:m5.1${ins}`, bk: 7 },
  { px: 3, py: 4, in: 2, rk: `owned:${owner}.${chr}:12.300`, bk: 300 }, { px: 3, py: 4, in: 2, rk: `owned:${owner}.${chr}:12.300`, bk: 301 },
  { px: 3, py: 4, in: 2, rk: `owned:${owner}.${chr}:boat.4`, bk: 4 }, { px: 3, py: 4, in: 2, rk: 'interior:m5.1', bk: 0 },
  { px: 3, py: 4, in: 2, rk: 'interior:m5.1', bk: 2 ** 32 }, { px: 3, py: 4, rk: 'interior:m5.1', bk: 5 }, { px: -4000, py: 300, in: 2, rk: 'interior:m5.1', bk: 0xffffffff }];
for (const n of tpNotes) add('notePlace', [n], tp.notePlace(n));
for (const who of [{ name: 'Ann' }, { name: 'Ann', via: 'note' }, { name: 'Ann', fb: 'missing' }, { name: 'Ann', fb: 'mismatch' }, { name: 'Ann', via: 'x', fb: '' }])
  add('staffTpLine', [who], tp.staffTpLine(who));
const dests = [
  { kind: 'exterior', pixel: { x: 1, y: -2 }, pos: [1, 2, 3] },
  { kind: 'interior', pixel: { x: 1, y: 2 }, door: { blockIndex: 0, recordIndex: 5, doorIndex: 0, buildingKey: 5 } },
  { kind: 'interior', pixel: { x: 1, y: 2 }, door: { blockIndex: 0, recordIndex: 5, doorIndex: 0, buildingKey: 5 }, layout: 'beautiful-villages@1.0.0+beautiful-cities@2.1.0', privateRoom: 'p', ins: 'i' },
  { kind: 'interior', pixel: { x: 1, y: 2 }, layout: 'beautiful-cities@1.0.0+beautiful-cities@2.0.0' },
  { kind: 'interior', pixel: { x: 1, y: 2 }, layout: 7, door: { recordIndex: 1.5 } },
  { kind: 'interior', pixel: { x: 1, y: 2 }, sailingCabin: { uid: 4, hull: 2, origin: [1, 2.5, 3] }, cabinOwner: 'own' },
  { kind: 'dungeon', pixel: { x: 1, y: 2 }, mapId: 77, whole: true }, { kind: 'dungeon', pixel: { x: 1, y: 2 }, mapId: 77, locationKey: 'k', ins: 'w', whole: false },
  { kind: 'gate', pixel: { x: 1, y: 2 }, gate: { day: 20000 } }, { kind: 'gate', pixel: { x: 1, y: 2 }, gate: { day: 20000, c: 3 } },
  { kind: 'abyss', pixel: { x: 1, y: 2 }, abyss: { PitMapX: 5, PitMapY: 6, TemplateRegionIndex: 7, TemplateLocationIndex: 8 } },
  { kind: 'other', pixel: { x: 0.5, y: 2 } },
];
for (const d of dests) add('staffDestinationKey', [d], tp.staffDestinationKey(d));
for (const e of [...tp.STAFF_TP_ERRORS, 'nope']) add('staffTpErrorText', [e], tp.STAFF_TP_ERROR_TEXT[e] ?? null);
add('staffPullLines', ['Ann'], [tp.staffPullLine({ name: 'Ann' }), tp.staffPulledLine()]);

// ---- staffHook's pure parts
const tagAnswers = [null, {}, { list: 'x' }, { list: [] }, { list: [{ sub: 'acct1', level: 'low', why: 'w' }, { sub: 'acct1', level: 'high', why: 'h' }, { sub: 'acct1', watch: true }], dist: 200 },
  { list: [{ sub: 'acct1', level: 'high', why: 'h' }, { sub: 'acct1', level: 'low', why: 'l' }], dist: 75, esp: false, lines: 0 },
  { list: [{ sub: 'a', level: 'high' }, { sub: 'acct2', level: 'urgent' }, { sub: 'acct3', watch: 1 }, { sub: 'acct4', watch: true, why: 'nope' }, { sub: 'acct5', level: 'medium', why: 'w'.repeat(81) }], dist: 350, lines: false },
  { list: Array.from({ length: 205 }, (_, i) => ({ sub: `acct${i}`, level: 'low' })) }];
for (const m of tagAnswers) add('validTags', [m], j(hook.validTags(m)));

// ---- staffBossPilot: steps on the real module state
const pilotSteps = [];
for (let n = 0; n < 160; n++) {
  const op = pick(['start', 'start', 'stop', 'yaw', 'press', 'press', 'steer', 'steer', 'steer', 'holds', 'lost', 'target']);
  const now = n * 100;
  if (op === 'start') pilotSteps.push([op, pick(['ev1', 'ev-2', '', 'bad id', 'x'.repeat(65)]), now]);
  else if (op === 'yaw') pilotSteps.push([op, pick([0.5, -2, NaN, Infinity, 3.1])]);
  else if (op === 'press') pilotSteps.push([op, pick([0, 2, 1]), now]);
  else if (op === 'lost') pilotSteps.push([op, pick([null, false, true])]);
  else if (op === 'stop') pilotSteps.push([op]);
  else {
    const foe = { puppet: R() < 0.1, dead: R() < 0.1, raidKey: pick(['s.ev1', 's.ev-2', 'r.x', null]), staffBoss: R() < 0.9 };
    const feet = [int(-20, 20) / 2, 0, int(-20, 20) / 2];
    const peers = Array.from({ length: int(0, 4) }, () => ({ health: pick([10, 0, -1, NaN]), feet: R() < 0.9 ? [int(-20, 20) / 2, 1, int(-20, 20) / 2] : null }));
    pilotSteps.push([op, foe, feet, peers, now, pick(['swing', 'cast']), pick([0, 1.2, -2.5])]);
  }
}
{
  pilot.resetPilot();
  const out = [];
  const brain = { feet: [0, 0, 0], moving: false, yaw: 0, target: null, _blowSwing: false, _blowAt: 5 };
  for (const s of pilotSteps) {
    const [op] = s;
    if (op === 'start') out.push(pilot.pilotStart(s[1], s[2]));
    else if (op === 'stop') out.push(pilot.pilotStop() ?? null);
    else if (op === 'yaw') out.push(pilot.pilotYaw(s[1]) ?? null);
    else if (op === 'press') out.push(pilot.pilotPress(s[1], s[2]));
    else if (op === 'lost') out.push(pilot.pilotLost(s[1] === null ? null : { dead: s[1] }, 0));
    else if (op === 'target') out.push((() => { const t = pilot.pilotTarget(s[2], s[6], s[3]); return t ? s[3].indexOf(t) : null; })());
    else {
      const f = { ...s[1], ai: brain, entity: { staffBoss: s[1].staffBoss } };
      const r = op === 'steer' ? pilot.pilotSteer(f, s[2], s[3], s[4]) : pilot.pilotHolds(f, s[5], s[4]);
      out.push({ r, brain: { ...brain, feet: [...brain.feet], target: brain.target ? s[3].indexOf(brain.target) : null } });
      brain.target = null;
    }
    out.push(pilot.pilotKey());
  }
  add('pilot', [pilotSteps], out);
}

console.log(`powers/staff: ${write('staff.json')} cases`);
