// retroMode.js's arithmetic against the Rust (crates/dfo-rulesz retro_screen): the UI's pillarboxed rectangle
// (retroScreenRect) under each mode and aspect the settings hold, the world's viewport rect, the targets and the aspect.
const src = '../../../src/';
const { setValue } = await import(`${src}systems/settings/settings.js`);
const R = await import(`${src}systems/retroMode.js`);
const { ruleszCases: rulesCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesCases();
const rng = mulberry32(0x2e7a0);

const SIZES = [
  [1920, 1080], [1280, 720], [800, 600], [1024, 768], [2560, 1440], [3440, 1440], [640, 400], [320, 200],
  [1366, 768], [1600, 900], [100, 1000], [1000.5, 562.25], [0, 0], [-5, 10], [10, -5], [1, 1], [7680, 4320],
];
for (let i = 0; i < 60; i++) SIZES.push([Math.floor(rng() * 4000) + rng() * (i % 3 === 0 ? 1 : 0), Math.floor(rng() * 2400)]);

for (const mode of [0, 1, 2, 3, -1]) {
  for (const aspect of [0, 1, 2, 5]) {
    setValue('Video', 'RetroRenderingMode', mode);
    setValue('Video', 'RetroModeAspectCorrection', aspect);
    // the settings clamp: the Rust takes the values getInt hands back
    const m = R.retroRenderingMode(), a = R.retroAspectCorrection();
    for (const [w, h] of SIZES) add('screenRect', [m, a, w, h], R.retroScreenRect(w, h));
  }
}
for (const [w, h] of SIZES.filter(([w, h]) => w > 0 && h > 0)) {
  for (const aspect of [1, 2]) {
    for (const hud of [0, 46 * 3, 207.5]) add('viewportRect', [w, h, aspect, hud], R.retroAspectViewportRect(w, h, aspect, hud));
  }
}
for (const mode of [0, 1, 2, 3]) {
  for (const docked of [false, true]) {
    add('targetSize', [mode, docked], R.retroTargetSize(mode, docked));
    add('worldAspect', [mode, docked], R.retroWorldAspect(mode, docked));
  }
}
console.log(`rulesz a_retro: ${write('a_retro.json')} cases`);
