// The needs' minute and the felt temperature (crates/dfo-travel needs.rs, felt.rs): needs.js survivalMinute,
// runSurvivalMinutes, drinkWater, eatRations and temperature.js feltTemperature with the wardrobe, run over generated
// bodies, places and outfits. Every input is made here from a seeded generator, so the file is the same each run.
import { travelCases } from './travelCases.mjs';

import * as needs from '../../src/systems/survival/needs.js';
import { SURVIVAL_RULES } from '../../src/systems/survival/difficulty.js';
import * as temp from '../../src/systems/survival/temperature.js';
import { maxFatigue } from '../../src/systems/statMods.js';

const { add, write } = travelCases();
const clone = (o) => JSON.parse(JSON.stringify(o));

// mulberry32: the inputs' generator (never compared, only replayed through the args)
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
const R = rng(0x5eed);
const pick = (list) => list[Math.floor(R() * list.length)];
const chance = (p) => R() < p;

// ---- places ----
const CLIMATES = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, undefined, 999];
const WEATHERS = ['sunny', 'cloudy', 'overcast', 'fog', 'rain', 'thunder', 'snow', 'sandstorm', 'ashfall', undefined, 'mist'];
function makeEnv() {
  const env = {};
  const c = pick(CLIMATES);
  if (c !== undefined) env.climateIndex = c;
  if (chance(0.95)) env.month = pick([0, 1, 3, 5, 6, 7, 9, 11, 13, -1, 2.5]);
  if (chance(0.95)) env.hour = pick([0, 3.5, 5, 6, 7.99, 8, 12, 15.5, 16, 17.98, 19, 20, 23.9, -2, 25]);
  const w = pick(WEATHERS);
  if (w !== undefined) env.weather = w;
  if (chance(0.15)) env.falling = { word: pick(['rain', 'snow', 'thunder', null]), level: pick([0, 0.3, 1, 2, undefined]), snow: pick([null, 0, 0.5, 1, 1.5, undefined]) };
  for (const k of ['insideBuilding', 'insideDungeon', 'inSunlight', 'sheltered', 'submerged', 'wading', 'swimming', 'transport', 'byFire', 'resting'])
    if (chance(k === 'inSunlight' ? 0.4 : 0.12)) env[k] = true;
  if (chance(0.15)) env.sleeping = pick(['bed', 'camp', 'rough']);
  return env;
}

// ---- outfits ----
const CHEST = [141, 143, 157, 158, 163, 164, 165, 171, 176, 196, 200, 201, 209, 216, 999];
const LEGS = [151, 153, 156, 162, 175, 190, 212, 999];
const FEET = [147, 148, 150, 186, 189];
const ARMOR_SLOTS = [12, 13, 15, 18, 20, 23, 26];
const MATERIALS = [0, 0x0100, 0x0200, 0x0203, 0x0205, null];
// The equip table as a slot-keyed object (the law reads either shape), so a case carries only what is worn.
function makeWorn() {
  const w = {};
  if (chance(0.6)) w[17] = { templateIndex: pick(CHEST), variant: pick([0, 1, 2]), group: 'MensClothing' };
  if (chance(0.6)) w[24] = { templateIndex: pick(LEGS), group: 'MensClothing' };
  if (chance(0.4)) w[26] = { templateIndex: pick(FEET), group: 'MensClothing' };
  for (const s of [14, 16]) if (chance(0.25)) w[s] = { templateIndex: pick([154, 155, 191, 192, 300]), variant: pick([0, 1, 2, 3, 4, 5, 6, null]) };
  for (const s of ARMOR_SLOTS)
    if (chance(0.25) && !(s === 26 && w[26]))
      w[s] = { group: 'Armor', templateIndex: 100 + s, material: pick(MATERIALS), name: `Piece ${s}`, maxCondition: pick([100, 800, 3000]), currentCondition: pick([5, 70, 500, undefined]) };
  return w;
}
const MODS = [null, {}, { warmth: 6, dry: 40, coldDegrees: 10, heatDegrees: 5 }, { warmth: 2.5, dry: 120 }, { coldDegrees: 30 }, { heatDegrees: 25, dry: '20' }];

// ---- bodies ----
function makeCtx() {
  const ctx = { raceId: pick([1, 2, 3, 4, 5, 6, 7, 8]) };
  if (chance(0.3)) ctx.raceTemplate = { resistanceFlags: pick([0, 8, 16, 24]), immunityFlags: pick([0, 16]), lowToleranceFlags: pick([0, 8]), criticalWeaknessFlags: pick([0, 16]) };
  if (chance(0.3)) ctx.frostResist = pick([0, 10, 30]);
  if (chance(0.3)) ctx.fireResist = pick([0, 15, 50]);
  if (chance(0.1)) ctx.vampire = true;
  if (chance(0.1)) ctx.lycanthrope = true;
  if (chance(0.06)) ctx.beastForm = true;
  return ctx;
}
const STATS = () => {
  const s = {};
  for (const k of ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck']) s[k] = pick([8, 30, 50, 75]);
  return s;
};
function makeItems() {
  const items = [];
  if (chance(0.6)) items.push({ templateIndex: 539, group: 'UselessItems2', name: 'Waterskin', water: pick([0, 0.05, 0.1, 0.3, 0.35, 2]) });
  if (chance(0.3)) items.push({ templateIndex: 539, group: 'UselessItems2', name: 'Waterskin', water: 1.2 });
  if (chance(0.5)) items.push({ templateIndex: 531, group: 'UselessItems2', stackCount: pick([1, 3, undefined]) });
  if (chance(0.5)) items.push({ templateIndex: 532, group: 'UselessItems2', foodStage: pick([0, 1, 3]), value: 5 });
  if (chance(0.4)) items.push({ templateIndex: 535, group: 'UselessItems2', rotDay: pick([0, 2, undefined]) });
  if (chance(0.3)) items.push({ templateIndex: 534, group: 'UselessItems2', noRot: true });
  if (chance(0.3)) items.push({ templateIndex: 537, group: 'UselessItems2', slowRot: true, rotDay: pick([0, 1, 3]) });
  if (chance(0.2)) items.push({ templateIndex: 531, group: 'Weapons', name: 'Not rations' });
  return items;
}
const NOTES = [{}, { hunger: 'hungry', thirst: 'thirsty' }, { temp: 'freezing', 'temp:red': 'freezing' }, { wet: 'soaked', 'wet:red': 'soaked' }, { naked: 'on', sun: 'on', feet: 'on', 'armor:hot': 'on' }, { 'temp@warming': 0, 'boon:fed': 'on', rot: 3, rust: 0 }, { temp: 'scorching', 'temp:red': 'scorching' }];
function makeRecord(now) {
  if (chance(0.05)) return pick([undefined, null, 5]);
  const r = {
    lastAte: now - pick([10, 100, 300, 800, 1500, 3000]),
    thirst: pick([0, 20, 49.9, 60, 85, 100, 119, 125, 150]),
    wet: pick([0, 3, 6, 40, 120, 250, 300]),
    sleepDebt: pick([0, 3.99, 5, 9, 12, 20, 24]),
    awakeSince: now - pick([0, 600, 961, 2000]),
    exposure: pick([0, 10, 40, 300]),
    fed: pick([0, 30, 59]),
    drunk: pick([0, 10, 40, 60]),
    rotMinutes: pick([0, 500, 719, 720]),
    rotDays: pick([0, 3, 10]),
    stiffUntil: pick([0, now + 30, now - 5]),
    notes: clone(pick(NOTES)),
  };
  if (chance(0.3)) r.lastMinute = now - pick([1, 2, 10]);
  if (chance(0.15)) r.mealUntil = now + pick([-1, 0, 30, 400]);
  if (chance(0.15)) r.wakingUntil = now + pick([-2, 0, 20]);
  if (chance(0.2)) r.wellRested = pick([0, 1, 300]);
  if (chance(0.2)) r.boons = pick([[], ['fed'], ['fed', 'quenched', 'rested', 'thriving']]);
  if (chance(0.2)) r.borrowed = pick([{ hunger: 64, temp: 30 }, { thirst: 12 }, { feet: 4, sleep: 8, other: 3 }, {}]);
  if (chance(0.15)) r.loanPool = pick([0, 3000, 10000]);
  if (chance(0.1)) r.warmed = true;
  if (chance(0.05)) r.offFor = pick([0, 30]);
  if (chance(0.05)) r.thirst = 'bad';
  if (chance(0.05)) r.felt = -12;
  return r;
}
function makeEntity(now) {
  const e = { stats: STATS(), health: pick([3, 6, 30, 80]), fatigue: pick([0, 64, 100, 3000, 6400, 9600]), items: makeItems(), activeEffects: [] };
  if (chance(0.2)) e.activeEffects.push({ kind: 'drainAttribute', stat: 'endurance', magnitude: pick([5, 40]) });
  if (chance(0.15)) e.activeEffects.push({ kind: 'disease', statMods: { strength: -10, endurance: -20 } });
  if (chance(0.2)) e.activeEffects.push({ kind: 'survival', statMods: { agility: -3 } });
  if (chance(0.2)) e.activeEffects.push({ kind: 'fortifyAttribute', stat: 'strength', magnitude: 20 });
  const mods = pick(MODS);
  if (mods) e._mods = clone(mods);
  const rec = makeRecord(now);
  if (rec !== undefined) e.survival = rec;
  if (chance(0.15)) e.wagonItems = [{ templateIndex: 532, group: 'UselessItems2', foodStage: 0 }];
  if (chance(0.1)) e.bagItems = [{ templateIndex: 538, group: 'UselessItems2', }];
  return e;
}

// The sinks the host hands in: they move the body's pools and log every call.
function sinksFor(e, log) {
  return {
    drainFatigue: (n) => { log.push(['drain', n]); e.fatigue = Math.max(0, (e.fatigue ?? 0) - n); },
    restoreFatigue: (n) => { log.push(['restore', n]); e.fatigue = Math.min(maxFatigue(e), (e.fatigue ?? 0) + n); },
    hurt: (n) => { log.push(['hurt', n]); e.health = (e.health ?? 0) - n; },
    say: (t) => log.push(['say', t]),
  };
}
const rollsOf = (list) => { let i = 0; return () => list[i++ % list.length]; };
const survivalEntry = (e) => e.activeEffects?.find((a) => a?.kind === 'survival')?.statMods ?? null;
// What a case answers: the record, the pools, the drains' entry, and each list only where the law changed it (0 where not).
const kept = (before, after) => (JSON.stringify(before ?? null) === JSON.stringify(after ?? null) ? 0 : after ?? null);
const state = (e, worn, was) => ({
  survival: e.survival, fatigue: e.fatigue, health: e.health,
  items: kept(was.items, e.items), wagonItems: kept(was.wagonItems, e.wagonItems), bagItems: kept(was.bagItems, e.bagItems),
  worn: kept(was.worn, worn), entry: survivalEntry(e), effects: e.activeEffects.length,
});
const TIERS = ['hard', 'casual', 'boons', null];
const rulesOf = (t) => (t ? SURVIVAL_RULES[t] : undefined);

// ---- the felt temperature and the wardrobe ----
for (let i = 0; i < 260; i++) {
  const env = makeEnv();
  const worn = chance(0.1) ? null : makeWorn();
  const ctx = makeCtx();
  if (chance(0.5)) ctx.hasWater = true;
  ctx.wet = pick([0, 4, 19.5, 45, 300, 500, -5]);
  const mods = pick(MODS);
  Object.assign(ctx, temp.wardrobeCtx(mods));
  add('feltTemperature', [env, worn, ctx], temp.feltTemperature(env, worn, ctx));
}
// odd numbers the law must carry as the JS does
for (const [k, v] of [['wet', NaN], ['wet', Infinity], ['frostResist', NaN], ['fireResist', -Infinity], ['gearWarmth', NaN], ['coldDegrees', Infinity], ['heatDegrees', -0], ['gearDry', NaN]])
  for (const climate of [226, 225, 231]) {
    const env = { climateIndex: climate, month: 6, hour: 13, weather: 'rain', inSunlight: true };
    const ctx = { raceId: 3, [k]: v, hasWater: true };
    const worn = makeWorn();
    add('feltTemperature', [env, worn, ctx], temp.feltTemperature(env, worn, ctx));
  }
for (let i = 0; i < 120; i++) {
  const worn = makeWorn();
  const natural = pick([-40, -5, 0, 11, 25, 33, 45, 60]);
  const wet = pick([0, 3, 10, 400]);
  const sun = chance(0.5);
  const gear = pick([0, 3, -2, 2.5]);
  const { cloak, hood } = temp.cloakState(worn);
  add('wardrobe', [worn, wet, natural, sun, gear], {
    cloak: { cloak, hood },
    clothing: temp.clothingWarmth(worn, { wet, natural, inSunlight: sun, gear }),
    armour: temp.armorWarmth(worn, { natural, wet, inSunlight: sun }),
  });
}
for (const t of [154, 155, 163, 191, 192, 200, 141, 999])
  for (const v of [0, 1, 2, 3, 5, null]) {
    const item = { templateIndex: t, variant: v };
    add('hoodUp', [item], temp.hoodUp(item));
    add('hoodCapable', [item], temp.hoodCapable(item));
  }
for (const m of [null, 0, {}, { warmth: 3, dry: 50, coldDegrees: 'x', heatDegrees: '7' }, { warmth: null, dry: true }]) add('wardrobeCtx', [m], temp.wardrobeCtx(m));
for (const t of [-80, -21, -20, -19, -0.5, 0, -0, 7, 39, 41, 100, NaN]) add('dungeonTemperature', [t], temp.dungeonTemperature(t));
for (const m of [0, 0x100, 0x200, 0x2ff, 0x0f00, 0x1100, null, NaN]) add('armorMaterialClass', [m], temp.armorMaterialClass(m));
for (const w of ['rain', 'thunder', 'snow', 'fog', 'sunny', undefined])
  for (const cloak of [false, true])
    for (const [fall, snow] of [[1, null], [0.5, null], [NaN, null], [2, 0.5], [1, 2], [1, -1], [0.3, NaN]])
      add('weatherWetGain', [w ?? null, cloak, true, fall, snow], temp.weatherWetGain(w, { cloak, hood: true, fall, snow }));
for (let i = 0; i < 60; i++) {
  const env = makeEnv();
  add('sunlit', [env], temp.sunlit(env));
}

// ---- drinkWater and eatRations ----
for (let i = 0; i < 40; i++) {
  const now = 500000 + i * 37;
  const e = makeEntity(now);
  const log = [];
  const args = [clone(e), now];
  const ok = needs.drinkWater(e, now, (t) => log.push(t));
  add('drinkWater', args, { ok, ...state(e, null, args[0]), log });
}
for (let i = 0; i < 30; i++) {
  const now = 500000 + i * 41;
  const e = makeEntity(now);
  e.items.push({ templateIndex: 531, group: 'UselessItems2', stackCount: pick([1, 2, 5, null, 2.5]) });
  const sack = e.items.length - 1;
  const log = [];
  const args = [clone(e), sack, now];
  const ok = needs.eatRations(e, e.items[sack], now, (t) => log.push(t));
  add('eatRations', args, { ok, ...state(e, null, args[0]), log });
}

// ---- one minute ----
for (let i = 0; i < 400; i++) {
  const now = 400000 + Math.floor(R() * 200000) * (chance(0.1) ? 10 : 1);
  const e = makeEntity(now);
  const worn = chance(0.1) ? null : makeWorn();
  const env = makeEnv();
  const tier = pick(TIERS);
  const deps = { ctx: makeCtx(), autoDrink: !chance(0.1), autoEat: !chance(0.1), replay: chance(0.15), landing: chance(0.1) };
  const rolls = [pick([0.01, 0.04, 0.2, 0.9]), R(), R(), R(), R(), R(), R()];
  const args = [clone(e), now, env, clone(worn), tier, deps, rolls];
  const log = [];
  const t = needs.survivalMinute(e, now, env, { ...deps, worn, rules: rulesOf(tier), rolls: rollsOf(rolls), sinks: sinksFor(e, log) });
  add('survivalMinute', args, { felt: t.felt, wetGain: t.wetGain, ...state(e, worn, { ...args[0], worn: args[3] }), log });
}
for (const now of [NaN, -15, -10]) {
  const e = makeEntity(500000);
  const env = { climateIndex: 226, month: 0, hour: 2, weather: 'snow' };
  const args = [clone(e), now, env, null, 'hard', { ctx: { raceId: 1 } }, [0.5]];
  const log = [];
  const t = needs.survivalMinute(e, now, env, { ctx: { raceId: 1 }, rules: SURVIVAL_RULES.hard, rolls: rollsOf([0.5]), sinks: sinksFor(e, log) });
  add('survivalMinute', args, { felt: t.felt, wetGain: t.wetGain, ...state(e, null, args[0]), log });
}

// ---- a span of minutes ----
const summary = (log) => {
  const out = { drain: [0, 0], restore: [0, 0], hurt: [0, 0], say: [] };
  for (const [k, v] of log) {
    if (k === 'say') out.say.push(v);
    else { out[k][0] += 1; out[k][1] += v; }
  }
  return out;
};
for (let i = 0; i < 110; i++) {
  const to = 450000 + Math.floor(R() * 100000) + pick([0, 0.5]);
  const span = pick([0, 1, 2, 5, 30, 61, 200, 1500, 3000, 6000]);
  const from = to - span;
  const e = makeEntity(Math.floor(to));
  if (e.survival && typeof e.survival === 'object') {
    if (chance(0.5)) e.survival.lastMinute = pick([from, from - 3, to + 5, to + 4000, Math.floor(to) - 1]);
    if (chance(0.2)) e.survival.outColdUntil = from + pick([10, 90, -3]);
    if (chance(0.05)) e.survival.outColdUntil = null;
  }
  const worn = chance(0.2) ? null : makeWorn();
  const env = makeEnv();
  const tier = pick(TIERS);
  const deps = { ctx: makeCtx(), skyFollows: chance(0.6) };
  if (chance(0.1)) deps.autoDrink = false;
  const rolls = Array.from({ length: 11 }, () => R());
  const args = [clone(e), from, to, env, clone(worn), tier, deps, rolls];
  const log = [];
  const t = needs.runSurvivalMinutes(e, from, to, env, { ...deps, worn, rules: rulesOf(tier), rolls: rollsOf(rolls), sinks: sinksFor(e, log) });
  add('runSurvivalMinutes', args, { felt: t?.felt ?? null, ...state(e, worn, { ...args[0], worn: args[4] }), log: summary(log) });
}

const n = write('needs.json');
console.log(`travel needs: ${n} cases`);
