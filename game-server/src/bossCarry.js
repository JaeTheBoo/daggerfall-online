// A character's count as its carries hold it between rooms (vitalsCarry.js parkVitals), read and written by the bridge to
// a big boss's room (bossBlows.js). A character fighting a boss on the relay holds no seat here, so its carries wait for
// its next room: the boss's blows come off them, its casts' magicka too, and that room goes on from them. A live seat's
// count is its room's.

/** A carried pool the bridge reads (`{ v, max, credit, creditAt }`), or null for one no count heard. @param {any} P */
const poolOf = (P) => (P && P.heard === true && P.max > 0 && Number.isFinite(P.v) ? { v: P.v, max: P.max, credit: Number(P.credit) || 0, creditAt: Number.isFinite(P.creditAt) ? P.creditAt : -Infinity } : null);

/**
 * The count in `vit` (`{ hp, max, dead, at, m }`, `m` its magicka or null), `count` written into it first when given;
 * null with none, or `held`.
 * @param {any} vit the carries' `vit`, plain data on the wall clock @param {boolean} held
 * @param {{ hp: number, dead: boolean, at?: number, m?: any } | null} [count] @param {number} [wallMs]
 */
export function bossCarried(vit, held, count = null, wallMs = Date.now()) {
  if (!vit || typeof vit !== 'object' || held || !(vit.max > 0)) return null;
  if (count) {
    if (count.dead && !vit.dead) vit.died = wallMs;
    vit.hp = count.dead ? 0 : Math.max(0, Math.min(vit.max, count.hp));
    vit.dead = !!count.dead;
    // stamped as the bridge stamped its own, so it reads its own write as no newer than what it holds
    vit.at = count.at > 0 ? count.at : wallMs;
    const P = count.m;
    if (P) vit.m = { ...(vit.m ?? {}), v: P.v, max: P.max, heard: true, credit: P.credit, creditAt: P.creditAt };
  }
  return { hp: vit.hp, max: vit.max, dead: vit.dead === true, at: Number.isFinite(vit.at) ? vit.at : 0, m: poolOf(vit.m) };
}
