// src/scenes/hostCombat.js, EnemySounds through the host's devices (enemySoundOccluded, tickEnemySound,
// playEnemyClip), against the Rust (crates/dfo-rulest sounds).
//
// Each case runs one foe's voice over a run of frames with a stand-in collider and audio; the dice the JS drew are
// recorded so the Rust's source draws the same ones.
const src = '../../../src/';
const H = await import(`${src}scenes/hostCombat.js`);
const { EnemySoundSource } = await import(`${src}characters/enemy/enemySounds.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { monsterVolume, companionVolume } = await import(`${src}systems/monsterVolume.js`);
const { rulestCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulestCases();
const rng = mulberry32(1400);
const pick = (a) => a[Math.floor(rng() * a.length)];
const pt = () => [rng() * 30 - 15, rng() * 4, rng() * 30 - 15];

// the probe alone
for (let n = 0; n < 200; n++) {
  const feet = pt();
  const player = pick([null, pt(), pt(), feet.slice()]);
  const hit = pick([Infinity, NaN, 0.5, 3, 40, 'none', 'nocollider']);
  const asked = [];
  const collider = hit === 'nocollider' ? null : hit === 'none' ? {} : { raycast: (o, d, m) => { asked.push([o, d, m]); return hit; } };
  add('enemySoundOccluded', [feet, player, typeof hit === 'number' ? hit : hit], [H.enemySoundOccluded(collider, feet, player), asked]);
}

const TYPES = [0, 3, 7, 11, 20, 128, 140, 146, 255];
for (let n = 0; n < 110; n++) {
  const mobileType = pick(TYPES);
  const drawn = [];
  const rolls = () => { const v = rng(); drawn.push(v); return v; };
  const source = new EnemySoundSource(mobileType, rolls);
  const companion = rng() < 0.25;
  const hearing = pick([1, 1, 1.5, 0.5]);
  const monster = pick([undefined, 1, 0.5, 0, 1.7, 'x']);
  const comp = pick([undefined, 1, 0.3, 0]);
  setPref('monsterVolume', monster);
  setPref('companionVolume', comp);
  const feet = pt();
  const frames = [];
  const out = [];
  for (let k = 0; k < 30; k++) {
    const dt = pick([1 / 60, 0.5, 1, 2.5, 0, -1]);
    const player = rng() < 0.1 ? null : [feet[0] + rng() * 40 - 20, feet[1], feet[2] + rng() * 40 - 20];
    const hit = pick([Infinity, Infinity, 2, 'nocollider']);
    const collider = hit === 'nocollider' ? null : { raycast: () => hit };
    const played = [];
    const audio = { play3d: (clip, at, vol, o) => played.push([clip, at, vol, o.maxDistance, o.distanceModel]) };
    frames.push([dt, player, hit]);
    const r = H.tickEnemySound(source, feet, player, dt, { audio, collider, hearing, companion });
    out.push([r, played]);
  }
  add('tickEnemySound', [mobileType, companion, hearing, monsterVolume(), companionVolume(), feet, frames, drawn], out);
}
setPref('monsterVolume', undefined);
add('tickEnemySound:none', [], [H.tickEnemySound(null, [0, 0, 0], null, 1), H.playEnemyClip(null, null, [0, 0, 0])]);
console.log(`c_sounds: ${write('c_sounds.json')} cases`);
