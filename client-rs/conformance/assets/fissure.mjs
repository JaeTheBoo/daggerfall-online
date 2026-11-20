// A brass fissure's pictures as fissureArt.js paints them: each record's albedo and emission (size and texel hash).
// Procedural: no ARENA2 bytes.
import './_worldpins.mjs';
import { picture } from './_mesh.mjs';

const F = await import('../../../src/world/fissureArt.js');

export default async function () {
  return { archive: F.FISSURE_ARCHIVE, art: F.fissureArt().map(([rec, a]) => [rec, picture(a.albedo), picture(a.emission)]) };
}
