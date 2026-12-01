// @ts-check
// The paid services' realm acts (net/realm/actKinds.js summon, donate, rentRoom): each rule runs in the judge on the
// server's copy of the character. The home seeds each roll by the service's count in the book (`rewardBook`), so a
// paid ask rolls anew and a refused one rolls nothing new. The page asks with its own window's half, and reads what
// the judge decided from the book the answer carries (`a`: each service's last answer).
import {
  DAEDRA,
  HIRCINE_INDEX,
  SHEOGORATH_INDEX,
  GLENMORIL_WITCHES,
  WITCHES_COVEN_TYPE,
  WITCHES_GUILD_GROUP,
  daedraForSummoner,
  attemptSummoning,
  noQuestText,
} from './daedraSummoning.js';
import { FACTION_FLAGS, GUILD_GROUPS } from '../formats/factionFile.js';
import { totalGoldAmount, deductGold } from './court.js';
import { seededRolls } from './seededRolls.js';
import { dayOfYearFromMinutes } from './gameDate.js';
import { skyOfEventLaw } from './skyCalendar.js';
import { sharedClassicMinutes } from '../net/wire.js';
import { actPlaceOf } from './actPlace.js';
import { orderHomeRegion } from './travel/journeyAct.js';
import { rentalDecision, findRentedRoom } from './tavern.js';
import { LAYOUT_MODS, LAYOUT_MOD_VERSIONS, layoutStampOf, layoutStampOfMapId, stampLayout } from './layoutPins.js';
import { skillValue, SKILLS } from './skills.js';
import { liveStat } from './statMods.js';
import { weatherFlags } from '../world/weather.js';
import { rewardBookOf } from '../net/realm/rewardBook.js';
import { activeMemberships, joinedGuildOfGroup } from './guild/guilds.js';
import { orderOf } from './guild/guildVariants.js';
import { getLocalizedFactionName, t } from './textManager.js';
import { donatedFavour } from './guildActs.js';

/** Each service's count in the book, which seeds its next roll (server/src/homeActs.js bookCountOf reads it). */
export const BOOK_COUNT = Object.freeze({ summon: 's', donate: 'd', rentRoom: 'r' });
/** A summoning's answers as the book keeps them (`a.s`: the answer and the prince who gave it). */
export const SUMMON_ANSWERS = Object.freeze(['failed', 'greeting', 'quest']);
/** The buildings a service stands in (world/buildingNames.js BUILDING_TYPES, pinned by test), and a coven's
 *  location type (formats/mapsFile.js LOCATION_TYPES.Coven). */
export const SERVICE_BUILDINGS = Object.freeze({ guildHall: 11, temple: 14, tavern: 15 });
export const COVEN_LOCATION = 13;
/** A building's room key carries its town's layout above this (world/interior/interiorShared.js layoutRoomKey). */
const LAYOUT_TAG = 0x1000000;
/** A knight's rank from which every tavern room is free (guildServices.js freeTavernRooms). */
const KNIGHT_FREE_RANK = 4;
const DAY_MINUTES = 24 * 60;

/** @type {() => number} the event clock's minute: the realm's, on the page and in the judge alike */
let eventClock = () => sharedClassicMinutes(Date.now());
/** @type {((place: import('./actPlace.js').ActPlace, minutes: number) => string | null) | null} the weather's word */
let weatherReader = null;

/** The clock door: the event clock's minute, or null for the realm's own. Tests set a minute. @param {(() => number) | null} fn */
export function setServiceClock(fn) {
  eventClock = typeof fn === 'function' ? fn : () => sharedClassicMinutes(Date.now());
}
/** The weather door: the word of the shared map at a place and an event minute (weatherMap.js weatherAt), or null
 *  for none, which reads as a clear sky. @param {((place: any, minutes: number) => string | null) | null} fn */
export function setServiceWeather(fn) {
  weatherReader = typeof fn === 'function' ? fn : null;
}
/** The event clock's minute now. */
export const serviceMinute = () => Math.floor(eventClock());
/** The event clock's day of the year now: a coven's day, never the sky's. */
export const serviceEventDay = (minute = serviceMinute()) => dayOfYearFromMinutes(minute);
/** The sky's day of the year at the event minute: the calendar a festival keeps. */
export const serviceSkyDay = (minute = serviceMinute()) => dayOfYearFromMinutes(skyOfEventLaw(minute));

const DONE = Object.freeze({ ok: true, text: '' });
const no = (/** @type {string} */ text) => ({ ok: false, text });
const refused = () => no(t('realm.act.refused', 'The realm refused this change. Try again later.'));
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;

/** The words the summoner answers with. */
export const summonPoorText = () => t('summon.act.poor', 'You cannot afford the summoning.');
/** @param {number} index */
export const summonNotTodayText = (index) =>
  t('summon.act.notToday', '{prince} will not answer today.', {
    prince: getLocalizedFactionName(DAEDRA[index].factionId, DAEDRA[index].name),
  });
export const roomPoorText = () => t('tavern.act.poor', 'You cannot afford the room.');
const donatePoorText = () => t('bank.act.noGold', 'You do not have that much gold.');

/**
 * A faction's standing as the save holds it: the live store's on the page, the saved columns in the judge (save.js
 * keeps them apart when no store stands). @param {any} entity @param {number} id @returns {{ rep: number, flags: number }}
 */
export function factionStanding(entity, id) {
  const store = entity?.factionRep;
  if (store?.dict instanceof Map) {
    const f = store.dict.get(id);
    return { rep: Number(f?.rep) || 0, flags: Number(f?.flags) || 0 };
  }
  const snap = entity?.savedFactionRep ?? store;
  const i = Array.isArray(snap?.ids) ? snap.ids.indexOf(id) : -1;
  return i < 0 ? { rep: 0, flags: 0 } : { rep: Number(snap.rep?.[i]) || 0, flags: Number(snap.flags?.[i]) || 0 };
}

/** The book as the rule writes it. @param {any} entity */
const bookOf = (entity) => rewardBookOf(entity.rewardBook);
/** A service's count in the book, and its book with that count one on. @param {any} entity @param {string} k */
function counted(entity, k) {
  const book = bookOf(entity);
  const x = BOOK_COUNT[/** @type {keyof typeof BOOK_COUNT} */ (k)];
  book.n[x] = (whole(book.n[x]) ? book.n[x] : 0) + 1;
  return book;
}
/** A prince met through a summoning: his key in the book. @param {number} index */
const metKey = (index) => `s${index}`;

/**
 * A coven's prince on event day `day`, as the character drew it: the draw kept for that day, or the day's draw from a
 * public seed, so the page names the prince the judge will. Answers the coven's state, never written onto `entity`.
 * @param {any} entity @param {number} day
 */
export function covenDraw(entity, day) {
  const state = { daedraSummonDay: entity?.daedraSummonDay, daedraSummonIndex: entity?.daedraSummonIndex };
  daedraForSummoner(
    /** @type {any} */ ({
      factionId: 0,
      factionType: WITCHES_COVEN_TYPE,
      dayOfYear: day,
      rerollDay: day,
      state,
      rolls: seededRolls(`coven:${entity?.characterId ?? ''}:${day}`),
    }),
  );
  return state;
}

/**
 * How a summoner calls at `place`: `hircine` at Glenmoril, `coven` a coven's prince of the day, `named` the prince the
 * player names at a temple or the Mages Guild, or null where no summoner stands. With no place (the page's own run)
 * every summoner but Glenmoril names. A building or a guild the files do not name takes the page's word.
 * @param {any} a @param {any} place
 */
export function summonWay(a, place) {
  if (a.t === GLENMORIL_WITCHES) return !place || place.kind === 'dungeon' ? 'hircine' : null;
  if (!place) return 'named';
  if (place.kind === 'dungeon') return place.locationType == null || place.locationType === COVEN_LOCATION ? 'coven' : null;
  if (place.kind !== 'interior') return null;
  const b = place.building;
  if (!b) return 'named';
  const hall = b.type === SERVICE_BUILDINGS.temple || b.type === SERVICE_BUILDINGS.guildHall;
  return hall && (b.factionId == null || b.factionId === a.t) ? 'named' : null;
}

/** The weather at the seated place and the event minute: rain and thunder, as the summoning reads them. */
function weatherAtSeat(/** @type {any} */ place, /** @type {number} */ minute) {
  try {
    return weatherFlags((place && weatherReader?.(place, minute)) || 'sunny');
  } catch {
    return weatherFlags('sunny');
  }
}

/**
 * The summoning (`summon { t, d, q }`): `t` the summoner's faction, `d` the prince asked for, `q` which quests the page
 * can make (1 the prince's, 2 Sheogorath's). The way is the seat's; a coven answers only its prince of the event day,
 * Glenmoril only Hircine. The price is the summoner's regard, the chance the prince's and his weather's. The roll is
 * the home's seed. A prince with no quest to give takes nothing; any other answer is paid, counted and kept.
 * @param {any} entity @param {any} a
 */
function summonRule(entity, a) {
  const place = actPlaceOf(a);
  if (place === false) return refused();
  const way = summonWay(a, place);
  if (!way) return refused();
  const minute = serviceMinute();
  const day = serviceEventDay(minute);
  const coven = way === 'coven' ? covenDraw(entity, day) : null;
  const expect = way === 'hircine' ? HIRCINE_INDEX : coven ? coven.daedraSummonIndex : a.d;
  if (a.d !== expect) return no(summonNotTodayText(a.d));
  const book = bookOf(entity);
  const r = attemptSummoning(
    /** @type {any} */ ({
      daedra: DAEDRA[a.d],
      summonerRep: factionStanding(entity, a.t).rep,
      summonerGuildGroup: way === 'named' ? null : WITCHES_GUILD_GROUP,
      gold: totalGoldAmount(entity),
      daedraRep: (/** @type {number} */ fid) => factionStanding(entity, fid).rep,
      hasSummoned: (/** @type {number} */ fid) =>
        (factionStanding(entity, fid).flags & FACTION_FLAGS.Summoned) > 0 ||
        Object.hasOwn(book.k, metKey(DAEDRA.findIndex((p) => p.factionId === fid))),
      offerQuest: (/** @type {string} */ quest) =>
        ((a.q & 1) === 1 && quest === DAEDRA[a.d].quest) || ((a.q & 2) === 2 && quest === DAEDRA[SHEOGORATH_INDEX].quest),
      ...weatherAtSeat(place, minute),
      rolls: seededRolls(`summon:${a.r ?? ''}`),
    }),
  );
  if (r.kind === 'poor') return no(summonPoorText());
  if (r.kind === 'noQuest') return no(noQuestText(r.daedra));
  deductGold(entity, r.cost);
  const called = DAEDRA.indexOf(r.daedra);
  const kept = counted(entity, 'summon');
  kept.a.s = [SUMMON_ANSWERS.indexOf(r.kind), called];
  if (r.kind === 'quest') kept.k[metKey(called)] = minute;
  entity.rewardBook = kept;
  if (coven) Object.assign(entity, coven);
  return DONE;
}

/**
 * A donation (`donate { g }`): `g` gold from the wallet, at a temple. The favour's roll is the home's seed; the page
 * reads it from the book (`a.d`, 0 to 99) and raises its own regard by it, as reputation is still the page's.
 * @param {any} entity @param {any} a
 */
function donateRule(entity, a) {
  const place = actPlaceOf(a);
  if (place === false) return refused();
  if (place && (place.kind !== 'interior' || (place.building && place.building.type !== SERVICE_BUILDINGS.temple))) return refused();
  if (totalGoldAmount(entity) < a.g) return no(donatePoorText());
  deductGold(entity, a.g);
  const book = counted(entity, 'donate');
  book.a.d = Math.floor(seededRolls(`donate:${a.r ?? ''}`)() * 100);
  // where the server holds the guilds the favour is the judge's, on that roll (guildActs.js)
  donatedFavour(entity, a.v, a.g, book.a.d);
  entity.rewardBook = book;
  return DONE;
}

/** The tavern's room key and map id a seat names (`interior:m<map>.<key>`), or null. @param {any} place */
function tavernSeat(place) {
  const m = /^interior:m(\d+)\.(\d+)/.exec(String(place?.room ?? ''));
  if (!m) return null;
  // no building's key is 0: the first building of a town's first block is keyed the tag's own size (talkTopics.js
  // BUILDING_KEY_0), so under a tag it reads as nothing left over
  const roomKey = Number(m[2]);
  const buildingKey = roomKey % LAYOUT_TAG || LAYOUT_TAG;
  // the tag's bits name the town mods the page stood the building in, one bit each in LAYOUT_MODS' order
  const tag = (roomKey - buildingKey) / LAYOUT_TAG;
  const vendors = LAYOUT_MODS.filter((_, bit) => tag & (1 << bit));
  const layout = layoutStampOf(vendors, (vendor) => LAYOUT_MOD_VERSIONS[vendor]);
  return { mapId: Number(m[1]), buildingKey, layout };
}
/** The character's own clock as the save last held it. @param {any} entity */
const ownOf = (entity) => (Number.isFinite(entity.lastGameMinutes) ? Math.floor(entity.lastGameMinutes) : 0);
/** The rooms still held: a room past its end on the held clock, or on the character's own, is gone. */
function liveRooms(/** @type {unknown} */ rooms, /** @type {number} */ held, /** @type {number} */ own) {
  return (Array.isArray(rooms) ? rooms : [])
    .filter((r) => record(r) && (!whole(r.heldEnd) || r.heldEnd > held) && Number(r.expiryMinutes) > own)
    .map((r) => ({ ...r }));
}
/**
 * Whether a knight's room is free: a knightly order's member of rank 4 or more, or in the order's own region. At a
 * seat the judge reads that region from the game's files and weighs it against the seat's; the page's word (`k`)
 * stands only in its own run, where no reader is set. @param {any} entity @param {any} a @param {any} place
 */
function knightFree(entity, a, place) {
  const m = joinedGuildOfGroup(activeMemberships(entity), GUILD_GROUPS.KnightlyOrder);
  const order = typeof m?.guild === 'string' && m.guild.startsWith('Order:') ? orderOf(m.guild.slice(6)) : null;
  if (!order) return false;
  if ((m.rank ?? -1) >= KNIGHT_FREE_RANK) return true;
  const home = place ? orderHomeRegion(order.factionId) : undefined;
  return home === undefined ? a.k === 1 : home != null && home === place.regionIndex;
}
/** The bed a room is given: one of the tavern's beds, or the one bed a tavern with no rest marker has. */
const bedOf = (/** @type {any} */ place, /** @type {() => number} */ rolls) => {
  const beds = place?.building?.beds;
  return Math.floor(rolls() * Math.max(1, whole(beds) ? beds : 1));
};

/**
 * A room (`rentRoom { m, b, d, q }`): map `m` and building `b` the seated tavern's, `d` days at the tavern's price, its
 * quality the building's where the files name it, else the page's `q`. Its end is kept on the held clock (`heldEnd`,
 * from the home's `h`) and on the character's own (`expiryMinutes`, which the page counts down and may only shorten).
 * A new room's bed is drawn from the seed. Heart's Day is the sky's day at the event minute.
 * @param {any} entity @param {any} a
 */
function rentRoomRule(entity, a) {
  const place = actPlaceOf(a);
  if (place === false) return refused();
  const seat = place ? tavernSeat(place) : null;
  if (place && (!seat || seat.mapId !== a.m >>> 0 || seat.buildingKey !== a.b)) return refused();
  if (place?.building && place.building.type !== SERVICE_BUILDINGS.tavern) return refused();
  const held = whole(a.h) ? a.h : 0;
  const own = ownOf(entity);
  const rooms = liveRooms(entity.rentedRooms, held, own);
  const room = findRentedRoom(rooms, a.m, a.b, true);
  const d = rentalDecision(
    String(a.d),
    /** @type {any} */ ({
      room,
      nowMinutes: own,
      date: { dayOfYear: serviceSkyDay() },
      quality: whole(place?.building?.quality) ? place.building.quality : whole(a.q) ? a.q : 0,
      free: knightFree(entity, a, place),
      skills: {
        mercantile: skillValue(entity, SKILLS.Mercantile),
        personality: entity.stats?.personality == null ? 50 : liveStat(entity, 'personality'),
      },
    }),
  );
  if (d.kind !== 'offer' && d.kind !== 'free') return refused();
  const price = d.kind === 'offer' ? d.price : 0;
  if (totalGoldAmount(entity) < price) return no(roomPoorText());
  if (price > 0) deductGold(entity, price);
  const span = DAY_MINUTES * a.d;
  // a renewal runs on from the room's end, or from now when the page's clock ran past it; a room from before the count
  // keeps none, as tavern.js rentRoom's renewal does
  if (room) {
    room.expiryMinutes = Math.max(Number(room.expiryMinutes), own) + span;
    room.heldEnd = Math.max(whole(room.heldEnd) ? room.heldEnd : held, held) + span;
    if (whole(room.nights)) room.nights += a.d;
  } else {
    const name = place?.name ?? '';
    const bed = bedOf(place, seededRolls(`rentRoom:${a.r ?? ''}`));
    const fresh = { name, mapId: a.m, buildingKey: a.b, allocatedBedIndex: bed, expiryMinutes: own + span, nights: a.d, heldEnd: held + span };
    // the layout the inn stood in, as tavern.js rentRoom stamps it: unstamped, the page reads the room as rented in
    // Daggerfall's own town and finds it at every inn of a town the town mods lay out
    rooms.push(stampLayout(fresh, seat ? seat.layout : layoutStampOfMapId(a.m)));
  }
  entity.rentedRooms = rooms;
  entity.rewardBook = counted(entity, 'rentRoom');
  return DONE;
}

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const SERVICE_RULES = Object.freeze({
  summon: summonRule,
  donate: donateRule,
  rentRoom: rentRoomRule,
});
