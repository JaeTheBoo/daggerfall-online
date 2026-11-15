// The heart part of the dungeon engine: the cache beside the heart's guardian. Sealed while the guardian stands; won when
// it falls, each player's own share rolled by the Delve vault's law on their own machine; once emptied, the same cache
// carries the player back to the way in. The guardian is marked on the layout's foe records before they are built
// (heartLaw.js markHeartGuardian), so it stands as an elite on every client alike.
import { getPref } from '../../systems/uiPrefs.js';
import { effectiveLevel } from '../../systems/mentorMode.js';
import { rollVault, vaultSource } from '../../systems/delve/delveVault.js';
import { worldAabb } from '../../player/activate.js';
import { floorLanding } from '../../player/enterExit.js';
import { colliderFireProbe } from '../../world/dungeon/dungeonFires.js';
import { DELVE_CHEST_MODEL, chestMatrix } from '../delve/delvePieces.js';
import {
  HEART_PREF,
  HEART_REACH_M,
  HEART_WITNESS_S,
  HEART_CACHE_DROP_M,
  HEART_TEXT,
  heartStands,
  heartCacheSpot,
  markHeartGuardian,
} from '../../systems/dungeon/heartLaw.js';

export const HEART_CACHE_KEY = 'engine:heart:cache';

/**
 * The host's one call, after its elite pick and before its foes are built: marks the heart's guardian on the layout's
 * foe records where the dungeon has a heart and the row is on. `allowed` and `classLevel` are what the host's own elite
 * pick read; `collider` the built dungeon's, whose floor under a marker the water's test reads (the Rift's own).
 */
export function markDungeonHeart(enemies, location, blocks, startMarker, { allowed = true, classLevel = Infinity, collider = null } = {}) {
  if (getPref(HEART_PREF) === false || !heartStands(location, blocks)) return -1;   // every client marks the same foe
  const key = location?.dungeon?.recordElement?.header?.locationId ?? location?.name ?? '';
  const floorOf = collider ? (mark) => floorLanding(collider, [mark.x, mark.y + 0.2, mark.z])[1] : null;
  const eliteDungeon = location?.elite === true || location?.superTier === true;
  return markHeartGuardian(enemies, startMarker, { allowed, eliteDungeon, key, blocks, floorOf, classLevel });
}
const BUCKET = 'engine:heart';

/** The engine part, or null where the dungeon has no heart. */
export function heartPart(engine) {
  const { api, deps, location, blocks, player, rollPile, hud } = engine.ctx;
  if (!api?.foes || !heartStands(location, blocks)) return null;
  const on = () => getPref(HEART_PREF) !== false;   // a rule the room agrees on: its switch alone, never this screen's skin
  const level = () => effectiveLevel(player?.() ?? null);
  let guardAt = -1,
    lookedAt = -Infinity,
    clock = 0,
    wasDown = false,
    seenStanding = 0,
    mine = false,
    items = null,
    chest = null,
    asked = false,
    dead = false;
  /** The guardian by its place in the foe list, which a respawn rebuilds in place; looked for again at most once a
   *  second when that place does not hold it. */
  const findGuardian = () => {
    if (api.foes[guardAt]?.src?.heartGuardian) return api.foes[guardAt];
    if (clock - lookedAt < 1) return null;
    lookedAt = clock;
    guardAt = api.foes.findIndex((foe) => foe?.src?.heartGuardian);
    return api.foes[guardAt] ?? null;
  };
  const down = () => !!findGuardian()?.dead;

  /** The cache beside the guardian's marker, on the first bearing with a body's width of open floor. */
  function standCache() {
    if (asked || !deps?.getGpuMesh) return;
    const guard = findGuardian();
    if (!guard?.src) return;
    asked = true;
    const collider = api.collider;
    const floor = collider ? colliderFireProbe(collider).floor : () => null;
    /** The floor under a spot by the marker, within HEART_CACHE_DROP_M of it, or null. */
    const floorY = (at) => {
      const under = floor(at);
      return under && under.y <= at[1] + 0.25 && at[1] - under.y <= HEART_CACHE_DROP_M ? under.y : null;
    };
    const clear = (at, [dx, dz]) => {
      const from = [guard.src.x, guard.src.y + 0.9, guard.src.z];
      const reach = Math.hypot(at[0] - from[0], at[2] - from[2]) + 0.6;
      return !(collider?.raycast?.(from, [dx, 0, dz], reach) < reach) && floorY(at) != null;
    };
    const found = heartCacheSpot(guard.src, clear);
    const y = found ? (floorY(found.at) ?? guard.src.y) : null;
    const spot = found && { at: [found.at[0], y, found.at[2]], yaw: found.yaw };
    void Promise.resolve(deps.getGpuMesh(DELVE_CHEST_MODEL))
      .then((gpu) => {
        const cpu = deps.cpuModels?.get?.(DELVE_CHEST_MODEL);
        if (dead || !gpu || !cpu || !spot) return;
        const pose = chestMatrix(spot.at, spot.yaw, cpu.positions);
        const entry = { gpu, object: { matrix: pose } };
        api.dynamicDraws?.push(entry);
        collider?.addMesh?.(BUCKET, cpu.positions, cpu.indices, pose);
        chest = { entry, aabb: worldAabb(cpu.positions, pose) };
      })
      .catch(() => {});
  }

  const unTargets = api.addActivationTargets?.(() => (chest && on() ? [{ key: HEART_CACHE_KEY, aabb: chest.aabb, reach: HEART_REACH_M }] : []));
  const unNamer = api.addActivationNamer?.((key) => {
    if (key !== HEART_CACHE_KEY) return null;
    const sub = !down()
      ? HEART_TEXT.sealed()
      : items == null && !mine
        ? HEART_TEXT.wonBefore()
        : items && !items.length
          ? HEART_TEXT.stoneHint()
          : HEART_TEXT.holds();
    return { title: HEART_TEXT.cache(), subs: [sub] };
  });

  return {
    name: 'heart',
    frame(dt) {
      clock += dt || 0;
      if (!on()) return;
      standCache();
      const now = down();
      if (wasDown == null) {
        wasDown = now; // the first frame after a load: the guardian as the save laid it back, no news
        return;
      }
      if (!now) seenStanding += dt || 0;
      if (now && !wasDown && seenStanding >= HEART_WITNESS_S) {
        mine = true;
        hud?.add?.(HEART_TEXT.opened());
      }
      if (!now && wasDown) {
        // the guardian stands again: a new heart to win, by whoever sees it stand
        items = null;
        mine = false;
        seenStanding = 0;
      }
      wasDown = now;
    },
    press(key) {
      if (key !== HEART_CACHE_KEY) return null;
      if (!on()) return 0;
      if (!down()) {
        hud?.add?.(HEART_TEXT.sealed());
        return 1;
      }
      if (items == null && !mine) {
        hud?.add?.(HEART_TEXT.wonBefore());
        return 1;
      }
      if (items == null) {
        const atLevel = level();
        items = rollVault(rollPile ?? (() => []), atLevel, vaultSource(location?.mapTableData?.dungeonType, location?.elite === true, atLevel));
      }
      if (items.length) {
        api.openLootList?.(items);
        return 1;
      }
      // emptied: the heart carries its winner back to the way in
      const pos = api.startSpawn?.({ preferEnterMarker: false }) ?? null;
      if (pos) {
        api.actions?.onTeleport?.({ pos, yawDeg: 0 });
        hud?.add?.(HEART_TEXT.returned());
      }
      return 1;
    },
    contents: (key) => (key === HEART_CACHE_KEY && down() && items?.length ? items : null),
    /** The save's record: the cache's items (a copy, so a later take does not reach the save) and whether its heart is
     *  this player's; null with neither. */
    snapshot: () => (items || mine ? { items: items ? items.slice() : null, mine } : null),
    restore(rec) {
      items = Array.isArray(rec?.items) ? rec.items.slice() : null;
      mine = rec?.mine === true || items != null;
      wasDown = null;
    },
    /** For a test: the part's state. */
    state: () => ({ guardian: findGuardian(), down: down(), items, chest, mine }),
    destroy() {
      dead = true;
      unTargets?.();
      unNamer?.();
      if (chest) {
        const k = api.dynamicDraws?.indexOf(chest.entry) ?? -1;
        if (k >= 0) api.dynamicDraws.splice(k, 1);
        api.collider?.removeBucket?.(BUCKET);
      }
      chest = null;
    },
  };
}
