// THE DWARVEN THUNDERLOCK'S STRIP - its shape, and nothing else (THUNDERLOCK-ART2, 2026-10-24; bible/05-Combat/
// Dwarven-Thunderlock.md "THUNDERLOCK-ART2"). A leaf, so the art's loader (combat/thunderlockArt.js), the anim table
// (combat/fpsWeapon.js THUNDERLOCK_ANIMS) and the machine's frame count (characters/weaponStates.js
// THUNDERLOCK_NUM_FRAMES) read the one number - the loader reaches the weapon tables, so they cannot read it there.

/** The owner's seven 160x98 first-person frames, side by side (public/art/thunderlock-frames.png): the rest frame, the
 *  shot, two of smoke, three settling. */
export const THUNDERLOCK_STRIP = Object.freeze({ frames: 7, cellW: 160, cellH: 98, file: 'thunderlock-frames.png' });

/** The forge's seven 200 x 150 frames, side by side (public/art/thunderlock-forge-frames.png): the rest, the shot, its
 *  flicker, two of smoke, two settling, cut from the 320 x 200 screen they were drawn on at (120, 50)
 *  (tools/sprite-forge/specs/THUNDERLOCK.json). Drawn only with the forge's art on. The cycle is seven either way. */
export const FORGE_THUNDERLOCK_STRIP = Object.freeze({
  frames: THUNDERLOCK_STRIP.frames,
  cellW: 200,
  cellH: 150,
  file: 'thunderlock-forge-frames.png',
});
