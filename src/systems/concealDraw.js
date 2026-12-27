// ECV1 - THE CONCEALED FOE'S DRAW CONSTANTS (2026-09-07), split out of
// systems/combatVisuals.js by AUDIT 65 PN-3.
//
// A LEAF: this module imports nothing, on purpose. render/renderer.js
// interpolates SHADE_DARK into its billboard fragment shader (ONE DFU
// MEMBER, ONE EXPORT - the shader used to restate 0.12 as a second
// literal), and combatVisuals.js reaches effects.js, which reaches
// inventory, spellcast, enchantments, paperdoll and the save/BSA
// readers: importing it from the renderer took renderer.js's static
// closure from 13 modules to 69, and src/tools/waterLab.js from 18 to
// 73. The numbers live here; systems/combatVisuals.js re-exports them
// and stays their one public home, so every reader keeps its import.

/** Chameleon: the base opacity, and the shimmer's swing and rate. */
export const BLEND_ALPHA = 0.22;
export const BLEND_SHIMMER = 0.08;
export const BLEND_HZ = 1.3;
/** Shadow: a dark silhouette - the opacity and how far the lit colour
 *  is pulled toward black (the shader's multiplier). Interpolated into
 *  renderer.js's BB_FS, so it must stay a DECIMAL - GLSL ES 3.00 will
 *  not multiply a vec3 by an int literal. */
export const SHADE_ALPHA = 0.55;
export const SHADE_DARK = 0.12;
/** The hit reveal: how long the flash lasts and how bright it starts. */
export const REVEAL_SECONDS = 0.35;
export const REVEAL_ALPHA = 0.8;

/** How a concealed body is drawn for the people who may see it: its owner, and its owner's party. Eye Of The Beholder's
 *  three tints ([IL] `UpdateMaterial`, IL_4f1e, IL_4f5f, IL_4f9f): invisible at 0.4, a shade BLACK at 0.6, blending at
 *  0.8. Mode 3 of the shaders' `uConceal` is a plain opacity, mode 4 the black. */
export const SEE_THROUGH = Object.freeze({
  invisible: Object.freeze({ mode: 3, alpha: 0.4, t: 0, phase: 0 }),
  shade: Object.freeze({ mode: 4, alpha: 0.6, t: 0, phase: 0 }),
  blending: Object.freeze({ mode: 3, alpha: 0.8, t: 0, phase: 0 }),
});

/**
 * The see-through look of a body under these concealments, or null for one under none. When two are up the order is
 * `UpdateMaterial`'s: invisible, then a shade, then blending.
 * @param {{ invisible?: boolean, blending?: boolean, shade?: boolean } | null | undefined} flags
 * @returns {{ mode: number, alpha: number, t: number, phase: number } | null}
 */
export function seeThroughLook(flags) {
  if (flags?.invisible) return SEE_THROUGH.invisible;
  if (flags?.shade) return SEE_THROUGH.shade;
  if (flags?.blending) return SEE_THROUGH.blending;
  return null;
}
