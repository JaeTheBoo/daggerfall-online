// The roads past the Bay's table (dfo_terrain::arena_roads) against src/world/arenaRoads.js over a MADE road table:
// the joins off its four edges, their runs past the table, their layer merged into a made one, a layer's bytes,
// corners and touches, its packing and its tiles. Matched by crates/dfo-terrain/tests/arenaroads.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';

/** The made table: roads that reach each edge at a few depths, some close enough to be one join. */
export function madeRoads() {
  const roads = new Uint8Array(1000 * 500);
  const put = (x, y) => { roads[y * 1000 + x] = 1; };
  for (const x of [40, 47, 52, 300, 640, 641, 995]) put(x, (x * 7) % 9);
  for (const x of [10, 120, 125, 700]) put(x, 499 - ((x * 3) % 8));
  for (const y of [5, 200, 207, 450]) put((y * 5) % 10, y);
  for (const y of [60, 61, 62, 300, 494]) put(999 - ((y * 11) % 8), y);
  return roads;
}
/** The made land: a notch of sea past the north edge drops a join. */
export const madeLand = (x, y) => !(y < -4 && x > 290 && x < 310);
export const PROBES = [[-1, 3], [40, -3], [300, -2], [1003, 61], [5, 503], [-5, 200], [999, 61], [41, 0], [120, 505]];

export default async function () {
  const A = await import('../../../src/world/arenaRoads.js');
  const joins = A.arenaJoins({ roads: madeRoads() }, madeLand);
  const runs = A.joinRunPixels(joins);
  const layer = A.joinLayer(joins);
  const extra = { roads: new Map([[A.beyondKey(-1, 3), 0x22], [A.beyondKey(40, -3), 0x01]]), tracks: new Map([[A.beyondKey(-5, 200), 0x88], [A.beyondKey(40, -3), 0x10]]) };
  A.mergeArenaRoads(layer, extra);
  const bytes = PROBES.flatMap(([x, y]) => [
    A.layerByte(layer, 'roads', x, y), A.layerByte(layer, 'tracks', x, y), A.layerByte(layer, 'join', x, y),
    (A.layerByte(layer, 'roads', x + 1, y) & 0x5) | (A.layerByte(layer, 'roads', x - 1, y) & 0x50),
    A.layerTouches(layer, x, y) ? 1 : 0,
  ]);
  const p = A.packArenaRoads(layer);
  const back = A.packArenaRoads(A.unpackArenaRoads(p));
  const tiles = [...new Set([...layer.roads.keys(), ...layer.tracks.keys()].map(A.roadTileOfKey))].sort((a, b) => a - b);
  return {
    joins: joins.map((j) => ({ side: j.side, gate: j.gate, meet: j.meet, run: j.run })),
    runs: runs.map(({ x, y }) => [x, y]),
    bytes: fnv(Uint8Array.from(bytes)),
    keys: f64s(p.keys), roads: fnv(p.roads), tracks: fnv(p.tracks), joinKeys: f64s(p.joinKeys), join: fnv(p.join),
    back: f64s(back.keys) + fnv(back.roads) + fnv(back.tracks) + f64s(back.joinKeys) + fnv(back.join),
    tiles, pixel: A.beyondPixel(A.beyondKey(-77, 12345)),
  };
}
