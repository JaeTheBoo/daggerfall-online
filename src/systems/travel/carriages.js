// @ts-check
// CARRIAGES: a driver waits outside every city gate (world/carriageStops.js). Talking to him opens his map, and a ride
// goes to any place on it: Daggerfall's fast travel by road, as on horseback, for a fare by distance alone - a boarding
// fare and a share for every map pixel of the straight line, inns included, the same offline and online.
// The drivers are a merchant faction of the game's own, so a click on one opens the merchant popup with the carriage
// as its service. Both map skins bill the driver's popup with `carriageTrip`, and online the realm bills the same ride
// (systems/travel/journeyAct.js).

import { registerCustomFaction, FACTION_TYPES, SOCIAL_GROUPS, GUILD_GROUPS } from '../../formats/factionFile.js';
import { LOCATION_TYPES } from '../../formats/mapsFile.js';
import { registerMerchantService } from '../guild/guildServices.js';
import { noteFirstUse } from '../tutorials.js';
import { t } from '../textManager.js';
import { calculateTravelTime } from './travel.js';
import { guildFastTravel } from '../guild/guildVariants.js';
import { CARRIAGE_DRIVERS_FACTION_ID, CARRIAGE_DRIVER_FLATS } from './carriageDriver.js';

export { CARRIAGE_DRIVERS_FACTION_ID, CARRIAGE_DRIVER_FLATS };

/** The kind a driver's map and its popup carry, beside the player's own map (null). */
export const CARRIAGE = 'carriage';

/** The drivers' faction record: Merchants, so a click opens the merchant popup and its service. Its two sprites are
 *  the drivers' man and lady, as a faction of Daggerfall's carries its male and female flat, and it names no portrait,
 *  so each driver shows the one FLATS.CFG gives his sprite. Its name is laid on at install, in the player's language
 *  (`CARRIAGE_TEXT.driversFactionName`). */
export const CARRIAGE_DRIVERS_FACTION = Object.freeze({
  id: CARRIAGE_DRIVERS_FACTION_ID,
  parent: 0,
  type: FACTION_TYPES.People,
  summon: -1,
  region: -1,
  power: 10,
  face: -1,
  race: -1,
  flat1: (CARRIAGE_DRIVER_FLATS.man.archive << 7) + CARRIAGE_DRIVER_FLATS.man.record,
  flat2: (CARRIAGE_DRIVER_FLATS.lady.archive << 7) + CARRIAGE_DRIVER_FLATS.lady.record,
  sgroup: SOCIAL_GROUPS.Merchants,
  ggroup: GUILD_GROUPS.GeneralPopulace,
  children: null,
});

/** The kinds of place a driver takes a rider to: the towns - a city, a hamlet or a village - and a tavern.
 *  @type {ReadonlySet<number>} */
export const CARRIAGE_DESTINATION_TYPES = Object.freeze(
  new Set([LOCATION_TYPES.TownCity, LOCATION_TYPES.TownHamlet, LOCATION_TYPES.TownVillage, LOCATION_TYPES.Tavern]),
);
/** Whether a driver goes to a place of `locationType` (LOCATION_TYPES), on the Bay's map or past it.
 *  @param {number | null | undefined} locationType */
export const carriageGoesTo = (locationType) => locationType != null && CARRIAGE_DESTINATION_TYPES.has(locationType);

/** The gold every ride costs before its distance. */
export const CARRIAGE_BOARDING_FARE = 10;
/** The gold each map pixel of the straight line adds. */
export const CARRIAGE_FARE_PER_PIXEL = 0.5;

/** The words a driver says, read when said so a language change reaches them. */
export const CARRIAGE_TEXT = Object.freeze({
  get driversFactionName() {
    return t('travel.carriage.driversFaction', 'Carriage Drivers');
  },
  get serviceLabel() {
    return t('travel.carriage.service', 'Hire Carriage');
  },
  get roadOnly() {
    return t('travel.carriage.roadOnly', 'The carriage goes by road. It does not sail.');
  },
  get innsPaid() {
    return t('travel.carriage.innsPaid', 'Your fare pays for the inns on the way.');
  },
  get townsOnly() {
    return t('travel.carriage.townsOnly', 'The carriage only goes to towns, villages and taverns.');
  },
});

/**
 * A ride's fare in gold: the boarding fare and a share for each map pixel of the straight line from `start` to `end`.
 * @param {{ x: number, y: number }} start @param {{ x: number, y: number }} end
 */
export function carriageFare(start, end) {
  const pixels = Math.hypot((end.x | 0) - (start.x | 0), (end.y | 0) - (start.y | 0));
  return Math.round(CARRIAGE_BOARDING_FARE + CARRIAGE_FARE_PER_PIXEL * pixels);
}

/** The popup's three toggles as a driver's map opens it: cautious, by road, at inns. Only the speed can change. */
export const carriagePopUpDefaults = () => ({ speedCautious: true, travelShip: false, sleepModeInn: true });

/**
 * A press on a toggle of the driver's popup: the key of the words the driver says for a toggle that cannot change
 * (`roadOnly` for the transport pair, `innsPaid` for the sleep pair), or null where the base popup handles the press
 * (the speed pair). The popup's state is never changed here.
 * @param {string} press 'transportClick', 'transportToggle', 'sleepClick', 'sleepToggle' or another
 */
export function carriageTogglePress(press) {
  if (press === 'transportClick' || press === 'transportToggle') return 'roadOnly';
  if (press === 'sleepClick' || press === 'sleepToggle') return 'innsPaid';
  return null;
}

/**
 * The words the driver says for a press on his popup, or null where the base popup handles the press: the one answer
 * both map skins show, the classic one in its box and the enhanced one in its panel's notice.
 * @param {string} press as `carriageTogglePress` takes it
 */
export function carriageToggleRefusalText(press) {
  const refusal = carriageTogglePress(press);
  return refusal ? CARRIAGE_TEXT[refusal] : null;
}

/** Daggerfall's travel time and the guild's blessing, the two laws a ride is billed by - the page's and the realm's
 *  alike, so the fare a player sees is the fare the realm takes. */
export const CARRIAGE_RIDE_CALCULATORS = Object.freeze({ calculateTravelTime, guildFastTravel });

/**
 * The ride a driver's popup bills: Daggerfall's travel time by road as on horseback, with the Temple of Akatosh's
 * blessing (`calc.guildFastTravel`), and the fare by distance. `calc` defaults to the game's own laws
 * (CARRIAGE_RIDE_CALCULATORS); a test hands stubs.
 * @param {{ start: { x: number, y: number }, end: { x: number, y: number }, speedCautious: boolean,
 *   getClimateIndex: (x: number, y: number) => number, playerEntity?: any,
 *   calc?: { calculateTravelTime: Function, guildFastTravel: Function } }} ride
 */
export function carriageTrip({
  start,
  end,
  speedCautious,
  getClimateIndex,
  playerEntity = null,
  calc = CARRIAGE_RIDE_CALCULATORS,
}) {
  const time = calc.calculateTravelTime(
    start,
    end,
    { speedCautious, sleepModeInn: true, travelShip: false, hasHorse: true, hasCart: false },
    getClimateIndex,
  );
  const minutes = calc.guildFastTravel(playerEntity, time.minutes);
  return { minutes, oceanPixels: time.oceanPixels, piecesCost: 0, totalCost: carriageFare(start, end) };
}

let installed = false;
/** The drivers' faction and their service, once, before the faction dictionary is built at the load (scenes/shared.js). */
export function installCarriages() {
  if (installed) return false;
  installed = true;
  const faction = { ...CARRIAGE_DRIVERS_FACTION, name: CARRIAGE_TEXT.driversFactionName };
  if (!registerCustomFaction(CARRIAGE_DRIVERS_FACTION_ID, faction)) {
    console.warn('[carriages] the drivers’ faction id is taken; no driver will offer a ride');
    return true;
  }
  registerMerchantService(CARRIAGE_DRIVERS_FACTION_ID, (door) => carriageService(door), CARRIAGE_TEXT.serviceLabel);
  return true;
}

/**
 * A driver's service: with enemies near the travel map's own refusal and nothing opens, else the driver's map. `door`
 * is the host's: `enemiesNearby()`, `messageBox(text)`, `enemiesText` and `openCarriageMap()`.
 * @param {any} door
 */
export function carriageService(door) {
  noteFirstUse('carriages');
  if (door?.enemiesNearby?.()) {
    door.messageBox?.(door.enemiesText);
    return false;
  }
  return !!door?.openCarriageMap?.();
}

/** Tests: forget the install. */
export function _resetCarriages() {
  installed = false;
}
