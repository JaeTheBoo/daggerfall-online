// src/characters/enemy/enemySounds.js: the rules, a seeded voice per kind run for a while, and the watch's call.
// tests/sounds.rs replays them on the same seeded streams.
import * as S from '../../../src/characters/enemy/enemySounds.js';
import { part, rng } from './enc.mjs';

const P = part('sounds');
const R = rng(121);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
for (let t = -1; t < 300; t++) P.put('kind', [t], { mute: S.ignoreHumanSounds(t), step: S.attractStep({ mobileType: t }, 0.5), comp: S.attractStep({ mobileType: t }, 0.5, true) });
for (const bits of [0, 1, 2, 3, 255]) for (const imp of [false, true])
  P.put('hearing', [bits, imp], S.acuteHearingMultiplier({ career: { abilityFlagsAndSpellPointsBitfield: bits }, ...(imp ? { _enchantMods: { improvedAcuteHearing: true } } : {}) }));
for (let k = 0; k < 120; k++) {
  const t = k < 50 ? k : pick([39, 128, 140, 146, 200, 999]);
  const seed = 1000 + k;
  const rolls = rng(seed), occ = rng(seed + 7);
  const src = new S.EnemySoundSource(t, rolls);
  const steps = [];
  for (let s = 0; s < 80; s++) {
    const dt = pick([0, 0.1, 0.5, 1, -1]), dist = pick([5, 15.9, 16, 30]), companion = R() < 0.2;
    const tick = src.tick(dt, dist, () => occ() < 0.3, { companion });
    const att = R() < 0.2 ? src.attack() : undefined;
    steps.push({ dt, dist, companion, att: att !== undefined, tick, attack: att ?? null, wait: src.waitTime });
  }
  P.put('voice', [t, seed], steps);
}
const w = new S.WatchVoice();
const calls = [];
for (let s = 0; s < 300; s++) {
  const dt = pick([0, 1, 3, 7]), quiet = R() < 0.1, dists = Array.from({ length: Math.floor(R() * 4) }, () => R() * 30);
  const end = R() < 0.03;
  if (end) w.end();
  const got = w.tick(dt, dists.map((dist, i) => ({ dist, i })), { quiet });
  calls.push({ end, dt, quiet, dists, r: got ? got.i : null });
}
P.put('watch', [], calls);
console.log(`actors/sounds: ${P.done()} cases`);
