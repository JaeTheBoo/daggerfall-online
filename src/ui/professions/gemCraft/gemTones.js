// @ts-check
// The colours of the eight kinds of gem on the crafting pages: the rough stone at the wheel, and a filled socket's glow.

/** Each gem's dark, middle and light tone. @type {Readonly<Record<string, readonly string[]>>} */
export const GEM_TONES = Object.freeze({
  ruby: ['#3a0406', '#c41616', '#ffc4aa'],
  emerald: ['#043208', '#28a024', '#dcffa0'],
  sapphire: ['#0c144e', '#3a62ce', '#cee4ff'],
  diamond: ['#404656', '#acb8c8', '#ffffff'],
  jade: ['#344c38', '#88ac84', '#e0eed0'],
  turquoise: ['#0e4850', '#46a8aa', '#beeade'],
  malachite: ['#022222', '#085c54', '#78e2b0'],
  amber: ['#5c1e02', '#e28010', '#ffec8c'],
});
/** The stone round an Unknown Gem: brown rock on every one, and a lining of crystal in the colour of its type.
 *  @type {Readonly<Record<string, readonly string[]>>} */
export const STONE_TONES = Object.freeze({
  rock: ['#160d08', '#6d4a31', '#dcbc94'],
  weapon: ['#2e0a03', '#b04416', '#ffb478'],
  technique: ['#2a1230', '#94548c', '#ecc0e2'],
  armour: ['#0b1a42', '#3a70c4', '#cde6ff'],
  accessory: ['#4a2f04', '#d09a24', '#fff0a4'],
});

const channels = (/** @type {string} */ hex) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
/** A colour between three tones. @param {readonly string[]} tones dark, middle and light, as hex @param {number} tone 0 dark
 *  to 1 light @returns {number[]} its red, green and blue */
export function colourOfTones(tones, tone) {
  const [dark, middle, light] = tones.map(channels);
  const [from, to, share] = tone < 0.5 ? [dark, middle, tone * 2] : [middle, light, tone * 2 - 1];
  return from.map((value, index) => Math.round(value + (to[index] - value) * share));
}

/** The colour a socket glows in with a gem of this kind in it. @param {string} kind */
export const gemGlowTone = (kind) => GEM_TONES[kind]?.[1] ?? 'transparent';
