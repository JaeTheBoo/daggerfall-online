// @ts-check
// The tiered ground a foe stands on: Cyrodiil's four tiers by the depth of its mask, and the open sea's four rings by
// its bands. In a cell the server reads it where it believes its asker's body, as the page reads it where its player
// stands (scenes/cyrodiilTiersHost.js); in a Cyrodiil hall's room it is the hall's tier. So its copy of the foe is as
// strong as the page's and its body's list is rolled at the tier's share. A Greater Giant is one of Cyrodiil's eight:
// one copy of each stands on a thread at a time, and one felled is down until its wait is nearly over.
import { cellOfRoom, isCellRoom, mapPixelOfWire, WORLD_CELL } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';
import { wildRingAt } from '../../src/systems/wild/wildMask.js';
import { etherWildRingAt } from '../../src/systems/wild/etherWild.js';
import { WILD_GIANT, WILD_GIANT_COUNT, WILD_GIANT_RESPAWN_MS, wildGiantRing } from '../../src/systems/wild/wildGiants.js';
import { packFoesAllow } from '../../src/characters/dungeonEnemies.js';
import { wildHallFoes, wildHallAllows } from '../../src/systems/wild/wildDungeons.js';
import { applyWildFoe } from '../../src/systems/wild/wildZone.js';
import { tamrielInstalled } from './serverTamriel.js';

/** How many tiers a Greater Giant's own may lie from its asker's: it roams past its tier's edge, and its stander is near. */
export const GIANT_TIER_SLACK = 1;
/** How much sooner than its pages' wait a felled Greater Giant may be asked for again: the clocks are not one. */
export const GIANT_DOWN_SLACK_MS = 60_000;

/** @typedef {{ ring: number, ground: 'sea' | 'cyrodiil' }} Tier */

/**
 * The tiered ground of a map pixel: the open sea's ring where it is the sea's, else Cyrodiil's tier. Null off both. With
 * no continent installed, Cyrodiil's mask would be the authored shape, which is not the page's, so only the sea is read.
 * @param {number} px @param {number} py @returns {Tier | null}
 */
function tierAtPixel(px, py) {
  const sea = etherWildRingAt(px, py);
  if (sea > 0) return { ring: sea, ground: 'sea' };
  const mask = tamrielInstalled() ? cyrodiilMask() : null;
  const ring = mask ? wildRingAt(px, py, mask) : 0;
  return ring > 0 ? { ring, ground: 'cyrodiil' } : null;
}

/**
 * The tiered ground under a body in a cell's frame, in the world's metres, or null (tierAtPixel).
 * @param {ArrayLike<number> | null} body @returns {Tier | null}
 */
export function tierAtBody(body) {
  if (!body) return null;
  const [px, py] = mapPixelOfWire(body[0] * STEP_UNITS_PER_M, body[2] * STEP_UNITS_PER_M);
  return tierAtPixel(px, py);
}

/**
 * The tier of a Cyrodiil hall's room: the ring its hall stands in (madeDungeons.js zoneHallAt), on Cyrodiil's ground.
 * Null in any other room. @param {any} level the room's level
 * @returns {Tier | null}
 */
export function hallTier(level) {
  const ring = level?.location?.wildHall?.ring;
  return Number.isInteger(ring) && ring > 0 ? { ring, ground: 'cyrodiil' } : null;
}

/**
 * The tiered ground of a whole room: its hall's tier, or for a cell of the open world the tier under its middle. Null
 * for any other room and off both grounds.
 * @param {string} key the room's key @param {any} level the room's level @returns {Tier | null}
 */
export function roomTier(key, level) {
  const cell = cellOfRoom(key);
  if (!cell) return hallTier(level);
  const [px, py] = cell.map((at) => at * WORLD_CELL + Math.floor(WORLD_CELL / 2));
  return tierAtPixel(px, py);
}

/**
 * The tiered ground an ask's foe stands on, or null: a Cyrodiil hall's tier in its room, else only in a cell of the
 * open world, and never an ally's, which stands as its maker made it. A building's room keeps its own frame, which no
 * map pixel is read from.
 * @param {any} level the room's level @param {ArrayLike<number> | null} body @param {{ ally?: boolean }} ask
 * @returns {Tier | null}
 */
export function askTier(level, body, ask) {
  if (ask.ally === true) return null;
  const hall = hallTier(level);
  if (hall) return hall;
  if (!level?.field || level.location?.building || !isCellRoom(level.roomKey)) return null;
  return tierAtBody(body);
}

/**
 * A room's layout records as its page stands them: in a Cyrodiil hall each low tier swapped for its tier's high one
 * (systems/wild/wildDungeons.js wildHallFoes), in any other room as they were laid.
 * @param {any[]} records the layout's records @param {any} level the room's level
 * @param {number} seed what the room's foes are rolled from (systems/dungeon/foeRoster.js)
 * @returns {any[]}
 */
export function hallLayoutFoes(records, level, seed) {
  const tier = hallTier(level);
  if (!tier) return records;
  return wildHallFoes(records, tier.ring, seed >>> 0);
}

/**
 * What a room's groups may be mixed with: in a Cyrodiil hall its tier's own foes, in a dungeon a pack names the enemies
 * of those, anywhere else any creature (null).
 * @param {any} level the room's level
 */
export const hallAllows = (level) => wildHallAllows(hallTier(level)?.ring) ?? packFoesAllow(level.location);

/**
 * A foe built in a Cyrodiil hall's room wears its tier, as its page's build stands every foe there but an ally.
 * A foe that wore the tier as a street mark already keeps it once: applyWildFoe scales a foe only the first time.
 * @param {any} entity the foe @param {{ ally?: boolean, allied?: boolean }} record what it was built from
 * @param {any} level the room's level
 */
export function wearHallTier(entity, record, level) {
  const tier = hallTier(level);
  if (tier && !record.ally && !record.allied) applyWildFoe(entity, tier);
}

/**
 * The street mark a foe's tier is worn by (dungeon/foeMarks.js wearStreetMarks): its ring, its ground, and a Greater
 * Giant's index where the ask names one. Null with no tier.
 * @param {Tier | null} tier @param {{ giant?: number }} ask
 */
export function tierMark(tier, ask) {
  if (!tier) return null;
  const mark = { ring: tier.ring, ground: tier.ground };
  return Number.isInteger(ask.giant) ? { ...mark, giant: ask.giant } : mark;
}

/** Each Greater Giant standing on this thread: its foe and the encounters' map it is numbered in. */
const standing = new Map();
/** When each Greater Giant was last felled on this thread, on the wall clock. */
const felled = new Map();

/**
 * Why an ask naming a Greater Giant is refused, or null. The server cannot walk the giant's path, which reads the
 * page's places and its own countryside, so it checks what it can: a giant's kind and index, a Cyrodiil tier near
 * its own under its asker, no other copy of it standing here, and no fall here within its wait.
 * @param {Tier | null} tier the asker's (askTier) @param {{ t: number, giant?: number }} ask @param {number} wallMs
 */
export function greaterGiantRefusal(tier, ask, wallMs) {
  if (ask.giant == null) return null;
  const g = ask.giant;
  if (ask.t !== WILD_GIANT || !Number.isInteger(g) || g < 0 || g >= WILD_GIANT_COUNT) return 'no such giant';
  if (tier?.ground !== 'cyrodiil' || Math.abs(wildGiantRing(g) - tier.ring) > GIANT_TIER_SLACK) return 'not on its tier';
  const held = standing.get(g);
  if (held && held.byId.get(held.foe.i) === held.foe && !held.foe.dead) return 'already standing';
  const fell = felled.get(g);
  if (fell != null && wallMs - fell < WILD_GIANT_RESPAWN_MS - GIANT_DOWN_SLACK_MS) return 'still down';
  return null;
}

/**
 * A Greater Giant's foe is held: kept as its one standing copy while it lives in `byId`.
 * @param {number} g @param {any} foe @param {Map<number, any>} byId
 */
export function holdGreaterGiant(g, foe, byId) {
  standing.set(g, { foe, byId });
}

/**
 * A Greater Giant fell: it is down for its wait from `wallMs`.
 * @param {number} g @param {number} wallMs
 */
export function greaterGiantFell(g, wallMs) {
  if (!Number.isInteger(g)) return;
  standing.delete(g);
  felled.set(g, wallMs);
}

/** Every Greater Giant forgotten, for a test that stands them again. */
export function forgetGreaterGiants() {
  standing.clear();
  felled.clear();
}
