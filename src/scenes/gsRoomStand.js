// @ts-check
// What the game server's full foes frames say of the dungeon this player is in (game-server/src/groupStand.js words):
// the level its foes stand at, which the limit on their hits reads, and the group they stand for, which the player is
// told on entering and each time it grows.
import { hudText } from '../systems/notify.js';
import { t } from '../systems/textManager.js';

/** The HUD's line for a group of `size`. @param {number} size */
export const groupLine = (size) => t('dungeon.groupStand', 'The enemies here are set for a group of {n} today.', { n: size });

/**
 * The listener of one page. `say` puts a line on the HUD and answers whether it went.
 * @param {(line: string) => unknown} [say]
 */
export function createGsRoomStand(say = hudText) {
  /** The dungeon last heard of, and the group its player was told. */
  let dungeon = /** @type {any} */ (null);
  let told = 1;
  return {
    /** One frame the dungeon took. @param {any} dungeonNow the dungeon's context @param {{ lv?: number, gz?: number }} data */
    hear(dungeonNow, data) {
      if (!dungeonNow || !Number.isInteger(data.lv)) return;
      if (dungeon !== dungeonNow) [dungeon, told] = [dungeonNow, 1];
      for (const { entity } of dungeonNow.foes ?? []) if (entity?.blowsLimited) entity.stoodLevel = data.lv;
      const size = Number.isInteger(data.gz) ? Number(data.gz) : 1;
      if (size > told && say(groupLine(size))) told = size;
    },
  };
}
