// Why a body stands where a placement put it, by what the server itself knows (shadow.js). A page places its body
// where the game does: at a room's way in or a quest's marker, on a building's bed or ladder, at a dungeon teleporter's
// far end, in the far pixel of a journey the judge let go, at a respawn's temple or town; back where the body stood
// before in the room (a step back, a Recall to an anchor laid here, a load's fall); where the character's save says it
// stood or laid its anchor, or where the body stood when its page said it laid one; or by a staff member's word. A
// placement with a cause stands at once, however many come; one with none is a warp.
import { ACTION_FLAGS } from '../../src/world/rdbLayout.js';
import { INTERIOR_MARKER } from '../../src/world/interior/interiorLayout.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';

/** The laws a placement is judged by (GS_PLACES): `log` lets one with no cause spend a few banked jumps and says it;
 *  `on` flags each one, and under enforce puts the body back. */
export const PLACE_LAWS = Object.freeze(['log', 'on']);
/** The law named by `v`, `log` where it names none. @param {unknown} v */
export function placeLawFromEnv(v) {
  if (v == null || v === '') return 'log';
  if (!PLACE_LAWS.includes(/** @type {string} */ (v))) throw new Error(`GS_PLACES must be one of ${PLACE_LAWS.join(', ')}`);
  return /** @type {'log' | 'on'} */ (v);
}
/** The law this process judges by. */
export const PLACE_LAW = placeLawFromEnv(globalThis.process?.env?.GS_PLACES);

/** How far across the ground a placement may land from its cause, past the ground the batch ran after it. */
export const PLACE_NEAR_M = 2;
/** How far above and below its cause a body may land: a page stands it on the floor under a marker. */
export const PLACE_ABOVE_M = 2.5;
export const PLACE_BELOW_M = 8;
/** How far from the saved feet a load lands: its fall is carried up to 4 m on each axis (motor.js HOLD_CARRY_MAX). */
export const PLACE_LOAD_M = 7;
/** A place the body stood is kept each this many metres from the last kept, so a Recall's anchor is near one. */
export const STOOD_STEP_M = 3;
/** The most places kept for a room, and the rooms a character keeps them for. */
export const STOOD_MAX = 512;
export const STOOD_ROOMS = 8;
/** How long a placement the server itself ordered (a rise, a staff pull) waits for the body to land. */
export const GRANT_MS = 10_000;
/** How long a journey the judge let go explains a landing in its far pixel, and how far past the pixel's edge one
 *  may land: a fast journey's arrival stands at one of the place's start markers. */
export const JOURNEY_LAND_MS = 120_000;
export const JOURNEY_EDGE_M = 50;
/** The editor markers a dungeon places a body at: the enter, the start and a quest's spawn (rdbLayout.js, place.js). */
const DUNGEON_MARKS = new Set([8, 10, 11]);
/** The markers a building places a body at: a door's landing, a bed and either end of a ladder. */
const BUILDING_MARKS = new Set([INTERIOR_MARKER.ENTER, INTERIOR_MARKER.REST, INTERIOR_MARKER.LADDER_BOTTOM, INTERIOR_MARKER.LADDER_TOP]);

/** Whether `at` stands on the spot `p` within `near` metres across the ground. */
const landsOn = (/** @type {ArrayLike<number>} */ p, /** @type {ArrayLike<number>} */ at, /** @type {number} */ near) =>
  Math.hypot(at[0] - p[0], at[2] - p[2]) <= near && at[1] - p[1] <= PLACE_ABOVE_M && p[1] - at[1] <= PLACE_BELOW_M;

const spotsOf = new WeakMap();
/**
 * The spots of a room's level where its game places a body, in the room's frame: a dungeon's enter, start and quest
 * spawn markers and each teleporter's far end (the object its action names next, as actionSystem.js _runRelay
 * resolves it); a building's door landings, beds and ladders. Read once a level. @param {any} level @returns {number[][]}
 */
export function placeSpots(level) {
  if (!level) return [];
  let spots = spotsOf.get(level);
  if (spots) return spots;
  spots = [];
  for (const b of level.dungeon?.blocks ?? []) {
    const lay = b.layout;
    const at = (/** @type {{ x: number, y: number, z: number }} */ e) => [e.x + b.originX, e.y, e.z + b.originZ];
    for (const m of lay?.markers ?? []) if (m.archive == null && DUNGEON_MARKS.has(m.record)) spots.push(at(m));
    for (const link of lay?.actionLinks?.values() ?? []) {
      if (link.action?.actionFlag !== ACTION_FLAGS.Teleport) continue;
      const to = lay.objectPositions?.get(link.action.nextObject);
      if (to) spots.push(at(to));
    }
  }
  for (const p of level.enter ?? []) spots.push([p[0], p[1], p[2]]);
  for (const m of level.markers ?? []) if (BUILDING_MARKS.has(m.type)) spots.push([m.x, m.y, m.z]);
  spotsOf.set(level, spots);
  return spots;
}

const savedOf = new WeakMap();
/**
 * Keeps what a save says of where its character stood, on the sheet restored from it (character.js recordStats): its
 * feet in the dungeon it was saved in, by that dungeon's location key, and its anchor's place where it was laid in a
 * dungeon. @param {object} sheet @param {any} snap
 */
export function noteSavedPlaces(sheet, snap) {
  if (!sheet || typeof sheet !== 'object') return;
  const feet = Array.isArray(snap?.position) && snap.position.length === 3 && snap.position.every(Number.isFinite) ? snap.position.slice() : null;
  const a = snap?.anchorPosition;
  const anchor = a?.insideDungeon && Array.isArray(a.local) && a.local.length === 3 && a.local.every(Number.isFinite) ? a.local.slice() : null;
  savedOf.set(sheet, { feet, key: typeof snap?.locationKey === 'string' ? snap.locationKey : null, anchor });
}

/** The location key a dungeon's save names it by (dungeonContext.js `_locationKey`), or null for a level that is no dungeon. */
const dungeonKeyOf = (/** @type {any} */ level) => {
  const id = level?.location?.dungeon?.recordElement?.header?.locationId;
  return level?.dungeon?.blocks?.length && id != null ? `dungeon:${id}` : null;
};

/** The places a body stood in each room, for a character: kept in its carries (seatEvents.js), so a seat after it has them. */
function stoodIn(/** @type {any} */ carry, /** @type {string} */ room) {
  if (!carry) return [];
  const rooms = (carry.stood ??= {});
  let list = rooms[room];
  if (!list) {
    const keys = Object.keys(rooms);
    if (keys.length >= STOOD_ROOMS) delete rooms[keys[0]];
    list = rooms[room] = [];
  }
  return list;
}

/**
 * What explains a placement of one seat's body in its room: the level's spots, what its character's save says, the
 * places it stood there before, the server's own orders, and a staff seat's word.
 */
export class PlaceCauses {
  /**
   * @param {{ level?: any, room?: string | null, carry?: any, sheet?: object | null, staff?: boolean }} [deps] `carry`
   *   is the character's carries, which keep where it stood; `sheet` the one restored from its save.
   */
  constructor({ level = null, room = null, carry = null, sheet = null, staff = false } = {}) {
    this.level = level;
    this.spots = placeSpots(level);
    this.stood = stoodIn(carry, room ?? level?.roomKey ?? '');
    const saved = sheet ? savedOf.get(sheet) : null;
    const here = dungeonKeyOf(level);
    this.feet = saved?.feet && here && saved.key === here ? saved.feet : null;
    this.anchor = here ? (saved?.anchor ?? null) : null;
    this.staff = staff;
    /** @type {{ at: number[], until: number }[]} */
    this.grants = [];
    /** Whether the seat's count lies dead or rose within GRANT_MS at a time (seats.js sets it): a respawn lands at
     *  its temple or town, which may stand in the same cell. */
    /** @type {((nowMs: number) => boolean) | null} */
    this.fallen = null;
    /** The far pixel of a journey the judge let go, in the room's frame, while it explains a landing. */
    /** @type {{ x: number[], z: number[], until: number } | null} */
    this.journey = null;
    // the anchor its page said it laid, kept with the character for the room it was laid in (mark)
    this.carry = carry;
    this.roomKey = room ?? level?.roomKey ?? '';
  }

  /**
   * The page says it laid a Recall's anchor where its body stands: the server keeps `pos`, where it believes the body
   * stands, for this room, in the character's carries, so a Recall back lands on a cause wherever it went between.
   * One anchor at a time, as the game keeps one. @param {ArrayLike<number>} pos
   */
  mark(pos) {
    if (this.carry) this.carry.mark = { room: this.roomKey, at: [pos[0], pos[1], pos[2]] };
  }

  /** The body stands at `pos`, believed: kept where it is STOOD_STEP_M from the last place kept. @param {ArrayLike<number>} pos */
  stand(pos) {
    const last = this.stood.at(-1);
    if (last && Math.hypot(pos[0] - last[0], pos[1] - last[1], pos[2] - last[2]) < STOOD_STEP_M) return;
    this.stood.push([pos[0], pos[1], pos[2]]);
    if (this.stood.length > STOOD_MAX) this.stood.shift();
  }

  /** A placement the server itself ordered, at `at`, which the body may land on for `ms` (GRANT_MS) from `nowMs`. */
  grant(/** @type {ArrayLike<number>} */ at, /** @type {number} */ nowMs, ms = GRANT_MS) {
    this.grants.push({ at: [at[0], at[1], at[2]], until: nowMs + ms });
  }

  /**
   * The judge let the character go on a journey to map pixel `to` at `nowMs`: in a cell of the open country, a
   * landing in that pixel within JOURNEY_LAND_MS is the journey's end. Answers whether the room took it.
   * @param {unknown} to @param {number} nowMs
   */
  journeyTo(to, nowMs) {
    if (!this.level?.field || !Array.isArray(to) || !to.every(Number.isSafeInteger)) return false;
    const m = PIXEL_UNITS / STEP_UNITS_PER_M;
    const [px, py] = /** @type {number[]} */ (to);
    // a cell's frame is the world's metres, its z running against the map's rows (wire.js mapPixelOfWire)
    this.journey = { x: [px * m - JOURNEY_EDGE_M, (px + 1) * m + JOURNEY_EDGE_M], z: [(499 - py) * m - JOURNEY_EDGE_M, (500 - py) * m + JOURNEY_EDGE_M], until: nowMs + JOURNEY_LAND_MS };
    return true;
  }

  /**
   * Why the body may stand at `at`, `run` metres from where it landed, or null for no reason the server knows.
   * @param {ArrayLike<number>} at @param {number} run @param {number} nowMs @returns {string | null}
   */
  of(at, run, nowMs) {
    if (this.staff) return 'staff';
    const near = PLACE_NEAR_M + run;
    this.grants = this.grants.filter((g) => g.until >= nowMs);
    const g = this.grants.findIndex((one) => landsOn(one.at, at, near));
    if (g >= 0) {
      this.grants.splice(g, 1);
      return 'ordered';
    }
    if (this.spots.some((p) => landsOn(p, at, near))) return 'room';
    if (this.fallen?.(nowMs) === true) return 'rise';
    const j = this.journey;
    if (j && j.until >= nowMs && at[0] >= j.x[0] && at[0] <= j.x[1] && at[2] >= j.z[0] && at[2] <= j.z[1]) {
      this.journey = null;
      return 'journey';
    }
    if (this.feet && landsOn(this.feet, at, PLACE_LOAD_M + run)) return 'save';
    if (this.anchor && landsOn(this.anchor, at, near)) return 'anchor';
    const mark = this.carry?.mark;
    if (mark?.room === this.roomKey && landsOn(mark.at, at, near)) return 'anchor';
    if (this.stood.some((p) => landsOn(p, at, STOOD_STEP_M + near))) return 'stood';
    return null;
  }
}
