// Part b's small leaves (crates/dfo-sysa, tests/b_small.rs): each run on the real JS with seeded inputs and recorded
// as [name, args, answer]. Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as gs from '../../../src/systems/gsWords.js';
import { setDoorRolls, doorRoll } from '../../../src/systems/doorRoll.js';
import { graphemesOf } from '../../../src/systems/graphemes.js';
import { conjuredLine } from '../../../src/systems/createItemAsk.js';
import { foeInWater, markFoeReach } from '../../../src/systems/foeReach.js';
import { tellHeldWaits, heldWaitMs, forgetHeldWaits } from '../../../src/systems/heldWaits.js';
import { ENHANCED_SOUNDS_KEY } from '../../../src/systems/enhancedSounds.js';
import { GRAVESTONE_PHRASES, randomEpitaph } from '../../../src/systems/gravestoneLore.js';
import { foeTitle } from '../../../src/systems/foeTitle.js';
import * as eb from '../../../src/systems/effectBroker.js';
import { HERO_THREAT, heroThreat } from '../../../src/systems/heroThreat.js';
import { createHeatAct } from '../../../src/systems/heatAct.js';
import { createFacetAct } from '../../../src/systems/facetAct.js';
import * as hm from '../../../src/systems/harmMark.js';
import { giftMarksOf } from '../../../src/systems/giftProofs.js';
import { HELD_SETTERS } from '../../../src/systems/heldFieldSetters.js';
import { HAND_WRAPS_TEMPLATES } from '../../../src/systems/handWraps.js';
import { FLETCH_TEMPLATES, fletchYield } from '../../../src/systems/fletching.js';

const { add, write } = sysaCases();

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
const num = (lo, hi) => Math.round((lo + R() * (hi - lo)) * 1e4) / 1e4;
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const odd = [0, -0, 1, -1, 0.5, 2147483647.5, 1e10, NaN, Infinity, -Infinity];
/** A JSON copy, as the Rust side reads it (undefined dropped). */
const j = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v, (_k, x) => (typeof x === 'number' && !Number.isFinite(x) ? `#num:${x}` : Object.is(x, -0) ? '#num:-0' : x))));

// ---- gsWords.js
add('gsWords', [], [gs.GS_UNSERVED_BODY_TEXT, gs.GS_BODY_AWAY_TEXT, gs.GS_BLOW_REFUSED_TEXT]);

// ---- doorRoll.js
for (let i = 0; i < 20; i++) {
  const served = R() < 0.5;
  const table = { evade: num(0, 1), mercy: num(0, 1) };
  const own = num(0, 1);
  setDoorRolls(served ? (n) => table[n] ?? 0.25 : null);
  const name = pick(['evade', 'mercy', 'other']);
  add('doorRoll', [served, table, name, own], doorRoll(name, () => own));
}
setDoorRolls(null);

// ---- graphemes.js
for (const s of ['', 'abc', 'a😀b', '👨‍👩‍👧 family', '🇫🇷🇩🇪', 'é', 'éx', 'नमस्ते', '\r\n', 'a‍b', '한국어'])
  add('graphemesOf', [s], graphemesOf(s));

// ---- createItemAsk.js
for (const [name, n] of [['Arrow', 12], ['Steel Dagger', 1], ['Robe', 0], ['X', 2]])
  add('conjuredLine', [name, n], conjuredLine({ name, stackCount: n }));

// ---- foeReach.js
for (let i = 0; i < 60; i++) {
  const f = R() < 0.1 ? {} : { ai: { swims: R() < 0.2, feet: R() < 0.1 ? null : [0, R() < 0.1 ? pick(odd) : num(-5, 5), 0] } };
  if (f.ai && R() < 0.5) f.ai.centreOffset = num(0, 2);
  const seaY = R() < 0.1 ? pick(odd) : num(-3, 3);
  const aboard = R() < 0.6;
  const g = j(f);
  markFoeReach([f], { aboard, seaY });
  add('foeReach', [g, seaY, aboard], [foeInWater(g, seaY), f.ai ? f.ai.unreachable : null]);
}

// ---- heldWaits.js
forgetHeldWaits();
for (let i = 0; i < 40; i++) {
  const w = R() < 0.1 ? pick([null, [1], 'x']) : { night: R() < 0.2 ? pick(odd) : num(-10, 4000), raise: num(0, 60), train: R() < 0.3 ? undefined : num(0, 5000) };
  const at = num(0, 1e6);
  tellHeldWaits(w, at);
  const nows = ['night', 'raise', 'train', 'other'].map(() => at + num(-100, 4e6));
  add('heldWaits', [j(w), at, nows], ['night', 'raise', 'train', 'other'].map((k, i) => heldWaitMs(k, nows[i])));
}

// ---- enhancedSounds.js
add('enhancedSoundsKey', [], ENHANCED_SOUNDS_KEY);

// ---- gravestoneLore.js
add('gravestonePhrases', [], [...GRAVESTONE_PHRASES]);
for (const r of [0, 0.0624, 0.0625, 0.5, 0.9999999, 1, 1.5]) add('randomEpitaph', [r], randomEpitaph(() => r));

// ---- foeTitle.js
for (let i = 0; i < 300; i++) {
  const e = {};
  const flag = (k, v) => R() < 0.2 && (e[k] = v());
  flag('wildGiant', () => pick([true, 1, 0]));
  flag('revenant', () => (R() < 0.5 ? { name: pick(['Grushnak the Kinslayer', '', 3]) } : {}));
  flag('bandName', () => pick(["Grushnak's Warband", '', 5]));
  flag('champion', () => pick(['mighty', 'thorned', '', 7]));
  flag('raidLeader', () => ({ name: pick(['Thorned Knight-Captain', '', null]) }));
  flag('staffBoss', () => pick([true, 0]));
  flag('eliteFoe', () => pick([true, 0, 'yes']));
  flag('bossTitle', () => pick(['Warded', '', 9]));
  flag('unquiet', () => pick([true, 1]));
  flag('wildFoe', () => pick([true, 0]));
  flag('bout', () => pick([true, 0]));
  flag('eventFoe', () => pick([true, 1]));
  const base = pick(['Orc Warlord', 'Rat', '', null]);
  const traits = R() < 0.8;
  add('foeTitle', [e, base, traits], foeTitle(e, base, { traits }));
}

// ---- effectBroker.js
eb.resetSyntheticTimeIncrease();
{
  const ops = Array.from({ length: 200 }, () => pick(['set', 'clear', 'claim', 'claim', 'read', 'reset']));
  const outs = ops.map((op) =>
    op === 'set' ? eb.setSyntheticTimeIncrease(true) : op === 'clear' ? eb.setSyntheticTimeIncrease(false) : op === 'claim' ? eb.claimSyntheticTimeIncrease() : op === 'read' ? eb.syntheticTimeIncrease() : (eb.resetSyntheticTimeIncrease(), null),
  );
  add('effectBroker', [ops], outs);
}

// ---- heroThreat.js
add('HERO_THREAT', [], j(HERO_THREAT));
for (let i = 0; i < 120; i++) {
  const level = R() < 0.1 ? pick(odd) : num(0, 40);
  const renown = R() < 0.2 ? null : R() < 0.1 ? pick(odd) : num(0, 60);
  add('heroThreat', [level, renown], heroThreat(level, renown));
}

// ---- heatAct.js and facetAct.js: random tick/strike runs
for (let i = 0; i < 60; i++) {
  const band = pick([1, 1.25, 1.5, 0.5, num(0, 3)]);
  const gentle = R() < 0.15;
  const act = createHeatAct({ band, gentle });
  const steps = [];
  for (let k = 0; k < 40 && !act.state.done; k++) {
    const r = R();
    if (r < 0.55) {
      const dt = R() < 0.05 ? pick(odd) : num(0, 0.3);
      act.tick(dt);
      steps.push(['tick', dt, act.glow, act.inBand]);
    } else if (r < 0.97) {
      const lead = R() < 0.1 ? pick([-1, 1, NaN, 'x']) : num(0, 0.15);
      steps.push(['strike', lead, act.strike(lead)]);
    } else {
      act.cancel();
      steps.push(['cancel']);
    }
  }
  add('heatAct', [band, gentle, j(steps.map((s) => s.slice(0, 2)))], j({ steps, report: act.report() }));
}
for (let i = 0; i < 60; i++) {
  const facets = pick([3, 5, 0, 1, 2.7]);
  const windowDeg = pick([10, 15, 0, 40, num(0, 60)]);
  const gentle = R() < 0.15;
  const draws = Array.from({ length: 12 }, () => (R() < 0.05 ? pick([-1, 2, NaN]) : num(0, 1)));
  let d = 0;
  const act = createFacetAct({ facets, windowDeg, gentle, rng: () => draws[d++ % draws.length] });
  const steps = [];
  for (let k = 0; k < 120 && !act.state.done; k++) {
    const r = R();
    if (r < 0.7) {
      const dt = R() < 0.03 ? pick(odd) : num(0, 0.6);
      act.tick(dt);
      steps.push(['tick', dt, act.bearing, act.inWindow, act.state.light]);
    } else if (r < 0.99) {
      const lead = num(0, 0.15);
      steps.push(['stop', lead, act.stop(lead), act.state.light]);
    } else {
      act.cancel();
      steps.push(['cancel']);
    }
  }
  add('facetAct', [facets, windowDeg, gentle, draws, j(steps.map((s) => s.slice(0, 2)))], j({ steps, report: act.report() }));
}

// ---- harmMark.js: a run over three foes and the player
hm._resetHarmMarkForTests();
{
  const foes = [{ id: 1 }, { id: 2 }, { id: 3 }, { id: 0, isPlayer: true }];
  const ops = [];
  const outs = [];
  let now = 0;
  for (let i = 0; i < 300; i++) {
    now += int(0, 20000);
    const k = int(0, 3);
    const op = pick(['mark', 'mark', 'struck', 'since', 'within', 'low', 'lowSince', 'end', 'mark?', 'clear', 'clearAll']);
    const arg = op === 'within' ? int(0, 60000) : op === 'lowSince' ? (R() < 0.2 ? null : now - int(0, 80000)) : null;
    let out = null;
    if (op === 'mark') hm.markPlayerHarm(foes[k], { now });
    else if (op === 'struck') hm.markPlayerHarm(foes[k], { ms: hm.HARM_MARK_STRUCK_MS, now });
    else if (op === 'since') out = hm.harmFightSince(foes[k], now);
    else if (op === 'within') out = hm.playerHarmedWithin(arg, now);
    else if (op === 'low') hm.markPlayerLow(now);
    else if (op === 'lowSince') out = hm.playerLowSince(arg);
    else if (op === 'end') hm.endPlayerFights();
    else if (op === 'mark?') out = hm.playerHarmMark(now)?.id ?? null;
    else if (op === 'clear') hm.clearPlayerHarm(foes[k]);
    else hm.clearPlayerHarm();
    ops.push([op, k, now, arg]);
    outs.push(out);
  }
  add('harmMark', [ops], outs);
}

// ---- giftProofs.js
for (let i = 0; i < 30; i++) {
  const e = {};
  for (const m of ['walletGift', 'binderGift', 'lockpickGift', 'portalGift', 'portalBookGift', 'other'])
    if (R() < 0.6) e[m] = pick([0, 1, 2, -1, 1.5, '1', null, 9007199254740992]);
  add('giftMarksOf', [e], giftMarksOf(e));
}

// ---- heldFieldSetters.js (the guilds' and the legal standing's setters)
for (const v of [null, [], [1], { a: { rank: 2 } }, 'x', 3, { b: 1, c: { d: [1, 2] } }]) {
  const ent = {};
  HELD_SETTERS.guildMemberships(ent, v);
  add('heldGuildMemberships', [v], ent.guildMemberships);
}
for (const v of [null, [], { 1: 3, 2: 'x', 3: null, 4: -5.5 }, 'x', { a: 1 }]) {
  const ent = { legalRep: { keep: 1 } };
  HELD_SETTERS.legalRep(ent, v);
  add('heldLegalRep', [v], ent.legalRep);
}
add('heldLegalRepInf', [], (() => {
  const ent = {};
  HELD_SETTERS.legalRep(ent, { a: Infinity, b: NaN, c: 2 });
  return ent.legalRep;
})());

// ---- handWraps.js
add('HAND_WRAPS_TEMPLATES', [], j(HAND_WRAPS_TEMPLATES));

// ---- fletching.js
add('FLETCH_TEMPLATES', [], [...FLETCH_TEMPLATES]);
for (const t of [8, 14, 1604, 9, 0, 132, null]) add('fletchYield', [t], fletchYield(t == null ? null : { templateIndex: t }));
// and with Roleplay & Realism: Items on (the client's default), whose patch makes the Arrow 0.1 kg: the yield still
// divides by the classic Arrow's weight
const { rriOn } = await import('../items/boot.mjs');
rriOn();
for (const t of [8, 14, 1604, 9]) add('fletchYieldRri', [t], fletchYield({ templateIndex: t }));

console.log(`sysa b_small: ${write('b_small.json')} cases`);
