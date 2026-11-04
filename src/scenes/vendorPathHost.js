// @ts-check
// Compass aim and a party-ping on the trader's door. Path only while farther
// than VENDOR_PATH_ARRIVE_M and within VENDOR_PATH_M; the world host wires this.
import { buildingSummaries } from '../world/buildingSummaries.js';
import { vendorWaypoint } from '../systems/vendorWaypoint.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import {
  VENDOR_PATH_ARRIVE_M,
  vendorCompassXZ,
  vendorDoorSceneXZ,
  vendorHouseLocal,
  vendorHouseSceneXZ,
  vendorPathShouldShow,
} from '../systems/vendorPath.js';

/** @param {any} deps */
export function createVendorPathHost(deps) {
  let cached = {
    key: '',
    local: /** @type {[number, number]|null} */ (null),
    origin: /** @type {number[]|null} */ (null),
    px: 0,
    py: 0,
    dfLoc: /** @type {object|null} */ (null),
    locBlocks: /** @type {object|null} */ (null),
  };

  const houseXZ = () => {
    const waypoint = deps.waypoint();
    if (!waypoint || deps.mode() !== 'exterior') {
      cached = { key: '', local: null, origin: null, px: 0, py: 0, dfLoc: null, locBlocks: null };
      return null;
    }
    const town = deps.townOf(waypoint.map);
    if (!town) return null;
    const cacheKey = `${waypoint.map}:${waypoint.buildingKey}`;
    if (cached.key !== cacheKey || !cached.local) {
      const built = deps.built(town.px, town.py);
      const local = built ? vendorHouseLocal(waypoint, built.summaries, deps.side) : null;
      cached = {
        key: cacheKey,
        local,
        origin: built?.locOrigin ? [built.locOrigin[0], built.locOrigin[1], built.locOrigin[2]] : null,
        px: town.px,
        py: town.py,
        dfLoc: built?.dfLoc ?? null,
        locBlocks: built?.locBlocks ?? null,
      };
    }
    const doorXZ = vendorDoorSceneXZ(
      waypoint.buildingKey,
      cached.dfLoc,
      cached.locBlocks,
      cached.origin,
      deps.doorsOf(cached.px, cached.py),
      deps.shiftDoor,
    );
    if (doorXZ) return doorXZ;
    if (!cached.local || !cached.origin) return null;
    const trans = deps.pixelTrans(cached.px, cached.py);
    return vendorHouseSceneXZ(cached.local, cached.origin, [Number(trans[0]), Number(trans[1]), Number(trans[2])]);
  };

  const townCentre = (/** @type {number} */ px, /** @type {number} */ py) => {
    const trans = deps.pixelTrans(px, py);
    return /** @type {[number, number]} */ ([Number(trans[0]) + TERRAIN_SIZE / 2, Number(trans[2]) + TERRAIN_SIZE / 2]);
  };

  return {
    compassMark() {
      if (deps.mode() !== 'exterior') return null;
      const waypoint = deps.waypoint();
      if (!waypoint) return null;
      return vendorCompassXZ(houseXZ(), deps.townOf(waypoint.map), deps.pixel?.() ?? null, townCentre);
    },
    frame() {
      const ping = deps.ping;
      if (deps.mode() !== 'exterior' || deps.travel?.() || !deps.waypoint()) {
        ping?.clearVendor?.();
        return;
      }
      const house = houseXZ();
      const feet = deps.feet();
      if (!house || !feet) {
        ping?.clearVendor?.();
        return;
      }
      const groundY = deps.ground(house[0], house[1]);
      const at = [house[0], Number.isFinite(groundY) ? groundY : Number(feet[1]), house[1]];
      const path = vendorPathShouldShow(feet, house);
      const owner = deps.waypoint()?.owner;
      ping?.pinVendor?.({
        at,
        name: owner ? `${owner}'s trader` : 'Trader',
        path,
        arriveM: VENDOR_PATH_ARRIVE_M,
      });
    },
    dispose() {
      deps.ping?.clearVendor?.();
    },
  };
}

/** World host wire (scenes/world.js). @param {any} deps */
export function createWorldVendorPath(deps) {
  return createVendorPathHost({
    now: deps.now,
    waypoint: () => vendorWaypoint(),
    mode: deps.mode,
    travel: deps.travel,
    pixel: deps.pixel,
    feet: deps.feet,
    ground: deps.ground,
    townOf: (/** @type {number} */ map) => deps._townOfMapId.get(Number(map) >>> 0) ?? null,
    built: (/** @type {number} */ px, /** @type {number} */ py) => {
      const key = `${px},${py}`;
      const dfLoc = deps.locationIndex.get(key);
      const built = deps.built.get(key);
      if (!dfLoc || !built?.locBlocks || !built.locOrigin) return null;
      return {
        locOrigin: built.locOrigin,
        dfLoc,
        locBlocks: built.locBlocks,
        summaries: buildingSummaries(dfLoc.exterior?.buildings ?? [], built.locBlocks, {
          locationName: dfLoc.name,
          regionName: deps.maps.getRegionName(dfLoc.regionIndex ?? 0),
          locationIndex: dfLoc.locationIndex ?? 0,
        }),
      };
    },
    pixelTrans: (/** @type {number} */ px, /** @type {number} */ py) => deps.state.pixelTranslation(px, py),
    doorsOf: (/** @type {number} */ px, /** @type {number} */ py) => {
      const key = `${px},${py}`;
      return deps.buildingDoors.filter((/** @type {{ pixelKey: string }} */ entry) => entry.pixelKey === key);
    },
    shiftDoor: deps.shiftDoor,
    side: deps.side,
    ping: deps.ping,
  });
}
