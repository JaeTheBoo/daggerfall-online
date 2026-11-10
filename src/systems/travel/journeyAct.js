// @ts-check
// A journey's fare and minutes as a realm act (net/realm/actKinds.js `journey`). The judge runs it on the server's copy
// of the character from the place the home says it sits in: a place's own pixel, or the page's origin checked inside
// the world cell the relay told. The fare is the travel window's own (ui/travel/travelPopUp.js refresh): Daggerfall's
// time and cost, the Temple of Akatosh's blessing, a knight's free rooms and ship, the room's Travel Options scale and
// the online half; or Immersive Travel's driver's and captain's. A wagon rider the home vouched for rides free.
import { actPlaceOf } from '../actPlace.js';
import { calculateTravelTime, calculateTripCost } from './travel.js';
import { guildFastTravel, orderOf } from '../guild/guildVariants.js';
import { freeShipTravel, freeTavernRooms } from '../guild/guildServices.js';
import { activeMemberships, joinedGuildOfGroup } from '../guild/guilds.js';
import { GUILD_GROUPS } from '../../formats/factionFile.js';
import { sailsShip, sailingShipCoords } from '../banking.js';
import { hasDragon } from '../dragon/dragonMount.js';
import { TRANSPORT_HORSE, TRANSPORT_SMALL_CART } from '../shopStock.js';
import { goldAmount, totalGoldAmount, deductGold, deductGoldPieces } from '../court.js';
import { itTrip, IT_POPUP, readImmersiveTravelSettings } from '../immersiveTravel.js';
import { scaleTripCost } from '../../ui/travel/travelPopUp.js';
import { modSetting } from '../modSettings.js';
import { worldRoom, worldPixelOk } from '../../net/wire.js';
import { JOURNEY_MINUTES_MOST, JOURNEY_WAYS } from '../../net/realm/actKinds.js';
import { t } from '../textManager.js';

/** How a journey goes (`w`, actKinds.js JOURNEY_WAYS). */
export const JOURNEY_WAY = JOURNEY_WAYS;

/**
 * What the rule reads of the world: a pixel's climate (the travel window's map read), the region of the place on a
 * pixel (0 in the wild, as DFU's CurrentLocation), and a knightly order's home region. The judge sets it.
 * @typedef {{ climateAt: (x: number, y: number) => number, placeRegionAt?: (x: number, y: number) => number | null,
 *   orderRegion?: (factionId: number) => number | null }} JourneyGround
 */
/** @type {JourneyGround | null} */
let ground = null;
/** The judge's door: the world's reads, or null for none. @param {JourneyGround | null} g */
export function setJourneyGround(g) {
  ground = g && typeof g.climateAt === 'function' ? g : null;
}
/** A knightly order's home region as the judge's files name it (null for none), or undefined where no reader is set:
 *  the page's own run. @param {number} factionId */
export const orderHomeRegion = (factionId) => (ground?.orderRegion ? ground.orderRegion(factionId) : undefined);

/** The answer to a journey whose origin stands outside the road cell the home holds: a code the page asks again on
 *  (actKinds.js ACT_ASK_AGAIN), after it has said its place. */
export const SEAT_TRAILS = 'again';

const yes = (/** @type {string} */ text, /** @type {number} */ minutes) => ({ ok: true, text, minutes });
const no = (/** @type {string} */ text) => ({ ok: false, text });
const pixelOf = (/** @type {unknown} */ v) =>
  Array.isArray(v) && v.length === 2 && worldPixelOk(v[0]) && worldPixelOk(v[1]) ? { x: v[0], y: v[1] } : null;

/** The knightly order a character serves, with its membership, or null. @param {any} entity */
export function knightOf(entity) {
  const km = joinedGuildOfGroup(activeMemberships(entity), GUILD_GROUPS.KnightlyOrder);
  const order = km?.guild?.startsWith('Order:') ? orderOf(km.guild.slice('Order:'.length)) : null;
  return order ? { order, km } : null;
}
/** DaggerfallBankManager.OwnsShip or GuildManager.FreeShipTravel: no passage is paid. @param {any} entity */
export function journeyShipFree(entity) {
  if (sailsShip(entity)) return true;
  const k = knightOf(entity);
  return !!k && freeShipTravel(k.order, k.km);
}
/**
 * The Knightly Order's FreeTavernRooms, as the fare reads it: at a rank, or in the order's home region.
 * @param {any} entity @param {number} regionIndex the place's region, 0 in the wild
 * @param {(factionId: number) => number | null} orderRegion
 */
export function journeyInnsFree(entity, regionIndex, orderRegion) {
  const k = knightOf(entity);
  return !!k && freeTavernRooms(k.order, k.km, { regionIndex, orderRegion: orderRegion(k.order.factionId) ?? null });
}

/**
 * Where act `a` sets out from, or null when no lawful origin answers. With no seat (the page's own run) the page's
 * origin. A town, a building or a dungeon is its own pixel. A world cell holds the page's origin, except on an owned
 * ship's deck, whose cell holds the deck and whose journeys start where the ship was boarded.
 * @param {any} entity @param {any} a @param {import('../actPlace.js').ActPlace | null} place
 */
export function journeyFrom(entity, a, place) {
  const o = pixelOf(a?.o);
  if (place === null) return o;
  if (place.kind !== 'world') return place.mapPixel ? { x: place.mapPixel.x, y: place.mapPixel.y } : null;
  if (!o) return null;
  if (worldRoom(o.x, o.y) === place.room) return o;
  const deck = sailingShipCoords(entity);
  const board = entity?.boardShipPosition?.mapPixel;
  return deck && board && worldRoom(deck.x, deck.y) === place.room && board.x === o.x && board.y === o.y ? o : null;
}

/** The room's Travel Options scale (onlineLane.js: the room holds both factors online). */
const roomScale = () => ({
  fastTravelCostScaleFactor: modSetting('travel-options', 'FastTravelCostScaling.FastTravelCostScaleFactor') | 0,
  shipTravelCostScaleFactor: modSetting('travel-options', 'FastTravelCostScaling.ShipTravelCostScaleFactor') | 0,
});

/**
 * Act `a`'s trip from `from` over `g`: `{ minutes, piecesCost, totalCost }`, the minutes blessed and the coin the inns
 * take apart from the whole fare.
 * @param {any} entity @param {any} a @param {{ x: number, y: number }} from @param {JourneyGround} g
 */
export function journeyTrip(entity, a, from, g) {
  const to = /** @type {{ x: number, y: number }} */ (pixelOf(a.to));
  const opts = { speedCautious: a.sp === 1, sleepModeInn: a.inn === 1, travelShip: a.ship === 1 };
  const items = Array.isArray(entity?.items) ? entity.items : [];
  const hasHorse = items.some((it) => it?.templateIndex === TRANSPORT_HORSE);
  const hasCart = items.some((it) => it?.templateIndex === TRANSPORT_SMALL_CART);
  const hasShip = journeyShipFree(entity);
  const free = journeyInnsFree(entity, g.placeRegionAt?.(from.x, from.y) ?? 0, (f) => g.orderRegion?.(f) ?? null);
  const getClimateIndex = (/** @type {number} */ x, /** @type {number} */ y) => g.climateAt(x, y);
  if (a.w === JOURNEY_WAY.carriage || a.w === JOURNEY_WAY.seafarer) {
    const kind = a.w === JOURNEY_WAY.seafarer ? IT_POPUP.seafarer : IT_POPUP.carriage;
    const calc = { calculateTravelTime, guildFastTravel };
    const it = itTrip(kind, readImmersiveTravelSettings(), {
      start: from, end: to, opts, hasHorse, hasCart, hasShip, freeTavernRooms: free, getClimateIndex, playerEntity: entity, calc,
    });
    return { minutes: it.minutes, piecesCost: it.piecesCost, totalCost: it.totalCost };
  }
  const dragon = hasDragon(items);
  const time = calculateTravelTime(from, to, { ...opts, hasHorse, hasCart, hasDragon: dragon }, getClimateIndex);
  const minutes = guildFastTravel(entity, time.minutes);
  if (a.w === JOURNEY_WAY.rider && a.rp === 1) return { minutes, piecesCost: 0, totalCost: 0 };
  const c = calculateTripCost(minutes, time.oceanPixels, {
    sleepModeInn: opts.sleepModeInn, hasShip, travelShip: opts.travelShip, freeTavernRooms: free, hasDragon: dragon,
  });
  // the act is online's alone, so its fare is online's: the room's scale and then the half
  return { minutes, ...scaleTripCost(c, roomScale(), entity, { online: true }) };
}

/** The line a journey's fare given back says: the journey never arrived. */
export const journeyBackText = () => t('travel.journey.back', 'The journey did not arrive, so its fare was given back.');

/** The line a kept journey says: the gold the record kept. @param {number} g */
export const journeyPaidText = (g) =>
  g > 0 ? t('travel.journey.paid', 'You paid {g, number} gold for the journey.', { g }) : t('travel.journey.free', 'The journey cost you nothing.');

/**
 * The journey act's rule: the trip from the seated place, refused when no lawful origin answers or the purse cannot
 * pay it (coin and letters for the whole, coin alone for the inns), else the fare paid as the window pays it and the
 * trip's minutes answered for the held clock. @param {any} entity @param {any} a
 */
export function journeyRule(entity, a) {
  const place = actPlaceOf(a);
  const from = place === false ? null : journeyFrom(entity, a, place);
  // the road's cell can trail the page: the relay hears a still or a lone page's pose late, so the page asks again
  if (!from && place && place.kind === 'world' && pixelOf(a?.o)) return no(SEAT_TRAILS);
  if (!from || !ground) return no(t('realm.act.seat', 'You must be there to do that.'));
  const trip = journeyTrip(entity, a, from, ground);
  if (!(totalGoldAmount(entity) >= trip.totalCost && goldAmount(entity) >= trip.piecesCost))
    return no(t('travel.journey.gold', 'You cannot afford this journey.'));
  deductGoldPieces(entity, trip.piecesCost);
  deductGold(entity, trip.totalCost - trip.piecesCost);
  return yes(journeyPaidText(trip.totalCost), Math.max(0, Math.min(JOURNEY_MINUTES_MOST, Math.floor(trip.minutes))));
}
