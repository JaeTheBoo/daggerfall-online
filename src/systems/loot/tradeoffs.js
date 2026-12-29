// @ts-check
// The trade-offs' rules: what each gives and takes, which ones a character wears, and the two that work. A piece
// carries one as a `tradeoff` line. It works once however many pieces carry it, and TRADEOFFS_AT_ONCE work together:
// the ones the player picked, else the first by the equip table. The others do nothing, good or bad. All of them sleep
// with loot rarity off and in a duel, as every power of the loot does. The page and the game server both read this: the
// server from the seat's record.
import { equipTableOf } from '../equip.js';
import { ownPowers } from '../ownPowers.js';
import { setsDueling } from '../sigil/sigilSets.js';
import { countedPieces, lootRarityOn, validAffix } from './lootRarity.js';
import { TRADEOFFS_AT_ONCE, tradeoffPicksOf } from './tradeoffPicks.js';

/**
 * Each trade-off's numbers. Shares are per cent, times are seconds.
 * - `glassEdge` `blow` more weapon damage, `taken` more damage taken;
 * - `overchannel` `spell` more spell damage, `cost` more magicka a spell;
 * - `heavySet` `less` off the part of a hit above `above` of the maximum health, `slower` to run;
 * - `bloodPrice` `leech` times the health leech;
 * - `longFuse` `share` of each enemy hit held back over `seconds`, `healLess` off each heal;
 * - `gambler` each hit from `least` to `most` of itself;
 * - `bloodCasting` `magickaLess` off the maximum magicka;
 * - `bloodOath` `share` of each hit to the sworn Revenant, `healthLess` off the maximum health for `seconds` at its fall.
 */
export const TRADEOFF = Object.freeze({
  glassEdge: Object.freeze({ blow: 15, taken: 10 }),
  overchannel: Object.freeze({ spell: 15, cost: 25 }),
  heavySet: Object.freeze({ above: 25, less: 20, slower: 10 }),
  bloodPrice: Object.freeze({ leech: 2 }),
  longFuse: Object.freeze({ share: 30, seconds: 6, healLess: 20 }),
  gambler: Object.freeze({ least: 60, most: 150 }),
  bloodCasting: Object.freeze({ magickaLess: 20 }),
  bloodOath: Object.freeze({ share: 20, healthLess: 20, seconds: 30 }),
});

/** How long past its moment a loss of health a trade-off owes may still be paid by the page, in seconds. The game
 *  server takes one unpaid for longer, and the page lets it go then, so none is paid twice. */
export const TRADEOFF_DUE_S = 10;

/** The trade-off a piece carries, or null. @param {any} item @returns {string | null} */
export const tradeoffOf = (item) =>
  (Array.isArray(item?.affixes) ? item.affixes : []).find((line) => line?.id === 'tradeoff' && validAffix(line))
    ?.param ?? null;

/**
 * Every trade-off `entity` wears, each once, in the equip table's order. None with loot rarity off.
 * @param {any} entity @returns {string[]}
 */
export function wornTradeoffs(entity) {
  if (!entity || !lootRarityOn()) return [];
  const worn = countedPieces(Object.values(equipTableOf(entity)).filter(Boolean)).map(tradeoffOf).filter(Boolean);
  return [...new Set(worn)];
}

/**
 * The trade-offs that work on `entity` when nothing sleeps: its picks among those it wears, then the first others.
 * @param {any} entity @returns {string[]}
 */
export function pickedTradeoffs(entity) {
  const worn = wornTradeoffs(entity);
  if (worn.length <= TRADEOFFS_AT_ONCE) return worn;
  const picks = tradeoffPicksOf(entity.tradeoffPicks).filter((id) => worn.includes(id));
  return [...picks, ...worn.filter((id) => !picks.includes(id))].slice(0, TRADEOFFS_AT_ONCE);
}

/** The trade-offs that work on `entity` now: none for another player's stand-in or in a duel. @param {any} entity @returns {string[]} */
export const activeTradeoffs = (entity) => (ownPowers(entity) && !setsDueling() ? pickedTradeoffs(entity) : []);

/** Whether trade-off `id` works on `entity` now. @param {any} entity @param {keyof typeof TRADEOFF} id */
export const hasTradeoff = (entity, id) => activeTradeoffs(entity).includes(id);

/**
 * Picks trade-off `id` for `entity`: it works from now, and the pick made longest ago gives way.
 * @param {any} entity @param {string} id @returns {boolean} whether the picks changed
 */
export function pickTradeoff(entity, id) {
  if (pickedTradeoffs(entity).includes(id) || !wornTradeoffs(entity).includes(id)) return false;
  entity.tradeoffPicks = [...pickedTradeoffs(entity), id].slice(-TRADEOFFS_AT_ONCE);
  return true;
}

/** What the wearer's trade-offs add to their weapon's blow, per cent. @param {any} entity */
export const tradeoffBlow = (entity) => (hasTradeoff(entity, 'glassEdge') ? TRADEOFF.glassEdge.blow : 0);

/** What they add to the wearer's damage spell, per cent. @param {any} entity */
export const tradeoffSpell = (entity) => (hasTradeoff(entity, 'overchannel') ? TRADEOFF.overchannel.spell : 0);

/** What they multiply a spell's magicka by. @param {any} entity */
export const tradeoffCost = (entity) =>
  hasTradeoff(entity, 'overchannel') ? 1 + TRADEOFF.overchannel.cost / 100 : 1;

/** What they multiply the health leech by. @param {any} entity */
export const tradeoffLeech = (entity) => (hasTradeoff(entity, 'bloodPrice') ? TRADEOFF.bloodPrice.leech : 1);

/** Whether the wearer's health comes back by itself: never under Blood Price. @param {any} entity */
export const regeneratesHealth = (entity) => !hasTradeoff(entity, 'bloodPrice');

/** The share of a heal that lands on the wearer, of 1. @param {any} entity */
export const tradeoffHeal = (entity) => (hasTradeoff(entity, 'longFuse') ? 1 - TRADEOFF.longFuse.healLess / 100 : 1);

/**
 * What the Gambler multiplies one hit of the wearer's by: anywhere in its range, 1 without it.
 * @param {any} entity @param {() => number} rolls
 */
export const gamble = (entity, rolls) =>
  hasTradeoff(entity, 'gambler')
    ? (TRADEOFF.gambler.least + rolls() * (TRADEOFF.gambler.most - TRADEOFF.gambler.least)) / 100
    : 1;

/**
 * What Heavy Set takes off a hit of `damage` on a body of `maxHealth`, as per cent of the whole hit.
 * @param {number} damage @param {number} maxHealth
 */
export function heavySetLess(damage, maxHealth) {
  const over = damage - (maxHealth * TRADEOFF.heavySet.above) / 100;
  return over > 0 && maxHealth > 0 ? (TRADEOFF.heavySet.less * over) / damage : 0;
}

/** The whole points of a hit of `damage` that Long Fuse holds back. @param {number} damage */
export const fuseHeld = (damage) => Math.floor((damage * TRADEOFF.longFuse.share) / 100 + 1e-9);

/**
 * The points Long Fuse pays each second for `held`: whole points that sum to it, a second apart.
 * @param {number} held @returns {number[]}
 */
export function fuseParts(held) {
  const { seconds } = TRADEOFF.longFuse;
  const paidBy = (/** @type {number} */ second) => Math.round((held * second) / seconds);
  return Array.from({ length: seconds }, (_, index) => paidBy(index + 1) - paidBy(index));
}

/**
 * The trade-offs' standing changes, laid on the entity's fold: Heavy Set's slower run, Blood Casting's smaller magicka.
 * @param {any} entity @param {() => any} mods answers the fold's own writable record
 */
export function foldTradeoffs(entity, mods) {
  const active = activeTradeoffs(entity);
  if (active.includes('heavySet')) mods().runLess += TRADEOFF.heavySet.slower;
  if (active.includes('bloodCasting')) mods().magickaLess += TRADEOFF.bloodCasting.magickaLess;
}
