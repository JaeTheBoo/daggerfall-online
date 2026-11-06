// @ts-check
// The game server's own frames, shared by the client that sends them and the server that reads them.
// A movement frame is one call the client made to its PlayerMotor's update: the server replays the
// same calls, so an honest client and the server land in the same place.
import { hitPoisonOf, FOE_SEQ_MAX } from './wire.js';
import { NUMBER_BODY_PARTS } from '../systems/armorMaterials.js';
import { readRestAsk } from '../systems/dungeon/roomEncounters.js';
import { validRoomWord, validRoomId, ROOM_CLAIMS_MAX } from '../systems/roomLoot.js';
import { validLootList, LOOT_LIST_MAX, LOOT_STACK_MAX } from '../systems/loot/loot.js';

/** The most frames one input batch carries; a batch goes up every 50 ms. */
export const IN_FRAMES_MAX = 64;
/** The longest frame the server will replay; the motor clamps to the same. */
export const IN_DT_MAX = 0.25;
/** No coordinate in a dungeon or an interior is anywhere near this. */
export const COORD_MAX = 1e7;
/** The most door and platform records one `act` frame carries; the server checks each one itself. */
export const ACT_RECORDS_MAX = 64;
/** The close a client gets for a room the server has no walls for: it does not ask again. */
export const CLOSE_NO_WALLS = 4004;
/** The highest jump boost a hello may claim: a full Jumping skill, the Jump spell and both athletic abilities, with room. */
export const JUMP_BOOST_MAX = 3;
/** How often a server that runs a dungeon's foes sends what changed: under the relay's own foes rate. */
export const GS_FOES_MS = 100;
/** The owner a client names the server's foes stream by. No relay id is this short, so no peer's stream is mistaken for it. */
export const GS_FOE_OWNER = 'gs';
/** No dungeon's layout holds more foes than this. */
export const GS_FOES_MAX = 4096;
/** The most damage a blow the server does not roll itself may claim, as the room host holds a peer's blow. */
export const GS_HIT_DMG_MAX = 10000;
/** The blows a client may claim on the server's foes: a melee blow is rolled there, the others carry the client's number. */
export const GS_HIT_KINDS = Object.freeze(['melee', 'arrow', 'spell']);
/** The most monster hits one foe's blow carries: a monster rolls at most three attacks a swing. */
export const GS_HARM_HITS_MAX = 3;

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
 * @typedef {{ frames: number[][], pos: number[], water: number|null, free: boolean, anchor: boolean, turn: number[]|null, fix: number, jumps: number[]|null, phase: number|null }} InputBatch
 * `free`: the client moved in a way the server does not model yet (climbing, flying, riding, a speed mod).
 * `anchor`: the client was placed (a spawn, a teleport, a platform's carry) during the batch.
 * `turn`: on an anchoring batch in a building, how the client stands it ([m0, m2, m8, m10]), for the server to check.
 * `fix`: the last correction the client obeyed (a `fix` frame's `n`), 0 before any. `jumps`: the frames its body
 * jumped on, null from a client that does not say. `phase`: on a free or anchored batch, its motor's step clock.
 */

const count = (/** @type {unknown} */ value) => Number.isSafeInteger(value) && /** @type {number} */ (value) >= 0;

/** An `in` frame's batch, or null for anything malformed. @returns {InputBatch|null} */
export function readInputBatch(/** @type {any} */ frame) {
  if (!frame || !Array.isArray(frame.f) || frame.f.length > IN_FRAMES_MAX || !Array.isArray(frame.p) || frame.p.length !== 3) return null;
  if (!frame.p.every((coord) => finite(coord) && Math.abs(coord) < COORD_MAX)) return null;
  if (frame.w != null && !finite(frame.w)) return null;
  if (frame.n != null && !count(frame.n)) return null;
  const frames = [];
  for (const entry of frame.f) {
    if (!Array.isArray(entry) || entry.length !== 6 || !entry.every(finite)) return null;
    const [dt, yaw, pitch, forward, strafe, bits] = entry;
    if (dt < 0 || !Number.isInteger(bits) || bits < 0 || bits >= 1 << BITS.length) return null;
    frames.push([Math.min(dt, IN_DT_MAX), yaw, pitch, clamp(forward, -1, 1), clamp(strafe, -1, 1), bits]);
  }
  if (frame.o != null && !(Array.isArray(frame.o) && frame.o.length === 4 && frame.o.every((v) => finite(v) && Math.abs(v) <= 1.001))) return null;
  if (frame.j != null && !(Array.isArray(frame.j) && frame.j.length <= frames.length && frame.j.every((i) => count(i) && i < frames.length))) return null;
  if (frame.a != null && !(finite(frame.a) && frame.a >= 0 && frame.a < 1)) return null;
  const jumps = frame.j ? frame.j.slice() : null;
  return { frames, pos: frame.p.slice(), water: frame.w ?? null, free: !!frame.free, anchor: !!frame.anchor, turn: frame.o ?? null, fix: frame.n ?? 0, jumps, phase: frame.a ?? null };
}

/**
 * A `fix` frame as the client takes it: the correction's number and where the server last believed the body,
 * in the room's frame. Null for anything malformed.
 * @returns {{ n: number, p: number[], why: string }|null}
 */
export function readFix(/** @type {any} */ frame) {
  if (!frame || !count(frame.n) || frame.n < 1 || !Array.isArray(frame.p) || frame.p.length !== 3) return null;
  if (!frame.p.every((coord) => finite(coord) && Math.abs(coord) < COORD_MAX)) return null;
  return { n: frame.n, p: frame.p.slice(), why: typeof frame.why === 'string' ? frame.why.slice(0, 16) : '' };
}

/**
 * Whether a frame names one of the server's foes: a layout foe by its index, or with `xs` 1 a rest's encounter by the
 * room's number for it, which counts from 1 as a room host's does.
 */
const servedFoe = (/** @type {any} */ frame) =>
  (frame.xs == null || frame.xs === 1) && count(frame.i) && (frame.xs === 1 ? frame.i >= 1 && frame.i <= FOE_SEQ_MAX : frame.i < GS_FOES_MAX);

/**
 * A blow on one of the server's foes, as a client's `hit` frame carries it: the foe `i` (with `xs` a rest's
 * encounter), the blow's `kind` and the client's own number `dmg`. The server rolls a melee blow itself and reads
 * `dmg` only for the kinds it does not judge yet. Null for anything malformed.
 * @returns {{ i: number, kind: 'melee'|'arrow'|'spell', dmg: number, xs?: true }|null}
 */
export function readGsHit(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame)) return null;
  if (frame.kind != null && !GS_HIT_KINDS.includes(frame.kind)) return null;
  if (frame.dmg != null && !(finite(frame.dmg) && frame.dmg >= 0)) return null;
  const kind = /** @type {'melee'|'arrow'|'spell'} */ (frame.kind ?? 'melee');
  return { i: frame.i, kind, dmg: Math.min(GS_HIT_DMG_MAX, frame.dmg ?? 0), ...(frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {}) };
}

/**
 * A rest's ask for its encounter, as a client's `rest` frame carries it (`rs`, the act frame's own), read as a room's
 * host reads the same ask. Null for anything malformed; a species no table gives is the server's to refuse.
 */
export const readGsRest = (/** @type {any} */ frame) => (frame && typeof frame === 'object' ? readRestAsk(frame.rs) : null);

/** The containers whose loot a game server judges: a layout pile, a layout body, a rest encounter's body. Its number
 *  has the dungeon's own bound (dungeonContext.js LOOT_KEY_RE). */
const GS_LOOT_KEY = /^(loot|corpse|enc):(0|[1-9]\d{0,4})$/;
/** A bonus's signature (roomLoot.js baseSignature), and a granted piece's id (grantUid.js). */
const GS_SIGNATURE = /^[0-9a-z]{1,16}$/;
const GS_UID = /^[0-9a-f]{16}$/;
/** The most words, the most bonus lists and the most pieces' ids one `loot` frame carries. */
export const GS_LOOT_WORDS_MAX = 64;

/**
 * A client's `claim` frame: the room word `w` it would have said to the relay's host (roomLoot.js claimWord), read by
 * the room's own reader, with `bq` its claims on its own bonus (`{ id, bp, n, tm, bh? }`, `bp` the bonus's place and
 * `bh` the signature of the bonus it is a place of). A word with no claims is an open. Null for anything malformed or
 * for a container the server does not judge.
 */
export function readGsClaim(/** @type {any} */ frame) {
  const rec = frame?.w;
  if (!rec || typeof rec !== 'object' || typeof rec.k !== 'string' || !GS_LOOT_KEY.test(rec.k)) return null;
  const word = validRoomWord(rec);
  if (!word) return null;
  const bonusClaims = [];
  if (rec.bq !== undefined) {
    if (!Array.isArray(rec.bq) || rec.bq.length > ROOM_CLAIMS_MAX) return null;
    for (const claim of rec.bq) {
      if (!claim || !validRoomId(claim.id) || !count(claim.bp) || claim.bp >= LOOT_LIST_MAX) return null;
      if (!Number.isInteger(claim.n) || claim.n < 1 || claim.n > LOOT_STACK_MAX) return null;
      if (claim.bh !== undefined && (typeof claim.bh !== 'string' || !GS_SIGNATURE.test(claim.bh))) return null;
      bonusClaims.push({ id: claim.id, bp: claim.bp, n: claim.n, tm: finite(claim.tm) ? claim.tm : 0, ...(claim.bh !== undefined ? { bh: claim.bh } : {}) });
    }
  }
  return { k: rec.k, ...word, bq: bonusClaims };
}

/**
 * The server's `loot` frame as the client takes it: `l` the room's words about the containers it judges, each landed
 * as the room host's word is; `b` this player's own bonus lists (`[canon, g, pieces, h]`, `pieces` at the counts left
 * and `h` the signature the bonus was rolled with); and `u` the ids of the pieces granted this player (`[claim, uid]`).
 * Null for anything malformed.
 * @returns {{ l: any[], b: { k: string, g: number, pieces: any[], h: string | null }[], u: [string, string][] } | null}
 */
export function readGsLoot(/** @type {any} */ frame) {
  if (!frame || !Array.isArray(frame.l) || frame.l.length > GS_LOOT_WORDS_MAX) return null;
  if (!frame.l.every((/** @type {any} */ rec) => rec && typeof rec === 'object' && GS_LOOT_KEY.test(String(rec.k)))) return null;
  const rows = frame.b ?? [];
  const uids = frame.u ?? [];
  if (!Array.isArray(rows) || rows.length > GS_LOOT_WORDS_MAX || !Array.isArray(uids) || uids.length > GS_LOOT_WORDS_MAX) return null;
  const bonus = [];
  for (const row of rows) {
    if (!Array.isArray(row) || (row.length !== 3 && row.length !== 4) || !GS_LOOT_KEY.test(String(row[0])) || !count(row[1])) return null;
    if (row.length === 4 && (typeof row[3] !== 'string' || !GS_SIGNATURE.test(row[3]))) return null;
    const pieces = Array.isArray(row[2]) && row[2].length <= LOOT_LIST_MAX ? validLootList(row[2]) : null;
    if (!pieces || pieces.length !== row[2].length) return null;
    bonus.push({ k: row[0], g: row[1], pieces, h: row[3] ?? null });
  }
  if (!uids.every((/** @type {any} */ pair) => Array.isArray(pair) && pair.length === 2 && validRoomId(pair[0]) && typeof pair[1] === 'string' && GS_UID.test(pair[1]))) return null;
  return { l: frame.l, b: bonus, u: uids.map((/** @type {any} */ pair) => /** @type {[string, string]} */ ([pair[0], pair[1]])) };
}

/**
 * @typedef {{ i: number, dmg: number, far: boolean, mh: number[], pt: number|null, bp: number, xs?: true }} GsHarm
 * A foe's melee blow at this player, rolled on the server: the foe `i` (with `xs` a rest's encounter) and the damage
 * `dmg` it landed (0 a miss). `far` is set when the swing did not reach. `mh` holds each monster hit that set off its
 * rider, and `pt` the poison its blade dosed, or null. `bp` is the body part the blow found, or -1 when it found none.
 */

/** A `harm` frame as the client takes it, or null for anything malformed. @returns {GsHarm|null} */
export function readGsHarm(/** @type {any} */ frame) {
  if (!frame || !servedFoe(frame)) return null;
  if (!finite(frame.dmg) || frame.dmg < 0) return null;
  const hits = frame.mh ?? [];
  if (!Array.isArray(hits) || hits.length > GS_HARM_HITS_MAX || !hits.every((hit) => finite(hit) && hit > 0)) return null;
  const poison = hitPoisonOf(frame);
  if (frame.pt != null && poison == null) return null;
  if (frame.bp != null && !(count(frame.bp) && frame.bp < NUMBER_BODY_PARTS)) return null;
  const bound = (/** @type {number} */ value) => Math.min(GS_HIT_DMG_MAX, value);
  const encounter = frame.xs === 1 ? { xs: /** @type {true} */ (true) } : {};
  return { i: frame.i, dmg: bound(frame.dmg), far: frame.far === 1, mh: hits.map(bound), pt: poison, bp: frame.bp ?? -1, ...encounter };
}

/**
 * Motor stats as a hello carries them, each held to a sane range. `jump` is the jump boost without a Jump
 * spell, read only when the hello carries it.
 */
export function readStats(/** @type {any} */ stats) {
  const stat = (/** @type {unknown} */ value, /** @type {number} */ fallback) => (finite(value) ? clamp(/** @type {number} */ (value), 0, 1000) : fallback);
  const jump = finite(stats?.jump) ? { jump: clamp(stats.jump, 1, JUMP_BOOST_MAX) } : {};
  return { speed: stat(stats?.speed, 50), running: stat(stats?.running, 30), swimming: stat(stats?.swimming, 30), ...jump };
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
