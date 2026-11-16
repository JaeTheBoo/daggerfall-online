// @ts-check
// THE DUNGEON STOOD IN: the Forge lets go of older dungeons' blocks and meshes as it makes others (forgeDungeon.js), but
// never those of the dungeon the world laid last (world/dungeon/dungeonLayout.js layoutDungeon), where the player is.
// A quest that reads other dungeons' blocks so never takes away the meshes of the one stood in. A module of its own, so
// the layout reads nothing else of the Forge.

/** @type {string | null} */
let pinned = null;

/** Pins the dungeon a location lays, by its first block's name; a location the Forge did not lay pins none.
 *  @param {any} loc */
export function pinForgeLocation(loc) {
  pinned = loc?.forge ? (loc.dungeon?.blocks?.[0]?.blockName ?? null) : null;
}

/** The first block name of the dungeon pinned, or null. */
export const pinnedForgeName = () => pinned;
