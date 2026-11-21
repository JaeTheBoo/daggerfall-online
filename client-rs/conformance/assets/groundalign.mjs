// DFU's two ground aligns as groundAlign.js ports them, over hits near, at, past their reach and none.
import './_worldpins.mjs';
import { f64s } from './_mesh.mjs';

const G = await import('../../../src/world/groundAlign.js');

export const HITS = [null, 0, 0.35, 1.9, 2, 2.01, 2.9, 3, 3.5, NaN];
export default async function () {
  return {
    billboard: f64s(HITS.flatMap((h) => [G.alignBillboardToGround(10.5, h, 1.7), G.alignBillboardToGround(-3, h, 0.4, 3)])),
    controller: f64s(HITS.flatMap((h) => [G.alignControllerToGround(10.5, h, 1.8), G.alignControllerToGround(2, h, 0.9, 1)])),
  };
}
