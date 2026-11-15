// A character's count as its carries hold it between rooms (vitalsCarry.js parkVitals), read and written by the bridge to
// a big boss's room (bossBlows.js). A character fighting a boss on the relay holds no seat here, so its carries wait for
// its next room: the boss's blows come off them, and that room goes on from them. A live seat's count is its room's.

/**
 * The count in `vit` (`{ hp, max, dead, at }`), `count` written into it first when given; null with none, or `held`.
 * @param {any} vit the carries' `vit`, plain data on the wall clock @param {boolean} held
 * @param {{ hp: number, dead: boolean } | null} [count] @param {number} [wallMs]
 */
export function bossCarried(vit, held, count = null, wallMs = Date.now()) {
  if (!vit || typeof vit !== 'object' || held || !(vit.max > 0)) return null;
  if (count) {
    if (count.dead && !vit.dead) vit.died = wallMs;
    vit.hp = count.dead ? 0 : Math.max(0, Math.min(vit.max, count.hp));
    vit.dead = !!count.dead;
    vit.at = wallMs;
  }
  return { hp: vit.hp, max: vit.max, dead: vit.dead === true, at: Number.isFinite(vit.at) ? vit.at : 0 };
}
