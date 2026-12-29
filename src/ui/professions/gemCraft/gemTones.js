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
/** The colour a socket glows in with a gem of this kind in it. @param {string} kind */
export const gemGlowTone = (kind) => GEM_TONES[kind]?.[1] ?? 'transparent';
