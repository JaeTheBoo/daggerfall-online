// What survival shows (systems/survival/status.js) against the Rust port.
import * as S from '../../../src/systems/survival/status.js';
import { SURVIVAL_RULES } from '../../../src/systems/survival/difficulty.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const TIERS = [null, 'boons', 'casual', 'hard'];
const rulesOf = (k) => (k ? SURVIVAL_RULES[k] : null);
for (const key of ['hunger', 'thirst', 'sleep', 'temp', 'stiff', 'wet', 'x'])
  for (const stage of ['starving', 'hungry', 'parched', 'dehydrated', 'thirsty', 'exhausted', 'tired', 'hot', 'cold', 'stiff'])
    for (const tier of TIERS)
      for (const at of [{}, { felt: 60, warmed: false }, { felt: -40, warmed: true }, { felt: -40 }, { held: true }, { felt: 0 }])
        add('needLevel', [key, stage, tier, at], S.needLevel(key, stage, { rules: rulesOf(tier), ...at }));
for (const [w, l] of [['Hot', 'danger'], ['Cold', 'warn'], ['Wet', 'ok'], ['x', 'toString']]) add('levelSaid', [w, l], S.levelSaid(w, l));

const NOW = 10_000_000;
const rnd = mulberry32(11);
const RECORDS = [null, {}, { lastAte: NOW - 100, thirst: 0, wet: 0, sleepDebt: 0, awakeSince: NOW, exposure: 0, fed: 0, drunk: 0, rotMinutes: 0, rotDays: 0, notes: {} }];
for (let i = 0; i < 40; i++) {
  const r = {
    lastAte: NOW - Math.floor(rnd() * 3000), thirst: Math.floor(rnd() * 1000), wet: Math.floor(rnd() * 120), sleepDebt: Math.floor(rnd() * 2000),
    awakeSince: NOW - 600, exposure: 0, fed: 0, drunk: Math.floor(rnd() * 60), rotMinutes: 0, rotDays: 0, notes: {},
  };
  if (rnd() < 0.5) r.boons = ['fed', 'quenched', 'rested', 'thriving', 'hearth', 'nope'].filter(() => rnd() < 0.5);
  if (rnd() < 0.5) r.felt = Math.round((rnd() - 0.5) * 140);
  if (rnd() < 0.3) r.warmed = true;
  if (rnd() < 0.3) r.stiffUntil = NOW + (rnd() < 0.5 ? 100 : -100);
  if (rnd() < 0.3) r.mealUntil = NOW + Math.floor(rnd() * 500);
  if (rnd() < 0.3) r.wellRested = Math.floor(rnd() * 500);
  if (rnd() < 0.3) r.wakingUntil = NOW + 50;
  RECORDS.push(r);
}
RECORDS.forEach((r, i) => {
  for (const tier of [null, 'casual', 'hard']) for (const vampire of [false, true]) {
    const o = { vampire, endurance: 40, rules: rulesOf(tier) };
    add('survivalHudChips', [r, tier, vampire, null], S.survivalHudChips(r ? { survival: r } : null, NOW, o));
    if (r && i % 3 === 0) add('survivalHudChips', [r, tier, vampire, [-30, true]], S.survivalHudChips({ survival: r }, NOW, { ...o, live: { felt: -30, env: { byFire: true } } }));
    if (r) add('survivalStatusLines', [r, tier, vampire], S.survivalStatusLines({ survival: r }, NOW, o));
  }
  for (const felt of [r?.felt, -70, -35, 0, 15, 45, 80, NaN]) for (const tier of [null, 'hard']) {
    add('temperatureReadout', [r, felt ?? null, tier, null], S.temperatureReadout(r ? { survival: r } : null, felt, { rules: rulesOf(tier) }));
  }
  if (i < 5) add('temperatureReadout', [r, -40, 'hard', true], S.temperatureReadout({ survival: r }, -40, { rules: rulesOf('hard'), env: { byFire: true } }));
});
for (const id of ['fed', 'quenched', 'rested', 'thriving', 'hearth', 'nope']) {
  add('boonEffect', [id], S.boonEffect(id));
  add('boonLine', [id], S.STATUS_TEXT.boon(id));
}
for (const w of [undefined, 0, 59, 60, 61, 120, 121, -5]) add('restedLeft', [w ?? null], S.restedLeft({ wellRested: w }));
for (const n of [0, -0.4, 0.5, -0.5, 1.5, -1.5, 23.7, NaN, -100]) add('signedDegrees', [n], (await import('../../../src/systems/survival/temperature.js')).signedDegrees(n));
console.log('b_survival_status', write('b_survival_status.json'));
