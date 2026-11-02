// A room's walls, from a place file the client's `gs_place` console command saves: the fallback
// for a room the server cannot build itself (levels.js). A room with neither still runs; it just
// checks no movement.
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Collider } from '../../src/player/collider.js';
import { placeFileName } from '../../src/net/gsWire.js';

export const PLACES_DIR = new URL('../places/', import.meta.url);
const IDENTITY = Object.freeze([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);

/** A collider holding a place file's buckets, as dungeonContext builds its own. */
export function colliderOfPlace(place) {
  const collider = new Collider(() => -Infinity);
  for (const b of place.buckets) {
    const count = b.tris.length / 3;
    const indices = Array.from({ length: count }, (_, i) => i);
    let sight = null;
    if (b.sight?.length) {
      sight = new Uint8Array(count / 3);
      for (const i of b.sight) sight[i] = 1;
    }
    collider.addMesh(b.key, b.tris, indices, IDENTITY, null, null, false, sight);
  }
  return collider;
}

/** The room's level from `dir` (walls only; the client says where the water is), or null when no file holds it. */
export function loadPlace(dir, room) {
  const path = join(dir instanceof URL ? fileURLToPath(dir) : dir, placeFileName(room));
  if (!existsSync(path)) return null;
  return { roomKey: room, collider: colliderOfPlace(JSON.parse(readFileSync(path, 'utf8'))), waterSurfaceYAt: null };
}
