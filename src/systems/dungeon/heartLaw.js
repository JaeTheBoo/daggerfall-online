// THE HEART: a reason to reach the bottom. The dungeon's end - the foe marker farthest from its way in, across the floor
// plan, the law the revenants' lairs and the Abyss's Rift already stand by - is held by its guardian, the layout foe that
// stands there, made an elite. When the guardian falls, a heart cache beside its marker opens: a vault rolled by the
// Delve vault's own law (no new loot, no new number), and a heart stone that returns the player to the way in.
// The same on every client: the guardian and the cache are a pure function of the layout's foes and its way in.
import { dungeonEndOf } from '../../world/dungeon/dungeonEnd.js';
import { isPalaceLayout } from '../../world/dungeon/dungeonFires.js';
import { madeLevelOf } from '../madeLevel.js';
import { isArenaFloor } from '../../world/arena/arenaFloor.js';
import { dungeonTier } from './dungeonTier.js';
import { eliteHash } from '../eliteFoes.js';
import { t } from '../textManager.js';
import { isMainStoryDungeon } from '../../world/dungeon/dungeonTextures.js';

export const HEART_PREF = 'dungeonHeart';
/** How far from the guardian's marker the cache stands (m), and how near a player must be to press it or the stone. */
export const HEART_CACHE_OFFSET_M = 1.6;
export const HEART_REACH_M = 2.5;
/** How long (s) a player must have seen the guardian standing before its fall is theirs: a joiner who walks in after
 *  the heart was won, or comes back while it lies won, finds the cache sealed. */
export const HEART_WITNESS_S = 10;

/**
 * Does this dungeon have a heart? Not a main-story dungeon (the Hold is one), a made level, the arena's floor, an
 * Abyss Hollow (which has its Rift) or a palace - the places Delve's encounters keep out of too.
 */
export function heartStands(location, blocks) {
  if (!location?.hasDungeon) return false;
  if (isMainStoryDungeon(location.mapTableData?.mapId) || madeLevelOf(location) != null || isArenaFloor(location))
    return false;
  if (dungeonTier(location) === 'super') return false;
  return !isPalaceLayout(blocks);
}

/** A foe record that may guard the heart: a hostile layout foe, not a copy an Elite dungeon stood beside it. */
const mayGuard = (e) => !!e && !e.allied && e.reaction !== 'passive' && !e.eliteCopy && !e.questSpawn;

/** The guardian's index among the layout's foe records: the one standing at the dungeon's end, or -1. */
export function heartGuardianIndex(enemies, startMarker) {
  const marks = [];
  (enemies ?? []).forEach((e, i) => {
    if (mayGuard(e) && Number.isFinite(e.x) && Number.isFinite(e.z)) marks.push({ x: e.x, z: e.z, i });
  });
  const end = dungeonEndOf(startMarker ? { x: startMarker.x, z: startMarker.z } : null, marks);
  return end ? end.i : -1;
}

/**
 * Marks the heart's guardian on the layout's foe records, before they are built: `heartGuardian` always, `eliteFoe`
 * where elites stand (`allowed`), with a trait's seed the same on every client. A regular dungeon keeps at most one
 * elite, so the guardian takes the place of one the normal chance drew. Answers the guardian's index, or -1.
 */
export function markHeartGuardian(enemies, startMarker, { allowed = true, eliteDungeon = false, key = '' } = {}) {
  const at = heartGuardianIndex(enemies, startMarker);
  if (at < 0) return -1;
  const guard = enemies[at];
  guard.heartGuardian = true;
  if (!allowed) return at;
  if (!eliteDungeon)
    enemies.forEach((e, i) => {
      if (i !== at && e?.eliteFoe) e.eliteFoe = false;
    });
  if (!guard.eliteFoe) {
    guard.eliteFoe = true;
    guard.eliteSeed = eliteHash('heart-trait', key, at);
  }
  return at;
}

/** The cache's spot: beside the guardian's marker, `offset` metres along the first of four bearings `clear` allows. */
export function heartCacheSpot(guardian, clear = () => true, offset = HEART_CACHE_OFFSET_M) {
  if (!guardian) return null;
  for (const [dx, dz] of [
    [1, 0],
    [0, 1],
    [-1, 0],
    [0, -1],
  ]) {
    const at = [guardian.x + dx * offset, guardian.y, guardian.z + dz * offset];
    if (clear(at, [dx, dz])) return { at, yaw: Math.atan2(-dx, -dz) * (180 / Math.PI) };
  }
  return { at: [guardian.x, guardian.y, guardian.z], yaw: 0 };
}

/** The player's words. */
export const HEART_TEXT = Object.freeze({
  cache: () => t('dungeon.heart.cache', 'Heart cache'),
  stone: () => t('dungeon.heart.stone', 'Heart stone'),
  sealed: () => t('dungeon.heart.sealed', 'Sealed while its guardian stands.'),
  opened: () => t('dungeon.heart.opened', 'The heart cache opens.'),
  stoneHint: () => t('dungeon.heart.stoneHint', 'Return to the entrance'),
  wonBefore: () => t('dungeon.heart.wonBefore', 'This heart was won before you came.'),
  returned: () => t('dungeon.heart.returned', 'The stone carries you back to the entrance.'),
  holds: () => t('dungeon.heart.holds', 'It holds gold, a Magic or better piece and treasure.'),
});
