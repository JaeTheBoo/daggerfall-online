// @ts-check
// A sworn revenant's strength, laid on the plain body a place stands for it: its rank, its Blade's stars, a Devoted
// one's loyalty and the kit its player gave it. The page lays it on the body it stands (revenantCompanions.js), and the
// game server on the stand-in it rolls the revenant's blows from (game-server/src/swornRecords.js), by this one rule.
import { DEVOTED, isDevoted } from './revenantFeud.js';
import { applySwornGear } from './revenantGear.js';
import { rvnStatScale, rvnStatsOf } from './revenantStars.js';

/** The share of its kind's health a sworn one gains a rank. A hostile revenant's share is its own (revenantSheet.js). */
export const SWORN_HEALTH_PER_RANK = 0.25;
/** The share of its kind's blows a sworn one gains a rank. */
export const SWORN_DAMAGE_PER_RANK = 0.1;

/**
 * Lays the strength of sworn record `r` on `entity`: its health, its blows, its name and its kit. The health is laid
 * once, on a `fresh` body: one that stands on a health it carried keeps it, and is only told how much of its kind's own
 * that is (`healthMult`, which its poise reads), once.
 * @param {any} entity @param {any} r the revenant's record @param {{ fresh?: boolean }} [options]
 */
export function applySwornStrength(entity, r, { fresh = true } = {}) {
  if (!entity || !r) return;
  const rank = Math.max(1, r.rank | 0);
  const stars = rvnStatsOf(r);
  const rankHealth = 1 + SWORN_HEALTH_PER_RANK * rank;
  const starHealth = rvnStatScale(stars, 'health');
  if (fresh) {
    entity.maxHealth = Math.max(1, Math.round((entity.maxHealth || 1) * rankHealth * starHealth));
    entity.health = entity.maxHealth;
  }
  if (fresh || !Number.isFinite(entity._swornWhole))
    entity.healthMult = (entity.healthMult ?? 1) * rankHealth * starHealth;
  entity._swornWhole = rankHealth * starHealth;
  const devotion = isDevoted(r.companion?.loyalty) ? DEVOTED.BLOWS : 1;
  // its player's gear stands on it (swornGifts.js), so the strength laid again keeps what that gives its blows
  const might = 1 + (entity._swornMight ?? 0);
  entity.damageScale = (1 + SWORN_DAMAGE_PER_RANK * rank) * devotion * rvnStatScale(stars, 'blows') * might;
  entity.revenant = { id: r.id, name: r.name, rank, sworn: true };
  applySwornGear(entity, r);
}
