// @ts-check
// The colour a garment's dye shows beside its name at the loom.
import { DYE_COLORS } from '../../characters/dyes.js';

/** Each cloth dye's middle shade in the game's palette, by the dye's number. @type {Readonly<Record<number, string>>} */
const SWATCHES = Object.freeze({
  [DYE_COLORS.Blue]: '#447cc0',
  [DYE_COLORS.Grey]: '#7a7a89',
  [DYE_COLORS.Red]: '#a2240c',
  [DYE_COLORS.DarkBrown]: '#a56446',
  [DYE_COLORS.Purple]: '#9b6282',
  [DYE_COLORS.LightBrown]: '#ad7f4e',
  [DYE_COLORS.White]: '#939393',
  [DYE_COLORS.Aquamarine]: '#4d8e8e',
  [DYE_COLORS.Yellow]: '#b7a800',
  [DYE_COLORS.Green]: '#5d825e',
});

/** The colour that shows a dye, or null for cloth left undyed. @param {number | null} dye @returns {string | null} */
export const dyeSwatch = (dye) => (dye === null ? null : (SWATCHES[dye] ?? null));
