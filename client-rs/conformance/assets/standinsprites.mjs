// The drawn stand-in sprites as the JS paints them (src/world/standInSprites.js STAND_IN_SPRITES): each sprite's name,
// size and pixel hash, in the table's order. Procedural: no ARENA2 bytes are read. dfo_scene::townstand::sprites
// matches them (crates/dfo-scene/tests/standinsprites.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const S = await import('../../../src/world/standInSprites.js');

export default async function () {
  return {
    sprites: Object.entries(S.STAND_IN_SPRITES).map(([name, make]) => {
      const p = make();
      return [name, p.width, p.height, fnv(p.data)];
    }),
  };
}
