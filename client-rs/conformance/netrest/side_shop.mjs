// The foes' health bound, the Aura Armory and the Aurum, held to the JS:
// client-rs/crates/dfo-netrest/tests/side_shop.rs reads fixtures/netrest/side_shop.json.
// Run: node client-rs/conformance/netrest/side_shop.mjs
import { netCases } from './cases.mjs';
import * as FB from '../../../src/net/foeBounds.js';
import * as AR from '../../../src/net/armoryLaw.js';
import * as AU from '../../../src/net/aurumLaw.js';

const { add, write } = netCases();
let s0 = 0x5b0b;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));
const pick = (a) => a[ri(0, a.length - 1)];

// ── foeBounds ──
add('foe.consts', [], [FB.FOE_BOUND, FB.FOE_HERO_HEALTH_MAX, [...FB.FOE_BOUND_ROWS]]);
const types = [0, 1, 16, 19, 27, 31, 35, 37, 39, 40, 42, 43, 128, 140, 146, 147, -1, 2.5, '5'];
for (let i = 0; i < 260; i++) {
  const r = { t: pick(types) };
  if (rnd() < 0.7) r.l = pick([0, 1, 2, 3, 10, 30, -1, 1.5, '4']);
  if (rnd() < 0.3) r.z = pick([1, 0, '1']);
  if (rnd() < 0.3) r.cp = pick([0, 1, 4, 7, -1, 1.5]);
  if (rnd() < 0.2) r.nm = pick(['Grim', '', 3]);
  if (rnd() < 0.2) r.gg = pick([1, 0.5]);
  if (rnd() < 0.8) r.h = pick([10, 100, 1e5, 5e6, NaN, -3]);
  if (rnd() < 0.6) r.k = pick([10, 500, 2e4, 1e7, null]);
  const o = { lane: pick(['street', 'dungeon', 'any', undefined]), wild: pick([true, false, undefined]), camp: pick([true, false, undefined]) };
  add('foe.bound', [r, o.lane ?? null, o.wild ?? null, o.camp ?? null], [FB.foeHealthBound(r, o), FB.foeStatsRefusal(r, o)]);
}
for (const r of [null, {}, { t: 'x' }]) add('foe.bound', [r, null, null, null], [FB.foeHealthBound(r), FB.foeStatsRefusal(r)]);

// ── armoryLaw ──
add('armory.consts', [], [AR.ARMORY_SLOTS, AR.ARMORY_EMPTY, AR.ARMORY_LINES, AR.ARMORY_SOURCE, AR.ARMORY_PIECES, AR.ARMORY_KEYS, AR.ARMORY_SETS, AR.ARMORY_NAME]);
for (const line of [...AR.ARMORY_LINES, 'odd']) add('armory.line', [line], [AR.armoryLinePieces(line).map((p) => p.key), AR.armoryLineKit(line)]);
for (const k of [...AR.ARMORY_KEYS, 'eternalset', 'nope', null, 5]) add('armory.ware', [k], [AR.armoryWarePieces(k), AR.armoryPieceOf(k)?.key ?? null]);
const kits = ['aaaaa', 'bbbbb', '00000', '0a000', 'a0000', '00c00', '00d0b', 'ccccc', 'aaaa', 'aaaaaa', 'ab0ba', '😀aaa', 5, null, 'a0b0x'];
for (const kit of kits) add('armory.kit', [kit], [AR.armoryKitOk(kit), AR.armoryKitPieces(kit), AR.armoryKitHeld(kit, ['burningcrown', 'eternaledge', 'crystalspurs'])]);
for (const w of [['burningcrown'], ['eternalhalo', 'burningcrown', 'crystalspurs'], { a: 'emberheart', b: 'nope' }, [], null, 'burningcrown', [5, 'eternaledge']])
  add('armory.of', [w], AR.armoryKitOf(w));
for (const kit of ['aaaaa', '00000', 'x', '0000b']) for (const slot of [...AR.ARMORY_SLOTS, 'odd']) for (const key of [null, 'burningcrown', 'eternaledge', 'insigniaarmlet', 'nope'])
  add('armory.with', [kit, slot, key], AR.armoryKitWith(kit, slot, key));

// ── aurumLaw ──
add('aurum.consts', [], [AU.AURUM_MAX, AU.AURUM_DEEDS, AU.AURUM_PACKS.map((w) => [w.id, w.aurum, w.cents]), AU.AURUM_DEAL, AU.AURUM_DAILY, AU.AURUM_DAILY_SLOTS, AU.AURUM_DAILY_FROM]);
for (const v of ['on', 'dev', 'off', 'ON', null, 1]) add('aurum.switch', [v], AU.aurumSwitchOf(v));
for (const s of [0, 1, 86400 * 4, 86400 * 4 - 1, 1.8e9, 1789344000, -5]) add('aurum.week', [s], [AU.aurumWeekOf(s), AU.aurumWeekEndMs(AU.aurumWeekOf(s))]);
for (const id of ['aurum:500', 'aurum:1100', 'aurum:2400', 'aurum:3900', 'kill:ashen', 'x', null]) add('aurum.bonus', [id], AU.aurumBonusOf(id));
for (const p of [500, 501, 1, 0, 2.5, -3]) add('aurum.deal', [p], AU.aurumDealOf(p));
for (const id of ['kill:ashen', 'icon:whitegold', 'aurum:500', null]) add('aurum.price', [id], [AU.aurumPriceOf(id), AU.aurumDayEndMs(20727)]);
const elig = [() => true, (id, d) => (d + id.length) % 3 !== 0, (id) => !id.startsWith('icon:'), (id) => id === 'kill:ashen' || id.startsWith('title')];
for (let e = 0; e < elig.length; e++) {
  const cache = {};
  const days = [20727, 20728, 20730, 20740, 20735, 20800, 20800, 20500, 20900, 1.5];
  add('aurum.daily', [e, days], days.map((d) => AU.aurumDailyOf(d, elig[e], cache)));
}
const cards = [null, {}, { open: 'yes' }, { open: true }, { open: false, balance: -50, daily: { until: 5, wares: [{ id: 'kill:ashen', held: true }, { id: 'kill:ashen' }, { id: 'nope' }, null, { id: 'icon:aurbis', held: 1 }] },
  week: { until: 0, deeds: { gate: 30, eg: 31, serpent: -1, star: 2.5, raid: 15, other: 3 } } }, { open: true, balance: 1e8, daily: 'x', week: { deeds: null } }];
for (const c of cards) add('aurum.card', [c], AU.aurumCardOf(c));

console.log('side_shop:', write('side_shop.json'));
