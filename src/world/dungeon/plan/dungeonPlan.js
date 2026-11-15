// THE DUNGEON PLAN: which dungeon a build lays, as plain data with a name of its own.
//
// Every record that outlives one build - a save, the room's memory - is keyed by where a thing falls in the build
// order (foe i, pile i, `act:<block>:<offset>`). Those keys only mean something against the layout that minted them,
// so the plan's print travels beside them: a record minted under another print is another layout's, and is refused
// rather than laid on the wrong foes. The print covers the blocks chosen and what each block actually laid, so a mod
// that serves a block's contents under its old name still changes it.
import { sha256Hex } from './sha256.js';
import { dungeonTier } from '../../../systems/dungeon/dungeonTier.js';
import { builtDungeonSize, smallerDungeonsStamp } from '../../smallerDungeons.js';
import { isForgeName, forgeModelKey } from '../../forge/forgeDungeon.js';
import { isMainStoryDungeon } from '../dungeonTextures.js';

/** The plan's shape. A change to what the plan holds or how it is printed raises it, so no two shapes share a name. */
export const PLAN_VERSION = 1;

/** A JSON text with sorted keys and no space: the same value always writes the same text. */
export function planJson(value) {
  if (value === null || typeof value !== 'object') {
    if (typeof value === 'number' && !Number.isFinite(value)) throw new RangeError(`planJson: ${value} is not finite`);
    return JSON.stringify(value ?? null);
  }
  if (Array.isArray(value)) return `[${value.map(planJson).join(',')}]`;
  const keys = Object.keys(value).filter((k) => value[k] !== undefined).sort();
  return `{${keys.map((k) => `${JSON.stringify(k)}:${planJson(value[k])}`).join(',')}}`;
}

/** What kind of place laid this dungeon. Informational: it never enters the hash. */
export function planKind(location) {
  if (location?.superTier === true) return 'hollow';
  if (location?.country) return 'lair';
  if (location?.spawned === true) return 'spawned';
  return 'classic';
}

/**
 * The plan of a location as it will be built - the one the size and curated laws return (smallerDungeons.js
 * dungeonLocationFor). Pure: it lays nothing and reads no model. `made` names a made level the caller knows of.
 */
export function dungeonPlanOf(location, { made = null } = {}) {
  const table = location?.mapTableData ?? {};
  const mapId = (table.mapId ?? 0) >>> 0;
  return {
    v: PLAN_VERSION,
    id: {
      mapId,
      locationId: (location?.dungeon?.recordElement?.header?.locationId ?? 0) >>> 0,
      region: location?.regionIndex ?? null,
      name: location?.name ?? '',
      kind: planKind(location),
      made: made ?? null,
      mainStory: isMainStoryDungeon(mapId),
    },
    type: table.dungeonType ?? null,
    tier: dungeonTier(location) ?? 'regular',
    size: builtDungeonSize(location),
    stamp: smallerDungeonsStamp(location),
    curated: Number.isInteger(location?.curated) ? location.curated : 0,
    kit: Number.isInteger(location?.kit) ? location.kit : 0,
    blocks: (location?.dungeon?.blocks ?? []).map((b) => ({
      name: b.blockName,
      x: b.x,
      z: b.z,
      start: b.isStartingBlock === true,
    })),
  };
}

/** The part of a plan that decides the build. Names, kinds and the region say which place it is, not what is laid. */
export function planCore(plan) {
  return {
    v: plan.v,
    mapId: plan.id.mapId,
    locationId: plan.id.locationId,
    type: plan.type,
    tier: plan.tier,
    size: plan.size,
    stamp: plan.stamp,
    curated: plan.curated,
    kit: plan.kit,
    blocks: plan.blocks,
  };
}

/** The plan's hash: SHA-256 of its core, 64 hex. Cheap - nothing is laid to name it. */
export const planHash = (plan) => sha256Hex(planJson(planCore(plan)));

const milli = (num) => Math.round((Number(num) || 0) * 1000);
const markerRow = (marker) => [marker.archive ?? 199, marker.record, marker.position ?? -1, milli(marker.x), milli(marker.y), milli(marker.z), marker.flags ?? 0, marker.factionOrMobileId ?? 0];

/**
 * The digest of what a layout laid (dungeonLayout.js layoutDungeon's `blocks`): every block's origin, placed models,
 * action doors, flats, markers and water, in build order. Two clients whose blocks laid the same things agree.
 */
export function layoutDigest(blocks) {
  const rows = (blocks ?? []).map((b) => {
    const lay = b.layout ?? {};
    // a Forge block's models by their place in it: its id window is the session's (world/forge/forgeDungeon.js)
    const model = isForgeName(b.name) ? forgeModelKey : (id) => id;
    return [
      b.name,
      milli(b.originX),
      milli(b.originZ),
      lay.waterLevel ?? 10000,
      lay.castleBlock ? 1 : 0,
      (lay.placements ?? []).map((placed) => [model(placed.modelIdNum), placed.position ?? -1, Array.from(placed.matrix ?? [], milli), placed.action ? placed.action.actionFlag ?? 0 : -1]),
      (lay.actionDoors ?? []).map((door) => [model(door.modelIdNum), door.position ?? -1, door.disabled ? 1 : 0, door.startingLockValue ?? 0, Array.from(door.matrix ?? [], milli)]),
      (lay.flats ?? []).map((flat) => [flat.archive, flat.record, flat.position ?? -1, milli(flat.x), milli(flat.y), milli(flat.z)]),
      (lay.markers ?? []).map(markerRow),
    ];
  });
  return sha256Hex(planJson(rows));
}

/** The print a save and the room's memory carry: the plan's core and what its blocks laid, one SHA-256. */
export function dungeonPrint(plan, blocks) {
  return sha256Hex(`${planJson(planCore(plan))}|${layoutDigest(blocks)}`);
}

/**
 * Whether a record that carries a print belongs to this build. A record with no print was written before prints
 * existed, and the stamps it carries already judge it, so it is let through here.
 */
export const printAgrees = (recordPrint, print) => recordPrint == null || recordPrint === print;
