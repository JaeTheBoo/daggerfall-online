// Part b's rule files (crates/dfo-sysa, tests/b_rules.rs): crewHall .. enemySpells, each run on the real JS with
// seeded inputs and recorded as [name, args, answer]. Draws are recorded beside the case so the Rust replays them.
import { sysaCases } from './cases.mjs';
import * as crew from '../../../src/systems/crewHall.js';
import { getNameBankOfRegion } from '../../../src/characters/nameHelper.js';
import * as crown from '../../../src/systems/crownHall.js';
import { isProvinceFactionId } from '../../../src/systems/faction/provinceFactions.js';
import * as dae from '../../../src/systems/daedraSummoning.js';
import * as dp from '../../../src/systems/deathPenalty.js';
import { isCasual, NO_LINEAGE } from '../../../src/systems/legacy/casual.js';
import * as dr from '../../../src/systems/deathRespawn.js';
import { maxFatigue } from '../../../src/systems/statMods.js';
import { inferVampireClan, repairLostCurses } from '../../../src/systems/curseRepair.js';
import * as hc from '../../../src/systems/healCurse.js';
import * as dis from '../../../src/systems/diseases.js';
import { savingChance, EFFECT_FLAGS } from '../../../src/systems/spellcast.js';
import { isEntityImmuneToDisease } from '../../../src/systems/effects.js';
import { INFECTION } from '../../../src/systems/infection.js';
import { healthStatusRows } from '../../../src/systems/healthStatus.js';
import * as enc from '../../../src/systems/encounters.js';
import * as es from '../../../src/systems/enemySpells.js';

const { add, write } = sysaCases();

function mulberry(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
/** A seeded stream that keeps what it drew. */
function recorder(seed, low = 0) {
  const base = mulberry(seed);
  const draws = [];
  const r = () => {
    // `low`: how often a draw is pushed under 0.04, so the rare arms (a 1-in-24 spawn, a 2% rider) are reached
    const x = base() < low ? base() * 0.04 : base();
    draws.push(x);
    return x;
  };
  return { r, draws };
}
const R = mulberry(0xb5b5);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const quiet = (fn) => {
  const e = console.error, i = console.info, w = console.warn, l = console.log;
  console.error = console.info = console.warn = console.log = () => {};
  try {
    return fn();
  } finally {
    Object.assign(console, { error: e, info: i, warn: w, log: l });
  }
};

// ---- crewHall.js
for (let i = 0; i < 40; i++) {
  const fee = pick([0, 180, 250.7, -5, NaN, 1e10, int(0, 2000)]);
  const raise = pick([0, 1, 3, 2.9, -1, NaN, int(0, 20)]);
  add('hireCharge', [fee, raise], crew.hireCharge(fee, raise));
}
for (const id of ['12:345:2', '0:0:0', 'x', '', '9:abc:1', '4: 17 :0', '5:-3:1', '7:1e3:0'])
  add('recruitDay', [id], crew.recruitDay(id));
for (const g of ['green', 'able', 'seasoned', 'veteran', 'nope'])
  for (const t of ['First Mate', 'Bosun', 'Gunner', 'Cook', 'Bard', 'Juggler'])
    add('recruitFee', [g, t], crew.recruitFee(g, t));
for (let i = 0; i < 30; i++) {
  const mapId = pick([int(0, 0xffffffff), int(0, 5000), -7, 123.5]);
  const day = pick([int(0, 9000), 0, -4, NaN, 12.7]);
  const regionIndex = pick([int(0, 61), 17, 63, -1, 2.5]);
  const all = crew.recruitsOf({ mapId, day, regionIndex });
  const serving = i % 3 === 0 ? [all[1]?.id, all[4]?.id].filter(Boolean) : [];
  const bank = getNameBankOfRegion(Number.isInteger(regionIndex) ? regionIndex : -1);
  add('recruitsOf', [mapId, day, regionIndex, serving, bank, all.map((r) => r.name)], crew.recruitsOf({ mapId, day, regionIndex, serving }));
}
for (let i = 0; i < 60; i++) {
  const o = {
    hull: pick([0, 1, 2, 3, 4, 5, 6, 9, -1, 1.5]),
    crew: pick([0, 3, 6, 12, 30, NaN, int(0, 80)]),
    maxCrew: pick([0, 6, 12, 24, 40, 80, NaN]),
    hands: pick([0, 1, 2, 3, 5, 9, -2, 2.6]),
  };
  add('enlistPlan', [o.hull, o.crew, o.maxCrew, o.hands], crew.enlistPlan(o));
}
for (const c of [0, 1, 3, 6, 7, 12, -3, NaN]) add('releasePlan', [c], crew.releasePlan({ crew: c }));
for (const t of ['First Mate', 'Bosun', 'Gunner', 'Carpenter', 'Lookout', 'Cook', 'Deckhand', 'Bard', 'bard', 'Juggler'])
  add('isRecruitTrade', [t], crew.isRecruitTrade(t));
const CT = crew.CREW_HALL_TEXT;
add('crewText', [], [
  CT.signed('Ann', 'Cook', 'the Gull'),
  CT.swapped('Ann', 'Cook', 'the Gull', 'Bo'),
  CT.short(1234567),
  CT.short(180),
  CT.paidOff('Ann', 'the Gull'),
  CT.steppedUp('Ann', 'the Gull', 'Bo'),
  CT.sameName('Ann'),
  CT.ashore('Ann'),
  CT.gone, CT.newDay, CT.lastMan, CT.full, CT.noPlace, CT.noCrew, CT.fighting, CT.noShip, CT.noSea,
]);

// ---- crownHall.js
for (let i = 0; i < 20; i++) {
  const region = pick([int(0, 61), 3, 70, 2.5, null]);
  const list = [];
  for (let k = 0; k < 8; k++)
    list.push({ id: 100 + k, type: pick([7, 4, 1]), region: int(0, 4), children: R() < 0.8 ? [100 + int(0, 9)] : [] });
  const m = new Map(list.map((f) => [f.id, f]));
  add('crownRulerFactionId', [list, region], crown.crownRulerFactionId(m, region));
}
/** The box room both sides cast against: walls at lo..hi, the floor gone where `open`. */
const boxRay = (lo, hi, open) => (o, d, max) => {
  let best = Infinity;
  for (let k = 0; k < 3; k++) {
    if (d[k] === 0) continue;
    for (const [plane, isFloor] of [[lo[k], k === 1], [hi[k], false]]) {
      if (isFloor && open) continue;
      const t = (plane - o[k]) / d[k];
      if (t > 1e-9 && t <= max && t < best) best = t;
    }
  }
  return best;
};
for (let i = 0; i < 40; i++) {
  const lo = [-int(2, 12) - R(), -R() * 0.3, -int(2, 12) - R()];
  const hi = [int(2, 12) + R(), pick([2.8, 3.5, 4, 6, 2.2]), int(2, 12) + R()];
  const open = i % 13 === 5;
  const at = { x: lo[0] + (hi[0] - lo[0]) * R(), y: 0.9, z: lo[2] + (hi[2] - lo[2]) * R() };
  add('crownHallPlan', [lo, hi, open, [at.x, at.y, at.z]], crown.crownHallPlan(at, boxRay(lo, hi, open)));
}
for (const ruler of [null, 201, 852, 1500, 60, 202]) {
  const people = [{ factionID: 5 }, { factionID: 852 }, { factionID: ruler === 202 ? 202 : 7 }];
  const ids = people.map((p) => p.factionID);
  const here = crown.crownRulerHere(people, ruler);
  add('crownRulerHere', [ids, ruler, ruler != null && isProvinceFactionId(ruler)], here ? people.indexOf(here) : null);
}
add('crownText', [], [crown.CROWN_HALL_TEXT.board, crown.CROWN_HALL_TEXT.chest, crown.CROWN_HALL_TEXT.chestShut('Mages'), crown.CROWN_HALL_TEXT.chestShut('')]);

// ---- daedraSummoning.js
const daedraRow = (d) => (d ? { factionId: d.factionId, quest: d.quest, dayOfYear: d.dayOfYear, name: d.name } : null);
for (const o of [{}, { online: true }, { online: true, factionId: 419 }, { online: true, factionType: 8 }, { online: true, factionId: 5, factionType: 2 }])
  add('summonsByName', [o.factionId ?? 0, o.factionType ?? null, !!o.online], dae.summonsByName(o));
add('PRINCES_BY_NAME', [], dae.PRINCES_BY_NAME.map((d) => d.name));
const rowsCases = [
  [{ text: 'Today is %dat, the day of summoning for %dae. Do you, %pcn,', center: true }, { text: 'wish to risk', center: false }],
  ['Plain row one. Rest', 'row two'],
  [{ text: 'No stop here', center: true }],
  [{ text: 'Ends here.', center: true }],
  ['A! B? C', { text: 'more', center: true }],
  [{ text: 'x.y and z.', center: false }, 'tail'],
];
for (const rows of rowsCases) add('summonQuestionRows', [rows], dae.summonQuestionRows(rows));
for (const n of [0, 10, -20, 55.5]) add('summoningCost', [n], dae.summoningCost(n));
for (const [a, b] of [[0, 30], [20, 0], [-5, 30]]) add('summoningChance', [a, b], dae.summoningChance(a, b));
for (let i = 0; i < 40; i++) {
  const factionId = pick([419, 300, 12]);
  const factionType = pick([8, 2, null]);
  const dayOfYear = pick([155, 1, 0, 46, 360, int(0, 365)]);
  const rerollDay = pick([dayOfYear, int(0, 3)]);
  const state = pick([null, {}, { daedraSummonIndex: 0, daedraSummonDay: rerollDay }, { daedraSummonIndex: 5, daedraSummonDay: rerollDay }, { daedraSummonIndex: 5, daedraSummonDay: -1 }]);
  const before = clone(state);
  const { r, draws } = recorder(1000 + i);
  const got = dae.daedraForSummoner({ factionId, factionType, dayOfYear, rerollDay, state, rolls: r });
  add('daedraForSummoner', [factionId, factionType, dayOfYear, rerollDay, before, draws], [daedraRow(got), clone(state)]);
}
for (const d of dae.DAEDRA)
  for (const w of [{}, { raining: true }, { storming: true }]) add('weatherBonus', [d.name, !!w.raining, !!w.storming], dae.weatherBonus(d, w));
add('weatherBonus', [null, false, false], dae.weatherBonus(null));
for (let i = 0; i < 60; i++) {
  const d = pick(dae.DAEDRA);
  const o = {
    daedra: d,
    summonerRep: pick([0, 10, 50, 199, 200]),
    summonerGuildGroup: pick([null, 22, 3]),
    gold: pick([0, 150000, 200000, 1e6]),
    raining: R() < 0.3,
    storming: R() < 0.3,
  };
  const rep = int(-30, 60);
  const summoned = R() < 0.3;
  const offers = R() < 0.7;
  const { r, draws } = recorder(2000 + i);
  const got = quiet(() =>
    dae.attemptSummoning({ ...o, daedraRep: () => rep, hasSummoned: () => summoned, offerQuest: () => (offers ? { q: 1 } : null), rolls: r }),
  );
  const ans = { ...got, daedra: got.daedra ? got.daedra.name : undefined, offered: undefined };
  add('attemptSummoning', [d.name, o.summonerRep, o.summonerGuildGroup, o.gold, o.raining, o.storming, rep, summoned, offers, draws], clone(ans));
}
add('noQuestText', ['Mephala'], dae.noQuestText({ factionId: 3, name: 'Mephala' }));

// ---- deathPenalty.js
for (const g of [0, 9, 10, 99, 1234.9, -50, NaN, Infinity]) add('deathGoldLoss', [g], dp.deathGoldLoss(g));
for (const n of [0, 1, 25, 1234567, -3]) add('deathPenaltyText', [n], dp.deathPenaltyText(n));
for (const n of [0, 1, 2, 1500, -1, NaN])
  for (const roll of [0, 0.3, 0.6, 0.99]) add('deathPenaltyLine', [n, roll], dp.deathPenaltyLine(n, () => roll));
for (let run = 0; run < 25; run++) {
  dp.setDeathHome(null);
  dp.stateDeathLoss(null);
  const ops = [];
  const outs = [];
  for (let k = 0; k < 12; k++) {
    const op = pick(['state', 'state', 'stated', 'home', 'left', 'held', 'told', 'told', 'shown', 'apply', 'apply']);
    let arg = null;
    let out = null;
    if (op === 'state') {
      arg = pick([0, 15, 250, -3, 2.5, null, 1e300]);
      dp.stateDeathLoss(arg);
    } else if (op === 'stated') out = dp.statedDeathLoss();
    else if (op === 'home') {
      arg = pick([1, 2, null]);
      dp.setDeathHome(arg);
    } else if (op === 'left') {
      arg = pick([1, 2]);
      dp.deathHomeLeft(arg);
    } else if (op === 'held') out = dp.deathHomeHeld();
    else if (op === 'told') {
      arg = pick([{ c: -40, dl: 40 }, { c: 25, dr: 25 }, { c: -5, dl: 6 }, { c: 0 }, { c: -7, dl: 7, dr: 7 }]);
      const said = [];
      dp.deathChangeTold(arg, (t) => said.push(t));
      out = said;
    } else if (op === 'shown') {
      arg = int(0, 500);
      out = dp.deathLossShown(arg);
    } else {
      const casual = R() < 0.2;
      const p = { goldPieces: pick([0, 37, 1000, 12345]) };
      if (casual) p.legacyChoice = NO_LINEAGE;
      arg = [p.goldPieces, isCasual(p)];
      const lost = dp.applyDeathPenalty(p);
      out = [lost, p.goldPieces];
    }
    ops.push([op, arg]);
    outs.push(out);
  }
  add('deathPenaltyRun', [ops], outs);
}
dp.setDeathHome(null);
dp.stateDeathLoss(null);

// ---- deathRespawn.js
const rowOf = () =>
  R() < 0.1
    ? null
    : { locationType: pick([0, 1, 2, 5, 12, 12, 7, 3]), dungeonType: pick([18, 18, 2, null]), longitude: int(0, 1000 * 128), latitude: int(0, 500 * 128) };
for (let i = 0; i < 30; i++) {
  const table = Array.from({ length: int(0, 14) }, rowOf);
  const at = { x: pick([int(0, 999), 2500, -40]), y: pick([int(0, 499), 1800]) };
  const noTemple = i % 4 === 1;
  const accept = noTemple ? (h) => h.kind !== 'temple' : null;
  add('nearestSafeLocation', [table, [at.x, at.y], noTemple], dr.nearestSafeLocation(table, at, accept));
  add('undergroundWakeSpot', [table, [at.x, at.y]], dr.undergroundWakeSpot(table, at));
}
for (let i = 0; i < 12; i++) {
  const regions = Array.from({ length: int(0, 4) }, () => Array.from({ length: int(0, 6) }, rowOf));
  const at = { x: int(0, 999), y: int(0, 499) };
  const maps = { regionCount: regions.length, getRegion: (r) => ({ mapTable: regions[r] }) };
  add('nearestSafeLocationAnywhere', [regions, [at.x, at.y]], dr.nearestSafeLocationAnywhere(maps, at));
}
// TAMRIEL-WIDE: the world registry's places run past the Bay (pixels past 1000 x 500).
for (let i = 0; i < 25; i++) {
  const lists = Array.from({ length: int(1, 3) }, () =>
    Array.from({ length: int(0, 8) }, () => {
      const p = { px: int(0, 4000), py: int(0, 3000), dungeonType: pick([18, 2, undefined]) };
      if (R() < 0.5) p.type = pick([0, 1, 2, 5, 12, 9]);
      else p.locationType = pick([0, 5, 12, 4]);
      return p;
    }),
  );
  const at = { x: pick([int(0, 4000), 2600]), y: pick([int(0, 3000), 2100]) };
  const noCity = i % 3 === 2;
  const hit = dr.nearestSafePlace(lists, at, noCity ? (h) => h.kind !== 'city' : null);
  let where = null;
  if (hit) lists.forEach((l, li) => l.forEach((p, pi) => p === hit.place && (where = [li, pi])));
  add('nearestSafePlace', [clone(lists), [at.x, at.y], noCity], hit ? [{ kind: hit.kind, locationIndex: hit.locationIndex, mapPixel: hit.mapPixel }, where] : null);
}
for (const k of ['temple', 'city', 'graveyard', 'dungeon', 'hour', 'other'])
  for (const roll of [0, 0.5, 0.999]) add('respawnFlavorText', [k, roll], dr.respawnFlavorText(k, () => roll));
for (const m of [0, 1, 3, 100, 77.7, -10, NaN, Infinity, null]) add('respawnHealth', [m], dr.respawnHealth(m));
for (const k of ['temple', 'city', 'graveyard', 'dungeon', 'other']) add('undergroundWakeText', [k], dr.undergroundWakeText(k));
const KINDS = ['poison', 'continuousDamage', 'transferHealth', 'paralyze', 'silenced', 'continuousDamageFatigue', 'continuousDamageSpellPoints', 'disease', 'buff'];
const effectsOf = () => Array.from({ length: int(0, 6) }, () => ({ kind: pick(KINDS), n: int(0, 9) }));
for (let i = 0; i < 30; i++) {
  const e = { activeEffects: effectsOf() };
  if (R() < 0.7) e.survival = { exposure: pick([0, 3, null, '0', -0]), wet: pick([0, 0.4, undefined]) };
  const a = clone(e), b = clone(e), c = clone(e);
  add('endLethalDrains', [clone(e)], [dr.endLethalDrains(a), a]);
  add('endDeathHolds', [clone(e)], [dr.endDeathHolds(b), b]);
  add('endLethalExposure', [clone(e)], [dr.endLethalExposure(c), c]);
}
for (let i = 0; i < 25; i++) {
  let e = {
    health: pick([0, -5, 30, NaN, 1]),
    maxHealth: pick([100, 57, NaN, 0]),
    fatigue: pick([0, 500, -3, 9000]),
    activeEffects: effectsOf(),
  };
  if (R() < 0.5) e.survival = { exposure: pick([0, 8]), wet: pick([0, 1]) };
  e = clone(e); // NaN reads null on both sides, as a save carries it
  const force = R() < 0.3;
  const mf = maxFatigue(clone(e));
  const got = clone(e);
  const res = dr.reviveForPlay(got, { force });
  add('reviveForPlay', [clone(e), force, mf], [res, got]);
}

// ---- curseRepair.js
for (const ids of [[85], [50, 1], [11, 12, 13], [11, 12], [23, 6, 20], [20, 33], [], [64, 94], [null, 17]])
  add('inferVampireClan', [ids], inferVampireClan(ids));
const spellSets = [
  [],
  [{ tag: 'vampire', index: 85 }, { tag: 'vampire', index: 3 }],
  [{ tag: 'vampire', index: 1 }],
  [{ tag: 'lycanthrope', index: 92 }],
  [{ tag: 'vampire', index: 20 }, { tag: 'vampire', index: 33 }, { tag: 'lycanthrope', index: 92 }],
  [{ tag: 'other', index: 85 }],
];
for (let i = 0; i < 30; i++) {
  const e = { spells: clone(pick(spellSets)), activeEffects: [] };
  const w = int(0, 5);
  if (w === 1) e.activeEffects.push({ kind: 'racialOverride', racial: pick(['vampirism', 'lycanthropy']), ended: R() < 0.5 });
  if (w === 2) e.activeEffects.push({ kind: 'disease', infection: 'Vampirism-Infection', ended: R() < 0.5 });
  if (w === 3) e.racialOverridePending = true;
  if (w === 4) e.racialOverride = { racial: 'vampirism' };
  const strain = pick([1, 2]);
  const before = clone(e);
  const got = quiet(() => repairLostCurses(e, { lycanthropyType: strain }));
  let ans = got;
  if (got === 'vampirism') ans = ['vampirism', inferVampireClan(before.spells.filter((s) => s.tag === 'vampire').map((s) => s.index))];
  if (got === 'lycanthropy') ans = ['lycanthropy', strain];
  add('repairLostCurses', [before, strain], ans);
}

// ---- healCurse.js
for (const [p, q] of [[1000, 10], [1000, 0], [800, 20], [1500, 25], [1000, -3], [0, 10], [1234, 7.9], [NaN, 10]])
  add('healCursePrice', [p, q], hc.healCursePrice({ priceAdjustment: p, quality: q }));
const curseEffects = () => {
  const out = [];
  for (let k = int(0, 3); k > 0; k--)
    out.push(
      pick([
        { kind: 'racialOverride', racial: 'vampirism' },
        { kind: 'racialOverride', racial: 'lycanthropy', ended: R() < 0.4 },
        { kind: 'disease', infection: 'Vampirism-Infection' },
        { kind: 'disease', infection: 'Werewolf-Infection', ended: R() < 0.4 },
        { kind: 'disease', infection: 'Plague-ish' },
        { kind: 'disease', infection: true, key: 'LYCAN-x' },
        { kind: 'disease', disease: 3 },
      ]),
    );
  return out;
};
for (let i = 0; i < 30; i++) {
  const e = { activeEffects: curseEffects(), goldPieces: pick([0, 5000, 20000]) };
  const p = pick([1000, 700]), q = pick([10, 3]);
  add('curseOf', [clone(e)], hc.curseOf(e));
  add('bearsCurse', [clone(e)], hc.bearsCurse(e));
  add('healCurseOffer', [clone(e), p, q], hc.healCurseOffer(e, { priceAdjustment: p, quality: q }));
  const paid = hc.healCursePaid(clone(e), { priceAdjustment: p, quality: q });
  add('healCursePaid', [clone(e), p, q, e.goldPieces], { kind: paid.kind, cost: paid.cost });
}
for (const c of [{ vampire: true, were: false, blood: 0 }, { vampire: false, were: true, blood: 0 }, { vampire: false, were: false, blood: 2 }])
  add('healCurseText', [c, 13200], [hc.healCurseText.offer(13200, c), hc.healCurseText.poor(13200), hc.healCurseText.none, hc.healCurseText.lifted]);

// ---- diseases.js
add('DISEASE_DATA', [], dis.DISEASE_DATA);
add('DISEASE_NAMES', [], dis.DISEASE_NAMES);
add('diseaseLists', [], [dis.DISEASE_LIST_A, dis.DISEASE_LIST_B, dis.DISEASE_LIST_C]);
add('CLASSIC_HIT_ARM', [], dis.CLASSIC_HIT_ARM);
const target = () => ({
  isPlayer: R() < 0.85,
  level: pick([1, 2, 5, 12, undefined]),
  activeEffects: R() < 0.5 ? [{ kind: 'disease', disease: pick([1, 3, 7]), ended: R() < 0.3 }] : undefined,
});
for (let i = 0; i < 40; i++) {
  const t = target();
  const type = int(0, 16);
  const day = int(0, 400);
  const special = R() < 0.2;
  const immune = isEntityImmuneToDisease(t);
  const before = clone(t);
  const { r, draws } = recorder(3000 + i);
  const got = quiet(() => dis.startDisease(t, type, day, r, { specialInfection: special }));
  add('startDisease', [before, type, day, special, immune, draws], [got ? t.activeEffects.length - 1 : null, clone(t)]);
}
const sinks = (log) => ({
  hurt: (n) => log.push(['hurt', n]),
  drainFatigue: (n) => log.push(['fat', n]),
  drainMagicka: (n) => log.push(['spl', n]),
});
for (let i = 0; i < 40; i++) {
  const t = { isPlayer: true, level: 5 };
  const { r: r0 } = recorder(4000 + i);
  quiet(() => dis.startDisease(t, int(0, 16), 10, r0));
  quiet(() => dis.startDisease(t, int(0, 16), 10, r0));
  if (R() < 0.3) t.activeEffects.push({ kind: 'disease', infection: 'Werewolf-Infection', lastDay: 3 });
  if (t.activeEffects?.[0] && R() < 0.3) t.activeEffects[0].daysOfSymptomsLeft = pick([1, 254, 2]);
  const before = clone(t);
  const day = pick([10, 11, 13, 40, 10.5]);
  const { r, draws } = recorder(5000 + i);
  const log = [];
  let alerts = 0;
  dis.updateDiseases(t, day, sinks(log), r, () => alerts++);
  add('updateDiseases', [before, day, draws], [alerts, log, clone(t)]);
  add('diseaseCounts', [clone(t)], [dis.diseaseCount(t), dis.curableDiseaseCount(t), (t.activeEffects ?? []).map(dis.diseaseIncubating)]);
}
const saveOf = (t) => {
  const sc = savingChance(2, EFFECT_FLAGS.Disease, t, 0, 0);
  return [!!sc.immune, sc.chance];
};
for (let i = 0; i < 40; i++) {
  const t = target();
  const list = pick([dis.DISEASE_LIST_A, dis.DISEASE_LIST_B, dis.DISEASE_LIST_C, []]);
  const before = clone(t);
  const save = saveOf(t);
  const immune = isEntityImmuneToDisease(t);
  const { r, draws } = recorder(6000 + i, 0.2);
  const got = quiet(() => dis.inflictDisease(t, list, { rolls: r, currentDay: 77 }));
  add('inflictDisease', [before, [...list], save, immune, draws], [got ? got.disease : null, clone(t)]);
}
for (let i = 0; i < 300; i++) {
  const arm = int(0, 10);
  const t = target();
  if (R() < 0.2) (t.activeEffects ??= []).push({ kind: 'paralyze' });
  const before = clone(t);
  const save = saveOf(t);
  const immune = isEntityImmuneToDisease(t);
  const { r, draws } = recorder(7000 + i, 0.5);
  const log = [];
  const rider = [];
  quiet(() =>
    dis.runMonsterHitArm(arm, {}, t, 9, {
      rolls: r,
      currentDay: 50,
      sinks: sinks(log),
      readySpell: (n) => rider.push(['spell', n]),
    }),
  );
  // startInfection is infection.js's (it may refuse): the case records that the arm asked it, and drops its entry
  const strain = { 4: INFECTION.Werewolf, 6: INFECTION.Wereboar, 9: INFECTION.Vampirism }[arm];
  if (strain && draws[0] * 100 <= dis.SPECIAL_INFECTION_CHANCE && before.isPlayer) rider.push(['infection', strain]);
  const plain = { ...t, activeEffects: (t.activeEffects ?? []).filter((a) => !a.infection) };
  if (!before.activeEffects && !plain.activeEffects.length) delete plain.activeEffects;
  add('runMonsterHitArm', [arm, before, save, immune, draws], [rider, log, clone(plain)]);
}

// ---- healthStatus.js
const rowsFn = (shape) => (id) => (shape === 'plain' ? [`row ${id}`] : shape === 'none' ? null : [{ text: `row ${id}`, center: true }]);
for (let i = 0; i < 30; i++) {
  const effs = [];
  for (let k = int(0, 4); k > 0; k--)
    effs.push(
      pick([
        { kind: 'disease', disease: int(0, 16), incubationOver: R() < 0.5 },
        { kind: 'disease', disease: int(0, 16), incubationOver: true, ended: true },
        { kind: 'disease', infection: 'Vampirism-Infection' },
        { kind: 'poison', state: pick(['waiting', 'active']) },
        { kind: 'poison', ended: true },
        { kind: 'buff' },
      ]),
    );
  const e = { activeEffects: effs };
  const shape = pick(['plain', 'record', 'none']);
  add('healthStatusRows', [clone(e), shape], healthStatusRows(e, rowsFn(shape)));
}

// ---- encounters.js
add('ENCOUNTER_TABLES', [], enc.ENCOUNTER_TABLES);
for (const m of [0, 11, 12, 143, 144, 150, 1440, 1451.5, -12, NaN]) add('timeForSpawn', [m], enc.timeForSpawn(m));
for (const r of [0, 0.04, 0.5, 0.999])
  add('rolls', [r], [enc.rollLocationNight(r), enc.rollWildernessDay(r), enc.rollWildernessNight(r), enc.rollDungeon(true, r), enc.rollDungeon(false, r)]);
const ctxOf = () => {
  const c = { underwater: R() < 0.05, inLocationRect: R() < 0.3, isDay: R() < 0.5 };
  const w = R();
  if (w < 0.25) c.dungeonType = int(0, 18);
  else if (w < 0.4) c.buildingType = pick([0, 2, 7, 11, 15, 20, 99]);
  else if (w < 0.5) c.fauna = [int(20, 40), int(20, 40), int(20, 40)];
  else c.climateIndex = pick([223, 224, 226, 228, 230, 231, 232, 233, 225]);
  if (R() < 0.8) c.playerLevel = pick([1, 2, 5, 9, 15, 20, 30]);
  if (R() < 0.1) c.table = [int(1, 50), int(1, 50), int(1, 50)];
  return c;
};
for (let i = 0; i < 80; i++) {
  const c = ctxOf();
  add('resolveEncounterTableIndex', [c], enc.resolveEncounterTableIndex(c));
  const { r, draws } = recorder(8000 + i);
  add('chooseRandomEnemy', [c, draws], enc.chooseRandomEnemy(c, r));
}
for (let i = 0; i < 300; i++) {
  const c = {
    ...ctxOf(),
    inside: R() < 0.4,
    inDungeon: R() < 0.5,
    isResting: R() < 0.6,
    enemyAlertActive: R() < 0.5,
    gameMinutes: pick([0, 144, 288 + 5, 13, int(0, 20000), 1440 * 3 + 2]),
    preventEnemySpawns: R() < 0.1,
  };
  if (R() < 0.3) c.skyMinutes = pick([100, 700, 1200, NaN]);
  if (R() < 0.3) c.restAsks = pick([1, 3, 8, 0, 2.7, NaN]);
  const { r, draws } = recorder(9000 + i, 0.4);
  const q = i % 17 === 3;
  const got = q ? enc.quietNights(() => enc.intermittentEnemySpawn(c, r)) : enc.intermittentEnemySpawn(c, r);
  add('intermittentEnemySpawn', [c, q, draws], got);
}
for (let i = 0; i < 30; i++) {
  const o = { legalRep: pick([0, -10, -11, -80, 5]), severePunishmentFlags: pick([0, 1, 2, 3]) };
  const { r, draws } = recorder(10000 + i, 0.5);
  add('passiveGuardSpawns', [o.legalRep, o.severePunishmentFlags, draws], enc.passiveGuardSpawns(o, r));
}
for (let run = 0; run < 10; run++) {
  const e = {};
  const ops = [];
  const outs = [];
  for (let k = 0; k < 8; k++) {
    const now = int(0, 3000);
    if (R() < 0.5) {
      const a = R() < 0.6;
      enc.setEnemyAlert(e, a, now);
      ops.push(['set', a, now]);
    } else {
      enc.decayEnemyAlert(e, now);
      ops.push(['decay', null, now]);
    }
    outs.push([!!e.enemyAlertActive, e.lastEnemyAlertTime ?? null]);
  }
  add('enemyAlert', [ops], outs);
}
const foeOf = () => {
  if (R() < 0.05) return null;
  const f = { dead: R() < 0.1 };
  if (R() < 0.93) {
    f.ai = {
      detected: R() < 0.5,
      inSight: R() < 0.5,
      wouldBeSpawned: R() < 0.3,
      unreachable: R() < 0.1,
      giveUpTimer: pick([0, 2, undefined]),
    };
    if (R() < 0.5) f.ai.targetIsLocalPlayer = R() < 0.6;
    if (R() < 0.3) f.ai.isHostile = R() < 0.5;
    if (R() < 0.6) f.ai._dist = pick([3, 11, 12, 13, 40]);
    if (R() < 0.3) f.ai._distLocal = pick([5, 20]);
    if (R() < 0.6) f.ai.feet = [int(-40, 40), int(-5, 5), int(-40, 40)];
  }
  if (R() < 0.4) f.entity = R() < 0.5 ? { mobileTeam: pick(['PlayerAlly', 'Undead']) } : { basics: { team: pick(['PlayerAlly', 'Orcs']) } };
  return f;
};
for (let i = 0; i < 80; i++) {
  const foes = Array.from({ length: int(0, 4) }, foeOf);
  const resting = R() < 0.5, pac = R() < 0.3;
  const feet = R() < 0.8 ? [int(-10, 10), 0, int(-10, 10)] : null;
  add('foes', [foes, resting, pac, feet], [
    enc.areEnemiesNearby(foes, { resting, includingPacified: pac }),
    enc.fightNear(foes, feet),
    foes.map(enc.foeHostile),
    foes.map(enc.foeAlerted),
  ]);
}

// ---- enemySpells.js
es._resetEnemySpellbooks();
add('MONSTER_SPELL_LISTS', [], es.MONSTER_SPELL_LISTS);
add('ENEMY_CLASS_SPELLS', [], es.ENEMY_CLASS_SPELLS);
add('SPELL_CAST_SOUND', [], es.SPELL_CAST_SOUND);
for (let i = 0; i < 60; i++) {
  const e = R() < 0.05 ? null : { isClass: R() < 0.5, careerIndex: pick([1, 18, 21, 28, 33, 2, 0, 40]), level: pick([0, 1, 2, 3, 9, 17, 18, 30, -1, -4]) };
  if (e && R() < 0.6) e.basics = { castsMagic: R() < 0.6 };
  const lvl = R() < 0.3 ? pick([5, 21, -2]) : undefined;
  add('enemySpellIndices', [e, lvl ?? null], es.enemySpellIndices(e, lvl));
}
for (let i = 0; i < 20; i++) {
  const e = { level: int(1, 30), skillOverrides: R() < 0.5 ? { 3: 40, 22: 1 } : undefined };
  const list = pick([[0x07, 0x0a, 0x1d, 0x2c], [0x22], [0x08, 0x32, 0x99]]);
  const book = new Map(list.filter((n) => n !== 0x99).map((n) => [n, { index: n, name: `spell ${n}` }]));
  const got = clone(e);
  quiet(() => es.setEnemySpells(got, list, book));
  add('setEnemySpells', [clone(e), list], got);
}
es.registerEnemySpellbook((e, level) => (e.careerIndex === 2 ? [level, 7] : null));
for (const e of [{ careerIndex: 2, level: 4, isClass: false }, { careerIndex: 1, level: 4 }])
  add('enemySpellIndicesBook', [e], es.enemySpellIndices(e));
es._resetEnemySpellbooks();

console.log(`sysa b_rules: ${write('b_rules.json')} cases`);
