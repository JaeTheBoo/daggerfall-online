// The LeFay monument's pictures as the JS paints them (src/world/lefayArt.js lefayArt), for every monument
// (src/world/lefayMonument.js MONUMENTS): each record's size and pixel hash, and the plaque's words (the Rust side's
// input). Procedural: no ARENA2 bytes are read. dfo_scene::lefay matches them (crates/dfo-scene/tests/lefay.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const A = await import('../../../src/world/lefayArt.js');
const { MONUMENTS } = await import('../../../src/world/lefayMonument.js');

export default async function () {
  return {
    monuments: Object.values(MONUMENTS).map((m) => ({
      plaque: m.plaque,
      lines: [...m.text.plaque],
      art: A.lefayArt(m).map(([rec, img]) => [rec, img.width, img.height, fnv(img.colors)]),
    })),
    odd: fnv(A.lefayPlaqueArt(['x-Ray 1950', 'TWO  LINES', 'A', 'B', 'LONGER LINE THAN THE PLAQUE CAN HOLD'], 7).colors),
  };
}
