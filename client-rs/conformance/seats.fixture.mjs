// Guild seats, forts, the crown castle, housing and fishing (crates/dfo-seats): each law over a spread of inputs, the
// Bay's and past it, written as [name, args, answer] cases to fixtures/seats/<part>.json for the Rust tests. Numbers
// JSON cannot carry (NaN, the infinities, -0) are tagged ("#num:NaN").
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as fort from '../../src/net/fortLaw.js';
import * as castle from '../../src/net/castleLaw.js';
import { CASTLE_MAP_IDS } from '../../src/net/instanceRoom.js';
import * as gift from '../../src/net/seatGiftLaw.js';
import * as house from '../../src/net/houseLaw.js';
import * as home from '../../src/net/homeLaw.js';
import * as listing from '../../src/net/homeListingLaw.js';
import * as vote from '../../src/net/homeVoteLaw.js';
import * as seat from '../../src/net/townSeatLaw.js';
import { marksText } from '../../src/net/marksLaw.js';
import * as edicts from '../../src/systems/seatEdicts.js';
import * as rent from '../../src/systems/homeRent.js';
import * as homeWords from '../../src/systems/homeWords.js';
import { homeSceneName } from '../../src/net/homeScene.js';
import * as book from '../../src/net/townSeatBook.js';
import { createSeatClock } from '../../src/net/seatLive.js';
import { createFishAct } from '../../src/systems/fishAct.js';
import * as prof from '../../src/net/professionLaw.js';
import { FISH_KEY, PEARL } from '../../src/net/professionLaw.js';
import { castAt, bearingWord, castOverWater, NET_WHERE_WORDS, fishPlan, haulId, haulLine } from '../../src/scenes/fishHost.js';
import { materialCountLabel } from '../../src/systems/professions/profItems.js';
import { goodsWhere } from '../../src/net/bagLaw.js';
import { isNight } from '../../src/world/worldClock.js';

let asked = [];
let said = [];
const OUT = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'seats');
const tag = (_k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? `#num:${Object.is(v, -0) ? '-0' : String(v)}` : v;
function part(file, fill) {
  const cases = [];
  const add = (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]);
  fill(add);
  mkdirSync(OUT, { recursive: true });
  writeFileSync(join(OUT, file), JSON.stringify(cases, tag));
  console.log(`seats: ${file} ${cases.length} cases`);
}

const NUMS = [0, -0, 1, 2, 3, 4, 0.5, 1.5, -1, -3, 7, 20, 64, 65, 100, 2047, 2048, 5000, 99999, 2 ** 53, NaN, Infinity, -Infinity];
const TIERS = [0, 1, 2, 3, 4, -1, 1.5, NaN];
const WORKS = fort.FORT_WORKS.map((w) => w.id).concat(['nothing', '']);
// regions: the Bay's crowns and lands, a March, a Free Land, and every region past the Bay (62..70), and out of range
const REGIONS = [0, 5, 9, 16, 17, 19, 20, 21, 22, 23, 26, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, -1, 1.5];

const G = {
  sh: { id: 'g-sh', name: 'The Silver Hand', tag: 'SH', heraldry: { field: 'azure', border: 'gold', device: null } },
  eo: { id: 'g-eo', name: 'Ebon Oath', tag: 'EO', heraldry: { field: 'crimson', border: 'argent', device: 'wolf' } },
  ic: { id: 'g-ic', name: 'the Iron Circle', tag: 'IC' },
  uni: { id: 'g-u', name: 'Ünïcode Guild', tag: 'ÜG' },
};
const NOW = Date.UTC(2026, 10, 18, 12, 0, 0);
const WEEK = seat.seatWeekOf(NOW);
const siegeAt = seat.siegeStartMs(WEEK, 3, 20);
// dressed seats: a palace, a held crown, a crown past the Bay, a March, a Free Land, a holding, a contested one
const SEATS = [
  { key: 101, name: 'Anticlere', region: 23, tier: 'palace', pixel: [400, 300] },
  {
    key: 102,
    name: 'Wayrest',
    region: 23,
    tier: 'crown',
    pixel: [500, 200],
    holder: { guild: G.eo, standing: 85, was: 70, since: WEEK - 3, tithe: 5, edict: 'curfew' },
    battle: { kind: 'siege', startsAt: siegeAt / 1000, endsAt: siegeAt / 1000 + 3600, state: 'placed', guild: G.ic, against: G.eo },
    forts: { walls: 2, market: 1, harbour: 1, forge: 2, workshop: 1 },
  },
  {
    key: 3405,
    name: 'Solitude',
    region: 64,
    tier: 'crown',
    pixel: [-1200, 40000],
    holder: { guild: G.sh, standing: 15, since: WEEK - 1, tithe: 8, edict: 'festival' },
  },
  { key: 103, name: 'Glenpoint', region: 21, tier: 'palace', pixel: [100, 100], holder: { guild: G.ic, standing: 50, edict: 'market-day' } },
  { key: 104, name: 'Orsinium', region: 26, tier: 'palace', pixel: [50, 60], holder: { guild: G.uni, standing: 0, edict: 'bounty' } },
  {
    key: 105,
    name: 'Kirkbeth',
    region: 23,
    tier: 'palace',
    pixel: [410, 310],
    charter: 102,
    charterSeat: { key: 102, name: 'Wayrest', region: 23, tier: 'crown', holder: { guild: G.eo, standing: 85, edict: 'levy' } },
  },
  {
    key: 106,
    name: 'Mournhold',
    region: 65,
    tier: 'crown',
    pixel: [90000, 50000],
    battle: { kind: 'tourney', startsAt: siegeAt / 1000, state: 'placed', guild: G.sh, against: G.eo },
  },
  { key: 107, name: 'Imperial City', region: 70, tier: 'crown', pixel: [60000, 60000], holder: { guild: G.eo, standing: 79 } },
  {},
];

part('law.json', (add) => {
  for (const id of WORKS) {
    add('fortWork', [id], fort.fortWork(id)?.name ?? null);
    add('fortMaxTier', [id], fort.fortMaxTier(id));
    for (const t of TIERS) {
      add('fortTierRow', [id, t], fort.fortTierRow(id, t));
      for (const builder of [false, true]) add('fortNeeds', [id, t, builder], fort.fortNeeds(id, t, { builder }));
      add('fortEffectWords', [id, t], fort.FORT_EFFECT_WORDS[id] ? fort.FORT_EFFECT_WORDS[id](t) : null);
    }
    for (const tier of ['palace', 'crown', null])
      for (const coastal of [false, true])
        for (const walls of [0, 2, 3, 5]) add('fortMayRaise', [id, tier, coastal, walls], fort.fortMayRaise(id, { tier, coastal, walls }));
  }
  for (const k of [...fort.FORT_MATERIALS, 'stone:rough', 'work:ram', '']) add('fortMaterialOk', [k], fort.fortMaterialOk(k));
  for (const last of [0, 1789344000, NaN, Infinity, -5])
    for (const t of TIERS) for (const sw of [false, true]) add('fortStandsAt', [last, t, sw], fort.fortStandsAt(last, t, { siegewright: sw }));
  const needs = [['stone:cut', 320], ['metal:iron', 200], ['wood:oak', 10]];
  for (const held of [{}, { 'stone:cut': 100 }, { 'stone:cut': 999, 'metal:iron': 200, 'wood:oak': 10 }, { 'metal:iron': -50 }])
    add('fortWanting', [needs, Object.entries(held)], [fort.fortWanting(needs, held), fort.fortMet(needs, held)]);
  for (const t of NUMS) {
    add('fortDropped', [t], fort.fortDropped(t));
    add('gatehouseVitality', [t], fort.gatehouseVitality(t));
    add('watchtowerShare', [t], fort.watchtowerShare(t));
    add('barracksGuards', [t], fort.barracksGuards(t) ?? null);
    add('marketHallListings', [10, t], fort.marketHallListings(10, t));
    add('marketHallTitheCap', [10, t], fort.marketHallTitheCap(10, t));
    add('shrineGateInfluence', [t], [fort.shrineStanding(t), fort.shrineGateInfluence(t)]);
    add('harbourPort', [t], fort.harbourPort(t));
    add('revoltDue', [t], fort.revoltDue(t));
    add('defendersWaveMs', [20000, t], fort.defendersWaveMs(20000, t));
    add('defendersWaveMs', [6000, t], fort.defendersWaveMs(6000, t));
  }
  const forts = [['walls', 3], ['gatehouse', 2], ['market', 1.7], ['forge', NaN]];
  for (const fortifier of [false, true])
    add('fortsAfterCapture', [forts, fortifier], Object.entries(fort.fortsAfterCapture(Object.fromEntries(forts), { fortifier })));
  add('fortsAfterSeason', [forts], Object.entries(fort.fortsAfterSeason(Object.fromEntries(forts))));
  for (const sw of [false, true]) add('ramVitality', [sw], fort.ramVitality(sw));
  const standings = [['g-a', 400], ['g-b', 1000], ['g-holder', 9000], ['g-c', 250], ['g-0', 1000]];
  for (const defence of [1000, 2000, 0, NaN])
    for (const t of [0, 1, 2, 3])
      add(
        'towersSee',
        [standings, 'g-holder', defence, t],
        fort.towersSee(
          standings.map(([guild, influence]) => ({ guild, influence })),
          { holder: 'g-holder', defence, t },
        ),
      );
  for (const share of [0.25, 0.5, 0.1]) add('towersText', ['Anticlere', 'the Iron Circle <IC>', share], fort.towersText('Anticlere', 'the Iron Circle <IC>', share));
  const sforts = [['forge', 2], ['workshop', 1], ['apothecary', 3]];
  for (const p of ['smithing', 'carpentry', 'masonry', 'alchemy', 'fishing', ''])
    for (const g of ['g-sh', 'g-x', null, '']) {
      add('stationSteps', [p, sforts], fort.stationSteps(p, Object.fromEntries(sforts)));
      add('hallStepsFor', [{ key: 7, holder: 'g-sh', forts: sforts }, g, p], fort.hallStepsFor({ key: 7, holder: { guild: { id: 'g-sh' } }, forts: Object.fromEntries(sforts) }, g, p));
      add('harbourPortFor', ['g-sh', 1, g], fort.harbourPortFor({ holder: { guild: { id: 'g-sh' } }, forts: { harbour: 1 } }, g));
      add('harbourPortFor', ['g-sh', 0, g], fort.harbourPortFor({ holder: { guild: { id: 'g-sh' } }, forts: { harbour: 0 } }, g));
    }
  // a sea one pixel east of (10, 10), and past the Bay at negative pixels
  const water = (x, y) => x === 11 && y === 10;
  for (const [px, py] of [[10, 10], [12, 10], [13, 10], [9, 9], [-500, -7], [NaN, 0]])
    for (const port of [false, true]) {
      add('coastalAt', [px, py, port], fort.coastalAt(px, py, water, port));
      add('seaBears', [px, py], fort.seaBears(px, py, water));
    }
  const camp = [['work:ram', 2], ['stone:cut', 5.7], ['metal:iron', 0], ['work:ram', -1], ['wood:oak', NaN]];
  for (const won of [false, true]) for (const gated of [false, true]) add('campSpent', [camp, won, gated], fort.campSpent(camp, { won, gated }));
  const rows = [
    { tier: 0 },
    { tier: 1 },
    { tier: 2, building: 3, standsAt: 1789344000 },
    { tier: 1, building: 2, needs: [['stone:cut', 1320], ['metal:iron', 200]], held: [['stone:cut', 20], ['metal:iron', 500]] },
    { tier: 0, building: 1, needs: [['stone:cut', 5]], held: [['stone:cut', 5]] },
    { tier: NaN },
  ];
  for (const id of WORKS)
    for (const w of rows)
      for (const st of [null, 'crown'])
        add('fortWorkLine', [id, w, st], fort.fortWorkLine(id, w, { nameOf: (k, n) => `${k}x${n}`, whenOf: (ms) => `at ${ms}`, seatTier: st }));

  // the crown castle
  for (const rank of [0, 1, 2, -1]) for (const p of ['buy', 'sell', 'enter', 'nope']) add('castleMay', [rank, p], castle.castleMay(rank, p));
  for (const r of REGIONS) add('castleRegion', [r], [castle.castleRegionOk(r), castle.castleCityOf(r)]);
  add('castleRegions', [], castle.CASTLE_REGIONS);
  for (const k of [...CASTLE_MAP_IDS, 0, 1, (0x341 << 20) | 0x80000, ((0x341 << 20) | 0x80000) + 7]) add('castleKeyOk', [k], castle.castleKeyOk(k));
  for (const paid of NUMS) add('castleRefund', [paid], [castle.castleSaleRefund(paid), castle.castleLostRefund(paid)]);
  const ids = CASTLE_MAP_IDS;
  const holds = [
    { key: ids[ids.length - 1], region: 70, tier: 'crown' },
    { key: ids[0], region: 17, tier: 'crown' },
    { key: ids[1], region: 23, tier: 'palace' },
    { key: 5, region: 20, tier: 'crown' },
    { key: ids[3], region: 64, tier: 'crown' },
  ];
  for (const kept of [[], [70], [17, 64]]) add('castleOffers', [holds, kept], castle.castleOffers(holds, kept));

  // the seat's gifts
  for (const n of NUMS) add('giftUnitsOk', [n], gift.giftUnitsOk(n));
  for (const place of ['stockpile', 'camp', 'x']) {
    for (const k of ['stone:cut', 'work:ram', 'gold']) add('giftMaterialOk', [k, place], gift.giftMaterialOk(k, place));
    add('giftMaterials', [place], gift.giftMaterials(place));
    const stores = { 'stone:cut': 4999.5, 'work:ram': 2, 'metal:iron': -5 };
    const bag = { 'stone:cut': 3, 'wood:oak': 7, 'metal:iron': 'x' };
    add('giftChoices', [place, Object.entries(stores), Object.entries(bag)], gift.giftChoices(place, (k) => stores[k], (k) => bag[k]));
  }

  // houses
  const names = ['Valenor', '', ' Pad', 'Pad ', 'a'.repeat(24), 'a'.repeat(25), 'Ölmar', "O'Neil", 'Two  Spaces', 'Dash-Name', 7, null, 'x☠'];
  for (const n of names) add('houseNameOk', [n], [house.houseNameOk(n), house.houseGivenOk(n)]);
  for (const c of [
    { hn: 'Valenor', hc: 'Ash' },
    { hn: 'Valenor' },
    { hn: 'Valenor', hc: '' },
    { hc: 'Ash' },
    {},
    { hn: 'Valenor', hc: 'Ash', hb: 1, hg: 2 },
    { hn: 'Valenor', hb: true },
    { hn: 'Valenor', hg: 1 },
    { hn: 'Valenor', hg: 21 },
    { hn: 'Valenor', hg: 2.5 },
    null,
    'x',
  ])
    add('houseClaimOk', [c], house.houseClaimOk(c));
  for (const n of [0, 1, 4, 9, 14, 19, 20, 21, 40, 3999, -1, 2.5, NaN]) add('romanOf', [n], house.romanOf(n));
  for (const h of [
    { hn: 'Valenor', hc: 'Ash', hg: 2 },
    { hn: 'of Sentinel', hc: 'Ash', hg: 3 },
    { hn: 'OF Sentinel' },
    { hn: 'Övenor', hc: 'Ash', hg: 2, hb: 1 },
    { hn: 'Valenor', hb: 1 },
    { hn: 'Ö', hc: 'X', hg: 14 },
    { hn: '', hc: 'X' },
    null,
  ])
    add('houseLine', [h], house.houseLine(h));
  const rec = {
    surname: ' Valenor ',
    model: 'bloodline',
    people: [
      { id: 1, given: 'Ash' },
      { id: 2, given: 'Ash', kind: 'spouse' },
      { id: 3, given: 'Ash ' },
      { id: 4, given: 'Bo' },
      { id: 5, given: '' },
      { id: 6, given: 'x'.repeat(30) },
      null,
    ],
  };
  for (const pid of [1, 2, 3, 4, 5, 6, 7, '1']) add('houseOfRecord', [rec, pid], house.houseOfRecord(rec, pid));
  add('houseOfRecord', [{ surname: 'of Sentinel', people: [{ id: 1, given: 'Ash' }] }, 1], house.houseOfRecord({ surname: 'of Sentinel', people: [{ id: 1, given: 'Ash' }] }, 1));
  add('houseOfRecord', [{ surname: '', people: [{ id: 1 }] }, 1], house.houseOfRecord({ surname: '', people: [{ id: 1 }] }, 1));
  add('houseOfRecord', [null, 'p1'], house.houseOfRecord(null, 'p1'));

  // homes
  for (const b of [0, 1, 4, 16, 63, 64, 65, NaN, -2, 1.5]) {
    add('homeTownFactor', [b], home.homeTownFactor(b));
    for (const fp of [0, 10, 33.3, 120, 800, 5000, NaN]) add('homeOnlinePrice', [fp, b], home.homeOnlinePrice(fp, b));
  }
  for (const g of [0, 10, 33.333, 2000, 2001, NaN, -1])
    for (const tb of [4, 64])
      for (const price of [5000, 10000, 12000, 250000, 5050]) add('homeGroundOk', [g, tb, price], home.homeGroundOk(g, tb, price));
  for (const g of [0, 33.333, 33.35, 12.05, -1.25, NaN]) add('homeGroundKept', [g], home.homeGroundKept(g));
  for (const v of [...NUMS, 0xffffffff, 0x100000000, 1 << 24, (1 << 24) + 1]) {
    add('homeIds', [v], [home.homeMapIdOk(v), home.homeBuildingKeyOk(v), home.homeRegionOk(v), home.homePriceOk(v)]);
    add('homeSaleRefund', [v], home.homeSaleRefund(v));
    for (const r of [1, 2, 7, 30, 31, 0]) add('rentCost', [v, r], [home.rentCost(v, r), home.rentRoomOk(v), home.rentPriceOk(v), home.rentDaysOk(v)]);
  }
  for (const e of ['private', 'party', 'public', 'guild', 'Public', '']) add('homeEntryOk', [e], home.homeEntryOk(e));
  const houses = {
    23: { homes: [{ mapId: 12345, buildingKey: 66049, location: 'Wayrest', bought: 1 }] },
    64: { homes: [{ mapId: 0x80001234, buildingKey: 513, layout: 'beautiful-cities@1.2' }] },
    70: { homes: 'junk' },
    x: { homes: [] },
  };
  for (const r of [23, 64, 70, 5]) add('regionDeedsOf', [houses, r], home.regionDeedsOf(houses, r));
  add('deedsOfHouses', [houses], home.deedsOfHouses(houses));
  add('deedsOfHouses', [null], home.deedsOfHouses(null));
  for (const [r, m, k] of [[23, 12345, 66049], [64, 0x80001234, 513], [64, 0x80001234 - 2 ** 32, 513], [23, 12345, 1]])
    add('homeDeedOf', [houses, r, m, k], home.homeDeedOf(houses, r, m, k));
  for (const [save, r, m, k, loc, lay] of [
    [{}, 23, 12345, 66049, 'Wayrest', null],
    [{ houses: structuredClone(houses) }, 23, 12345, 66049, 'Wayrest', null],
    [{ houses: { 64: { homes: [{}, {}, {}] } } }, 64, 7, 9, 'Solitude', null],
    [{}, 71, 7, 9, '', null],
    [{}, 66, 7, 9, 'x'.repeat(80), 'beautiful-villages@2'],
    [{}, 66, 7, 9, 5, 'bad layout!'],
    [null, 1, 1, 1, '', null],
  ]) {
    const s = structuredClone(save);
    const err = home.deedIntoSave(s, r, { mapId: m, buildingKey: k, location: loc, layout: lay });
    add('deedIntoSave', [save, r, m, k, loc, lay], [err, s]);
  }
  const doors = [
    null,
    { hall: true, member: true, entry: 'private' },
    { hall: true, member: false, entry: 'public' },
    { hall: true, member: false, entry: 'guild' },
    { mine: true, entry: 'private' },
    { entry: 'private', tenant: 2000 },
    { entry: 'private', tenant: 500 },
    { entry: 'public' },
    { entry: 'party', owner: 'Ash Valenor' },
    { entry: 'guild', guildmate: true },
    { entry: 'guild', guildmate: false },
  ];
  for (const d of doors)
    for (const party of [[], ['ash valenor'], ['Someone']]) add('homeMayEnter', [d, party, 1000], home.homeMayEnter(d, { partyNames: party, nowS: 1000 }));
  for (const l of [null, 'beautiful-villages@1.0', 'beautiful-cities@2+beautiful-villages@1', 'x@1', 'beautiful-villages', '', 5, 'beautiful-villages@1.0 '])
    for (const m of [null, 'beautiful-villages@1.0', 'beautiful-villages@1.1'])
      add('homeLayout', [l, m], [home.homeLayoutOk(l), home.homeLayoutsMatch(l, m)]);
  for (const [m, k] of [[home.HOME_ARENA_MAP_ID, 0x040300], [home.HOME_ARENA_MAP_ID, 0x040301], [home.HOME_ARENA_MAP_ID, 0x050300], [5, 0x040300], [home.HOME_ARENA_MAP_ID, 1 << 24]])
    add('homeInArenaCell', [m, k], home.homeInArenaCell(m, k));
  for (const a of ['[1,2,3]', '[1.5,-2,3e2]', 'null', '[1,2]', 'x', '', null, [1, 2, 3], '[1,2,"3"]', '[1e400,0,0]'])
    add('rentAnchorOf', [a], home.rentAnchorOf(a));
  for (const [now, until, days] of [[1000, 0, 1], [1000, 5000, 3], [1000, 500, 7], [1000, 5000, 31], [1000, 5000, 0], [NaN, 1, 1]]) {
    add('rentUntil', [now, until, days], home.rentUntil(now, until, days));
    add('rentDaysLeft', [until, now], home.rentDaysLeft(until, now));
  }
  for (const look of [
    null,
    {},
    { walls: { set: 0, climate: 'temperate' } },
    { roof: { climate: 'desert', record: 3 }, walls: { set: 1, climate: 'swamp' } },
    { door: { climate: 'mountain', record: 3 } },
    { door: { climate: 'mountain', record: 4 }, windows: null },
    { chimney: {} },
    '{"walls":{"set":0,"climate":"desert"}}',
    'not json',
    [1],
    { walls: 5 },
  ]) {
    add('homeLookOf', [look], home.homeLookOf(look));
    add('homeLookSig', [look], home.homeLookSig(look));
  }

  // listings
  const lrows = [
    { map: 12345, key: 66049, sale: false },
    { map: 12345, cell: [2, 3], price: 9000 },
    { map: 99, key: 513, price: 12000 },
    { map: 99, key: 513, cell: [0, 0], sale: false },
    { map: 99, cell: [8, 0], sale: false },
    { map: 99 },
    { map: 0, key: 1, sale: false },
    { map: 99, key: 513, sale: true },
    'row',
  ];
  for (const r of lrows) add('homeListingProblems', [r], listing.homeListingProblems(r));
  add('homeListingsOf', [{ listings: lrows }], listing.homeListingsOf({ listings: lrows }));
  add('homeListings', [], listing.HOME_LISTINGS);
  const good = listing.homeListingsOf({ listings: lrows });
  for (const k of [66049, 0x020300, 0x020301, 513, 1 << 24, 0]) add('homeKeyCell', [k], listing.homeKeyCell(k));
  for (const [m, k] of [[12345, 66049], [12345, 0x020301], [99, 513], [99, 7], [12345 - 2 ** 32, 66049]])
    for (const lay of [null, 'beautiful-villages@1']) {
      add('homeListingOf', [m, k, good, lay], listing.homeListingOf(m, k, good, lay));
      add('homeListedOff', [m, k, good, lay], listing.homeListedOff(m, k, good, lay));
      add('homeListedPrice', [m, k, 7777, good, lay], listing.homeListedPrice(m, k, 7777, good, lay));
      for (const [price, ground] of [[9000, 20], [5000, 200], [100000, 40]])
        add('homeGroundPrice', [m, k, price, ground, 16, listing.HOME_LISTINGS, lay], listing.homeGroundPrice(m, k, price, ground, 16, lay));
    }
  const bundles = { 12345: { w: 4, h: 4 }, 99: { w: 1, h: 1 }, 7: null };
  add(
    'homeListingsUnplaced',
    [good.concat([{ map: 7, key: 513 }, { map: 8, key: 513 }]), Object.entries(bundles)],
    listing.homeListingsUnplaced(good.concat([{ map: 7, key: 513 }, { map: 8, key: 513 }]), (m) =>
      m in bundles ? (bundles[m] ? { exterior: bundles[m] } : null) : undefined,
    ),
  );

  // votes
  for (const v of [-1, 0, 1, 2, -0, 0.5, '1', null]) add('homeVote', [v], [vote.homeVoteOk(v), vote.homeMyVoteOf(v)]);
  for (const o of ['Ash', '', 'x'.repeat(64), 'x'.repeat(65), 5]) add('homeVoteOwnerOk', [o], vote.homeVoteOwnerOk(o));
  for (const s of [-6, -5, -4, 0, 3, 2 ** 53, 1.5, null, '3', -0])
    for (const mine of [-1, 0, 1]) {
      add('homeScore', [s, mine], [vote.homeScoreOf(s), vote.homeShunned(s), vote.homeScoreText(s), vote.homeVotesLine(s, mine), vote.homeVotedLine(mine, s)]);
      add('homeShunnedInsiderLine', [s, mine === 1], vote.homeShunnedInsiderLine(s, mine === 1));
      for (const who of [{ mine: true }, { member: true }, { insider: true }, {}])
        add('homeDecorShown', [{ ...who, score: s }], vote.homeDecorShown({ ...who, score: s }));
    }
  add('homeDecorShown', [null], vote.homeDecorShown(null));
  for (const e of ['homes-need-account', 'no-home', 'other']) add('homeVoteRefusalLine', [e], vote.homeVoteRefusalLine(e));
  for (const st of ['vendor', 'bed', null]) add('decorStaysShunned', [{ station: st }], vote.decorStaysShunned({ station: st }));
});

part('seat.json', (add) => {
  for (const r of REGIONS) {
    add('seatRegion', [r], [seat.seatRegionOk(r), seat.CROWN_SEAT_REGIONS[r] ?? null]);
    add('seatPlainBanner', [{ region: r }], seat.seatPlainBanner({ region: r }));
  }
  for (const v of ['off', 'dev', 'on', 'ON', null]) add('seatsSwitchOf', [v], seat.seatsSwitchOf(v));
  for (const k of [0, 1, 0xffffffff, 0x100000000, -1, 1.5]) add('seatKeyOk', [k], seat.seatKeyOk(k));
  const reports = [
    ...SEATS.slice(0, 4).map(({ key, name, region, tier, pixel }) => ({ key, name, region, tier, pixel })),
    { key: 9, name: 'Wayrest', region: 17, tier: 'crown', pixel: [1, 2] },
    { key: 9, name: ' Bad', region: 17, tier: 'palace', pixel: [1, 2] },
    { key: 9, name: 'Ok', region: 71, tier: 'palace', pixel: [1, 2] },
    { key: 9, name: 'Ok', region: 3, tier: 'palace', pixel: [1.5, 2] },
    { key: 9, name: 'Ok', region: 3, tier: 'palace', pixel: [1, 2, 3] },
    null,
  ];
  for (const r of reports) {
    const s = seat.seatReportOf(r);
    add('seatReportOf', [r], s);
    if (s) {
      const text = seat.seatReportText(s);
      add('seatReportText', [s], text);
      add('parseSeatReport', [text], seat.parseSeatReport(text));
      add('parseSeatReport', [text.replace('[', '[ ')], seat.parseSeatReport(text.replace('[', '[ ')));
    }
  }
  for (const g of Object.values(G)) add('guildWords', [g], seat.guildWords(g));
  for (const s of SEATS.slice(0, 8)) {
    const nowCases = [NOW, siegeAt + 7200 * 1000];
    add('charterName', [s], seat.charterName(s));
    add('holdingWords', [s, false], seat.holdingWords(s));
    add('holdingWords', [s, true], seat.holdingWords(s, true));
    add('holdingTabLine', [s], seat.holdingTabLine(s));
    for (const n of nowCases) {
      add('seatArrivalLine', [s, null, false, n], seat.seatArrivalLine(s, undefined, n));
      add('seatArrivalLine', [s, G.ic, true, n], seat.seatArrivalLine(s, G.ic, n));
      add('seatArrivalLine', [s, null, true, n], seat.seatArrivalLine(s, null, n));
      add('seatTipOf', [s, n], seat.seatTipOf(s, n));
    }
    add('seatInfoLine', [s, s.holder?.guild ?? null], seat.seatInfoLine(s, s.holder?.guild ?? null));
    add('seatMapMark', [s], seat.seatMapMark(s));
    add('seatBannerOf', [s], seat.seatBannerOf(s));
    add('seatNoStandingsLine', [s], seat.seatNoStandingsLine(s));
    add('seatHolderLine', [s.holder ?? null], seat.seatHolderLine(s.holder ?? null));
    add('seatBattleLine', [s.battle ?? null], seat.seatBattleLine(s.battle ?? null));
    add('standingTrend', [s.holder ?? null], [seat.standingTrend(s.holder ?? null), seat.standingTrendWords(seat.standingTrend(s.holder ?? null))]);
    for (const d of [null, 0, 1234.5]) add('seatClaimLine', [s, d], seat.seatClaimLine(s, d));
    for (const g of ['g-eo', 'g-sh', 'g-ic', null]) {
      add('seatShopFactor', [s, g], seat.seatShopFactor(s, g));
      add('seatHallOf', [s, g], seat.seatHallOf(s, g));
    }
    add('seatHoldingLines', [s, s.holder ?? null], seat.seatHoldingLines(s, s.holder ?? null));
    add('seatRuleLine', [s, s.holder ?? null], seat.seatRuleLine(s, s.holder ?? null) ?? null);
    add('seatArrivalNews', [s], seat.seatArrivalNews(s));
    add('festivalRules', [s], seat.festivalRules(s));
    add('seatTitheCap', [s], seat.seatTitheCap(s));
    add('hallOfRecordsTitle', [s], seat.hallOfRecordsTitle(s));
    for (const act of ['pledge', 'move', 'drop', 'full', 'x']) {
        const w = seat.SEAT_PLEDGE_WORDS[act];
        add('seatPledgeWords', [act, s], typeof w === 'function' ? w(s) : (w ?? null));
      }
  }
  add('hallOfRecordsTitle', [null], seat.hallOfRecordsTitle(null));
  add('charterName', [null], seat.charterName(null));
  for (const ms of [NOW, seat.SEAT_WEEK0_MS, seat.SEAT_WEEK0_MS - 1, siegeAt, NOW + 5 * 86400000, NOW + 6.5 * 86400000])
    add('seatWeek', [ms], [seat.seatWeekOf(ms), seat.seatWeekStartMs(seat.seatWeekOf(ms)), seat.seatPhaseOf(ms), seat.battleWhenText(ms)]);
  for (const rank of [0, 1, 2, 3]) for (const p of ['pledge', 'tribute', 'claim', 'edict', 'tithe', 'relinquish', 'sign', 'x']) add('seatMay', [rank, p], seat.seatMay(rank, p));
  for (const s of [0, 30, 59, 60, 61, 3599, 3600, 3661, 86399, 86400, 90061, 172800, -5, NaN]) add('seatSpanWords', [s], seat.seatSpanWords(s));
  for (const ph of ['pledging', 'reckoning', 'x'])
    for (const now of [1000, 5000, 9000]) add('seatWeekLine', [ph, 4000, 8000, now], seat.seatWeekLine({ phase: ph, reckoningAt: 4000, turningAt: 8000 }, now));
  const st = [
    { guild: G.sh, influence: 1234.5, legacy: 10 },
    { guild: G.ic, influence: 0 },
    { guild: G.uni, influence: 1e6, mine: true },
  ];
  st.forEach((s, i) => add('seatStandingLine', [s, i], seat.seatStandingLine(s, i)));
  for (const mine of [
    null,
    { pledges: [], seasoned: false },
    { pledges: [{ region: 23, key: 102, held: true }], seasoned: true, influence: 12345, guild: 'g', bound: 'g' },
    { pledges: [{ region: 23, key: 101, held: true }], seasoned: true, bound: 'h', guild: 'g' },
    { pledges: [{ region: 23, key: 999, held: true }], seasoned: true, influence: 0 },
    { pledges: [{ region: 23, key: 102 }], seasoned: true, influence: 1500.5 },
    { pledges: [{ region: 23, key: 101 }, { region: 64, key: 3405 }], seasoned: true, influence: 7 },
    { pledges: [{ region: 23, key: 999 }], seasoned: true },
  ])
    add('seatMineLines', [SEATS[1], mine], seat.seatMineLines(SEATS[1], mine, (k) => (k === 101 ? 'Anticlere' : null)));
  for (const room of [0, 1, 50, 1234567, -3]) add('seatTributeLine', [room], seat.seatTributeLine(room));
  for (const [o, t] of [[0, 0], [100, 0], [100, 30], [5, 100], [NaN, 0]]) add('tributeRoom', [o, t], seat.tributeRoom(o, t));
  for (const s of [0, 19, 20, 50, 79, 80, 100, -5, NaN]) add('standingModifier', [s], [seat.standingModifier(s), seat.seatInUnrest(s), fort.revoltDue(s)]);
  add('seatInUnrest', [null], seat.seatInUnrest(null));
  for (const n of [0, 1, 7, 13, 20, 21, 31, 45, 99, 100, 1234, -1, 2.5]) add('countWords', [n], seat.countWords(n));
  for (const [a, b] of [[0, 60], [0, 1860], [100, 100], [0, 59], [NaN, 3], [0, 7200.5]]) add('siegeMinutes', [a, b], seat.siegeMinutes(a, b));
  for (const n of [0, 1, 2, 1000, 1234567.5, -2]) add('marksText', [n], marksText(n));
  for (const zero of [null, WEEK - 30, WEEK + 5])
    for (const w of [WEEK, WEEK - 12, 0, WEEK - 30]) add('chronicleWhen', [w, zero], seat.chronicleWhen(w, zero));
  for (const n of [1, 2, 3, 0, -1, 1.5, 12]) add('seatSeasonName', [n], seat.seatSeasonName(n));
  for (const v of ['3000', ' 12 ', '12345678', 'x', null, 7, '-1'])
    add('seasonZeroOf', [v], seat.seasonZeroOf(v));
  for (const zero of [null, WEEK - 30, WEEK + 5, WEEK])
    for (const w of [WEEK, WEEK - 1, WEEK + 13, WEEK - 30]) {
      const s = seat.seasonOf(w, zero);
      add('seasonOf', [w, zero], s);
      add('seasonLine', [w, s], seat.seasonLine(w, s));
      add('pactUntil', [w, zero], seat.pactUntil(w, zero));
    }
  const kinds = ['claim', 'contested', 'right', 'held', 'season-end', 'relinquish', 'strike', 'unregistered', 'neglect', 'late', 'lapse', 'edict', 'edict-unpaid', 'battle-moved', 'battle-void', 'siege-taken', 'siege-held', 'siege-forfeit', 'siege-absent', 'tourney-won', 'tourney-unheld', 'revolt', 'revolt-down', 'revolt-stood', 'siege-void', 'siege-voided', 'conscription', 'conscripted', 'royal-champion', 'royal-none', 'fealty-sworn', 'fealty-broken', 'fealty-tribute', 'fealty-lapsed', 'fort-begun', 'walls-kept', 'fort-raised', 'nope'];
  const datas = [
    { guild: G.sh, a: G.eo, b: G.ic, holder: G.eo, from: G.ic, against: G.eo, total: 12345.5, season: 2, kept: true, refund: 500, edict: 'curfew', at: siegeAt / 1000, minutes: 31, throne: 1, battle: 'siege', carried: true, restored: true, marks: 1500, crown: G.ic, name: 'Ash', wins: 1, kingdom: 'wayrest', vassal: G.ic, liege: G.sh, breaker: G.eo, work: 'walls', tier: 2 },
    { guild: G.uni, a: G.sh, b: G.eo, holder: G.sh, from: G.eo, against: G.ic, season: 'x', kept: false, refund: 0, edict: 'bogus', minutes: 1, throne: 0, battle: 'tourney', carried: false, restored: false, wins: 3, kingdom: 'nowhere', vassal: G.sh, liege: G.uni, breaker: G.sh, work: 'forge', tier: 9 },
    { guild: G.eo, against: G.sh, from: G.sh, holder: G.ic, minutes: 0, battle: 'revolt', work: 'nothing', tier: 1, edict: 'festival', name: '' },
  ];
  for (const k of kinds)
    for (const [i, d] of datas.entries())
      for (const zero of i === 0 ? [null, WEEK - 30] : [null]) {
        const row = { kind: k, week: WEEK - 2, data: d };
        let line;
        try {
          line = seat.chronicleLine(row, SEATS[i % 3], zero);
        } catch {
          continue; // the JS throws on a row missing its guild: no answer to hold the Rust to
        }
        add('chronicleLine', [row, SEATS[i % 3], zero], line);
      }
  const rows = kinds.slice(0, 12).map((k, i) => ({ kind: k, week: WEEK - (i % 4), data: datas[0] }));
  for (const zero of [null, WEEK - 30]) add('hallOfRecordsChapters', [rows, SEATS[1], zero], seat.hallOfRecordsChapters(rows, SEATS[1], zero));
  add('seatGlyphsOf', [SEATS.slice(0, 8)], seat.seatGlyphsOf(SEATS.slice(0, 8)));
  add('seatGlyphsOf', [[]], seat.seatGlyphsOf([]));
  for (const tier of ['palace', 'crown', 'x']) {
    add('tierNumbers', [tier], [seat.CLAIM_THRESHOLD[tier] ?? null, seat.CLAIM_FEE[tier] ?? null, seat.SIEGE_SIDE_MAX[tier] ?? null, seat.SELLSWORDS_MAX[tier] ?? null]);
    for (const pct of [0, 5, 10, 15, 20, 1.5, -1]) add('titheOk', [tier, pct], seat.titheOk(tier, pct));
    for (const kind of ['siege', 'tourney', 'revolt', 'x']) {
      add('battleLength', [kind, tier], [seat.battleLengthMs({ kind, tier }), seat.battleSpanMs({ kind, tier }), seat.passWindowEnds({ starts_at: 1000, kind, tier })]);
    }
    for (const e of Object.keys(seat.EDICTS).concat(['x']))
      for (const tide of ['calm', 'plague', 'wedding', 'orcs']) {
        add('edictCost', [e, tier, tide], seat.edictCost(e, tier, tide));
        add('edictLine', [e, tier, tide, SEATS[1]], seat.edictLine(e, tier, tide, SEATS[1]));
      }
  }
  for (const e of Object.keys(seat.EDICTS).concat(['x', 'toString'])) {
    add('edictWords', [e], [seat.edictOk(e), seat.edictWords(e), seat.edictForTier(e, 'palace'), seat.edictForTier(e, 'crown'), seat.edictMayFollow(e, e), seat.edictMayFollow(e, null)]);
  }
  for (const [a, p] of [[1000, 5], [999, 10], [-5, 5], [1000, -1], [1234567, 15]]) add('titheOf', [a, p], seat.titheOf(a, p));
  const list = SEATS.slice(0, 8);
  for (const [r, px] of [[23, null], [23, [480, 210]], [23, [405, 305]], [64, null], [65, [0, 0]], [26, [1, 1]], [5, null]]) {
    const b = seat.bailiwickOf(list, r, px);
    add('bailiwickOf', [list, r, px], b?.key ?? null);
    add('boardTithePct', [list, r, px], seat.boardTithePct(list, r, px));
  }
  for (const site of ['camp:10:20', 'camp:-5:7', 'camp:1.5:2', 'camp:x', 'den:hideout:-40:9000', 'den:lair:5:6', 'den:other:5:6', '', 'camp:99999:-99999']) {
    add('bountySite', [site], [seat.bountySitePixel(site), seat.bountyDenPixel(site), seat.bountyClaimPixel(site)]);
  }
  for (const [k, x, y] of [['hideout', 5, 6], ['lair', -40, 9000], ['lair', 1.5, 2], ['x', 1, 1], ['lair', NaN, 1]]) add('bountyDenId', [k, x, y], seat.bountyDenId(k, x, y));
  for (const d of [0, 1, 3, 6, 7]) for (const h of [17, 18, 20, 22, 23, 1.5]) {
    add('siegeWindow', [d, h], [seat.siegeWindowOk(d, h), seat.siegeWindowText({ day: d, hour: h }) ?? null]);
    add('siegeStartMs', [WEEK, d, h], seat.siegeStartMs(WEEK, d, h));
  }
  for (const [s, n] of [[siegeAt, NOW], [siegeAt, siegeAt - 3600000], [siegeAt, siegeAt]]) add('signOpen', [s, n], seat.signOpen(s, n));
  for (const n of [0, 1, 500, 100000, 1e9, -1, 1.5]) add('sellswordFeeOk', [n], seat.sellswordFeeOk(n));
  for (const s of SEATS.slice(0, 8))
    for (const g of [G.ic, G.eo, G.sh]) add('sideOf', [s.battle ?? null, g], seat.sideOf(s.battle ?? null, g) ?? null);
  const boards = [
    { kind: 'siege', startsAt: siegeAt, moved: false, attackerGuild: G.ic, defenderGuild: G.eo },
    { kind: 'tourney', startsAt: siegeAt, moved: true, attackerGuild: G.sh, defenderGuild: G.uni },
    null,
  ];
  for (const b of boards) add('battleAnnouncement', [b, 'Wayrest'], seat.battleAnnouncement(b, 'Wayrest'));
  for (const [l, n, m, s] of [['Attackers', 3, 20, 0], ['Defenders', 20, 20, 2], ['x', 0, 5, 1]]) add('sideLine', [l, n, m, s], seat.sideLine(l, n, m, s));
  const tables = [seat.SIGN_WHY, seat.SIEGE_WHY, seat.ROYAL_WHY, seat.FEALTY_WHY, seat.POLITICS_ACTS];
  for (const code of [...new Set(tables.flatMap((t) => Object.keys(t))), 'x', 'toString'])
    add('whys', [code], tables.map((t) => (Object.hasOwn(t, code) ? t[code] : null)));
  add('passOpens', [1000], seat.passOpens({ starts_at: 1000 }));
  for (const r of [null, {}, { prize: 25000, ladder: [] }, { prize: 1234567, ladder: [{ name: 'Ash', wins: 3, losses: 1 }, { name: '', wins: 0, losses: 2 }] }])
    add('royalTourneyLines', [r], seat.royalTourneyLines(r));
  add('pactBrokenText', [G.sh, G.ic], seat.pactBrokenText(G.sh, G.ic));
  for (const p of [
    null,
    {
      fealty: [
        { state: 'sworn', asVassal: true, liege: G.sh, vassal: G.ic },
        { state: 'sworn', asVassal: false, liege: G.sh, vassal: G.ic },
        { state: 'breaking', asVassal: false, liege: G.uni, vassal: G.eo },
        { state: 'offered', mine: true, asVassal: true, liege: G.sh, vassal: G.ic },
        { state: 'offered', mine: true, asVassal: false, liege: G.sh, vassal: G.ic },
        { state: 'offered', asVassal: true, liege: G.ic, vassal: G.sh },
        { state: 'offered', asVassal: false, liege: G.sh, vassal: G.ic },
      ],
      pacts: [
        { state: 'signed', with: G.eo, until: WEEK + 4 },
        { state: 'offered', mine: true, with: G.uni, until: WEEK + 4 },
        { state: 'offered', with: G.ic, until: WEEK + 2 },
      ],
    },
  ])
    add('politicsRows', [p], seat.politicsRows(p));
  for (const h of SEATS.slice(0, 8).map((s) => s.holder).filter(Boolean)) {
    add('seatHolderLine', [h], seat.seatHolderLine(h));
  }
  for (const n of [1, WEEK, 'x']) add('seatWeekName', [n], seat.seatWeekName(n));
  add('seatWeekName', [], seat.seatWeekName(undefined));
});

part('edicts.json', (add) => {
  for (const n of [0, 1, 50, 1234.5]) add('bountyPaidText', [n], [edicts.bountyPaidText(n), edicts.bountyDenPaidText(n)]);
  for (const c of [null, { dungeon: 1, px: 5, py: 6 }, { dungeon: 0, px: 5, py: 6 }, { dungeon: 'x', px: -40, py: 9000 }, { dungeon: true, px: 1.5, py: 1 }])
    add('lairDenOf', [c], edicts.lairDenOf({ country: c }));
  for (const m of [0, 359, 360, 361, 1079, 1080, 1439, 1440, 1441, 2000, 1e6]) add('isNight', [m], isNight(m));
  // the host: the seats, the player's spot and guild, the clocks; a region of a pixel its x's hundreds past 60
  const HOSTS = [
    { here: 102, guild: 'g-eo', minutes: 600, tide: 'calm' },
    { here: 102, guild: null, minutes: 1200, tide: 'orcs' },
    { here: 105, guild: 'g-sh', minutes: 1400, tide: 'calm' },
    { here: 3405, guild: 'g-sh', minutes: 100, tide: 'orcs' },
    { here: 104, guild: 'g-u', minutes: 1300, tide: 'calm' },
    { here: 999, guild: null, minutes: 0, tide: 'calm' },
  ];
  const list = SEATS.slice(0, 8);
  const regionAt = (px, py) => (px < 0 ? 64 : px >= 50000 ? 65 : py < 150 ? 26 : 23);
  for (const h of HOSTS) {
    let now = 1e6;
    const host = {
      seatAt: (m) => list.find((s) => s.key === m) ?? null,
      here: () => h.here,
      seats: () => list,
      guildId: () => h.guild,
      minutes: () => h.minutes,
      regionAt,
      tideAt: () => h.tide,
      now: () => now,
    };
    const ed = edicts.createSeatEdicts(hostFor(host));
    const out = [];
    for (const town of [...list, null]) {
      said = [];
      ed.arrived(town);
      out.push(['arrived', town?.key ?? null, said, ed.festive()]);
    }
    for (const m of [102, 103, 105, 3405, 104, 999]) out.push(['shop', m, ed.shopFactor({ townMapId: m })]);
    for (const m of [0, 300, 700, 1100, 1439]) out.push(['guard', m, ed.guardLevelBonus(m), ed.crimeFactor()]);
    for (const [x, y] of [[400, 300], [-1200, 40000], [55, 60], [90000, 50000], [480, 210]]) out.push(['at', x, y, ed.bountyAt(x, y), ed.orcsAt(x, y)]);
    for (const site of ['camp:55:60', 'camp:-1200:40000', 'den:lair:55:60', 'den:lair:55:60', 'den:hideout:56:61', 'camp:x', 'camp:400:300']) {
      out.push(['camp', site, asks(() => ed.campCleared(site))]);
      now += 60 * 1000;
    }
    now += 11 * 60 * 1000;
    out.push(['camp', 'den:lair:55:60', asks(() => ed.campCleared('den:lair:55:60'))]);
    out.push(['den', 'lair', 55, 60, asks(() => ed.denCleared('lair', 55, 60))]);
    out.push(['den', 'x', 55, 60, asks(() => ed.denCleared('x', 55, 60))]);
    add('edictsRun', [h, list], out);
  }
});

// The net's act: seeded runs (a fixed roll list) over scripted ticks.
part('fish.json', (add) => {
  for (const r of [0, 1, 4, 5, 9, 10, 20, 50, 100, -1, NaN]) add('fishBand', [r], prof.fishBand(r));
  for (const a of [false, true]) add('tugWindow', [a], prof.tugWindow(a));
  for (const h of [0, 5, 6, 7, 12, 17, 18, 21, 23]) for (const st of [false, true]) add('waitMult', [h, st], prof.waitMult(h, st));
  for (const sec of [0, 0.29, 0.3, 1, 1.5, 2.5, 10, NaN]) add('throwM', [sec], prof.throwM(sec));
  let seed = 7;
  const lcg = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
  const school = (m) => (m > 9 ? 1 : m > 6 ? 0 : null);
  const OPTS = [
    { rank: 0 },
    { rank: 30, band: 1.2, angler: true, hour: 7, storm: true },
    { rank: 90, hour: 17 },
    { rank: 10, gentle: true },
    { rank: 100, band: 2 },
  ];
  const STYLES = ['hold', 'pulse', 'idle', 'attack', 'cancel'];
  for (const [oi, o] of OPTS.entries())
    for (const style of STYLES)
      for (const windTicks of [3, 40]) {
        const rolls = Array.from({ length: 2000 }, lcg);
        let ri = 0;
        const rng = () => rolls[ri++];
        const act = createFishAct({ ...o, rng, schoolAt: school });
        const inputs = [];
        const trace = [];
        for (let i = 0; i < 600 && !act.state.done && !act.state.cancelled; i++) {
          const dt = i % 7 === 0 ? 0.3 : i % 5 === 0 ? 0.01 : 1 / 30;
          let held, attack = false;
          if (i < windTicks) held = true;
          else if (style === 'hold') held = true;
          else if (style === 'pulse') held = i % 9 < 5;
          else if (style === 'attack') { held = false; attack = i % 4 === 0; }
          else held = act.state.phase === 'tug' ? i % 2 === 0 : false;
          if (style === 'cancel' && i === 200) { act.cancel(); inputs.push(['cancel']); break; }
          inputs.push([dt, held, attack]);
          act.tick(dt, { held, attack });
          trace.push([act.state.phase, act.progress]);
        }
        add('fishRun', [{ ...o }, rolls.slice(0, ri), inputs], { trace: trace.filter((_, i) => i % 5 === 0 || i === trace.length - 1), report: act.report(), state: pick(act.state) });
      }
  const P = [0, 1.6, 0];
  for (const dir of [[0, 0, 1], [1, -0.5, 0], [0, 1, 0], [0, -1, 0], [3, 10, 4], [-1, -0.1, -1], [1e-7, 1, 0]]) {
    add('castAt', [P, dir], castAt({ pos: P, dir }));
    add('bearingWord', [dir[0], dir[2]], bearingWord(dir[0], dir[2]));
  }
  for (const [at, y] of [[[0, 10, 0], 4], [[0, 10, 0], 4.5], [[0, 10, 0], null], [[0, 10, 0], NaN], [[0, -2, 0], -9]]) add('castOverWater', [at, y], castOverWater(at, y));
  for (const k of ['inside', 'town', 'x']) add('netWhereWords', [k], NET_WHERE_WORDS[k] ?? null);
  for (const o of [
    { taken: true, counting: false, rank: 5, storesFull: false },
    { taken: false, counting: false, rank: 5, storesFull: false, where: 'not in here' },
    { taken: false, counting: false, rank: 5, storesFull: true, fullWords: 'Bag full' },
    { taken: false, counting: false, rank: 37, storesFull: false, school: 'a school rises 12 m east' },
    { taken: false, counting: false, rank: 0, storesFull: false },
  ])
    add('fishPlan', [o, materialCountLabel(FISH_KEY, 2)], fishPlan(o));
  {
    let r = 0;
    const seq = [0, 0.99, 0.5, 0.0625, 0.9375, 0.3, 0.7, 0.1, 0.2, 0.4, 0.6, 0.8];
    add('haulId', [seq], haulId(() => seq[r++]));
  }
  for (const d of [
    { qty: 2 },
    { qty: 0, gem: PEARL.key },
    { qty: 3, gem: 'gem:ruby', extra: 'hide:slaughterfish', extraQty: 2 },
    { qty: 1, extra: 'hide:slaughterfish', bag: true },
  ])
    for (const sp of [null, { itemName: 'Largemouth Bass' }]) {
      const n = Number(d.qty) || 1;
      const labels = { fish: materialCountLabel(FISH_KEY, n), gem: d.gem ? materialCountLabel(d.gem, 1) : null, extra: d.extra ? materialCountLabel(d.extra, Number(d.extraQty) || 1) : null };
      add('haulLine', [d, sp?.itemName ?? null, labels, goodsWhere(d)], haulLine(d, sp));
    }
});

/** The asks a clear made of the service: `[orcCamp, claim]`, each its arguments or null. */
function asks(run) {
  asked = [];
  run();
  const orc = asked.find(([k]) => k === 'orc');
  const claim = asked.find(([k]) => k === 'claim');
  return [orc ? orc.slice(1) : null, claim ? claim.slice(1) : null];
}
function hostFor(h) {
  return {
    seatAt: (m) => h.seatAt(m),
    here: () => h.here(),
    seats: () => h.seats(),
    guildId: () => h.guildId(),
    minutes: () => h.minutes(),
    regionAt: (px, py) => h.regionAt(px, py),
    tideAt: (r) => h.tideAt(r),
    nowMs: () => h.now(),
    say: (text) => said.push(text),
    orcCamp: (site, region) => (asked.push(['orc', site, region]), Promise.resolve({ counted: false })),
    claim: (site, region) => (asked.push(['claim', site, region]), Promise.resolve({ paid: 0 })),
  };
}
function pick(st) {
  const { phase, t, done, cancelled, wind, windS, throwM, waitS, waitLeft, tugS, tugLeft, tugged, weight, speed, bandAt, bandW, fill, slip, haulS, slipped, school, clean, why } = st;
  return { phase, t, done, cancelled, wind, windS, throwM, waitS, waitLeft, tugS, tugLeft, tugged, weight, speed, bandAt, bandW, fill, slip, haulS, slipped, school, clean, why };
}

// A home's rooms to rent, its words and scene; the seats' book's chat words and the page's clock of a named seat.
part('rent.json', (add) => {
  for (const n of [0, 1, 50, 1234, 1234567.891, -2000, NaN]) {
    add('goldSum', [n], [homeWords.goldSum(n), rent.rentRowLabel(n), rent.rentShortLine(n)]);
  }
  for (const e of [true, false]) add('accountWords', [e], homeWords.accountWords(e));
  for (const [m, k] of [[12345, 66049], [-1, 513], [2 ** 32 + 5, 7], [1.5, 1]]) add('homeSceneName', [m, String(k)], homeSceneName(m, k));
  for (const d of [0, 1, 2, 30]) {
    add('rentDayWords', [d], [rent.rentTenantLabel(d), rent.rentWelcomeLine(d), rent.rentDoneLine(3, d), rent.rentConfirmLines(3, d, 50), rent.rentDaysLines(d, 1500)]);
  }
  add('rentPickLines', ['Ash'], rent.rentPickLines('Ash'));
  add('rentFullLine', [], rent.RENT_FULL_LINE);
  const now = 1_800_000_000;
  for (const h of [null, { own: true }, { hall: true, member: true }, { hall: true }, { tenant: now + 10 }, { tenant: now - 10 }, {}])
    add('homeBedIsMine', [h, now], rent.homeBedIsMine(h, now));
  for (const r of [null, { yours: true, until: now + 20 * 86400 }, { yours: true, until: now + 29 * 86400 }, { yours: false, until: now + 29 * 86400 }, { yours: true, until: now - 5 }])
    add('rentDayRows', [r, now], rent.rentDayRows(r, now));
  const rooms = [
    { room: 1, listed: true, taken: false, price: 50 },
    { room: 2, listed: true, taken: true, yours: true, until: now + 86400 * 2 + 5, price: 75 },
    { room: 3, listed: false, taken: true, yours: true, until: now + 86400, tenant: 'Ash', price: 1200 },
    { room: 4, listed: true, taken: true, tenant: 'Bo', until: now + 3 * 86400, price: 10 },
    { room: 5, listed: false, taken: false, price: 10 },
  ];
  add('rentNoneLine', [rooms, now], rent.rentNoneLine(rooms, now));
  add('rentNoneLine', [rooms.slice(0, 2), now], rent.rentNoneLine(rooms.slice(0, 2), now));
  add('rentable', [rooms], rent.rentable(rooms));
  for (const p of [0, 1, 50, 9990, 10000, 1.5, NaN]) for (const st of rent.RENT_PRICE_STEPS) add('rentPriceStep', [p, st], rent.rentPriceStep(p, st));
  for (const o of [null, ...rooms]) for (const offerable of [true, false]) add('rentRowSub', [o, offerable, now], rent.rentRowSub({ offer: o, offerable }, now));
  const origin = [100, 0, -50];
  for (const eye of [[101.234, 1.6, -48.005], [1000, 0, 0], [100, 0, -50]]) add('rentAnchorOfRoom', [eye, origin], rent.rentAnchorOfRoom({ eye }, origin));
  const found = [
    { id: 1, name: 'Hall', eye: [102, 1, -48] },
    { id: 2, name: 'Loft', eye: [110, 4, -40] },
    { id: 9, name: 'Cellar', eye: [90, -3, -60] },
    { id: 3, name: 'Nook', eye: [95, 1, -55] },
  ];
  const offers = [
    { room: 1, anchor: [2, 1, 2], price: 50, listed: true },
    { room: 3, anchor: [10, 4, 10], price: 80, listed: true },
    { room: 5, anchor: [400, 0, 0], price: 80, listed: true },
    { room: 6, anchor: null, moved: true, price: 80, listed: false },
  ];
  // the finder: a point's room by the nearest found eye within 3 m
  const roomOf = (p) => {
    const f = found.find((r) => Math.hypot(r.eye[0] - p[0], r.eye[1] - p[1], r.eye[2] - p[2]) <= 3);
    return f ? { id: f.id } : null;
  };
  add('rentRoomsView', [found, offers, origin], rent.rentRoomsView(found, offers, roomOf, origin));
  add('rentRoomsView', [found, [], origin], rent.rentRoomsView(found, [], roomOf, origin));
  const eight = Array.from({ length: 8 }, (_, i) => ({ room: i + 1, anchor: [500, 0, i], price: 5, listed: true }));
  add('rentRoomsView', [found, eight, origin], rent.rentRoomsView(found, eight, roomOf, origin));

  for (const t of ['/seat strike 102', '  /SEAT   Strike   3405  ', '/seat strike', '/seat', '/seat strike 1.5', '/seat strike 102 more', '/seats strike 1', '/seat void 1', '/seat strike 4294967296', 'hello', '/seat strike 007'])
    add('parseSeatCommand', [t], [book.parseSeatCommand(t), book.parseSiegeCommand(t.replace(/seat/i, 'siege').replace(/strike/i, 'void'))]);
  const runs = [
    [['heard', 0], ['live', 100], ['live', 6000], ['frame', 6100], ['live', 6200]],
    [['frame', 0], ['heard', 10], ['frame', 100], ['frame', 7000], ['live', 7100], ['live', 12999], ['live', 13000]],
    [['live', 0], ['frame', 0], ['frame', 6000], ['live', 6001]],
  ];
  for (const r of runs) {
    const c = createSeatClock();
    add('seatClock', [r], r.map(([op, t]) => (op === 'live' ? c.live(t) : (c[op](t), null))));
  }
});
