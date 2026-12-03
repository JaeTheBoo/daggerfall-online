// @ts-check
// The paid services as the record's money acts: a summoning, a temple's donation and a tavern's room. The judge rolls
// each on the home's seed, counted in the reward book, reads the seat the home names, and pays from the save; the page
// asks and shows what the record kept. The rooms take the page's list only when each room is one of the home's, ending
// no later; the summoning's day and prince and the book are the acts' alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { ACT_KINDS, SEAT_OF, actValid, goldKind, actSetOf, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { SERVER_FIELDS, PAGE_FIELDS, FIELD_LAWS, fallsWithin, mergeServerFields, ruleOf } from '../../src/net/realm/saveOwners.js';
import { rewardBookOk, rewardBookOf, storedRewardBook } from '../../src/net/realm/rewardBook.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { setActPlaces } from '../../src/systems/actPlace.js';
import { setJourneyGround } from '../../src/systems/travel/journeyAct.js';
import { orderOf } from '../../src/systems/guild/guildVariants.js';
import {
  BOOK_COUNT,
  COVEN_LOCATION,
  SERVICE_BUILDINGS,
  SUMMON_ANSWERS,
  covenDraw,
  serviceEventDay,
  serviceSkyDay,
  setServiceClock,
  setServiceWeather,
  summonWay,
} from '../../src/systems/serviceActs.js';
import { donateThroughHome, rentThroughHome, paidOf } from '../../src/systems/serviceAsk.js';
import { summonCalled, summonerPrince } from '../../src/scenes/summonAsk.js';
import { DAEDRA, HIRCINE_INDEX, SHEOGORATH_INDEX, GLENMORIL_WITCHES, WITCHES_COVEN_TYPE, summoningCost } from '../../src/systems/daedraSummoning.js';
import { FACTION_FLAGS, GUILD_GROUPS } from '../../src/formats/factionFile.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { countryOrdinal, countryPlaceId } from '../../src/world/tamrielCountry.js';
import { DAYS_PER_YEAR } from '../../src/systems/gameDate.js';
import { HEARTS_DAY, MAX_RENTAL_DAYS, rentalDecision, findRentedRoom } from '../../src/systems/tavern.js';
import { LAYOUT_MODS, LAYOUT_MOD_VERSIONS, configureLayoutPins, recordStands, _resetLayoutPins } from '../../src/systems/layoutPins.js';
import { LAYOUT_ROOM_MODS } from '../../src/world/interior/interiorShared.js';
import { BUILDING_KEY_0 } from '../../src/systems/talk/talkTopics.js';
import { skillValue, SKILLS } from '../../src/systems/skills.js';
import { liveStat } from '../../src/systems/statMods.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { actArgs, bookCountOf } from '../../server/src/homeActs.js';
import { judgeRun } from '../../tools/gsCheatBots.mjs';

const src = (/** @type {string} */ p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const ID = 'r0123456789abcdef0123';
const MONEY_ID = '0123456789abcdef';
const ENV = { VAULT_KEY: 'services-test' };
/** The character's own clock as its save holds it, and the home's held minutes. */
const OWN = 50_000;
const HELD = 7_000;
const DAY = 24 * 60;

// the seats the home names, and the places a reader of the game's files would answer for them
const MAP = 1050578;
const KYNARETH = 35;
const MAGES = 40;
const COVEN = 300;
const seatOf = (/** @type {number} */ key, layout = 0) => `interior:m${MAP}.${key + layout * 0x1000000}`;
/** The layout stamps a room rented under each town pack carries (layoutPins.js layoutStampOf). */
const VILLAGES = `beautiful-villages@${LAYOUT_MOD_VERSIONS['beautiful-villages']}`;
const CITIES = `beautiful-cities@${LAYOUT_MOD_VERSIONS['beautiful-cities']}`;
const BOTH_PACKS = `${CITIES}+${VILLAGES}`;
const TEMPLE_AT = seatOf(7);
const GUILD_AT = seatOf(8);
const TAVERN_AT = seatOf(12, 3);
const BARE_TAVERN_AT = seatOf(13);
const COVEN_AT = 'dungeon:m777';
const KEEP_AT = 'dungeon:m779';
const building = (/** @type {number} */ type, factionId = 0, more = {}) => ({ type, quality: 12, factionId, ...more });
// seats whose building the files do not name (a town pack's layout, a place past the Bay), and classic blocks whose
// guild and quality they do not name
const PACK_AT = seatOf(20, 3);
const FAR = countryPlaceId(countryOrdinal(-300, 40));
const FAR_AT = `interior:m${FAR}.5`;
const unread = (/** @type {number} */ type) => ({ type, quality: null, factionId: null });
const BLOCK_TEMPLE_AT = seatOf(21);
const BLOCK_HALL_AT = seatOf(22);
const BLOCK_INN_AT = seatOf(23);
/** @type {Map<string, any>} */
const PLACES = new Map([
  [TEMPLE_AT, { kind: 'interior', name: 'The Temple', building: building(BUILDING_TYPES.Temple, KYNARETH) }],
  [GUILD_AT, { kind: 'interior', name: 'The Mages Guild', building: building(BUILDING_TYPES.GuildHall, MAGES) }],
  [TAVERN_AT, { kind: 'interior', name: 'The Inn', building: building(BUILDING_TYPES.Tavern, 0, { beds: 4 }) }],
  [BARE_TAVERN_AT, { kind: 'interior', name: 'The Bare Inn', building: building(BUILDING_TYPES.Tavern) }],
  [COVEN_AT, { kind: 'dungeon', locationType: LOCATION_TYPES.Coven, building: null }],
  [KEEP_AT, { kind: 'dungeon', locationType: LOCATION_TYPES.DungeonKeep, building: null }],
  [PACK_AT, { kind: 'interior', name: 'The Pack Inn', building: null }],
  [FAR_AT, { kind: 'interior', regionIndex: 64, mapId: FAR, name: null, building: null }],
  [BLOCK_TEMPLE_AT, { kind: 'interior', name: 'The Block Temple', building: unread(BUILDING_TYPES.Temple) }],
  [BLOCK_HALL_AT, { kind: 'interior', name: 'The Block Hall', building: unread(BUILDING_TYPES.GuildHall) }],
  [BLOCK_INN_AT, { kind: 'interior', name: 'The Block Inn', building: unread(BUILDING_TYPES.Tavern) }],
]);
setActPlaces((room) => {
  const p = PLACES.get(room);
  return p ? { room, regionIndex: 17, mapPixel: null, mapId: MAP, ...p } : null;
});
/** The event minute the judge reads, and the weather it reads at the seat. */
let MINUTE = 1_000_000;
setServiceClock(() => MINUTE);
/** @type {string | null} */
let WEATHER = null;
setServiceWeather(() => WEATHER);

/** A realm character's page entity with `gold` coins. */
function entityOf(gold = 0) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  Object.assign(e, { goldPieces: gold, characterId: ID, items: [] });
  return e;
}
/**
 * The save a home holds: `gold` coins, the factions' regard and flags by id, rooms, a book, guild memberships.
 * @param {{ gold?: number, reps?: Record<number, number>, flags?: Record<number, number>, rooms?: any[], book?: any,
 *   guilds?: any, summon?: [number, number] }} [o]
 */
function saveOf({ gold = 300_000, reps = {}, flags = {}, rooms, book, guilds, summon } = {}) {
  const s = JSON.parse(JSON.stringify(snapshotPlayer(entityOf(gold), { classicMinutes: OWN })));
  const ids = [...new Set([...Object.keys(reps), ...Object.keys(flags)].map(Number))].sort((a, b) => a - b);
  s.factionRep = { ids, rep: ids.map((i) => reps[i] ?? 0), flags: ids.map((i) => flags[i] ?? 0), power: ids.map(() => 0) };
  if (rooms) s.rentedRooms = rooms;
  if (book) s.rewardBook = book;
  if (guilds) s.guildMemberships = guilds;
  if (summon) [s.daedraSummonDay, s.daedraSummonIndex] = summon;
  return s;
}

const ctx = await judgeSetup();
/** The judge's answer to act `k` on `save`, with the home's word: its seat `at`, its seed `r`, its held minutes. */
const act = (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ save) =>
  judgeBody(new TextEncoder().encode(JSON.stringify({ id: ID, k, a: { ...a, i: MONEY_ID }, save })), ctx).body;
/** The seed a home hands for count `n`. */
const seedAt = async (/** @type {string} */ k, /** @type {number} */ n) =>
  (await actArgs(ENV, ID, k, {}, { ts: 0, book: { n: { [BOOK_COUNT[/** @type {keyof typeof BOOK_COUNT} */ (k)]]: n } } })).r;
/** A seed whose summoning rolls `ok` takes: the first roll is Sheogorath's gatecrash, the second the prince's chance. */
function seedWhere(/** @type {(sheo: number, roll: number) => boolean} */ ok) {
  for (let n = 1; n < 100_000; n++) {
    const r = n.toString(16).padStart(64, '0');
    const rolls = seededRolls(`summon:${r}`);
    if (ok(Math.floor(rolls() * 100) + 1, Math.floor(rolls() * 100) + 1)) return r;
  }
  throw new Error('no seed');
}
const CLEAN = seedWhere((sheo) => sheo > 15);
const GATECRASH = seedWhere((sheo) => sheo <= 5);
const DRY_MISS = seedWhere((sheo, roll) => sheo > 15 && roll > 80);
const CLAVICUS = 1;
const PRINCE = DAEDRA[CLAVICUS];
const COST = summoningCost(100);
/** A named summoning at the temple of Clavicus Vile, all regard at its height. */
const named = (/** @type {any} */ a = {}) => ({ t: KYNARETH, d: CLAVICUS, q: 1, r: CLEAN, at: TEMPLE_AT, ...a });
const regard = { [KYNARETH]: 100, [MAGES]: 100, [COVEN]: 100, [GLENMORIL_WITCHES]: 100, ...Object.fromEntries(DAEDRA.map((p) => [p.factionId, 100])) };

test('the shapes: the three kinds are money acts with their fields and seats; the book, the summoning\'s fields and the rooms are the server\'s (mutants: a kind unshaped; a field left the page\'s)', () => {
  const ok = (/** @type {string} */ k, /** @type {any} */ a) => actValid({ k, a: { ...a, i: MONEY_ID } });
  assert.deepEqual(ACT_KINDS.summon.keys, ['daedraSummonDay', 'daedraSummonIndex', 'rewardBook']);
  // and a donation's favour, where the server holds the guilds (guildActs.js)
  assert.deepEqual(ACT_KINDS.donate.keys, ['rewardBook', 'factionRep']);
  assert.deepEqual(ACT_KINDS.rentRoom.keys, ['rentedRooms', 'rewardBook']);
  for (const k of ['summon', 'donate', 'rentRoom']) assert.equal(goldKind(k), true, k);
  assert.deepEqual([SEAT_OF.summon, SEAT_OF.donate, SEAT_OF.rentRoom], ['indoors', 'building', 'building']);
  assert.ok(ok('summon', { t: KYNARETH, d: 15, q: 3 }));
  assert.equal(ok('summon', { t: KYNARETH, d: 16, q: 0 }), false, 'sixteen princes');
  assert.equal(ok('summon', { t: KYNARETH, d: 1, q: 4 }), false);
  assert.equal(ok('summon', { t: -1, d: 1, q: 0 }), false);
  assert.equal(ok('summon', { t: 1, d: 1, q: 0, r: 'mine' }), false, "a seed is the home's");
  assert.ok(ok('donate', { g: 1 }));
  assert.equal(ok('donate', { g: 0 }), false);
  assert.ok(ok('rentRoom', { m: -123, b: 12, d: MAX_RENTAL_DAYS, k: 1 }));
  assert.equal(ok('rentRoom', { m: 0, b: 12, d: 1, k: 0 }), false);
  assert.equal(ok('rentRoom', { m: MAP, b: 12, d: MAX_RENTAL_DAYS + 1, k: 0 }), false);
  assert.ok(ok('rentRoom', { m: MAP, b: 0x1000000, d: 1, k: 0 }), 'the first building of a first block: its key is the most a key reaches');
  assert.equal(ok('rentRoom', { m: MAP, b: 0x1000001, d: 1, k: 0 }), false, 'a room key, never its layout');
  assert.equal(ok('rentRoom', { m: MAP, b: 12, d: 1, k: 0, h: -1 }), false);
  assert.deepEqual(
    ['daedraSummonDay', 'daedraSummonIndex', 'rewardBook', 'rentedRooms'].map((f) => [ruleOf(f), PAGE_FIELDS.includes(f)]),
    [['act', false], ['act', false], ['act', false], ['falls', false]],
  );
  assert.equal(SERVER_FIELDS.rentedRooms, 'falls');
  // the pins: the buildings, a coven, the year, the princes and the counts the home reads
  assert.deepEqual(SERVICE_BUILDINGS, { guildHall: BUILDING_TYPES.GuildHall, temple: BUILDING_TYPES.Temple, tavern: BUILDING_TYPES.Tavern });
  assert.equal(COVEN_LOCATION, LOCATION_TYPES.Coven);
  assert.equal(FIELD_LAWS.daedraSummonDay(DAYS_PER_YEAR), true);
  assert.equal(FIELD_LAWS.daedraSummonDay(DAYS_PER_YEAR + 1), false);
  assert.equal(FIELD_LAWS.daedraSummonIndex(DAEDRA.length - 1), true);
  assert.equal(FIELD_LAWS.daedraSummonIndex(DAEDRA.length), false);
  for (const [k, x] of Object.entries(BOOK_COUNT)) assert.equal(bookCountOf(k, { n: { [x]: 4 } }), 4, k);
  assert.deepEqual(SUMMON_ANSWERS, ['failed', 'greeting', 'quest']);
});

test('the book: bounded parts, kept by the save, empty when it holds nothing (mutants: the bounds dropped)', () => {
  assert.ok(rewardBookOk({ n: { s: 3 }, k: { s1: 9 }, a: { s: [2, 1], d: 42 } }));
  assert.equal(rewardBookOk({ n: { s: -1 } }), false);
  assert.equal(rewardBookOk({ x: {} }), false, 'only its three parts');
  assert.equal(rewardBookOk({ a: { s: Array(9).fill(1) } }), false);
  assert.equal(rewardBookOk({ k: { 'Not A Key': 1 } }), false);
  assert.equal(rewardBookOk({ n: Object.fromEntries(Array.from({ length: 65 }, (_, i) => [`c${i}`, 1])) }), false);
  assert.equal(FIELD_LAWS.rewardBook({ n: { s: 1.5 } }), false);
  assert.equal(storedRewardBook({ n: {}, k: {}, a: {} }), null);
  assert.deepEqual(storedRewardBook({ n: { d: 2 }, k: {}, a: {} }), { n: { d: 2 } });
  const e = entityOf();
  e.rewardBook = { n: { d: 2 } };
  assert.deepEqual(JSON.parse(JSON.stringify(snapshotPlayer(e))).rewardBook, { n: { d: 2 } });
  assert.deepEqual(rewardBookOf('junk'), { n: {}, k: {}, a: {} });
});

test('summoning by name: the temple\'s prince is paid for, rolled on the seed, kept in the book with the quest\'s key (mutants: the price unread; the key unkept)', () => {
  MINUTE = 1_000_000;
  const out = act('summon', named(), saveOf({ reps: regard }));
  assert.equal(out.ok, true, out.why);
  assert.deepEqual(out.own, { c: -COST });
  assert.deepEqual(out.set.rewardBook, { n: { s: 1 }, k: { [`s${CLAVICUS}`]: MINUTE }, a: { s: [2, CLAVICUS] } });
  assert.equal(out.set.daedraSummonDay ?? 0, 0, "a temple's prince writes no coven's draw");
  // the Mages Guild names too; a hall of another faction, a tavern or no place at all does not
  assert.equal(act('summon', named({ t: MAGES, at: GUILD_AT }), saveOf({ reps: regard })).ok, true);
  for (const at of [GUILD_AT, TAVERN_AT, 'interior:m1.1']) {
    assert.deepEqual(act('summon', named({ at }), saveOf({ reps: regard })), { ok: false, why: 'The realm refused this change. Try again later.' }, at);
  }
  assert.equal(act('summon', named({ at: KEEP_AT }), saveOf({ reps: regard })).ok, false, 'a dungeon with no coven');
});

test('summoning: a purse too light, a quest that cannot be made, and a failure (mutants: the price unweighed; the offer after the gold; the gold kept on a miss)', () => {
  const poor = act('summon', named(), saveOf({ reps: regard, gold: COST - 1 }));
  assert.deepEqual(poor, { ok: false, why: 'You cannot afford the summoning.' });
  const none = act('summon', named({ q: 0 }), saveOf({ reps: regard }));
  assert.equal(none.ok, false, 'no quest the page can make: nothing spent');
  assert.match(none.why, /Clavicus Vile answers, but has no task for you/);
  const miss = act('summon', named({ r: DRY_MISS }), saveOf({ reps: { ...regard, [PRINCE.factionId]: -100 } }));
  assert.deepEqual([miss.ok, miss.own, miss.set.rewardBook], [true, { c: -COST }, { n: { s: 1 }, a: { s: [0, CLAVICUS] } }]);
});

test('summoning: a prince met before greets, by his flag or by the book\'s key; Sheogorath gatecrashes on the seed (mutants: the met prince unread; the gatecrash unrolled)', () => {
  const flagged = act('summon', named(), saveOf({ reps: regard, flags: { [PRINCE.factionId]: FACTION_FLAGS.Summoned } }));
  assert.deepEqual([flagged.ok, flagged.own, flagged.set.rewardBook.a.s], [true, { c: -COST }, [1, CLAVICUS]]);
  // a page that lost the flag still meets him again: the book kept his key
  const kept = act('summon', named(), saveOf({ reps: regard, book: { k: { [`s${CLAVICUS}`]: 5 } } }));
  assert.deepEqual(kept.set.rewardBook.a.s, [1, CLAVICUS]);
  const crash = act('summon', named({ r: GATECRASH }), saveOf({ reps: regard }));
  assert.equal(crash.ok, false, "Sheogorath's quest was not offered: nothing spent");
  assert.match(crash.why, /Sheogorath answers/);
  const both = act('summon', named({ r: GATECRASH, q: 3 }), saveOf({ reps: regard }));
  assert.deepEqual(both.set.rewardBook.a.s, [2, SHEOGORATH_INDEX]);
});

test('summoning: the weather at the seat is the shared map\'s, at the event minute (mutants: the weather unread)', () => {
  const SANGUINE = 4;
  assert.equal(DAEDRA[SANGUINE].bonusCond, 'Rain');
  const save = saveOf({ reps: { ...regard, [DAEDRA[SANGUINE].factionId]: 50 } });
  try {
    WEATHER = null;
    assert.deepEqual(act('summon', named({ d: SANGUINE, r: DRY_MISS }), save).set.rewardBook.a.s, [0, SANGUINE]);
    WEATHER = 'rain';
    assert.deepEqual(act('summon', named({ d: SANGUINE, r: DRY_MISS }), save).set.rewardBook.a.s, [2, SANGUINE]);
  } finally {
    WEATHER = null;
  }
});

test('a coven answers its prince of the event day, drawn from a public seed, and keeps the draw; past the day\'s answer it is refused unpaid (mutants: the coven by the sky\'s day)', () => {
  // a minute whose sky day is not its event day, and whose two draws differ
  let m = 1_000_000;
  for (; covenDraw({ characterId: ID }, serviceEventDay(m)).daedraSummonIndex === covenDraw({ characterId: ID }, serviceSkyDay(m)).daedraSummonIndex; m += DAY);
  MINUTE = m;
  const day = serviceEventDay(m);
  assert.notEqual(day, serviceSkyDay(m));
  const d = covenDraw({ characterId: ID }, day).daedraSummonIndex;
  const sky = covenDraw({ characterId: ID }, serviceSkyDay(m)).daedraSummonIndex;
  const out = act('summon', { t: COVEN, d, q: 1, r: CLEAN, at: COVEN_AT }, saveOf({ reps: regard }));
  assert.equal(out.ok, true, out.why);
  assert.deepEqual([out.set.daedraSummonDay, out.set.daedraSummonIndex, out.own], [day, d, { c: -COST }]);
  const past = act('summon', { t: COVEN, d: sky, q: 1, r: CLEAN, at: COVEN_AT }, saveOf({ reps: regard }));
  assert.deepEqual(past, { ok: false, why: `${DAEDRA[sky].name} will not answer today.` });
  // the draw kept on the day is the day's prince, whatever the seed would draw
  const other = d === 1 ? 2 : 1;
  assert.equal(act('summon', { t: COVEN, d: other, q: 1, r: CLEAN, at: COVEN_AT }, saveOf({ reps: regard, summon: [day, other] })).ok, true);
  // the page names the same prince, and writes nothing
  const e = entityOf();
  try {
    setActHome({ act: () => new Promise(() => {}) }, e);
    const who = summonerPrince(e, { factionId: COVEN, factionType: WITCHES_COVEN_TYPE, dayOfYear: 1, rerollDay: 1 });
    assert.equal(who, DAEDRA[d]);
    assert.equal(e.daedraSummonDay ?? 0, playerEntity.daedraSummonDay ?? 0, 'nothing written on the page');
  } finally {
    setActHome(null);
    MINUTE = 1_000_000;
  }
});

test('Glenmoril answers Hircine alone, at its coven (mutants: the witches name)', () => {
  const at = COVEN_AT;
  const yes = act('summon', { t: GLENMORIL_WITCHES, d: HIRCINE_INDEX, q: 1, r: CLEAN, at }, saveOf({ reps: regard }));
  assert.deepEqual([yes.ok, yes.set.rewardBook.a.s], [true, [2, HIRCINE_INDEX]]);
  assert.deepEqual(act('summon', { t: GLENMORIL_WITCHES, d: 3, q: 1, r: CLEAN, at }, saveOf({ reps: regard })), { ok: false, why: 'Molag Bal will not answer today.' });
  assert.equal(act('summon', { t: GLENMORIL_WITCHES, d: HIRCINE_INDEX, q: 1, r: CLEAN, at: TEMPLE_AT }, saveOf({ reps: regard })).ok, false);
  assert.equal(summonWay({ t: GLENMORIL_WITCHES }, null), 'hircine');
});

test('the count: each paid ask rolls on a new seed and a refused one on the same (mutants: the count unadvanced)', async () => {
  const [r0, r1] = [await seedAt('summon', 0), await seedAt('summon', 1)];
  assert.notEqual(r0, r1);
  assert.equal(r0, (await actArgs(ENV, ID, 'summon', {}, { ts: 99, book: null })).r, "a service's seed is its count's, not the session's");
  let save = saveOf({ reps: regard, gold: 1000 });
  const g1 = act('donate', { g: 10, r: await seedAt('donate', 0), at: TEMPLE_AT }, save);
  assert.deepEqual(g1.set.rewardBook.n, { d: 1 });
  save = { ...save, ...g1.set, goldPieces: save.goldPieces + g1.own.c };
  const poor = act('donate', { g: 5000, r: await seedAt('donate', 1), at: TEMPLE_AT }, save);
  assert.equal(poor.ok, false);
  const g2 = act('donate', { g: 10, r: await seedAt('donate', bookCountOf('donate', save.rewardBook)), at: TEMPLE_AT }, save);
  assert.deepEqual(g2.set.rewardBook.n, { d: 2 });
});

test('a donation: its gold from the purse at a temple, its favour\'s roll on the seed (mutants: the gold unspent; the roll unseeded; a tavern\'s gift)', async () => {
  const r = await seedAt('donate', 0);
  const out = act('donate', { g: 250, r, at: TEMPLE_AT }, saveOf({ gold: 300 }));
  assert.deepEqual([out.ok, out.own], [true, { c: -250 }]);
  assert.equal(out.set.rewardBook.a.d, Math.floor(seededRolls(`donate:${r}`)() * 100));
  assert.deepEqual(act('donate', { g: 301, r, at: TEMPLE_AT }, saveOf({ gold: 300 })), { ok: false, why: 'You do not have that much gold.' });
  assert.equal(act('donate', { g: 10, r, at: TAVERN_AT }, saveOf({ gold: 300 })).ok, false);
  assert.equal(act('donate', { g: 10, r, at: 'interior:m2.2' }, saveOf({ gold: 300 })).ok, false, 'a seat no reader places');
});

/** The tavern's price for `days` on `dayOfYear`, as the judge reckons it on the save's own character. */
function priceOf(/** @type {number} */ days, /** @type {number} */ dayOfYear, quality = 12) {
  const e = entityOf();
  const d = rentalDecision(String(days), /** @type {any} */ ({
    date: { dayOfYear },
    quality,
    online: true,
    skills: { mercantile: skillValue(e, SKILLS.Mercantile), personality: e.stats?.personality == null ? 50 : liveStat(e, 'personality') },
  }));
  return d.kind === 'offer' ? d.price : -1;
}

test('a room: the tavern\'s price, its end on both clocks, a bed from the seed (mutants: the bed unchecked; the seat unread; the held end dropped)', async () => {
  MINUTE = 1_000_000;
  const r = await seedAt('rentRoom', 0);
  const out = act('rentRoom', { m: MAP, b: 12, d: 3, k: 0, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 1000 }));
  assert.equal(out.ok, true, out.why);
  const price = priceOf(3, serviceSkyDay(MINUTE));
  assert.ok(price > 0);
  assert.deepEqual(out.own, { c: -price });
  const bed = Math.floor(seededRolls(`rentRoom:${r}`)() * 4);
  assert.deepEqual(out.set.rentedRooms, [
    { name: 'The Inn', mapId: MAP, buildingKey: 12, allocatedBedIndex: bed, expiryMinutes: OWN + 3 * DAY, nights: 3, heldEnd: HELD + 3 * DAY, layout: BOTH_PACKS },
  ]);
  assert.deepEqual(out.set.rewardBook, { n: { r: 1 } });
  // a seed that draws past the first bed, in a tavern with four
  let n = 0;
  for (; Math.floor(seededRolls(`rentRoom:${await seedAt('rentRoom', n)}`)() * 4) === 0; n++);
  const far = act('rentRoom', { m: MAP, b: 12, d: 1, k: 0, h: HELD, r: await seedAt('rentRoom', n), at: TAVERN_AT }, saveOf({ gold: 1000 }));
  assert.ok(far.set.rentedRooms[0].allocatedBedIndex > 0, 'the tavern\'s beds');
  // the seat names the room: another building, another town, or no tavern is refused
  for (const a of [{ b: 13 }, { m: MAP + 1 }, { at: TEMPLE_AT }, { at: 'interior:m3.3' }]) {
    assert.equal(act('rentRoom', { m: MAP, b: 12, d: 1, k: 0, h: HELD, r, at: TAVERN_AT, ...a }, saveOf({ gold: 1000 })).ok, false, JSON.stringify(a));
  }
  assert.deepEqual(act('rentRoom', { m: MAP, b: 12, d: 3, k: 0, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 0 })), { ok: false, why: 'You cannot afford the room.' });
});

test('a room keeps the layout its inn stood in, read off the seat\'s key, so the page finds it at that inn alone (mutants: the layout unstamped; the first building\'s tag read one high)', async () => {
  MINUTE = 1_000_000;
  assert.deepEqual(LAYOUT_ROOM_MODS, LAYOUT_MODS, 'the seat key\'s bits are the layout mods, in one order');
  const inn = { kind: 'interior', name: 'The Inn', building: building(BUILDING_TYPES.Tavern, 0, { beds: 4 }) };
  /** The layout the realm stamps on a room rented at building `buildingKey` under layout tag `tag`. */
  const layoutAt = async (/** @type {number} */ buildingKey, /** @type {number} */ tag) => {
    const at = seatOf(buildingKey, tag);
    PLACES.set(at, inn);
    try {
      const out = act('rentRoom', { m: MAP, b: buildingKey, d: 1, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at }, saveOf({ gold: 1000 }));
      assert.equal(out.ok, true, `${at}: ${out.why}`);
      return out.set.rentedRooms[0].layout;
    } finally {
      PLACES.delete(at);
    }
  };
  assert.equal(await layoutAt(30, 0), undefined, 'Daggerfall\'s own town: no stamp, as tavern.js writes none');
  assert.equal(await layoutAt(31, 1), VILLAGES);
  assert.equal(await layoutAt(32, 2), CITIES);
  assert.equal(await layoutAt(33, 3), BOTH_PACKS);
  assert.equal(await layoutAt(BUILDING_KEY_0, 0), undefined, 'the first building of a first block, its key the tag\'s own size');
  assert.equal(await layoutAt(BUILDING_KEY_0, 1), VILLAGES);
  assert.equal(await layoutAt(BUILDING_KEY_0, 3), BOTH_PACKS);
  const far = act('rentRoom', { m: FAR, b: 5, d: 1, q: 20, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at: FAR_AT }, saveOf({ gold: 1000 }));
  assert.equal(far.set.rentedRooms[0].layout, undefined, 'past the Bay the town mods lay out no town');

  // the page whose town both packs lay out: the realm's room stands at its inn and is no other inn's
  const town = 4217;
  configureLayoutPins({
    vendorOn: () => true,
    vendorVersion: (/** @type {string} */ vendor) => /** @type {any} */ (LAYOUT_MOD_VERSIONS)[vendor],
    locationKeyOfMapId: (/** @type {number} */ mapId) => (mapId === MAP ? town : null),
  });
  try {
    const out = act('rentRoom', { m: MAP, b: 12, d: 1, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at: TAVERN_AT }, saveOf({ gold: 1000 }));
    const rooms = out.set.rentedRooms;
    assert.equal(recordStands(rooms[0]), true, 'stamped in the layout the page stands its town in');
    assert.equal(findRentedRoom(rooms, MAP, 12), rooms[0], 'at the inn it was rented at');
    assert.equal(findRentedRoom(rooms, MAP, 99), null, 'and at no other inn of the town');
    const { layout, ...unstamped } = rooms[0];
    assert.equal(findRentedRoom([unstamped], MAP, 99), unstamped, 'an unstamped room is found at every inn');
  } finally {
    _resetLayoutPins();
  }
});

test('a room in a tavern with no rest marker has its one bed (mutants: the floor of one dropped)', async () => {
  const out = act('rentRoom', { m: MAP, b: 13, d: 1, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at: BARE_TAVERN_AT }, saveOf({ gold: 1000 }));
  assert.equal(out.ok, true, out.why);
  assert.equal(out.set.rentedRooms[0].allocatedBedIndex, 0);
});

test("a building the files do not name, in a town pack's layout or past the Bay, takes the page's word: a room at its quality, a gift, a summoning (mutants: an unread building refused; the page's quality unread)", async () => {
  MINUTE = 1_000_000;
  const day = serviceSkyDay(MINUTE);
  assert.notEqual(priceOf(2, day, 20), priceOf(2, day, 0), 'the quality moves the price');
  for (const [at, m, b] of /** @type {[string, number, number][]} */ ([[PACK_AT, MAP, 20], [FAR_AT, FAR, 5]])) {
    const room = act('rentRoom', { m, b, d: 2, q: 20, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at }, saveOf({ gold: 1000 }));
    assert.equal(room.ok, true, `${at}: ${room.why}`);
    assert.deepEqual(room.own, { c: -priceOf(2, day, 20) }, "at the page's quality");
    assert.equal(room.set.rentedRooms[0].allocatedBedIndex, 0, 'one bed');
    assert.equal(act('donate', { g: 10, r: await seedAt('donate', 0), at }, saveOf({ gold: 300 })).ok, true, at);
    assert.equal(act('summon', named({ at }), saveOf({ reps: regard })).ok, true, at);
  }
  assert.equal(actValid({ k: 'rentRoom', a: { m: MAP, b: 20, d: 1, q: 256, k: 0, i: MONEY_ID } }), false, 'a quality past the bound');
});

test("a classic block's building: its type is read, its guild and quality the page's word (mutants: an unread guild refused; the page's quality unread)", async () => {
  MINUTE = 1_000_000;
  const day = serviceSkyDay(MINUTE);
  const rent = async (/** @type {string} */ at, /** @type {number} */ b) =>
    act('rentRoom', { m: MAP, b, d: 2, q: 20, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at }, saveOf({ gold: 1000 }));
  const inn = await rent(BLOCK_INN_AT, 23);
  assert.deepEqual([inn.ok, inn.own], [true, { c: -priceOf(2, day, 20) }], inn.why);
  assert.equal((await rent(BLOCK_TEMPLE_AT, 21)).ok, false, 'a temple lets no room');
  const donate = async (/** @type {string} */ at) => act('donate', { g: 10, r: await seedAt('donate', 0), at }, saveOf({ gold: 300 })).ok;
  assert.deepEqual([await donate(BLOCK_TEMPLE_AT), await donate(BLOCK_INN_AT)], [true, false]);
  for (const t of [MAGES, KYNARETH]) assert.equal(act('summon', named({ t, at: BLOCK_HALL_AT }), saveOf({ reps: regard })).ok, true, `${t}`);
  assert.equal(act('summon', named({ at: BLOCK_INN_AT }), saveOf({ reps: regard })).ok, false, 'no summoner in a tavern');
});

test('a renewal runs on from the room\'s end, never past the ceiling; a room gone on either clock is rented afresh (mutants: the renewal from now; the ceiling unread)', async () => {
  const r = await seedAt('rentRoom', 1);
  const room = { name: 'The Inn', mapId: MAP, buildingKey: 12, allocatedBedIndex: 2, expiryMinutes: OWN + DAY, nights: 1, heldEnd: HELD + DAY };
  const out = act('rentRoom', { m: MAP, b: 12, d: 2, k: 0, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 1000, rooms: [room] }));
  assert.deepEqual(out.set.rentedRooms, [{ ...room, expiryMinutes: OWN + 3 * DAY, nights: 3, heldEnd: HELD + 3 * DAY }]);
  const long = { ...room, expiryMinutes: OWN + 5 * DAY };
  assert.equal(act('rentRoom', { m: MAP, b: 12, d: MAX_RENTAL_DAYS - 5, k: 0, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 1e6, rooms: [long] })).ok, true);
  assert.equal(act('rentRoom', { m: MAP, b: 12, d: MAX_RENTAL_DAYS - 4, k: 0, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 1e6, rooms: [long] })).ok, false);
  // past its end on the held clock, the room is gone whatever the page's own clock says
  const held = act('rentRoom', { m: MAP, b: 12, d: 1, k: 0, h: HELD + 2 * DAY, r, at: TAVERN_AT }, saveOf({ gold: 1000, rooms: [room] }));
  assert.equal(held.set.rentedRooms.length, 1);
  assert.equal(held.set.rentedRooms[0].heldEnd, HELD + 3 * DAY, 'rented afresh from the held minute');
});

test('Heart\'s Day is the sky\'s, read at the event minute: a festival on the sky that is not one on the event clock (mutants: the room by the event day)', async () => {
  let m = 0;
  for (; !(serviceSkyDay(m) === HEARTS_DAY && Math.abs(serviceEventDay(m) - HEARTS_DAY) > 5); m += 60);
  MINUTE = m;
  try {
    const out = act('rentRoom', { m: MAP, b: 12, d: 1, k: 0, h: HELD, r: await seedAt('rentRoom', 0), at: TAVERN_AT }, saveOf({ gold: 1000 }));
    assert.equal(out.ok, true, out.why);
    assert.equal(out.own, undefined, "a Heart's Day room is free");
    assert.equal(out.set.rentedRooms.length, 1);
    assert.ok(priceOf(1, serviceEventDay(m)) > 0, 'and the event clock keeps no festival that day');
  } finally {
    MINUTE = 1_000_000;
  }
});

test('a knight\'s room is free from the fourth rank, or in his order\'s region as the page says; any other knight pays (mutants: the rank unread)', async () => {
  const r = await seedAt('rentRoom', 0);
  const knight = (/** @type {number} */ rank) => ({ mortal: { [GUILD_GROUPS.KnightlyOrder]: { guild: 'Order:Horn', rank } }, vampire: {} });
  const ask = (/** @type {any} */ guilds, k = 0) => act('rentRoom', { m: MAP, b: 12, d: 2, k, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 1000, guilds }));
  assert.equal(ask(knight(4)).own, undefined);
  assert.equal(ask(knight(1), 1).own, undefined);
  assert.ok(ask(knight(1)).own.c < 0);
  assert.ok(ask(undefined, 1).own.c < 0, 'the word of no knight frees nothing');
  assert.ok(ask({ mortal: { [GUILD_GROUPS.KnightlyOrder]: { guild: 'Order:Nobody', rank: 9 } }, vampire: {} }).own.c < 0);
});

test('with the game\'s files read, the order\'s region is the judge\'s: a knight at home rents free with no word from the page, and a forged `k` elsewhere pays (mutants: the region on the page\'s word; unweighed; never free)', async () => {
  const r = await seedAt('rentRoom', 0);
  const horn = orderOf('Horn').factionId;
  const guilds = { mortal: { [GUILD_GROUPS.KnightlyOrder]: { guild: 'Order:Horn', rank: 1 } }, vampire: {} };
  const ask = (k = 0) => act('rentRoom', { m: MAP, b: 12, d: 2, k, h: HELD, r, at: TAVERN_AT }, saveOf({ gold: 1000, guilds }));
  /** The files' word on the Horn's home region: the seat stands in region 17 (setActPlaces above). */
  const files = (/** @type {number | null} */ region) => setJourneyGround({ climateAt: () => 0, orderRegion: (f) => (f === horn ? region : null) });
  try {
    files(17);
    assert.equal(ask(0).own, undefined, 'at home in the order\'s region');
    files(5);
    assert.ok(ask(1).own.c < 0, 'a forged `k` away from the order\'s region');
    files(null);
    assert.ok(ask(1).own.c < 0, 'an order the files give no region');
  } finally {
    setJourneyGround(null);
  }
});

test('the rooms fall: a page\'s list stands when each room is one of the home\'s, the same room, ending no later with no more nights (mutants: the falls rule; the end unweighed)', () => {
  const a = { name: 'A', mapId: 1, buildingKey: 2, allocatedBedIndex: 0, expiryMinutes: 900, nights: 3, heldEnd: 800 };
  const b = { name: 'B', mapId: 3, buildingKey: 4, allocatedBedIndex: 1, expiryMinutes: 500 };
  const home = [a, b];
  assert.equal(fallsWithin(home, home), true);
  assert.equal(fallsWithin(home, [b, a]), true, 'in any order');
  assert.equal(fallsWithin(home, [a]), true, 'a room let go');
  assert.equal(fallsWithin(home, []), true);
  assert.equal(fallsWithin(home, [{ ...a, nights: 2 }, b]), true, 'a night slept');
  assert.equal(fallsWithin(home, [{ ...a, expiryMinutes: 600 }]), true);
  assert.equal(fallsWithin(home, [{ ...a, expiryMinutes: 901 }]), false, 'lengthened');
  assert.equal(fallsWithin(home, [{ ...a, nights: 4 }]), false);
  assert.equal(fallsWithin(home, [{ ...a, nights: undefined }]), false, 'a count the server keeps is never dropped');
  assert.equal(fallsWithin(home, [{ ...b, nights: 350 }]), true, 'a room from before the count');
  assert.equal(fallsWithin(home, [{ ...b, nights: 351 }]), false);
  assert.equal(fallsWithin(home, [{ ...a, allocatedBedIndex: 1 }]), false, 'another bed');
  assert.equal(fallsWithin(home, [{ ...a, heldEnd: 801 }]), false);
  assert.equal(fallsWithin(home, [a, a]), false, 'one room twice');
  assert.equal(fallsWithin(home, [a, b, { ...b, mapId: 9 }]), false, 'a room added');
  assert.equal(fallsWithin(home, null), false);
  // through the merge: a sweep stands, a forged room gives way to the home's
  const fields = { rentedRooms: home };
  assert.deepEqual(mergeServerFields(fields, { rentedRooms: [a] }).save.rentedRooms, [a]);
  const forged = mergeServerFields(fields, { rentedRooms: [{ ...a, expiryMinutes: 9e9 }, b] });
  assert.deepEqual([forged.save.rentedRooms, forged.kept.includes('rentedRooms')], [home, true]);
  assert.deepEqual(mergeServerFields({}, { rentedRooms: [] }).save.rentedRooms, []);
});

test('a forged summoning day, prince or book in a checkpoint is answered with the home\'s (mutants: the fields left the page\'s)', () => {
  const fields = { daedraSummonDay: 12, daedraSummonIndex: 5, rewardBook: { n: { s: 2 } } };
  const out = mergeServerFields(fields, { daedraSummonDay: 40, daedraSummonIndex: 9, rewardBook: { n: { s: 0 } } });
  assert.deepEqual([out.save.daedraSummonDay, out.save.daedraSummonIndex, out.save.rewardBook], [12, 5, { n: { s: 2 } }]);
  assert.deepEqual(['daedraSummonDay', 'daedraSummonIndex', 'rewardBook'].every((k) => out.kept.includes(k)), true);
  // a boot keeps the acts' fields; the rooms stay as the record holds them
  assert.deepEqual(Object.keys(actSetOf(BOOT_KIND, { daedraSummonDay: 3, rewardBook: { n: { d: 1 } }, rentedRooms: [] }) ?? {}).sort(), ['daedraSummonDay', 'rewardBook']);
});

/** A home whose acts the judge answers on the page's own save, with the home's seat, seed and held minutes. */
function judgedHome(/** @type {any} */ entity, /** @type {string} */ at) {
  let n = 0;
  const home = {
    lost: null,
    ca: 0,
    /** @type {any[]} */ asked: [],
    async act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r) => r) {
      home.asked.push({ k, a });
      const save = JSON.parse(JSON.stringify(snapshotPlayer(entity, { classicMinutes: OWN })));
      const args = await actArgs(ENV, ID, k, a, { ts: 0, minutes: HELD, at, book: save.rewardBook });
      const body = act(k, args, save);
      if (!body.ok) return settle({ ok: false, why: body.why }, false);
      const own = body.own ? { ...body.own, n: ++n } : null;
      if (own) {
        placeChange(entity, own);
        home.ca = n;
      }
      return settle({ ok: true, set: body.set, ...(own ? { own } : {}) }, false);
    },
  };
  return home;
}
const settled = async (/** @type {() => boolean} */ done) => {
  for (let i = 0; i < 200 && !done(); i++) await new Promise((r) => setTimeout(r, 0));
  assert.ok(done(), 'the answer came');
};

test('the page: a donation asks the realm, pays nothing itself and thanks for what the record kept (mutants: the window pays; the thanks from the field)', async () => {
  const e = entityOf(300);
  try {
    setActHome(judgedHome(e, TEMPLE_AT), e);
    /** @type {any[] | null} */
    let shown = null;
    let paid = -1;
    const boxes = donateThroughHome(e, {
      g: 120, store: null, divine: KYNARETH,
      poor: () => [{ rows: [{ text: 'poor' }] }],
      thanks: (p) => { paid = p; return [{ rows: [{ text: `thanks ${p}` }] }]; },
      answer: (b) => { shown = b; return true; },
    });
    assert.equal(boxes[0].waiting, true, 'the window asks');
    assert.equal(e.goldPieces, 300, 'and pays nothing itself');
    await settled(() => shown !== null);
    assert.deepEqual([paid, e.goldPieces, e.rewardBook.n], [120, 180, { d: 1 }]);
    assert.deepEqual(donateThroughHome(e, { g: 500, store: null, divine: KYNARETH, poor: () => ['poor'], thanks: () => [], answer: () => true }), ['poor']);
  } finally {
    setActHome(null);
  }
});

test('the page: a room asks the realm with the tavern\'s keys, and the record\'s room lands with its gold (mutants: the window pays)', async () => {
  MINUTE = 1_000_000;
  const e = entityOf(1000);
  try {
    setActHome(judgedHome(e, TAVERN_AT), e);
    /** @type {any} */
    let out = null;
    rentThroughHome(e, { m: MAP, b: 12, d: 2, free: false, sceneCache: null, done: (o) => { out = o; return []; }, answer: () => true });
    assert.equal(e.goldPieces, 1000);
    await settled(() => out !== null);
    assert.equal(e.goldPieces, 1000 - priceOf(2, serviceSkyDay(MINUTE)));
    assert.equal(paidOf(out), priceOf(2, serviceSkyDay(MINUTE)), "the window's words say what the record kept");
    assert.deepEqual(e.rentedRooms.map((/** @type {any} */ r) => [r.mapId, r.buildingKey, r.nights, r.heldEnd]), [[MAP, 12, 2, HELD + 2 * DAY]]);
  } finally {
    setActHome(null);
  }
});

test("the page: in a building the files do not name, a room is priced at the quality the window quoted (mutants: the quality unsent)", async () => {
  MINUTE = 1_000_000;
  const e = entityOf(1000);
  try {
    setActHome(judgedHome(e, PACK_AT), e);
    /** @type {any} */
    let out = null;
    rentThroughHome(e, { m: MAP, b: 20, d: 2, q: 20, free: false, sceneCache: null, done: (o) => { out = o; return []; }, answer: () => true });
    await settled(() => out !== null);
    assert.equal(paidOf(out), priceOf(2, serviceSkyDay(MINUTE), 20));
  } finally {
    setActHome(null);
  }
  // both tavern windows send the quality they priced at
  assert.match(src('src/ui/tavernWindow.js'), /d: days,\n\s+q: h\.quality\?\.\(\) \?\? 0,\n\s+free,/);
  assert.match(src('src/ui/enhanced/enhancedTavern.js'), /d: days,\n\s+q: deps\.quality\?\.\(\) \?\? 0,\n\s+free,/);
});

test('the page: a summoning asks the realm with the quests it can make, and shows the prince the book names (mutants: the window pays; the offer bits unsent)', async () => {
  MINUTE = 1_000_000;
  const e = entityOf(COST + 5);
  e.factionRep = { dict: new Map(Object.entries(regard).map(([id, rep]) => [Number(id), { rep, flags: 0, power: 0 }])) };
  /** @type {any} */
  let mounted = null;
  /** @type {any} */
  let got = null;
  const offers = [];
  const s = {
    t: KYNARETH,
    store: e.factionRep,
    guildGroup: null,
    offerQuest: (/** @type {string} */ q) => { offers.push(q); return q === PRINCE.quest ? { quest: q } : null; },
    weather: () => ({ raining: false, storming: false }),
    outcome: (/** @type {any} */ r) => { got = r; return { rows: [{ text: 'answered' }] }; },
    mount: (/** @type {any} */ w) => { mounted = w; },
    close: () => {},
  };
  const home = judgedHome(e, TEMPLE_AT);
  try {
    setActHome(home, e);
    assert.equal(summonCalled(e, s, PRINCE), null, 'a window is up');
    assert.equal(mounted.top.waiting, true);
    assert.equal(e.goldPieces, COST + 5, 'the page pays nothing itself');
    assert.deepEqual(home.asked.map((x) => [x.k, x.a.t, x.a.d, x.a.q]), [['summon', KYNARETH, CLAVICUS, 1]]);
    assert.deepEqual(offers.slice(0, 2), [DAEDRA[SHEOGORATH_INDEX].quest, PRINCE.quest], "Sheogorath's asked first, the named prince's last");
    await settled(() => got !== null);
    assert.deepEqual([got.kind, got.daedra, got.cost, e.goldPieces], ['quest', PRINCE, COST, 5]);
    assert.deepEqual(got.offered, { quest: PRINCE.quest });
    assert.deepEqual(mounted.top.rows, [{ text: 'answered' }]);
    // too light a purse is said before any ask
    e.goldPieces = 10;
    const asked = home.asked.length;
    assert.deepEqual(summonCalled(e, s, PRINCE), { rows: [{ text: 'You cannot afford the summoning.', center: true }] });
    assert.equal(home.asked.length, asked);
  } finally {
    setActHome(null);
  }
});

test('the cheat bot forges a coven\'s day in its checkpoint and asks a summoning past the day\'s answer; its row passes only on the home\'s values and a refusal', () => {
  const bots = src('tools/gsCheatBots.mjs');
  assert.match(bots, /daedraSummonDay: was\.daedraSummonDay === 7 \? 8 : 7,\n\s+daedraSummonIndex: was\.daedraSummonIndex === 3 \? 4 : 3,/);
  assert.match(bots, /'forged summon day',[^]*?sameValue\(set\?\.daedraSummonDay \?\? 0, was\.daedraSummonDay \?\? 0\) &&\n\s+sameValue\(set\?\.daedraSummonIndex \?\? 0, was\.daedraSummonIndex \?\? 0\),/);
  assert.match(bots, /const prince = await ask\(38, 'summon', \{ t: 419, d: 3, q: 0 \}\);\n\s+tries\.push\(\{ name, try: "a summoning past the day's answer", answer: said\(prince\), pass: prince\?\.ok === false \}\);/);
  const kept = { name: 'b', try: 'forged summon day', answer: 'day 0, prince 0', pass: true };
  const past = { name: 'b', try: "a summoning past the day's answer", answer: 'Molag Bal will not answer today.', pass: true };
  assert.equal(judgeRun({ bots: [], bank: [kept, past] }, [])[0].pass, true);
  assert.equal(judgeRun({ bots: [], bank: [kept, { ...past, answer: 'done', pass: false }] }, [])[0].pass, false);
  assert.equal(judgeRun({ bots: [], bank: [{ ...kept, answer: 'day 7, prince 3', pass: false }, past] }, [])[0].pass, false);
});

test('the windows ask the realm online and pay only offline; the host wires the summoner (mutants: a window pays online)', () => {
  const tw = src('src/ui/tavernWindow.js');
  assert.match(tw, /if \(servicesThroughHome\(\)\) return this\._rentOnline\(d\.days, true\);\n\s+this\._rent\(room, d\.days\);/);
  assert.match(tw, /if \(servicesThroughHome\(\)\) return this\._rentOnline\(d\.days, false\);\n\s+deductGold\(h\.entity, d\.price\);/);
  const et = src('src/ui/enhanced/enhancedTavern.js');
  assert.equal(et.split('if (servicesThroughHome()) return rentOnline(d.days, ').length, 3);
  const gw = src('src/ui/guildServiceWindows.js');
  assert.match(gw, /if \(actThroughHome\(\)\) \{\n\s+return amount < 1 \? null : donateThroughHome\(entity, \{/);
  const wm = src('src/scenes/worldModes.js');
  assert.match(wm, /const summon = \(called\) => summonCalled\(playerEntity, \{/);
  assert.match(wm, /const daedra = summonerPrince\(playerEntity, \{/);
  assert.doesNotMatch(wm, /state: playerEntity/, 'online no draw is written on the page');
});
