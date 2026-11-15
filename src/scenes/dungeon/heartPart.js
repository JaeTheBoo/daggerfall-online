// The heart part of the dungeon engine: the cache beside the heart's guardian. Sealed while the guardian stands; won when
// it falls, each player's own share rolled by the Delve vault's law on their own machine; once emptied, the same cache
// carries the player back to the way in. The guardian is marked on the layout's foe records before they are built
// (heartLaw.js markHeartGuardian), so it stands as an elite on every client alike.
import { getPref } from '../../systems/uiPrefs.js';
import { effectiveLevel } from '../../systems/mentorMode.js';
import { rollVault, vaultSource } from '../../systems/delve/delveVault.js';
import { worldAabb } from '../../player/activate.js';
import { DELVE_CHEST_MODEL, chestMatrix } from '../delve/delvePieces.js';
import { HEART_PREF, HEART_REACH_M, HEART_WITNESS_S, HEART_TEXT, heartStands, heartCacheSpot, markHeartGuardian } from '../../systems/dungeon/heartLaw.js';

export const HEART_CACHE_KEY = 'engine:heart:cache';

/**
 * The host's one call, after its elite pick and before its foes are built: marks the heart's guardian on the layout's
 * foe records where the dungeon has a heart and the row is on. `allowed` is the elite gate the host's own pick read.
 */
export function markDungeonHeart(enemies, location, blocks, startMarker, { allowed = true } = {}) {
  if (getPref(HEART_PREF) === false || !heartStands(location, blocks)) return -1;   // every client marks the same foe
  const key = location?.dungeon?.recordElement?.header?.locationId ?? location?.name ?? '';
  return markHeartGuardian(enemies, startMarker, { allowed, eliteDungeon: location?.elite === true || location?.superTier === true, key });
}
const BUCKET = 'engine:heart';

/** The engine part, or null where the dungeon has no heart. */
export function heartPart(engine) {
  const { api, deps, location, blocks, player, rollPile, hud } = engine.ctx;
  if (!api?.foes || !heartStands(location, blocks)) return null;
  const on = () => getPref(HEART_PREF) !== false;   // a rule the room agrees on: its switch alone, never this screen's skin
  const level = () => effectiveLevel(player?.() ?? null);
  let guardian = null,
    wasDown = false,
    seenStanding = 0,
    mine = false,
    items = null,
    chest = null,
    asked = false,
    dead = false;
  const findGuardian = () => (guardian ??= api.foes.find((foe) => foe?.src?.heartGuardian) ?? null);
  const down = () => !!findGuardian()?.dead;

  /** The cache beside the guardian's marker, on the first bearing with a body's width of open floor. */
  function standCache() {
    if (asked || !deps?.getGpuMesh) return;
    const guard = findGuardian();
    if (!guard?.src) return;
    asked = true;
    const collider = api.collider;
    const clear = (at, [dx, dz]) => {
      const from = [guard.src.x, guard.src.y + 0.9, guard.src.z];
      const reach = Math.hypot(at[0] - from[0], at[2] - from[2]) + 0.6;
      return !(collider?.raycast?.(from, [dx, 0, dz], reach) < reach);
    };
    const spot = heartCacheSpot(guard.src, clear);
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
    const sub = !down() ? HEART_TEXT.sealed() : items && !items.length ? HEART_TEXT.stoneHint() : HEART_TEXT.holds();
    return { title: HEART_TEXT.cache(), subs: [sub] };
  });

  return {
    name: 'heart',
    frame(dt) {
      if (!on()) return;
      standCache();
      const now = down();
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
    snapshot: () => (items ? { items } : null),
    restore(rec) {
      items = Array.isArray(rec?.items) ? rec.items : null;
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
