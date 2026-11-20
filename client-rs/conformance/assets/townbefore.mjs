// A town's ground and blend before the edge band, as terrain/townBlendBefore.js makes them, over made inputs (an
// outline, a shore's samples): the mask's hash, the blended samples' hash and the height. Procedural.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const B = await import('../../../src/world/terrain/townBlendBefore.js');
const { isWaterHeight, sampleHeight } = await import('../../../src/world/terrain/terrainTiles.js');

const H = 129, D = 128;
/** The made inputs (the Rust test makes the same): an outline over a block of tiles, a ground rising off a sea west. */
export function inputs(k) {
  const shape = new Uint8Array(D * D), ground = new Float32Array(H * H);
  for (let y = 0; y < D; y++)
    for (let x = 0; x < D; x++) if (x >= 6 + k * 20 && x < 70 + k * 20 && y >= 30 && y < 90) shape[x + y * D] = 1 + ((x * 7 + y * 13) % (40 + k));
  for (let x = 0; x < H; x++) for (let y = 0; y < H; y++) ground[y + x * H] = x / 1600 + ((x * 31 + y * 17) % 100) / 40000;
  return { shape, ground };
}

export default async function () {
  return [0, 1, 2].map((k) => {
    const { shape, ground } = inputs(k);
    const samples = Float32Array.from(ground, (v, i) => v * 1.02 + (i % 7) / 9000);
    const mask = B.townGroundMaskBefore(shape, ground, H);
    const height = B.blendShapedBefore(samples, shape, ground, H);
    return { wet: ground.filter((v) => isWaterHeight(sampleHeight(v))).length, mask: fnv(mask), samples: fnv(samples), height };
  });
}
