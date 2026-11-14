// THE DWARVEN THUNDERLOCK'S STRIP - its shape, and nothing else (THUNDERLOCK-ART2, 2026-10-24; bible/05-Combat/
// Dwarven-Thunderlock.md "THUNDERLOCK-ART2"). A leaf, so the art's loader (combat/thunderlockArt.js), the anim table
// (combat/fpsWeapon.js THUNDERLOCK_ANIMS) and the machine's frame count (characters/weaponStates.js
// THUNDERLOCK_NUM_FRAMES) read the one number - the loader reaches the weapon tables, so they cannot read it there.

/** The seven 200 x 150 first-person frames, side by side (public/art/thunderlock-frames.png): the rest, the shot, its
 *  flicker, two of smoke, two settling. Each is the forge's, cut from the 320 x 200 screen it was drawn on at (120, 50)
 *  (tools/sprite-forge/specs/THUNDERLOCK.json), so it holds the blast before the crosshair. */
export const THUNDERLOCK_STRIP = Object.freeze({ frames: 7, cellW: 200, cellH: 150, file: 'thunderlock-frames.png' });
