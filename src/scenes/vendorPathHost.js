// @ts-check
// HOME-VENDOR: compass aim + a PartyPing on the trader's door (MMB mark + floor
// route). Path only while farther than VENDOR_PATH_ARRIVE_M and within
// VENDOR_PATH_M; the world host wires this (scenes/world.js).
import { buildingSummaries } from '../world/buildingSummaries.js';
import { vendorWaypoint } from '../systems/vendorWaypoint.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import {
  VENDOR_PATH_ARRIVE_M,
  vendorCompassXZ,
  vendorHouseLocal,
  vendorHouseSceneXZ,
  vendorPathShouldShow,
} from '../systems/vendorPath.js';

/**
 * @param {{
 *   now: () => number,
 *   waypoint: () => { map: number, buildingKey: number, owner?: string }|null,
 *   mode: () => string,
 *   travel?: () => boolean,
 *   pixel?: () => { x: number, y: number }|null,
 *   feet: () => ArrayLike<number>|null,
 *   ground: (x: number, z: number) => number,
 *   townOf: (map: number) => { px: number, py: number }|null,
 *   built: (px: number, py: number) => { locOrigin: number[], summaries: ReadonlyArray<{ buildingKey: number, position?: number[], blockX?: number, blockY?: number }> }|null,
 *   pixelTrans: (px: number, py: number) => ArrayLike<number>,
 *   side: number,
 *   ping?: { pinVendor?: (o: { at: number[], name?: string, path?: boolean, arriveM?: number }) => boolean, clearVendor?: () => void },
 * }} deps
 */
export function createVendorPathHost(deps) {
  /** @type {{ key: string, local: [number, number]|null, origin: number[]|null, px: number, py: number }} */
  let cached = { key: '', local: null, origin: null, px: 0, py: 0 };

  const houseXZ = () => {
    const wp = deps.waypoint();
    if (!wp || deps.mode() !== 'exterior') {
      cached = { key: '', local: null, origin: null, px: 0, py: 0 };
      return null;
    }
    const t = deps.townOf(wp.map);
    if (!t) return null;
    const key = `${wp.map}:${wp.buildingKey}`;
    if (cached.key !== key || !cached.local) {
      const b = deps.built(t.px, t.py);
      const local = b ? vendorHouseLocal(wp, b.summaries, deps.side) : null;
      cached = {
        key,
        local,
        origin: b?.locOrigin ? [b.locOrigin[0], b.locOrigin[1], b.locOrigin[2]] : null,
        px: t.px,
        py: t.py,
      };
    }
    if (!cached.local || !cached.origin) return null;
    return vendorHouseSceneXZ(cached.local, cached.origin, deps.pixelTrans(cached.px, cached.py));
  };

  const townCentre = (px, py) => {
    const tr = deps.pixelTrans(px, py);
    return [tr[0] + TERRAIN_SIZE / 2, tr[2] + TERRAIN_SIZE / 2];
  };

  return {
    /** Compass: the house when built, else the town while still approaching. */
    compassMark() {
      if (deps.mode() !== 'exterior') return null;
      const wp = deps.waypoint();
      if (!wp) return null;
      return vendorCompassXZ(houseXZ(), deps.townOf(wp.map), deps.pixel?.() ?? null, townCentre);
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
      const gy = deps.ground(house[0], house[1]);
      const at = [house[0], Number.isFinite(gy) ? gy : feet[1], house[1]];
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

/**
 * The world host's door (scenes/world.js).
 * @param {{
 *   now: () => number,
 *   mode: () => string,
 *   travel?: () => boolean,
 *   pixel?: () => { x: number, y: number }|null,
 *   feet: () => ArrayLike<number>|null,
 *   ground: (x: number, z: number) => number,
 *   _townOfMapId: Map<number, { px: number, py: number }>,
 *   locationIndex: { get: (k: string) => object|undefined },
 *   built: { get: (k: string) => { locBlocks?: object, locOrigin?: number[] }|undefined },
 *   maps: { getRegionName: (i: number) => string },
 *   state: { pixelTranslation: (px: number, py: number) => ArrayLike<number> },
 *   side: number,
 *   ping?: { pinVendor?: (o: object) => boolean, clearVendor?: () => void },
 * }} deps
 */
export function createWorldVendorPath(deps) {
  return createVendorPathHost({
    now: deps.now,
    waypoint: () => vendorWaypoint(),
    mode: deps.mode,
    travel: deps.travel,
    pixel: deps.pixel,
    feet: deps.feet,
    ground: deps.ground,
    townOf: (map) => deps._townOfMapId.get(Number(map) >>> 0) ?? null,
    built: (px, py) => {
      const key = `${px},${py}`;
      const dfLoc = deps.locationIndex.get(key);
      const b = deps.built.get(key);
      if (!dfLoc || !b?.locBlocks || !b.locOrigin) return null;
      return {
        locOrigin: b.locOrigin,
        summaries: buildingSummaries(dfLoc.exterior?.buildings ?? [], b.locBlocks, {
          locationName: dfLoc.name,
          regionName: deps.maps.getRegionName(dfLoc.regionIndex),
          locationIndex: dfLoc.locationIndex ?? 0,
        }),
      };
    },
    pixelTrans: (px, py) => deps.state.pixelTranslation(px, py),
    side: deps.side,
    ping: deps.ping,
  });
}
