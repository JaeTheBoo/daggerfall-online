// src/scenes/hostCombat.js, the combat voices (enemyAttackVoice, enemyHeavyPainVoice, enemyPainVoice, playFoeVoice,
// playerAttackGrunt, playerClimbStrain, playerPainVoice, playPlayerVoice), against the Rust (crates/dfo-rulesw voices).
//
// Each case records the dice the JS drew (so the Rust draws the same ones), the answer and the race a foe kept.
const src = '../../../src/';
const H = await import(`${src}scenes/hostCombat.js`);
const { setValue } = await import(`${src}systems/settings/settings.js`);
const { RACES } = await import(`${src}systems/races.js`);
const { rulestCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulestCases();
const rng = mulberry32(140);
const pick = (a) => a[Math.floor(rng() * a.length)];
/** A die that keeps what it gave. */
const dice = () => {
  const drawn = [];
  const r = () => { const v = rng(); drawn.push(v); return v; };
  return { r, drawn };
};

const GENDERS = ['male', 'female', undefined];
const TYPES = [0, 7, 128, 130, 145, 146, 140];
for (let n = 0; n < 900; n++) {
  const on = rng() < 0.8;
  setValue('Enhancements', 'CombatVoices', on);
  const gender = pick(GENDERS);
  const mobileType = pick(TYPES);
  const isClass = rng() < 0.7;
  const maxHealth = pick([undefined, 0, 40, 100, 7]);
  const voiceRace = pick([undefined, undefined, 1, 3, 5]);
  const f = { gender, mobileType, entity: { isClass, maxHealth } };
  if (voiceRace !== undefined) f.voiceRace = voiceRace;
  const which = pick(['attack', 'pain', 'heavy']);
  const damage = pick([0, -1, 3, 10, 25, 99, NaN]);
  const d = dice();
  const v = which === 'attack' ? H.enemyAttackVoice(f, d.r) : which === 'pain' ? H.enemyPainVoice(f, damage, d.r) : H.enemyHeavyPainVoice(f, d.r);
  const feet = [rng() * 10, rng() * 3, rng() * 10];
  const played = [];
  let asked = 0;
  H.playFoeVoice({ play3d: (clip, at, vol, o) => played.push([clip, at, vol, o.maxDistance, o.pitch]) }, { ai: { feet } }, v, () => { asked++; return 0.6; });
  add('foeVoice', [which, on, gender ?? null, mobileType, isClass, maxHealth ?? null, voiceRace ?? null, damage, d.drawn, feet],
    [v, f.voiceRace ?? null, played, asked]);
}

const RACE_KEYS = [...Object.keys(RACES), 'Nobody', undefined];
for (let n = 0; n < 900; n++) {
  const on = rng() < 0.8;
  setValue('Enhancements', 'CombatVoices', on);
  const race = pick(RACE_KEYS);
  const female = rng() < 0.5;
  const curse = pick([null, null, 'vampirism', 'lycanthropy', 'beast', 'ended']);
  const activeEffects = curse == null ? [] : [{
    kind: 'racialOverride', racial: curse === 'beast' ? 'lycanthropy' : curse === 'ended' ? 'vampirism' : curse,
    isTransformed: curse === 'beast', ended: curse === 'ended',
  }];
  const maxHealth = pick([undefined, 0, 80, 200]);
  const e = { race, gender: female ? 'female' : pick(['male', undefined]), activeEffects, maxHealth };
  const which = pick(['grunt', 'strain', 'pain']);
  const isBow = rng() < 0.2;
  const damage = pick([0, 2, 20, 50, 300, NaN, -4]);
  const d = dice();
  const v = which === 'grunt' ? H.playerAttackGrunt(e, isBow, d.r) : which === 'strain' ? H.playerClimbStrain(e, d.r) : H.playerPainVoice(e, damage, d.r);
  const shots = [];
  const played = H.playPlayerVoice({ playOneShot: (c, vol, rate) => shots.push([c, vol, rate]) }, v);
  add('playerVoice', [which, on, RACES[race] ?? null, female, curse, maxHealth ?? null, isBow, damage, d.drawn], [v, played, shots]);
}
add('playerVoice:none', [], [H.playPlayerVoice(null, null), H.playPlayerVoice(null, { clip: -1, pitchLift: 0 })]);
console.log(`b_voices: ${write('b_voices.json')} cases`);
