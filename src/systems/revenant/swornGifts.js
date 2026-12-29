// @ts-check
// What the player's worn gear gives a sworn revenant (loot/supportPowers.js): more health and stronger blows, added fire,
// frost or shock damage on its hits, and a shorter rest and smaller losses of loyalty. The page lays the first two on the
// body it stands, and the game server on the stand-in it rolls the revenant's blows from.
import { entitySupport } from '../entityMods.js';
import { elementShare } from '../loot/lootPowers.js';
import { SUPPORT_MOST, SWORN_ELEMENTS } from '../loot/supportAffixes.js';

/** Per cent as a share. */
const PER_CENT = 1 / 100;

/** The share of a loss and of a rest that the player's gear takes off, 0 to 0.6. @param {any} player @returns {number} */
export const swornBond = (player) => entitySupport(player, 'swornBond') * PER_CENT;

/**
 * The health a sworn body would stand on without its player's gear, from `health` of `maxHealth`: what its record keeps,
 * so that a change of gear between two places moves nothing.
 * @param {any} body @param {number} health @param {number} maxHealth @returns {{ health: number, maxHealth: number }}
 */
export function bareSwornHealth(body, health, maxHealth) {
  if (!body?._swornMight || !(maxHealth > 0)) return { health, maxHealth };
  return { health: (health * body._swornBareHealth) / maxHealth, maxHealth: body._swornBareHealth };
}

/** Lays the might `share` on `body` in place of the one it wears: its whole and its health in proportion, and its blows. */
function layMight(/** @type {any} */ body, /** @type {number} */ share) {
  const worn = body._swornMight ?? 0;
  if (share === worn) return;
  if (!worn) body._swornBareHealth = body.maxHealth;
  const whole = Math.max(1, Math.round(body._swornBareHealth * (1 + share)));
  const change = (1 + share) / (1 + worn);
  if (body.health > 0) body.health = Math.min(whole, Math.max(1, (body.health * whole) / body.maxHealth));
  body.maxHealth = whole;
  if (Number.isFinite(body.healthMult)) body.healthMult *= change;
  if (Number.isFinite(body.damageScale)) body.damageScale *= change;
  body._swornMight = share;
}

/** The elements `player`'s gear adds to a sworn one's hits, each a share of the hit, held to one top together. */
function elementsOf(/** @type {any} */ player) {
  const shares = SWORN_ELEMENTS.map((element) => ({
    element,
    share: entitySupport(player, `swornElement.${element}`) * PER_CENT,
  }));
  const together = shares.reduce((sum, { share }) => sum + share, 0);
  const most = SUPPORT_MOST.swornElement * PER_CENT;
  const held = together > most ? most / together : 1;
  return shares.filter(({ share }) => share > 0).map(({ element, share }) => ({ element, share: share * held }));
}

/**
 * Lays on a sworn revenant's `body` what `player` wears for it now. Safe to call each frame and before each blow: a body
 * that wears it already is left alone.
 * @param {any} body the revenant's entity @param {any} player the entity whose gear counts
 */
export function laySwornGifts(body, player) {
  if (!body || !player) return;
  layMight(body, entitySupport(player, 'swornMight') * PER_CENT);
  body._swornElements = elementsOf(player);
}

/**
 * A sworn revenant's hit with the elements its player's gear adds, each as the struck foe takes it: none where it is
 * immune, half where it resists. The part of a point left over goes to its next hit. Any other foe's hit is unchanged.
 * @param {any} attacker @param {any} target @param {number} damage @returns {number}
 */
export function swornElementBlow(attacker, target, damage) {
  const elements = attacker?._swornElements;
  if (!(damage > 0) || !elements?.length) return damage;
  const added = elements.reduce(
    (/** @type {number} */ sum, /** @type {{ element: string, share: number }} */ { element, share }) =>
      sum + damage * share * elementShare(target, element),
    attacker._swornElementCarry ?? 0,
  );
  const whole = Math.floor(added + 1e-9);
  attacker._swornElementCarry = Math.max(0, added - whole);
  return damage + whole;
}
