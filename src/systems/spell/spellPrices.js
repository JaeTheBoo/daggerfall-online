// @ts-check
// What a spell costs in gold: a shop's offer (DFU DaggerfallSpellBookWindow UpdateSelection :520-534 and GetTradePrice
// :685-688) and the spell maker's price (DaggerfallSpellMakerWindow UpdateSpellCosts :346-360), each with the hall's
// chapter band laid over it online. The windows price with these, and so do the realm's spellBuy and spellMake acts on
// the page and on the server, so the price shown is the price the rule charges.
//
// DEPARTURE: online, a shop prices the cast cost without the port's cast-cost powers (sets, Legendary powers, free
// casts). DFU has none of them, and the server cannot read them, so a price that held them would differ on the two
// sides. Offline the shop prices them as before.
import { calculateCastCost } from '../spellcost.js';
import { calculateTradePrice } from '../shopStock.js';
import { chapterPriced } from '../../net/npcChapterLaw.js';
import { getHolidayId, HOLIDAYS } from '../holidays.js';
import { skyMinutes } from '../worldTick.js';
import { SKILLS, skillValue } from '../skills.js';
import { liveStat } from '../statMods.js';
import { isOnlinePage } from '../online/onlineLane.js';

/** Whether the character plays online: the page's own flag, or the server's sheet (character.js restoredSheet). @param {any} entity */
export const onlineOf = (entity) => entity?._online === true || isOnlinePage();

/** The spell points a shop prices a spell at: the cast cost for this caster, online with no port power in it. @param {any} spell @param {any} entity */
export const offerCastCost = (spell, entity) => {
  const online = onlineOf(entity);
  return calculateCastCost(spell, entity, { portMods: !online, online }).sp;
};

/** The haggler's two numbers a shop reads: live Mercantile and live Personality (50 for a sheet with no stats). @param {any} entity */
export function shopSkills(entity) {
  return {
    mercantile: skillValue(entity, SKILLS.Mercantile),
    personality: entity?.stats?.personality == null ? 50 : liveStat(entity, 'personality'),
  };
}

/** @type {(() => number) | null} the server's sky, which has no shared clock of its own */
let serverSky = null;
/** The judge's door: the sky's minute as the server reads it (game-server/src/actVerdict.js), or null. @param {(() => number) | null} sky */
export function setShopSky(sky) {
  serverSky = typeof sky === 'function' ? sky : null;
}

/** The minute a shop reads the calendar at (the Witches Festival): the sky's, on the page and on the server alike. */
export const shopMinutes = () => Math.floor(serverSky ? serverSky() : skyMinutes());

/** The cost a shop presents: the cast cost times 4, halved on the Witches Festival with a floor of 1. @param {number} castCost @param {number} minutes */
export function presentedCost(castCost, minutes) {
  let cost = castCost * 4;
  if (getHolidayId(minutes, 0) === HOLIDAYS.Witches_Festival) {
    cost >>= 1;
    if (cost === 0) cost = 1;
  }
  return cost;
}

/**
 * A shop's price of a presented cost: through the shop's quality against the haggler's skills, then the hall's band.
 * @param {number} presented
 * @param {{ quality: number, skills: { mercantile?: number, personality?: number }, factor?: number, online?: boolean }} o
 */
export const shopPrice = (presented, { quality, skills, factor = 1, online = isOnlinePage() }) =>
  chapterPriced(calculateTradePrice(presented, quality, skills, false, { online }), factor);

/**
 * A shop's price of a spell from its cast cost and the calendar's minute (presentedCost, then shopPrice).
 * @param {{ castCost: number, minutes: number, quality: number, skills: { mercantile?: number, personality?: number }, factor?: number, online?: boolean }} o
 */
export const offerPrice = ({ castCost, minutes, ...shop }) => shopPrice(presentedCost(castCost, minutes), shop);

/** A shop's price of `spell` for `entity`, every number but the shop's own read off the character. @param {any} spell @param {any} entity @param {{ quality: number, factor: number }} shop */
export const spellOfferPrice = (spell, entity, { quality, factor }) =>
  offerPrice({
    castCost: offerCastCost(spell, entity),
    minutes: shopMinutes(),
    quality,
    skills: shopSkills(entity),
    factor,
    online: onlineOf(entity),
  });

/** The spell maker's price of `spell` for `entity`: its gold cost, then the hall's band. @param {any} spell @param {any} entity @param {number} [factor] */
export const makerPrice = (spell, entity, factor = 1) =>
  chapterPriced(calculateCastCost(spell, entity, { portMods: false, online: onlineOf(entity) }).gold, factor);
