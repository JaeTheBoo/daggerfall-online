// The might, the regions' clock, the Tides and the referee's uses, held to the JS: client-rs/crates/dfo-netrest/tests/
// laws_a.rs reads fixtures/netrest/laws_a.json. Run: node client-rs/conformance/netrest/laws_a.mjs
import { netCases } from './cases.mjs';
import * as MG from '../../../src/net/mightLaw.js';
import * as RC from '../../../src/net/regionClockLaw.js';
import * as TD from '../../../src/net/tideLaw.js';
import * as RU from '../../../src/net/refereeUses.js';

const { add, write } = netCases();
let s0 = 0x51a7e;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const odd = [0, -0, 1, -1, 2.5, -2.5, 1e9, -1e9, NaN, Infinity, -Infinity, 0.1, 7, 99, 100, 101, 999, 1000, 1001];

add('might.consts', [], [MG.MIGHT_NONE, MG.MIGHT_MOST]);
for (const p of [[], [0], [10], [-10], [NaN], [Infinity], [50, 50], [900], [1000, 1000], [0.4], [12.5, 7, 3]]) add('might.of', [p], MG.mightOf(p));
for (let i = 0; i < 60; i++) {
  const p = Array.from({ length: ri(0, 4) }, () => ri(-20, 120) + (rnd() < 0.3 ? rnd() : 0));
  add('might.of', [p], MG.mightOf(p));
}
for (const k of [...odd, '150', null, true, [150], 150, 500.5]) add('might.signed', [k], MG.mightSigned(k));

// ── the regions' clock ──
add('rc.consts', [], [RC.REGION_CLOCK_REGIONS, RC.REGION_ACTS_SETTLE_DAYS, RC.REGION_CLOCK_TURN, RC.REGION_CLOCK_MAX_LAG,
  RC.REGION_HALF_DAYS, RC.REGION_IMPULSE_MAX, RC.REGION_PROSPERITY_MAX, RC.REGION_TERM_MAX, RC.REGION_TERM_HALF]);
for (const r of [...odd, 70, 71, 69.5, '3', null]) add('rc.ok', [r], RC.regionClockOk(r));
for (const c of [0, -0, 1, 69, 70, 71, 140, -1, -72, 35.5]) {
  for (const res of [[], [3, 3, 70], [71, -1, 0, 5.5, '4', 64, 69], [70, 0, 1, 2]]) add('rc.due', [res, c], RC.regionClockDue(res, c));
}
for (let i = 0; i < 30; i++) {
  const res = Array.from({ length: ri(0, 6) }, () => ri(-3, 75));
  const c = ri(-200, 200);
  add('rc.due', [res, c], RC.regionClockDue(res, c));
}
for (const v of [0, -0, 1, -1, 3, -3, 7, -7, 2 ** 31, -(2 ** 31), 1e10, 16000, 5.7, -5.7, NaN])
  for (const n of [0, 1, 2, 31, 32, 40, -1, 1.5, NaN, Infinity]) add('rc.halved', [v, n], RC.halvedToward0(v, n));
for (const a of [...odd, 1999.9, 2000, 2001, '50', null]) add('rc.impulse', [a], RC.regionImpulse(a));
for (const [f, t] of [[0, 0], [0, 4], [3, 4], [4, 8], [-5, 3], [7, 3], [1, 100], [NaN, 4], [0, Infinity], [2.5, 9.5]]) add('rc.halvings', [f, t], RC.regionHalvings(f, t));
for (let i = 0; i < 60; i++) {
  const v = ri(-100, 17000), t = ri(-10, 40), im = ri(-50, 2500);
  add('rc.step', [v, t, im], RC.regionProsperityStep(v, t, im));
}
for (const [v, t, im] of [[NaN, 4, 5], [5, NaN, 5], [5, 4, NaN], [-0, 0, 0], [1, 8, 0], [16000, 1, 2000]]) add('rc.step', [v, t, im], RC.regionProsperityStep(v, t, im));
for (let i = 0; i < 40; i++) {
  const v = ri(0, 16500), from = ri(-5, 50), to = from + ri(-3, 30);
  const imps = rnd() < 0.3 ? null : Array.from({ length: ri(0, 30) }, () => ri(-10, 2500));
  add('rc.stepTo', [v, from, to, imps], RC.regionProsperityStepTo(v, from, to, imps && ((t) => imps[t - from - 1])));
}
for (const [v, f, t] of [[100, 0, 8], [-5, 0, 0], [20000, 0, 3], [5.9, 0, 0], [NaN, 0, 4], [1e12, 0, 1]]) add('rc.at', [v, f, t], RC.regionProsperityAt(v, f, t));
for (const v of [...odd, 600, 15999, 16000, 16001, 1e7, '600', null]) add('rc.term', [v], RC.regionTermOf(v));

// ── the Tides ──
add('tide.tables', [], [TD.TIDE_SALT, TD.TIDES.map((t) => [t.id, t.name, t.weight]), TD.TIDE_LANDS, TD.HARVEST_KINDS,
  TD.TIDE_EFFECTS.harvestYield, TD.TIDE_EFFECTS.blightYield, TD.TIDE_EFFECTS.stormsFish, TD.TIDE_EFFECTS.banditsCourier]);
for (const id of [...TD.TIDES.map((t) => t.id), 'nope', '']) add('tide.name', [id], TD.tideName(id));
for (const id of TD.TIDES.map((t) => t.id)) add('tide.words', [id], TD.TIDE_WORDS[id]);
const regions = [...Array(72).keys(), -1, 19.5, NaN, 100];
for (const r of regions) add('tide.landOf', [r], TD.tideLandOf(r));
for (const l of [...TD.TIDE_LANDS, 'skyrim', 'cyrodiil', 'nope', null]) add('tide.landName', [l], TD.tideLandName(l));
for (let w = -3; w < 200; w++) for (const l of [...TD.TIDE_LANDS, 'skyrim']) add('tide.of', [w, l], TD.tideOf(w, l));
for (const w of [NaN, 1.5, Infinity, 2 ** 53, 1e6, -0]) add('tide.of', [w, 'wayrest'], TD.tideOf(w, 'wayrest'));
for (let i = 0; i < 120; i++) {
  const w = ri(0, 5000), r = regions[ri(0, regions.length - 1)], c = rnd() < 0.8;
  add('tide.at', [w, r, c], TD.tideAt(w, r, c));
}
const ids = TD.TIDES.map((t) => t.id);
for (const r of [17, 23, 20, 19, 9, 64, 70, 31, 63, 200, NaN])
  for (const now of [...ids, null]) for (const next of [null, 'calm', 'plague', 'nope']) add('tide.line', [r, now, next], TD.tideLine(r, now, next));
for (const t of [...ids, 'nope']) for (const k of [...TD.HARVEST_KINDS, 'haul', 'body', '']) add('tide.yield', [t, k], TD.tideYield(t, k));
for (const t of [...ids, 'nope']) add('tide.courier', [t], TD.tideCourier(t));

// ── the referee's uses ──
add('ru.consts', [], [RU.SWING_FLOOR_S, RU.SWING_CREDIT_BANK, RU.SWING_PAIR_FLOOR_S, RU.REFEREE_SEND_MS, RU.REFEREE_CREDITS_MAX,
  RU.HOME_SWING_BANK, RU.CAST_CREDIT_FLOOR_S, RU.CAST_CREDIT_BANK, Object.entries(RU.SWING_SKILLS), Object.entries(RU.REFEREE_SKILLS),
  Object.entries(RU.WEAPON_SKILLS).map(([k, v]) => [Number(k), v])]);
for (const w of [-1, -0, 0, null, 113, 113.5, 130, 131, 512, 513, 563, 564, NaN, 1e9, -2]) add('ru.skillOf', [w], RU.swingSkillOf(w));
for (const a of [-1, 0, 113, -0]) for (const b of [-1, 0, 113]) add('ru.paired', [a, b], RU.pairedHands(a, b));
for (let i = 0; i < 80; i++) {
  const bank = { n: rnd() < 0.2 ? ri(0, 3) : rnd() * 3, at: ri(0, 10000) };
  const now = bank.at + ri(-2000, 3000), want = rnd() < 0.2 ? rnd() * 4 : ri(-1, 5);
  const floorS = [RU.SWING_FLOOR_S, RU.SWING_PAIR_FLOOR_S, RU.CAST_CREDIT_FLOOR_S][ri(0, 2)], cap = ri(1, 12);
  const b = { ...bank };
  const got = RU.drawSwingCredits(b, now, want, floorS, cap);
  add('ru.draw', [bank, now, want, floorS, cap], { got, bank: b });
}
for (const [now, want] of [[NaN, 1], [5000, NaN], [Infinity, 1], [-Infinity, 1]]) {
  const bank = { n: 1, at: 1000 }, b = { ...bank };
  add('ru.draw', [bank, now, want, RU.SWING_FLOOR_S, 2], { got: RU.drawSwingCredits(b, now, want, RU.SWING_FLOOR_S, 2), bank: b });
}
for (let i = 0; i < 40; i++) {
  const bank = { n: rnd() * 2, at: ri(0, 5000) }, now = bank.at + ri(-500, 2000), b = { ...bank };
  add('ru.take', [bank, now], { ok: RU.takeSwingCredit(b, now), bank: b });
}
for (let i = 0; i < 300; i++) {
  const args = [(rnd() - 0.5) * 14, ri(-50, 50), ri(-50, 50), ri(-50, 50) + rnd(), ri(-50, 50)];
  add('ru.back', args, RU.backTurned(...args));
}
for (let k = 0; k < 16; k++) add('ru.back', [0, 0, 0, Math.sin((k * Math.PI) / 8), Math.cos((k * Math.PI) / 8)], RU.backTurned(0, 0, 0, Math.sin((k * Math.PI) / 8), Math.cos((k * Math.PI) / 8)));
add('ru.back', [NaN, 0, 0, 1, 1], RU.backTurned(NaN, 0, 0, 1, 1));

console.log('laws_a:', write('laws_a.json'));
