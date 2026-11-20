// The nr group's small rules (crates/dfo-sysb/src/nr): the road's wanderers, Renown's loot share, the blow powers,
// the Portal Book and Stone, the refusal lines, the realm copy, the page's query, the pocket, the practice door.
import { trivialOnRoad, roadCompany, wandererCount } from '../../../src/systems/roadEncounters.js';
import { renownLootQuarters } from '../../../src/systems/renownLoot.js';
import { SET_TIER_BLOW, POWER_BLOW } from '../../../src/systems/powerBlows.js';
import * as book from '../../../src/systems/portalBook.js';
import * as stone from '../../../src/systems/portalStone.js';
import { findExistingStack } from '../../../src/systems/inventory.js';
import { portalStones } from '../../../src/systems/gate/gateSpoils.js';
import { refusedLine, unsoldLine } from '../../../src/systems/packRefusals.js';
import { itemLongName } from '../../../src/systems/item/itemInfo.js';
import { realmCopyIds } from '../../../src/systems/realmCopyMark.js';
import { pageParam, pageHas } from '../../../src/systems/pageQuery.js';
import { askHomePocket } from '../../../src/systems/pocketHome.js';
import { setStockHome } from '../../../src/systems/stockLists.js';
import * as door from '../../../src/systems/practiceDoor.js';
import { servedRecord } from '../../../src/systems/ownPowers.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const clone = (v) => JSON.parse(JSON.stringify(v));

// the road
const kinds = [0, 1, 2, 3, 4, 7, 10, 16, 19, 20, 24, 30, 32, 42, 43, 128, 140, 146, 255, -1, 2.5];
const levels = [0, 1, 2, 3, 5, 6, 9, 15, 17, 23, 30, 60, 200, -4];
for (const k of kinds) for (const l of [...levels, NaN]) c.add('trivialOnRoad', [k, l], trivialOnRoad(k, l));
for (const k of kinds) for (const l of levels) for (const r of [0, 0.05, 0.1, 0.39, 0.4, 0.99])
  c.add('roadCompany', [k, l, r], roadCompany(k, l, r));
for (const k of kinds) for (const e of [0, 1, 2, 5, -1, 1.7]) for (const co of [0, 1, 3, -2, 2.9])
  c.add('wandererCount', [k, e, co], wandererCount(k, e, co));

// Renown's share
for (const online of [true, false]) for (const r of [0, 1, 9, 10, 19, 20, 29, 30, 39, 40, 50, 999, -3, 1.5, NaN, null])
  c.add('renownLootQuarters', [online, r], renownLootQuarters({ online, renown: r }));

// the blows
const v = { more: 7, stack: 2, armed: 11 };
for (const k of Object.keys(SET_TIER_BLOW)) c.add('setTierBlow', [k, v], SET_TIER_BLOW[k](v));
c.add('setTierBlow', ['nothing', v], null);
const p = { pct: 4, max: 3, beast: 9 };
for (const k of Object.keys(POWER_BLOW)) c.add('powerBlow', [k, p], [POWER_BLOW[k].pct(p), POWER_BLOW[k].moment]);
c.add('powerBlow', ['nothing', p], null);

// the book: spots on the Bay and past it
const at = (x, y) => [x * 32768 + 100, 12.5, (499 - y) * 32768 + 50];
const spots = [
  { k: 'home', n: '', t: 'Daggerfall', m: 1234, b: 77, d: [200, 300], a: at(200, 300), w: 1.5 },
  { k: 'hall', n: 'The Wolves', t: 'Sentinel', m: 9, b: 3, d: [10, 20], a: at(10, 20), w: 0 },
  { k: 'hall', n: '', t: 'Wayrest', m: 9, b: 4, d: [10, 21], a: at(10, 21), w: -2 },
  { k: 'friend', n: 'Joker', t: 'Vivec', m: 4000000, b: 5, d: [3000, 1200], a: at(3000, 1200), w: 3 },
  { k: 'friend', n: '', t: 'Vivec', m: 1, b: 5, d: [3000, 1200], a: at(3000, 1200), w: 3 },
  { k: 'home', n: 'x', t: 'Daggerfall', m: 1, b: 1, d: [200, 300], a: at(200, 300), w: 1 },
  { k: 'home', n: '', t: '', m: 1, b: 1, d: [200, 300], a: at(200, 300), w: 1 },
  { k: 'home', n: '', t: 'Town', m: -1, b: 1, d: [200, 300], a: at(200, 300), w: 1 },
  { k: 'home', n: '', t: 'Town', m: 1, b: 1.5, d: [200, 300], a: at(200, 300), w: 1 },
  { k: 'home', n: '', t: 'Town', m: 1, b: 1, d: [200, 301], a: at(200, 300), w: 1 },
  { k: 'home', n: '', t: 'Town', m: 1, b: 1, d: [9000, 300], a: at(9000, 300), w: 1 },
  { k: 'home', n: '', t: 'Town', m: 1, b: 1, d: [-5, -600], a: at(-5, -600), w: 1 },
  { k: 'home', n: '', t: 'Town', m: 1, b: 1, d: [200, 300], a: [1, 2], w: 1 },
  { k: 'home', n: '', t: 'Town', m: 1, b: 1, d: [200, 300], a: at(200, 300), w: '1' },
  { k: 'home', n: '', t: 'Tow\nn', m: 1, b: 1, d: [200, 300], a: at(200, 300), w: 1 },
  { k: 'home', n: '', t: 'T'.repeat(41), m: 1, b: 1, d: [200, 300], a: at(200, 300), w: 1 },
  { k: 'friend', n: 'N'.repeat(60), t: 'T'.repeat(40), m: 4294967295, b: 0, d: [7000, 7000], a: at(7000, 7000), w: 1 },
  { k: 'castle', n: '', t: 'Town', m: 1, b: 1, d: [200, 300], a: at(200, 300), w: 1 },
  null, [], 'spot',
];
for (const s of spots) c.add('readPortalSpot', [s], book.readPortalSpot(s));
c.add('readPortalBook', [spots], book.readPortalBook(spots));
c.add('readPortalBook', ['x'], book.readPortalBook('x'));
const many = Array.from({ length: 14 }, (_, i) => ({ ...spots[0], b: i }));
c.add('readPortalBook', [many], book.readPortalBook(many));
for (const s of spots.slice(0, 5)) c.add('portalSpotLabel', [s], book.portalSpotLabel(s));
for (const [bk, s] of [[spots.slice(0, 3), spots[3]], [spots.slice(0, 3), { ...spots[1], t: 'Moved' }], [many, spots[3]], [many, { ...many[2], w: 9 }], [[], spots[7]], [[], spots[16]]])
  c.add('keepPortalSpot', [bk, s], book.keepPortalSpot(bk, s));
for (const i of [0, 1, 2, 5, -1]) c.add('forgetPortalSpot', [spots.slice(0, 4), i], book.forgetPortalSpot(spots.slice(0, 4), i));
const places = [
  { home: null, deed: true, mapId: 77, buildingKey: 5, town: 'Daggerfall', pixel: { x: 200, y: 300 }, at: at(200, 300), yaw: 1 },
  { home: null, deed: false, mapId: 77, buildingKey: 5, town: 'Daggerfall', pixel: { x: 200, y: 300 }, at: at(200, 300), yaw: 1 },
  { home: { own: true }, mapId: -1, buildingKey: 2 ** 32 + 3, town: 'Vivec', pixel: { x: 3000, y: 1200 }, at: at(3000, 1200), yaw: 0 },
  { home: { owner: 'Joker' }, mapId: 5, buildingKey: 5, town: 'Vivec', pixel: { x: 3000, y: 1200 }, at: at(3000, 1200), yaw: 0 },
  { home: { owner: null }, mapId: 5, buildingKey: 5, town: 'Vivec', pixel: { x: 3000, y: 1200 }, at: at(3000, 1200), yaw: 0 },
  { home: { hall: { name: 'Wolves' } }, mapId: 5, buildingKey: 5, town: null, pixel: { x: 3, y: 4 }, at: at(3, 4), yaw: 0 },
  { home: { hall: { name: 'Wolves' }, member: true }, mapId: 5, buildingKey: 5, town: 'T'.repeat(50), pixel: { x: 3, y: 4 }, at: at(3, 4), yaw: 0 },
  { home: { hall: { name: 'W'.repeat(70) } }, mapId: 5, buildingKey: 5, town: 'Town', pixel: { x: 3, y: 4 }, at: at(3, 4), yaw: 0 },
  { home: { own: true }, mapId: 5, buildingKey: 5, town: 'Town', pixel: { x: 3, y: 4 }, at: at(3, 5), yaw: 0 },
];
for (const pl of places) c.add('portalSpotOf', [pl], book.portalSpotOf(pl));
c.add('portalBookLines', [], book.portalBookLines());
for (const n of [0, 1, 2, 10]) c.add('portalBookStones', [n], book.PORTAL_BOOK_TEXT.stones(n));
c.add('portalBookFull', [], book.PORTAL_BOOK_TEXT.full());

// the stone
const flags = ['dead', 'busy', 'duel', 'siege', 'enemies', 'journey'];
for (let m = 0; m < 64; m++) {
  const h = Object.fromEntries(flags.map((f, i) => [f, !!(m & (1 << i))]));
  c.add('portalHold', [h], stone.portalHold(h));
}
const shard = (n, o = {}) => ({ group: 'Gems', templateIndex: 571, stackCount: n, ...o });
const stoneRec = (n, o = {}) => ({ ...portalStones(n), ...o });
const packs = [
  [], [shard(5)], [shard(4)], [shard(3), shard(7)], [shard(12, { locked: true }), shard(6)],
  [shard(10, { equipSlot: 3 }), shard(25)], [shard(1), { group: 'Gems', templateIndex: 571 }, shard(9)],
  [shard(100), stoneRec(65530)], [shard(100), stoneRec(65535)], [shard(40), stoneRec(10, { locked: true })],
  [shard(5000000)], [{ group: 'Weapons', templateIndex: 2 }, shard(15)],
];
for (const items of packs) {
  const st = findExistingStack(items, portalStones(1));
  const onto = st ? (st.stackCount ?? 1) : null;
  c.add('shards', [items], [stone.shardsKept(items), stone.portalStoneRoom(items), stone.portalStoneMax(items), onto]);
  for (const n of [0, 1, 2, 3, 5, 6, 1.5, -1, 1000000])
    c.add('portalStoneRefusal', [items, onto, n], stone.portalStoneRefusal(items, n));
  for (const r of ['shards', 'stack', 'count']) c.add('portalStoneRefusalText', [items, r], stone.portalStoneRefusalText(items, r));
  for (const n of [0, 1, 4, 5, 9, 16, 100]) {
    const copy = clone(items);
    const spendShards = (await import('../../../src/systems/reforge.js')).spendShards;
    c.add('spendShards', [items, n], [spendShards(copy, n), copy]);
  }
}
for (const [n, h] of [[1, 3], [2, 12], [0, 0], [2000, 12000], [1.5, 1234.5]]) c.add('portalAsk', [n, h], stone.PORTAL_TEXT.ask(n, h));
for (const n of [1, 3, 0]) c.add('portalBought', [n], stone.PORTAL_TEXT.bought(n));
for (const m of [65535, 999, 1000, 1234567]) c.add('portalFull', [m], stone.PORTAL_TEXT.full(m));
for (const [h, k] of [[3, 2], [0, 0], [1, 0]]) c.add('portalShards', [h, k], stone.PORTAL_TEXT.shards(h, k));
c.add('portalTexts', [], [stone.PORTAL_TEXT.row, stone.PORTAL_TEXT.event, stone.PORTAL_TEXT.gone, stone.PORTAL_TEXT.opened('Vivec'), stone.PORTAL_TEXT.gift(10), ...stone.portalStoneLines(), ...Object.values(stone.PORTAL_HOLD_TEXT)]);
for (const [items, i] of [[[stoneRec(3)], 0], [[stoneRec(1), shard(2)], 0], [[shard(2)], 0], [[stoneRec(2)], 1]]) {
  const copy = clone(items);
  c.add('spendPortalStone', [items, i], [stone.spendPortalStone(copy[i], copy), copy]);
}
const feetSet = [[0, 0, 0], [10.5, 3, -7.25], [1e5, -20, 3e4]];
for (const feet of feetSet) for (const yaw of [0, 1, Math.PI, -2.5, 7]) for (const g of [null, 0.5, 1, 3, 3.5, NaN]) for (const w of [null, 0.5, 1.7, 1.9, 2.4, 5, NaN]) {
  const ground = g === null ? null : () => g;
  const wall = w === null ? null : () => w;
  c.add('portalPlace', [feet, yaw, g, w], stone.portalPlace(feet, yaw, { ground, wall }));
}
const pts = [[0, 0, 0], [0.5, 0, 0.5], [0.9, 0, 0], [0.64, 1.99, 0.64], [0.64, 2.01, 0.64], [0, -2, 0.91]];
for (const f of pts) {
  c.add('insidePortal', [f, [0, 0, 0]], stone.insidePortal(f, [0, 0, 0]));
  for (const was of [null, false, true]) c.add('portalStepIn', [was, f, [0, 0, 0]], stone.portalStepIn(was, f, [0, 0, 0]));
}
const gates = [
  { id: 'abc', native: [1.234, 5.678, -9.995], dest: { pixel: { x: 200, y: 300 } }, until: 30000 },
  { id: 'x_y-Z', native: [1e6 + 0.005, 2, 3], dest: { pixel: { x: 3000, y: 1200 }, at: [1.111, 2.225, 3.335] }, until: 1500.4 },
];
for (const g of gates) for (const now of [0, 1000, 40000, 1499.9]) c.add('portalWire', [g, now], stone.portalWire(g, now));
const recs = [
  { i: 'abc', p: [1, 2, 3], d: [200, 300], r: 100 },
  { i: 'abc', p: [1, 2, 3], d: [3000, 1200], r: 30000, a: at(3000, 1200) },
  { i: 'abc', p: [1, 2, 3], d: [3000, 1200], r: 30000, a: at(3000, 1201) },
  { i: 'abc', p: [1, 2, 3], d: [3000, 1200], r: 30000, a: null },
  { i: 'abc', p: [1, 2, 3], d: [200, 300], r: 30001 },
  { i: 'abc', p: [1, 2, 3], d: [200, 300], r: 0 },
  { i: 'a'.repeat(25), p: [1, 2, 3], d: [200, 300], r: 5 },
  { i: 'a b', p: [1, 2, 3], d: [200, 300], r: 5 },
  { i: '', p: [1, 2, 3], d: [200, 300], r: 5 },
  { i: 'abc', p: [268435457, 2, 3], d: [200, 300], r: 5 },
  { i: 'abc', p: [1, 100001, 3], d: [200, 300], r: 5 },
  { i: 'abc', p: [1, 2], d: [200, 300], r: 5 },
  { i: 'abc', p: [1, 2, 3], d: [8192, 300], r: 5 },
  { i: 'abc', p: [1, 2, 3], d: [-8191, -8191], r: 5 },
  { i: 'abc', p: [1, 2, 3], d: [1.5, 300], r: 5 },
  { i: 'abc', p: [1, 2, 3], d: [200, 300], r: '5' },
  { i: 5, p: [1, 2, 3], d: [200, 300], r: 5 },
  null, [], 7,
];
for (const r of recs) c.add('validPortalRecord', [r], stone.validPortalRecord(r));

// the refusal lines
const its = [{ name: 'Thing' }, { name: '  ' }, {}, { group: 'Weapons', templateIndex: 2, material: 0 }, { name: 'Gem', group: 'Gems', templateIndex: 0 }];
const lists = [
  [], [{ it: its[0], n: 1, no: 'law' }], [{ it: its[0], n: 3, no: 'gold' }, { it: its[1], n: 1, no: 'x' }],
  [{ it: its[2], n: 0, no: 'gone' }, { it: its[3], n: 2, no: 'kept' }, { it: its[4], n: 1 }, { it: its[0], n: 1 }],
  [{ it: its[4], n: 1.5, no: 'wait' }, { it: its[1], n: 1, no: 'changed' }], [null, { it: its[1], n: 1, no: 'source' }],
];
for (const l of lists) {
  const names = l.map((r) => { try { return r ? itemLongName(r.it) : null; } catch { return null; } });
  c.add('refusedLine', [l, names], refusedLine(l));
  c.add('unsoldLine', [l, names], unsoldLine(l));
}

// the realm copy
c.add('realmCopyIds', [[
  { characterId: 'a', saveName: 'x', realmCopy: true }, { characterId: 'b', saveName: 'Copied from the realm', realmCopy: false },
  { characterId: null, saveName: 'Copied from the realm', realmCopy: true }, { characterId: 'c', saveName: 'y', realmCopy: false },
  { characterId: '', saveName: 'x', realmCopy: true }, { characterId: 'a', saveName: 'z', realmCopy: false },
]], [...realmCopyIds([
  { characterId: 'a', saveName: 'x', realmCopy: true }, { characterId: 'b', saveName: 'Copied from the realm', realmCopy: false },
  { characterId: null, saveName: 'Copied from the realm', realmCopy: true }, { characterId: 'c', saveName: 'y', realmCopy: false },
  { characterId: '', saveName: 'x', realmCopy: true }, { characterId: 'a', saveName: 'z', realmCopy: false },
])].sort());

// the query
const searches = ['', '?', '?online', '?skin=dark&air=off', 'skin=a+b&skin=c', '?blood=%6Ff%66', '?x=%E2%82%AC&y=%zz&z=%',
  '?a=1=2&&b', '?=v&k=', '?%C3%28=bad', '?renderscale=0.5#frag', '?a%20b=c%2Bd'];
for (const s of searches) for (const n of ['online', 'skin', 'air', 'blood', 'x', 'y', 'z', 'a', 'b', '', 'k', 'a b', '�(', 'renderscale'])
  c.add('pageQuery', [n, s], [pageParam(n, s), pageHas(n, s)]);

// the pocket: the level asked, the answer acted
let asked = null;
for (const [foe, a] of [[null, { ok: true, got: true, g: 5 }], [{ level: 7 }, { ok: true, got: false, g: 0 }], [{ level: 300 }, { ok: false }],
  [{ level: 0 }, null], [{ level: '12.9' }, { ok: 1, got: 1, g: 3 }], [{}, { ok: true, got: true }], [{ level: -5 }, { ok: true, got: true, g: 2 }]]) {
  setStockHome({ pocket: async (_m, lv) => { asked = lv; return a; } }, {});
  asked = 'none';
  const out = await askHomePocket(foe ? { foe } : { person: {} });
  c.add('pocket', [foe === null ? null : foe.level ?? null, foe !== null, a], [asked === undefined ? null : asked, out]);
}
setStockHome(null);

// the practice door
const entityPractice = [undefined, null, [], { 18: 2, 3: 'x' }, { 17: -1 }, { 21: 1.5 }];
for (const homed of [true, false]) {
  door.setPracticeHome(homed);
  for (const served of [true, false]) for (const free of [true, false]) {
    door.setPracticeServed(() => served);
    door.setPracticeFree(() => free);
    for (const id of [3, 16, 17, 18, 21, 0, 34]) c.add('practiceCounts', [homed, served, free, id], [door.servedCounts(id), door.serverCounts(id)]);
  }
  for (const pr of entityPractice) for (const [id, n] of [[18, 1], [3, 2], [0, 1], [17, 0], [21, -1], [16, 2.5]]) {
    const e = { practice: clone(pr ?? null) };
    if (pr === undefined) delete e.practice;
    door.notePractice(e, id, n);
    c.add('notePractice', [homed, pr ?? null, id, n], e.practice ?? null);
  }
  for (const s of [null, { status: 'open', room: 'world:12,34', layer: 2 }, { status: 'open', room: 'dungeon:m77', layer: 0 },
    { status: 'open', room: 'lobby', layer: 1 }, { status: 'closed', room: 'world:12,34' }, { status: 'open', room: 'world:-512,700', layer: 1.5 }]) {
    door.setPracticeRoom(() => s);
    c.add('practiceRoom', [homed, s], door.practiceRoom());
  }
}
door.setPracticeHome(false);
for (const v of [null, [], { 18: 2, 3: 4, 0: 1, 17: -1, 21: 1.5, 16: 0 }, { x: 1 }]) c.add('practiceSaved', [v], door.practiceSaved(v));
for (const v of [null, 'x', [0, 34, 35, -1, 1.5, '3', 4, 5, 6, 7, 8, 9, 10, 11]]) c.add('lessonsSaved', [v], door.lessonsSaved(v));
for (const e of [{ isPlayer: true, servedPlayer: true }, { isPlayer: true }, { isPlayer: false, servedPlayer: true }, { isPlayer: true, servedPlayer: 1 }])
  c.add('servedRecord', [e], servedRecord(e));

console.log(`sysb nr_small: ${c.write('nr_small.json')} cases`);
