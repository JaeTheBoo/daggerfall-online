// infection.js against the Rust (crates/dfo-rulesf systems::infection): the constants, the cancels, the start, the
// day steps and the cemetery pick.
import * as inf from '../../../src/systems/infection.js';
import { rulesfCases, mulberry32, recorder } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(7331);
const int = (lo, hi) => lo + Math.floor(rng() * (hi + 1 - lo));
const pick = (a) => a[Math.floor(rng() * a.length)];
const chance = (p) => rng() < p;
const K = Object.values(inf.INFECTION);
const KEYS = [...K, 'toString', 'Plague', ''];

add('consts', [], [inf.LYCANTHROPY_TYPES, inf.VAMPIRE_CLANS, inf.INFECTION, inf.LYCANTHROPY_OF, inf.LYCANTHROPY_DREAM_VIDEO,
  inf.VAMPIRE_DREAM_VIDEO, inf.VAMPIRE_DEATH_VIDEO, inf.DEATH_IS_NOT_ETERNAL_TEXT_ID, inf.DREAM_AFTER_DAYS, inf.TURN_AFTER_DAYS]);
for (const k of [...KEYS, 'valueOf', '__proto__', 'Werewolf']) add('isLycanthropyInfection', [k], inf.isLycanthropyInfection(k));
for (const f of [null, {}, { vam: 150 }, { vam: 158 }, { vam: 0 }, { vam: 159 }, { vam: '151' }, { vam: 155 }, { vam: null }])
  add('vampireClanForFaction', [f], inf.vampireClanForFaction(f));
for (const h of [0, 6, 18, 19, 22, 23.5, -1]) add('vampireTurnRaiseSeconds', [h], inf.vampireTurnRaiseSeconds(h));

function effect() {
  if (chance(0.5)) {
    const e = inf.createInfection(pick(KEYS), { day: int(0, 20), regionIndex: int(-1, 70) });
    if (chance(0.2)) e.ended = true;
    return e;
  }
  return pick([{ kind: 'disease', disease: 3 }, { kind: 'spell', infection: '' }, { infection: 1 }, { infection: ['toString'] }, { kind: 'x' }]);
}
function entity() {
  const e = {};
  if (chance(0.9)) e.isPlayer = chance(0.85) ? true : pick([1, 'y', 0, false]);
  if (chance(0.9)) e.level = pick([int(1, 40), 1, 2, '5', 'x', null, 1.5]);
  if (chance(0.1)) e.racialOverride = pick([{ race: 'vampire' }, 0, '']);
  if (chance(0.1)) e.racialOverridePending = true;
  const r = int(0, 9);
  if (r === 0) e.activeEffects = pick([{}, 5, 'x', null]);
  else if (r > 2) e.activeEffects = [...Array(int(0, 4))].map(effect);
  return e;
}
for (let n = 0; n < 220; n++) {
  const e = entity();
  const key = pick(KEYS);
  const accepted = KEYS.map((k) => { try { return inf.infectionAccepted(e, k); } catch { return 'throw'; } });
  const c = structuredClone(e);
  const day = int(0, 9);
  const region = int(-1, 70);
  let started;
  try {
    started = inf.startInfection(c, key, { day, regionIndex: region });
  } catch {
    started = 'throw';
  }
  let live;
  try {
    live = [inf.liveInfection(e), inf.liveInfections(e)];
  } catch {
    live = 'throw';
  }
  add('entity', [e, key, day, region], { accepted, started: started ?? null, after: c, live });
}
for (let n = 0; n < 200; n++) {
  const e = inf.createInfection(pick(K), { day: int(0, 10) });
  if (chance(0.3)) e.dreamScheduled = true;
  if (chance(0.5)) e.dreamPlayed = true;
  if (chance(0.2)) e.deathScheduled = true;
  if (chance(0.2)) e.deployed = true;
  if (chance(0.05)) e.ended = true;
  if (chance(0.05)) e.daysOfSymptomsLeft = pick([254, 0, '254']);
  if (chance(0.03)) delete e.startingDay;
  const day = int(0, 20);
  const step = inf.infectionStep(e, day);
  const m = structuredClone(e);
  inf.markDreamPlayed(m);
  add('step', [e, day], [step, m]);
}
add('step null', [], inf.infectionStep(null, 5));
for (let n = 0; n < 60; n++) {
  const table = chance(0.1) ? pick([null, {}, []]) : [...Array(int(0, 12))].map(() => (chance(0.1) ? null : { dungeonType: pick([18, 18, 0, 17, '18', 255]) }));
  const rec = recorder(n + 77);
  const roll = chance(0.1) ? () => pick([NaN, -0.5, 1, 0.9999]) : rec.roll;
  let rolls = [];
  const fixed = roll === rec.roll ? null : roll();
  const got = inf.randomCemeteryLocationIndex(table, fixed === null ? rec.roll : () => fixed);
  rolls = fixed === null ? rec.rolls : [fixed];
  add('cemetery', [table, rolls], got);
}
console.log('d_infection', write('d_infection.json'));
