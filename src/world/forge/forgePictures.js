// THE FORGE'S PICTURES: the dungeon sets each style of Forge dungeon wears, the record of each set every face takes by
// its role, and the way out's door. They stand apart from the Forge so the texture pack (world/procTex/procPack.js)
// lists every picture a Forge dungeon wears without loading the Forge into its paint workers.

/** The texture roles, by record, in every swappable dungeon archive. */
export const FORGE_ROLE = Object.freeze({ wall: 0, wallAlt: 1, floor: 2, ceiling: 3, trim: 4 });

/** Each style's sets: its main archive and its second, swappable dungeon archives (world/dungeon/dungeonTextures.js). */
export const FORGE_STYLE_SETS = Object.freeze({
  crypt: Object.freeze([123, 124]),
  hall: Object.freeze([122, 124]),
  cave: Object.freeze([120, 123]),
  cells: Object.freeze([122, 123]),
  temple: Object.freeze([124, 122]),
  mine: Object.freeze([120, 122]),
  court: Object.freeze([122, 124]),
});

/** Daggerfall's exit-door picture (TEXTURE.095, world/meshReader.js DUNGEON_EXIT_DOORS). */
export const FORGE_EXIT_TEXTURE = Object.freeze([95, 0]);
