// @ts-check
// The game server's own frames, shared by the client that sends them and the server that reads them.
// A movement frame is one call the client made to its PlayerMotor's update: the server replays the
// same calls, so an honest client and the server land in the same place.

/** The most frames one input batch carries; a batch goes up every 50 ms. */
export const IN_FRAMES_MAX = 64;
/** The longest frame the server will replay; the motor clamps to the same. */
export const IN_DT_MAX = 0.25;
/** No coordinate in a dungeon or an interior is anywhere near this. */
export const COORD_MAX = 1e7;
/** The most door and platform records one `act` frame carries; the server checks each one itself. */
export const ACT_RECORDS_MAX = 64;

const BITS = Object.freeze(['run', 'autoRun', 'back', 'sneak', 'jump', 'up', 'down', 'crouch']);

/**
 * One motor update as `[dt, yaw, pitch, forward, strafe, bits]`.
 * @param {number} dt @param {Record<string, any>} input @param {number} yaw @param {number} pitch
 * @returns {number[]}
 */
export function encodeFrame(dt, input, yaw, pitch) {
  let bits = 0;
  for (let i = 0; i < BITS.length; i++) if (input[BITS[i]]) bits |= 1 << i;
  return [dt, yaw, pitch, Number(input.forward) || 0, Number(input.strafe) || 0, bits];
}

/** The input object PlayerMotor.update takes, back out of a frame's fields. */
export function inputOf(/** @type {number} */ forward, /** @type {number} */ strafe, /** @type {number} */ bits) {
  /** @type {Record<string, any>} */
  const input = { forward, strafe };
  for (let i = 0; i < BITS.length; i++) input[BITS[i]] = (bits & (1 << i)) !== 0;
  return input;
}

const finite = (/** @type {unknown} */ value) => typeof value === 'number' && Number.isFinite(value);
const clamp = (/** @type {number} */ value, /** @type {number} */ lo, /** @type {number} */ hi) => Math.min(hi, Math.max(lo, value));

/**
 * @typedef {{ frames: number[][], pos: number[], water: number|null, free: boolean, anchor: boolean, turn: number[]|null, home: boolean }} InputBatch
 * `free`: the client moved in a way the server does not model yet (climbing, flying, riding, a speed mod).
 * `anchor`: the client was placed (a spawn, a teleport, a platform's carry) during the batch.
 * `turn`: on an anchoring batch in a building, how the client stands it ([m0, m2, m8, m10]), for the server to check.
 * `home`: on an anchoring batch, the building is a home, whose owner may take its furniture out.
 */

/** An `in` frame's batch, or null for anything malformed. @returns {InputBatch|null} */
export function readInputBatch(/** @type {any} */ frame) {
  if (!frame || !Array.isArray(frame.f) || frame.f.length > IN_FRAMES_MAX || !Array.isArray(frame.p) || frame.p.length !== 3) return null;
  if (!frame.p.every((coord) => finite(coord) && Math.abs(coord) < COORD_MAX)) return null;
  if (frame.w != null && !finite(frame.w)) return null;
  const frames = [];
  for (const entry of frame.f) {
    if (!Array.isArray(entry) || entry.length !== 6 || !entry.every(finite)) return null;
    const [dt, yaw, pitch, forward, strafe, bits] = entry;
    if (dt < 0 || !Number.isInteger(bits) || bits < 0 || bits >= 1 << BITS.length) return null;
    frames.push([Math.min(dt, IN_DT_MAX), yaw, pitch, clamp(forward, -1, 1), clamp(strafe, -1, 1), bits]);
  }
  if (frame.o != null && !(Array.isArray(frame.o) && frame.o.length === 4 && frame.o.every((v) => finite(v) && Math.abs(v) <= 1.001))) return null;
  return { frames, pos: frame.p.slice(), water: frame.w ?? null, free: !!frame.free, anchor: !!frame.anchor, turn: frame.o ?? null, home: frame.h === true };
}

/** Motor stats as a hello carries them, each held to a sane range. */
export function readStats(/** @type {any} */ stats) {
  const stat = (/** @type {unknown} */ value, /** @type {number} */ fallback) => (finite(value) ? clamp(/** @type {number} */ (value), 0, 1000) : fallback);
  return { speed: stat(stats?.speed, 50), running: stat(stats?.running, 30), swimming: stat(stats?.swimming, 30) };
}

/** The file a room's walls are kept in: the key with anything a file name cannot hold made `_`. */
export const placeFileName = (/** @type {string} */ room) => `${String(room).replace(/[^A-Za-z0-9._-]/g, '_')}.json`;

const round4 = (/** @type {number} */ value) => Math.round(value * 1e4) / 1e4;

/**
 * The fixed walls of a collider as a place file: every bucket that does not move, its triangles in
 * world space. Doors and platforms move, so they are left out.
 * @param {string} room @param {{ _buckets: Map<string, any> }} collider
 */
export function placeOfCollider(room, collider) {
  const buckets = [];
  for (const [key, b] of collider._buckets) {
    if (b.moves) continue;
    const tris = [];
    const sight = [];
    for (let i = 0; i < b.tris.length; i++) {
      for (const corner of b.tris[i]) tris.push(round4(corner[0]), round4(corner[1]), round4(corner[2]));
      if (b.sight?.[i]) sight.push(i);
    }
    buckets.push(sight.length ? { key, tris, sight } : { key, tris });
  }
  return { v: 1, room, buckets };
}
