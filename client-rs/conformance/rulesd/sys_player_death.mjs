// playerDeath.js against crates/dfo-rulesd systems::player_death: the cries and scripted death sequences.
import { raceGenderPain3Sound, playerDeathSound, deathCameraTarget, PlayerDeathSequence } from '../../../src/systems/playerDeath.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
for (const race of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 2.5]) for (const g of ['male', 'female', 'x']) {
  c.add('pain3', [race, g], raceGenderPain3Sound(race, g));
  for (const v of [false, true]) c.add('deathSound', [race, g, v], playerDeathSound(race, g, () => v));
}
for (const h of [1.8, 0.9, 0, -1]) c.add('cameraTarget', [h], deathCameraTarget(h));
const r = mulberry32(3);
for (let s = 0; s < 12; s++) {
  const eye = [1.7, 0.6, 3, -2][s % 4], cap = [1.8, 0.9, 2.2, 1][s % 4];
  const race = s % 3 ? 1 + (s % 9) : null, gender = s % 2 ? 'male' : 'female', voices = s % 5 !== 0;
  let resets = 0;
  const d = new PlayerDeathSequence({ eyeHeight: eye, capsuleHeight: cap, race, gender, voices: () => voices, onReset: () => resets++ });
  const frames = [], dts = [];
  for (let t = 0; t < 30; t++) { dts.push(r() * 0.3); d.tick(dts[t]); frames.push([d.currentCameraHeight, d.elapsed, d.reset, d.drop, d.fade, resets]); }
  c.add('sequence', [eye, cap, race, gender, voices, dts], { sound: d.deathSound, frames });
}
console.log(`sys_player_death: ${c.write('sys_player_death.json')} cases`);
