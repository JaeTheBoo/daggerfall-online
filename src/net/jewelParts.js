// @ts-check
// The switches of the Jewelcrafting release: one for each part of it, kept by the account service and changed by an
// Admin on the staff page's Settings tab, so a part that goes wrong stops without a new build. A part reads its own
// switch. The move to the new profession and the return of ordinary gems from sockets have none: each changes saved
// characters once. Pure: every server and the game read it.
import { SPECIAL_GEMS } from './specialGemLaw.js';

/** What a switch may say: the part is everyone's, only developers' and Admins', or nobody's. */
const JEWEL_PART_STATES = Object.freeze(['on', 'dev', 'off']);

/** Gems from enemies: a share of the old odds, a whole number from 0 (none) to {@link ENEMY_GEM_SHARE_MAX}. */
export const ENEMY_GEM_SHARE_PART = 'enemyGems';
/** The most of the old odds the enemies' gems may keep, in per cent. */
export const ENEMY_GEM_SHARE_MAX = 100;
/** The share the release starts at: a third of the old odds. */
const ENEMY_GEM_SHARE_START = 33;

/** Every part with a switch and where it stands until an Admin changes it, in the page's order. */
export const JEWEL_PARTS = Object.freeze({
  gemCrafting: 'on',
  gemVeins: 'on',
  [ENEMY_GEM_SHARE_PART]: ENEMY_GEM_SHARE_START,
  sockets: 'on',
  unknownGems: 'on',
  imprintGems: 'on',
  chainArmour: 'on',
  spellCost: 'on',
  newAffixes: 'on',
  harderEnemies: 'on',
  toolAffixes: 'on',
});

/** The switch of one special gem's effect. @param {string} gemId */
export const specialGemPart = (gemId) => `gem:${gemId}`;
/** Every special gem's switch and where it stands until an Admin changes it: a gem that is off stays set and does nothing. */
export const SPECIAL_GEM_PARTS = Object.freeze(
  Object.fromEntries(SPECIAL_GEMS.map(({ id }) => [specialGemPart(id), 'on'])),
);
/** Every switch of the release. @type {Readonly<Record<string, string|number>>} */
export const ALL_JEWEL_PARTS = Object.freeze({ ...JEWEL_PARTS, ...SPECIAL_GEM_PARTS });

/** Whether a word names a part with a switch. */
export const isJewelPart = (/** @type {unknown} */ part) =>
  typeof part === 'string' && Object.hasOwn(ALL_JEWEL_PARTS, part);

/**
 * A part's value as it is kept, or null for one its switch does not take. The enemies' share may come as digits, as a
 * page's text field sends it.
 * @param {string} part @param {unknown} value
 * @returns {string|number|null}
 */
export function jewelPartValueOf(part, value) {
  if (!isJewelPart(part)) return null;
  if (part !== ENEMY_GEM_SHARE_PART) return typeof value === 'string' && JEWEL_PART_STATES.includes(value) ? value : null;
  const share = typeof value === 'string' && /^\d{1,3}$/.test(value) ? Number(value) : value;
  return typeof share === 'number' && Number.isInteger(share) && share >= 0 && share <= ENEMY_GEM_SHARE_MAX ? share : null;
}
