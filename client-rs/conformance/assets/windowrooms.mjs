// The rooms behind a house's glass (src/world/windowRoomArt.js): the colour table, the styles' patterns, the shares'
// thresholds, and a sweep of window seeds with every law read off each.
import { fnv } from './_util.mjs';

const W = await import('../../../src/world/windowRoomArt.js');

export default async function () {
  const seeds = [];
  for (const [nqx, nqy, nqz] of [[4, 0, 0], [-4, 0, 0], [0, 0, 4], [0, 0, -4], [3, 1, -2]])
    for (const plane of [0, 1, -1, 4096, -123456, 2000000])
      for (const [tx, ty] of [[0, 0], [3, 1], [-7, 2], [100, -5]]) {
        const h = W.roomSeedBits(nqx, nqy, nqz, plane, tx, ty), c = W.curtainBitsOf(h);
        seeds.push([nqx, nqy, nqz, plane, tx, ty, h, W.roomLitAt(h), c, W.roomCurtained(c), W.curtainEdges(c).map(String), W.roomRugAt(h)]);
      }
  const picks = [0, 0.1, 0.125, 0.3333, 0.5, 0.875, 0.99999, 1].map((s) => [s, W.roomStyleOf(s), W.roomPieceOf(s), W.roomFabricOf(s)]);
  return {
    colors: fnv(Uint8Array.from(W.roomColorTable().flat())),
    patterns: W.ROOM_STYLES.map((s) => [s.name, s.pattern]),
    litK: W.ROOM_LIT_K,
    curtainK: W.ROOM_CURTAIN_K,
    seeds,
    picks,
  };
}
