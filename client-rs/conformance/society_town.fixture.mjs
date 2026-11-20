// The living world's towns (crates/dfo-society lw_*): the census, the town's places, the day plan, the companies,
// looks, lives, keepsakes, patrons, the People page and the friend line. Each case runs through the real JS and is
// written down for tests/town.rs to match exactly. The towns and their navgrids are generated here from a seeded
// stream; nothing here reads ARENA2. The world's geography and the name banks the census asks (the CensusWorld trait)
// are written as tables of the questions asked and the JS's answers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as census from '../../src/systems/livingWorld/census.js';
import * as pl from '../../src/systems/livingWorld/places.js';
import * as dp from '../../src/systems/livingWorld/dayPlan.js';
import * as co from '../../src/systems/livingWorld/companies.js';
import * as looks from '../../src/systems/livingWorld/looks.js';
import * as lives from '../../src/systems/livingWorld/lives.js';
import * as ks from '../../src/systems/livingWorld/keepsake.js';
import * as pat from '../../src/systems/livingWorld/patrons.js';
import * as people from '../../src/systems/livingWorld/people.js';
import * as fw from '../../src/systems/livingWorld/friendWord.js';
import { lwSeed } from '../../src/systems/livingWorld/seed.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { NAV_CELL, HALF_CELL } from '../../src/world/city/cityNavigation.js';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { ORDERS } from '../../src/systems/guild/guildVariants.js';
import { getNameBank, BANK_TYPES, GENDERS } from '../../src/characters/nameHelper.js';
import { THEATRE_KEYS, areaRace, theatreOfArea, areaAt } from '../../src/world/worldWide/worldGrid.js';
import { theatreOfRegion } from '../../src/formats/mapsTables.js';
import { HOLIDAY_DAYS_OF_YEAR, REGION_CELEBRATING_HOLIDAY } from '../../src/systems/holidays.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { nameBankOfArea } from '../../src/characters/areaNameBank.js';
import { seededPersonName } from '../../src/characters/personNames.js';
import {
  PROVINCE_FOLK,
  ZONE_FOLK,
  folkOfArea,
  folkOfRegion,
  withZone,
  folkKeyOf,
  folkNameBank,
} from '../../src/characters/provinceFolk.js';
import { PERSON_TEXTURES, PERSON_FACE_RECORDS } from '../../src/characters/mobile/mobilePerson.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_town');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x70a1);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
const B = BUILDING_TYPES;

// ─── THE TABLES ───────────────────────────────────────────────────────────────────────────────────────────────────────
write('tables.json', {
  building: B,
  mobile: MOBILE_TYPES,
  navCell: NAV_CELL,
  halfCell: HALF_CELL,
  mages: GUILDS.MagesGuild.factionId,
  fighters: GUILDS.FightersGuild.factionId,
  orders: Object.entries(ORDERS),
  banks: ['Breton', 'Redguard', 'Nord', 'DarkElf', 'HighElf', 'WoodElf', 'Khajiit', 'Argonian', 'Imperial', 'Orc', 'x'].map(
    (r) => [r, getNameBank(r), folkNameBank(r)],
  ),
  imperial: BANK_TYPES.Imperial,
  genders: GENDERS,
  theatres: THEATRE_KEYS,
  theatreOfRegion: [-1, 0, 1.5, 17, 61, 62, 66, 70, 71, 200, NaN].map((r) => [Number.isNaN(r) ? 'NaN' : r, theatreOfRegion(r)]),
  holidayDays: HOLIDAY_DAYS_OF_YEAR,
  holidayRegions: REGION_CELEBRATING_HOLIDAY,
  provinceFolk: Object.entries(PROVINCE_FOLK),
  zoneFolk: Object.entries(ZONE_FOLK),
  textures: Object.entries(PERSON_TEXTURES),
  faces: Object.entries(PERSON_FACE_RECORDS),
  stills: Object.entries(looks.STILL_FLATS),
  moving: [...looks.MOVING_STILLS],
  guildClasses: Object.entries(looks.GUILD_CLASSES),
  jobs: Object.values(census.JOBS),
  travellerJobs: census.TRAVELLER_JOBS,
  roadJobs: census.ROAD_JOBS,
  moreJobs: census.MORE_JOBS,
  wideJobs: census.WIDE_JOBS,
  classes: [census.ADVENTURER_CLASSES, census.MERCENARY_CLASSES, census.COURIER_CLASSES, census.HUNTER_CLASSES, census.RETAINER_CLASSES],
  errandNeeds: Object.entries(dp.ERRAND_NEEDS),
  companyWords: co.COMPANY_WORDS,
  companyBeasts: co.COMPANY_BEASTS,
  hazard: Object.entries(lives.HAZARD),
  roadHazard: Object.entries(lives.ROAD_HAZARD),
});

// ─── THE WORLD THE CENSUS ASKS ────────────────────────────────────────────────────────────────────────────────────────
const world = { areaRace: {}, theatre: {}, bank: {}, biome: {}, names: {}, full: {} };
const askArea = (a) => {
  if (a == null) return;
  if (Number.isInteger(a)) world.areaRace[a] = areaRace(a) ?? null;
  world.theatre[a] = theatreOfArea(a);
  world.bank[a] = nameBankOfArea(a);
};
const askPixel = (px, py) => {
  if (!Number.isFinite(px) || !Number.isFinite(py)) return;
  const x = Math.floor(px),
    y = Math.floor(py);
  world.biome[`${x},${y}`] = tamrielBiomeAt(x, y)?.key ?? null;
};
/** The name the census asked for a resident, read again off the JS's own helpers - the test's trait answers it. */
const askName = (town, r, gen = null) => {
  const seed =
    gen == null
      ? lwSeed(town.mapId >>> 0, r.roll.charCodeAt(0), r.slot)
      : lwSeed(town.mapId >>> 0, r.roll.charCodeAt(0), r.slot, 0x67656e, gen);
  const folk = withZone(town.area != null ? folkOfArea(town.area) : folkOfRegion(town.region ?? -1), town.px, town.py);
  const region = town.area ?? town.region ?? -1;
  const bank = folk ? folkNameBank(r.race) : nameBankOfArea(region);
  const home = folkKeyOf(folk);
  const srand = (seed ^ 0x5eed1e55) >>> 0 || 1;
  const name = seededPersonName(seed ^ 0x5eed1e55, bank, r.gender, { race: r.race, region, home });
  if (name !== r.name) throw new Error(`name read again differs: ${name} vs ${r.name}`);
  world.names[`${srand}|${bank}|${r.gender}|${r.race}|${region}|${home ?? ''}`] = name;
};
const askTown = (town) => {
  askArea(town.area ?? town.region ?? -1);
  if (town.area != null) askArea(town.area);
  askPixel(town.px, town.py);
};
const resRow = (r) => [
  r.id, r.town, r.slot, r.roll, r.name, r.gender, r.sex, r.race, r.variant, r.archive, r.face, r.guard, r.job,
  r.home, r.work, r.temper, r.social, r.pious, r.drink, r.cls, r.level, r.faction, r.civvies ?? null,
];
const noteAll = (town, list) => {
  for (const r of list) askName(town, r, /~(\d+)$/.exec(r.id)?.[1] != null ? Number(/~(\d+)$/.exec(r.id)[1]) : null);
};

// a pixel of each zone whose people differ from its province's, found on a coarse walk of the continent
const zonePixels = {};
for (let y = -1200; y < 2600 && Object.keys(zonePixels).length < Object.keys(ZONE_FOLK).length; y += 23)
  for (let x = -300; x < 3600; x += 23) {
    const k = tamrielBiomeAt(x, y)?.key;
    if (k && Object.hasOwn(ZONE_FOLK, k) && !zonePixels[k]) zonePixels[k] = [x, y];
  }

// the towns: on the Bay (a Breton region, a Redguard one), past it (an area and a province's region), a zone's own
const townsList = [
  { mapId: 1234, name: 'Ripmarket', region: 17, people: 3, blocks: 20, type: 0, port: true, px: 300.4, py: 200.9 },
  { mapId: 77, name: 'Sentinel', region: 1, people: 3, blocks: 42, type: 0, port: true, px: 120, py: 410 },
  { mapId: 5, name: 'Hamlet', region: 30, people: 0, blocks: 1, type: 1, px: 600, py: 100 },
  { mapId: 9, name: 'Farmstead', region: 30, people: 0, blocks: 2, type: 3, px: 610, py: 110 },
  { mapId: 4000000123, name: 'Colovia Town', area: areaAt(1500, 900, () => -1), region: -1, people: 2, blocks: 9, type: 2, px: 1500.5, py: 900.5 },
  { mapId: 99999, name: 'Pinewood', area: areaAt(2000, 300, () => -1), region: -1, people: 0, blocks: 64, type: 0, px: 2000, py: 300 },
  { mapId: 3141, name: 'Skyrim Region', region: 64, people: 0, blocks: 16, type: 0 },
  { mapId: 2718, name: 'Reaper', area: areaAt(1800, 1800, () => -1), region: -1, people: 3, blocks: 30, type: 0, px: 1800, py: 1800 },
  ...Object.entries(zonePixels).map(([k, [x, y]], i) => ({
    mapId: 500000 + i, name: k, area: areaAt(x, y, () => -1), region: -1, people: 3, blocks: 12 + 7 * i, type: i % 4, px: x + 0.25, py: y + 0.75, port: i % 2 === 1,
  })),
  { mapId: -5, name: 'Negative', region: 3, blocks: 5.7, type: 2 },
  { mapId: 6, name: 'NoRegion', blocks: 3 },
];
for (const t of townsList) askTown(t);
const townRow = (t) => ({
  mapId: t.mapId, name: t.name ?? null, px: t.px ?? null, py: t.py ?? null, type: t.type ?? null, region: t.region ?? null,
  area: t.area ?? null, people: t.people ?? null, blocks: t.blocks, port: !!t.port,
});

// ─── THE CENSUS ───────────────────────────────────────────────────────────────────────────────────────────────────────
const randomBuildings = (n, quarterKeys = 0) => {
  const types = [B.Alchemist, B.Armorer, B.Bank, B.Bookseller, B.ClothingStore, B.FurnitureStore, B.GemStore, B.GeneralStore, B.Library,
    B.PawnShop, B.WeaponSmith, B.Tavern, B.Temple, B.GuildHall, B.Palace, B.House1, B.House2, B.House3, B.House4, B.House5, B.House6,
    B.HouseForSale, B.Ship];
  const list = [];
  for (let i = 0; i < n; i++) {
    const r = R();
    const type = r < 0.55 ? int(B.House1, B.House6) : pick(types);
    list.push({ key: 1000 + quarterKeys + int(0, 4000), type, quality: int(0, 20), factionId: pick([0, 40, 41, 411, 82, 0]) });
  }
  if (R() < 0.5) list.push({ key: NaN, type: B.House1 });
  return list;
};
const censusCases = [];
for (const town of townsList) {
  const buildings = randomBuildings(town.name === 'Ripmarket' ? 170 : town.name === 'Sentinel' ? 110 : int(5, 60));
  const keys = buildings.filter((b) => Number.isFinite(b.key)).map((b) => b.key);
  const opens = keys.filter(() => R() < 0.8);
  const t = census.townCensus(town, buildings, opens.length ? new Set(opens) : null);
  noteAll(town, t);
  const roster = census.travellerRoster(town);
  const watch = census.watchRoster(town);
  const q1 = keys.filter(() => R() < 0.3),
    q2 = keys.filter((k) => !q1.includes(k) && R() < 0.3);
  const qc = census.quarterCensus(town, buildings, [new Set(opens.filter((k) => !q1.includes(k) && !q2.includes(k))), new Set(q1), new Set(q2)]);
  noteAll(town, qc);
  censusCases.push({
    town: townRow(town),
    buildings: buildings.map((b) => [Number.isFinite(b.key) ? b.key : 'NaN', b.type, b.quality ?? null, b.factionId ?? null]),
    opens: opens.length ? opens : null,
    q1,
    q2,
    census: t.map(resRow),
    roster: roster.map((r) => r.id),
    wideFrom: roster.wideFrom,
    watch: watch.map((r) => r.id),
    quarter: qc.map(resRow),
    counts: [census.travellerCounts(town), census.roadCounts(town), census.moreCounts(town), census.wideCounts(town)].map((c) => Object.values(c)),
    max: census.censusMaxOf(town),
    crowd: census.houseCrowdOf(town),
    shift: census.watchShiftSize(town),
    extra: census.watchExtraOf(town),
    watchCount: census.townWatchCount(town),
  });
}
// newcomers and the census's own mint for each job
const mints = [];
for (let i = 0; i < 300; i++) {
  const town = pick(townsList);
  const roll = pick(['h', 't', 'w', 'q']);
  const job = pick([...Object.values(census.JOBS), 'resident']);
  const gen = R() < 0.4 ? int(0, 40) : null;
  const at = { home: R() < 0.5 ? int(1, 900) : null, work: R() < 0.5 ? int(1, 900) : null, faction: R() < 0.5 ? int(0, 420) : undefined, gen };
  const r = census.mintResident(town, roll, int(0, 2000), job, at);
  askName(town, r, gen);
  mints.push({ town: townsList.indexOf(town), roll, job, at: { ...at, faction: at.faction ?? null }, out: resRow(r) });
}
const names = [];
for (let i = 0; i < 40; i++) {
  const seed = i < 3 ? [0, 4294967296, -1][i] : int(0, 0xffffffff);
  const bank = int(0, 7),
    gender = int(0, 1);
  const name = census.residentName(seed, bank, gender);
  world.full[`${seed >>> 0 || 1}|${bank}|${gender}`] = name;
  names.push({ seed, bank, gender, name });
}
write('census.json', { towns: censusCases, mints, names, isWide: [0, 3, 40].map((s) => census.isWidePlace({ slot: s }, census.travellerRoster(townsList[1]))) });

// ─── THE PLACES ───────────────────────────────────────────────────────────────────────────────────────────────────────
/** A town's navgrid: streets, buildings (their footprints shut, a door on one side), water, and where asked a wall
 *  that splits the town in two (each side its doors - a town of quarters), or a walled ring about the middle. */
function makeTown(bw, bh, { wall = false, ring = false, water = true, lots = 11 } = {}) {
  const W = 64 * bw,
    H = 64 * bh;
  const grid = new Uint8Array(W * H).fill(1 << 4);
  const shut = (x0, y0, x1, y1) => {
    for (let y = Math.max(0, y0); y <= Math.min(H - 1, y1); y++)
      for (let x = Math.max(0, x0); x <= Math.min(W - 1, x1); x++) grid[y * W + x] = 0;
  };
  if (water) shut(0, 0, W - 1, int(2, 6));
  if (wall) shut(Math.floor(W / 2), 0, Math.floor(W / 2) + 1, H - 1);
  if (ring) {
    const m = 20;
    shut(m, m, W - 1 - m, m);
    shut(m, H - 1 - m, W - 1 - m, H - 1 - m);
    shut(m, m, m, H - 1 - m);
    shut(W - 1 - m, m, W - 1 - m, H - 1 - m);
  }
  const doors = [],
    buildings = [];
  const kinds = [B.Tavern, B.Temple, B.GuildHall, B.Palace, B.Alchemist, B.Armorer, B.Bank, B.Bookseller, B.GeneralStore, B.Library,
    B.WeaponSmith, B.GemStore, B.PawnShop, B.ClothingStore, B.FurnitureStore, B.Ship];
  let key = 100;
  for (let ly = 10; ly < H - 8; ly += lots) {
    for (let lx = 3; lx < W - 8; lx += lots) {
      if (R() < 0.2) continue;
      const w = int(3, 6),
        h = int(3, 6);
      if (wall && lx <= W / 2 + 2 && lx + w >= W / 2 - 1) continue;
      shut(lx, ly, lx + w - 1, ly + h - 1);
      const r = R();
      const type = r < 0.5 ? int(B.House1, B.House6) : pick(kinds);
      const k = (key += int(1, 9));
      const factionId = type === B.GuildHall ? pick([40, 41, 411, 368, 99]) : type === B.Temple ? int(80, 90) : 0;
      buildings.push({ key: k, type, quality: int(0, 20), factionId });
      const side = int(0, 3);
      const flip = R() < 0.15 ? -1 : 1;
      const mx = (lx + w / 2) * NAV_CELL,
        mz = (ly + h / 2) * NAV_CELL;
      const d =
        side === 0 ? { x: mx, z: ly * NAV_CELL, nx: 0, nz: -1 } : side === 1 ? { x: mx, z: (ly + h) * NAV_CELL, nx: 0, nz: 1 }
          : side === 2 ? { x: lx * NAV_CELL, z: mz, nx: -1, nz: 0 } : { x: (lx + w) * NAV_CELL, z: mz, nx: 1, nz: 0 };
      doors.push({ key: k, x: d.x + R() * 0.2, z: d.z + R() * 0.2, nx: d.nx * flip * 2, nz: d.nz * flip * 2 });
      if (R() < 0.15) doors.push({ key: k, x: d.x + 0.4, z: d.z, nx: d.nx, nz: d.nz }); // a second door
    }
  }
  // a yard shut all round, its house's door inside it: off the net
  shut(W - 8, H - 8, W - 1, H - 8);
  shut(W - 8, H - 8, W - 8, H - 1);
  buildings.push({ key: 9001, type: B.House2, factionId: 0 });
  doors.push({ key: 9001, x: (W - 3) * NAV_CELL, z: (H - 3) * NAV_CELL, nx: 0, nz: 1 });
  doors.push({ key: 9002, x: NaN, z: 5, nx: 0, nz: 1 });
  const nav = { width: W, height: H, grid, weightAt: (gx, gy) => grid[gy * W + gx] >> 4 };
  return { nav, doors, buildings };
}
const netHash = (net) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < net.length; i++) {
    h ^= net[i] & 0xffff;
    h = Math.imul(h, 0x01000193);
  }
  return h >>> 0;
};
const sref = (s) => (s ? `${s.kind}:${s.key}` : null);
const spotRow = (s) => [s.key, s.kind, s.cell, s.x, s.z, s.yaw, s.building ?? null, s.side ?? null];
const placesRow = (p, nav) => ({
  doors: [...p.doors].map(([k, s]) => [k, spotRow(s)]),
  square: p.square ? spotRow(p.square) : null,
  squares: p.squares.map(spotRow),
  corners: p.corners.map(spotRow),
  social: p.social.map(spotRow),
  market: p.market.map(spotRow),
  dock: p.dock.map(spotRow),
  exits: p.exits.map(spotRow),
  netId: p.netId,
  net: netHash(p.net),
  quarters: p.quarters ? p.quarters.map((q) => placesRow(q, nav)) : null,
  quarterAt: p.quarterAt ? [...p.doors.values()].map((s) => p.quarterAt(s.cell)) : null,
});
const walkBits = (nav) => Array.from(nav.grid, (g) => (g >> 4 > 0 ? '1' : '0')).join('');

const townDefs = [
  { bw: 2, bh: 2, o: {} },
  { bw: 2, bh: 1, o: { wall: true } },
  { bw: 2, bh: 2, o: { ring: true, lots: 13 } },
  { bw: 1, bh: 1, o: { water: false, lots: 9 } },
  { bw: 3, bh: 2, o: { wall: true, lots: 12 } },
];
const placeCases = [];
const builtTowns = [];
for (const [i, def] of townDefs.entries()) {
  const t = makeTown(def.bw, def.bh, def.o);
  const quarters = !!def.o.wall;
  const places = pl.townPlaces(t.nav, t.doors, t.buildings, { quarters });
  const streets = pl.streetNet(t.nav);
  const street = pl.streetGeometry(t.nav, places);
  const probes = [];
  for (let k = 0; k < 60; k++) {
    const ax = R() * t.nav.width * NAV_CELL,
      az = R() * t.nav.height * NAV_CELL;
    const bx = k % 5 === 0 ? ax : ax + (R() - 0.5) * 20,
      bz = k % 7 === 0 ? az : az + (R() - 0.5) * 20;
    probes.push([ax, az, bx, bz, street.holds(ax, az), street.reach(ax, az, bx, bz), street.clear(ax, az, bx, bz)]);
  }
  const berths = [];
  for (let k = 0; k < 6; k++) {
    const x = (R() * 1.4 - 0.2) * t.nav.width * NAV_CELL,
      z = (R() * 1.4 - 0.2) * t.nav.height * NAV_CELL;
    berths.push([x, z, spotRow(pl.harbourDock(t.nav, places, x, z) ?? { key: null, kind: null, cell: null, x: null, z: null, yaw: null })]);
  }
  const toward = [0, 1, -1, 2.5, -3, Math.PI, 10, -20, 1e6].map((y) => [y, sref(pl.exitToward(places, y))]);
  const nearest = [];
  for (let k = 0; k < 10; k++) {
    const c = [int(-5, t.nav.width + 5), int(-5, t.nav.height + 5)];
    nearest.push([c, sref(pl.exitNearest(places, c))]);
  }
  const quartersIds = pl.quartersOf(t.nav, [...t.doors].filter((d) => Number.isFinite(d.x) && Number.isFinite(d.z)).sort((a, b) => a.key - b.key || a.x - b.x || a.z - b.z), streets, places.netId);
  placeCases.push({
    width: t.nav.width,
    height: t.nav.height,
    walk: walkBits(t.nav),
    doors: t.doors.map((d) => [d.key, Number.isFinite(d.x) ? d.x : 'NaN', d.z, d.nx, d.nz]),
    buildings: t.buildings.map((b) => [b.key, b.type, b.factionId ?? null]),
    quarters,
    streets: { id: streets.id, size: streets.size, hash: netHash(streets.label) },
    places: placesRow(places, t.nav),
    probes,
    berths,
    toward,
    nearest,
    quartersOf: quartersIds,
  });
  builtTowns.push({ ...t, places, i });
}
write('places.json', placeCases);

// ─── THE DAY ──────────────────────────────────────────────────────────────────────────────────────────────────────────
const entryRow = (e) => [
  e.kind, sref(e.at), e.t0, e.t1, sref(e.from), sref(e.to),
  'armed' in e ? e.armed : 'absent', 'duty' in e ? e.duty : 'absent', 'pair' in e ? e.pair : 'absent',
];
const bands = ['failing', 'steady', 'thriving', 'ascendant', 'shut', null, 'odd'];
const dayCases = [];
const dayTownSpecs = [
  { town: 0, skip: 0.75, def: { mapId: 4242, name: 'Daytown', region: 17, people: 3, blocks: 30, type: 0, port: true, px: 300, py: 200 } },
  { town: 1, skip: 0, def: { mapId: 77, name: 'Walled', region: 1, people: 3, blocks: 9, type: 2, px: 120, py: 410 } },
  { town: 2, skip: 0.85, def: { mapId: 99999, name: 'Pinewood', area: areaAt(2000, 300, () => -1), region: -1, people: 0, blocks: 64, type: 0, px: 2000, py: 300 } },
  { town: 3, skip: 0, def: { mapId: 5, name: 'Hamlet', region: 30, people: 0, blocks: 3, type: 1, px: 600, py: 100 } },
];
for (const spec of dayTownSpecs) {
  const built = builtTowns[spec.town];
  const town = spec.def;
  askTown(town);
  const places = built.places;
  const residents = census.townCensus(town, built.buildings, new Set(places.doors.keys()));
  noteAll(town, residents);
  const size = census.watchShiftSize(town);
  const tavernDoors = [...places.doors.values()].filter((s) => places.types.get(s.building) === B.Tavern);
  const plans = [];
  const days = [0, 1, 2, 3, 41];
  for (const r of residents) {
    const guard = r.guard;
    if (R() < (guard ? spec.skip / 2 : spec.skip)) continue;
    for (const day of guard ? (spec.town === 0 ? [0, 1, 2, 41] : days.slice(0, 4)) : [days[(r.slot + spec.town) % days.length]]) {
      const o = { mpm: pick([60, 75, 40, 0.05]), watch: size };
      const D0 = day * 1440 + 240;
      if (!guard && R() < 0.3) {
        const exit = R() < 0.9 ? pick(places.exits) : null;
        const t0 = D0 + int(-200, 1300);
        o.away = [{ t0, t1: t0 + int(30, 900), exit, armed: R() < 0.5, halt: R() < 0.3 ? int(1, 20) : 0 }];
        if (R() < 0.3) o.away.push({ t0: D0 + int(800, 1500), t1: D0 + int(1500, 1700), exit: pick(places.exits), armed: true });
      }
      if (!guard && R() < 0.15 && tavernDoors.length) {
        o.visitor = true;
        o.home = pick(tavernDoors);
      }
      if (R() < 0.4) {
        const table = Object.fromEntries([40, 41, 411, 368, 99].map((f) => [f, pick(bands)]));
        o.bandOf = (f) => table[f] ?? null;
        o.bandTable = table;
      }
      if (R() < 0.2) {
        const doorsList = [...places.doors.values()];
        o.errands = [{ at: pick(doorsList), from: D0 + int(200, 900), dur: int(10, 40) }];
        if (R() < 0.3) o.errands.push({ at: null, from: D0 + 600, dur: 20 });
      }
      if (R() < 0.2) o.browse = [...places.doors.values()].filter(() => R() < 0.1);
      const plan = dp.dayPlan(r, places, day, o);
      plans.push({
        res: r.id,
        day,
        mpm: o.mpm,
        watch: o.watch,
        away: (o.away ?? []).map((w) => [w.t0, w.t1, sref(w.exit), !!w.armed, w.halt ?? 0]),
        visitor: !!o.visitor,
        home: o.home ? sref(o.home) : null,
        bands: o.bandTable ? Object.entries(o.bandTable) : null,
        errands: (o.errands ?? []).map((e) => [sref(e.at), e.from, e.dur]),
        browse: (o.browse ?? []).map(sref),
        plan: plan.map(entryRow),
        at: [D0 + 1, D0 + 600, D0 + 1439].map((t) => dp.entryAt(plan, t)),
      });
    }
  }
  // a newcomer holding a place planned after its first holder reads the first holder's favourites (kept by the places)
  const later = residents.filter((r) => r.roll === 't').slice(0, 3);
  for (const r of later) {
    const nr = census.mintResident(town, 't', r.slot, r.job, { gen: 7, home: r.home });
    askName(town, nr, 7);
    plans.push({ res: nr.id, newcomer: [r.slot, r.job, r.home], day: 2, mpm: 60, watch: 1, away: [], visitor: false, home: null, bands: null, errands: [], browse: [], plan: dp.dayPlan(nr, places, 2, { mpm: 60 }).map(entryRow), at: [] });
  }
  const duties = [];
  for (const r of residents.filter((x) => x.guard))
    for (const day of [0, 1, 2, 3])
      for (const sz of [0, 1, 2, 3, 5, 6]) {
        const d = dp.watchDuty(r, places, day, sz);
        duties.push([r.id, day, sz, d.shift, d.company, d.rank, d.kind, sref(d.post), d.patrol, d.pair]);
      }
  const beats = [];
  for (let k = 0; k < 20; k++) {
    const args = [town.mapId >>> 0, int(0, 3), int(0, 4), int(0, 9), int(0, 2)];
    beats.push([args, dp.patrolBeat(places, ...args).map(sref)]);
  }
  const favs = residents.slice(0, 80).map((r) => {
    const home = r.home != null ? (places.doors.get(r.home) ?? null) : null;
    const f = dp.favourites(r, places, home);
    return [r.id, f.social.map(sref), sref(f.tavern), sref(f.temple), sref(f.guild), sref(f.market), f.shops.map(sref), sref(f.square), sref(dp.squareOf(r, places)),
      dp.guildDay(r, 3, 2), dp.guildDay(r, -4, 3), dp.guildDay(r, 10, 1), dp.isLodger(r, places, home)];
  });
  dayCases.push({ spec: spec.town, town: townRow(town), residents: residents.map(resRow), plans, duties, beats, favs });
}
write('days.json', dayCases);
{
  const w = [1, 2, 3, 0.1, 0, NaN, 200].map((m) => [m, dp.walkMinutes({ cell: [0, 0] }, { cell: [3, 4] }, m), dp.walkMinutes({ cell: [1, 1] }, { cell: [1, 1] }, m)]);
  const classes = [null, 127, 128, 133, 134, 139, 140, 145, 146].map((c) => [c, dp.isMageClass(c), dp.isWarriorClass(c)]);
  write('day_small.json', { walk: w.map(([m, a, b]) => [Number.isNaN(m) ? 'NaN' : m, Number.isNaN(a) ? 'NaN' : a, b]), classes });
}

// ─── COMPANIES, LOOKS, LIVES, KEEPSAKES, PATRONS, PEOPLE, THE FRIEND LINE ─────────────────────────────────────────────
{
  const comps = [];
  for (const town of townsList) {
    const roster = census.travellerRoster(town);
    const list = co.companiesOf(roster).map((c) => [c.key, c.places.map((p) => p.id), c.name, !!c.wide, co.namedIn(c, town.name ?? '').name]);
    const of = roster.map((r) => co.companyOfPlace(r, roster)?.key ?? null);
    const heads = co.companiesOf(roster).map((c) => co.headOf(c.places)?.id ?? null);
    const roles = co.byRole(roster).map((r) => r.id);
    comps.push({ town: townsList.indexOf(town), list, of, heads, roles });
  }
  const namesOut = [];
  for (let i = 0; i < 60; i++) {
    const key = `C${int(0, 99999)}.${int(0, 9)}`;
    const first = pick(['Ada Lark', '', 'Bo', 'X Y Z', ' lead']);
    const town = pick(['', 'Daggerfall', 'Wayrest']);
    namesOut.push([key, first, town, co.companyName(key, first, town)]);
  }
  const holy = [];
  for (let i = 0; i < 80; i++) {
    const temples = Array.from({ length: int(0, 4) }, () => (R() < 0.15 ? {} : { region: int(-1, 61) }));
    const day0 = int(-400, 2000),
      days = int(0, 30);
    const h = co.holyDayOf(temples, day0, days);
    holy.push([temples.map((t) => t.region ?? null), day0, days, h ? [temples.indexOf(h.town), h.day, h.id] : null]);
  }
  const depart = [];
  for (let i = 0; i < 20; i++) {
    const mapId = int(-5, 5000000000),
      day = int(-10, 900);
    depart.push([mapId, day, co.holyDepartMin({ mapId }, day)]);
  }
  const draws = [];
  for (let i = 0; i < 30; i++) {
    const r = { town: int(0, 4000000000), slot: int(0, 200) };
    const k = int(-3, 300);
    draws.push([r.town, r.slot, k, co.holyDraw(r, k)]);
  }
  const roles = [null, 0, 128, 133, 134, 139, 140, 145, 146].map((c) => [c, co.roleOf(c)]);
  write('companies.json', { comps, names: namesOut, holy, depart, draws, roles });
}
{
  const cls = [];
  for (let i = 0; i < 200; i++) {
    const res = {
      id: `L${int(0, 9999)}.${pick(['', 't', 'w'])}${int(0, 300)}`,
      job: pick(['priest', 'guildsman', 'keeper', 'adventurer', 'guildsman']),
      cls: R() < 0.2 ? int(128, 145) : null,
      faction: R() < 0.1 ? undefined : pick([40, 41, 411, 0, 99, 368]),
    };
    cls.push([res.id, res.job, res.cls, res.faction ?? null, looks.townClassOf(res)]);
  }
  const still = [];
  for (let i = 0; i < 200; i++) {
    const res = { job: pick(['beggar', 'merchant', 'crafter', 'fisher', 'labourer', 'priest', 'courier']), work: R() < 0.7 ? int(1, 5) : null };
    const e = R() < 0.05 ? null : { kind: pick(['beg', 'stall', 'social', 'work']), at: R() < 0.2 ? null : { building: int(1, 5) } };
    still.push([res.job, res.work, e ? e.kind : null, e?.at?.building ?? null, looks.stillRoleOf(res, e)]);
  }
  const flats = [];
  for (let i = 0; i < 200; i++) {
    const res = { id: `L${int(0, 9999)}.t${int(0, 300)}`, sex: pick(['male', 'female']) };
    const role = pick(Object.keys(looks.STILL_FLATS));
    flats.push([res.id, res.sex, role, looks.stillFlatOf(res, role)]);
  }
  write('looks.json', { cls, still, flats });
}
{
  const cases = [];
  for (let i = 0; i < 70; i++) {
    const job = pick([...Object.keys(lives.HAZARD), ...Object.keys(lives.ROAD_HAZARD), 'keeper']);
    const id = `L${int(1, 9999)}.t${int(0, 60)}${R() < 0.3 ? `~${int(0, 40)}` : ''}`;
    const res = { id, town: int(1, 9999), slot: int(0, 60), job };
    // a hazard many times the game's, so deaths fall within a few dozen cycles
    const turns = R() < 0.5 ? null : {
      spared: new Set(), fallen: new Set(), slain: new Map(), died: new Map(), killed: new Map(),
    };
    if (turns) for (let k = 0; k < 6; k++) {
      const key = lives.turnKey(res, int(0, 40));
      const which = pick(['spared', 'fallen', 'slain', 'died', 'killed']);
      if (which === 'spared' || which === 'fallen') turns[which].add(key);
      else turns[which].set(key, { t: int(0, 99999) });
    }
    const out = [];
    for (let k = 0; k < 41; k++) {
      const p = lives.placeAt(res, k, turns ?? undefined);
      out.push([p.vacant, p.holder, p.dies, p.diced, p.since, p.hand, lives.fateHits(res, k, turns ?? undefined), lives.deathCounted(res, k, turns ?? undefined)]);
    }
    cases.push({
      res,
      turns: turns && {
        spared: [...turns.spared], fallen: [...turns.fallen],
        slain: [...turns.slain].map(([k, v]) => [k, v.t]), died: [...turns.died].map(([k, v]) => [k, v.t]), killed: [...turns.killed].map(([k, v]) => [k, v.t]),
      },
      out,
    });
  }
  const keys = ['L1.t2', 'L1.t2~3', 'L1.t2~', 'L1~2~3', 'x~a', '~5', 'L5.w9~12'].map((id) => [id, lives.placeKeyOf({ id })]);
  write('lives.json', { cases, keys });
}
{
  const minted = [];
  for (let i = 0; i < 40; i++) {
    const res = { id: `L${int(0, 999)}.t${int(0, 40)}${R() < 0.4 ? `~${int(1, 9)}` : ''}`, name: pick(['Ada Lark', 'Bo', 'Celia Moss']), town: int(-3, 999), home: R() < 0.6 ? int(1, 40) : undefined };
    minted.push([res.id, res.name, res.town, res.home ?? null, ks.mintKeepsake(res)]);
  }
  const found = [];
  for (let i = 0; i < 120; i++) {
    const items = Array.from({ length: int(0, 5) }, () => {
      if (R() < 0.2) return { templateIndex: 1800 };
      if (R() < 0.1) return { templateIndex: 5, livingKeepsake: { id: 'L1.t1', name: 'x', town: 1, home: 1 } };
      return ks.mintKeepsake({ id: `L${int(1, 2)}.t${int(0, 4)}${R() < 0.3 ? '~2' : ''}`, name: 'N', town: int(1, 2), home: R() < 0.7 ? int(1, 2) : undefined });
    });
    const town = int(1, 2),
      home = R() < 0.9 ? int(1, 2) : null,
      holder = `L${town}.t${int(0, 4)}`;
    const homes = R() < 0.5 ? Object.fromEntries(Array.from({ length: 5 }, (_, k) => [`L${town}.t${k}`, int(1, 2)])) : null;
    const it = ks.keepsakeFor(items, town, home, holder, homes ? (id) => homes[id] ?? null : null);
    found.push([
      items.map((x) => [x.templateIndex, x.livingKeepsake ? [x.livingKeepsake.id, x.livingKeepsake.name, x.livingKeepsake.town, x.livingKeepsake.home] : null]),
      town, home, holder, homes, it ? items.indexOf(it) : null,
    ]);
  }
  write('keepsake.json', { minted, found });
}
{
  const town = townsList[0];
  const residents = census.townCensus(town, randomBuildings(60), null);
  noteAll(town, residents);
  const told = Array.from({ length: 60 }, () => ({ door: int(1, 900), t: int(0, 20) * 1440 + int(-2000, 3000) + (R() < 0.2 ? 0.5 : 0), seed: int(-5, 0xffffffff) }));
  const visits = [];
  for (const day of [0, 1, 2, 3, 5, 9, 14]) visits.push([day, pat.patronVisits(told, day, residents)]);
  const ofs = told.map((v) => pat.patronOf(v.seed, residents)?.id ?? null);
  const words = [[{ name: 'Ada' }, 'Wayrest'], [{ name: 'Ada' }, ''], [null, 'Wayrest'], [{}, ''], [{ name: '' }, 'X']].map(([r, t]) => [r?.name ?? null, t, pat.patronWords(r, t)]);
  write('patrons.json', { town: 0, buildings: null, residents: residents.map(resRow), told, visits, ofs, words, empty: pat.patronOf(5, []) });
}
{
  const townOf = (mapId) => townsList.find((t) => t.mapId >>> 0 === mapId) ?? null;
  const ids = [];
  for (let i = 0; i < 160; i++) {
    const town = pick(townsList.filter((t) => t.mapId >= 0));
    const roll = pick(['', 't', 'w', 't', 'q']);
    const roster = census.travellerRoster(town);
    const slot = roll === 't' && roster.length ? pick(roster).slot : int(0, 40);
    ids.push(`L${town.mapId >>> 0}.${roll}${slot}${R() < 0.2 ? `~${int(0, 9)}` : ''}`);
  }
  ids.push('L12345678.t1', 'nonsense', 'L1.x5', 'L001.t02', 'L5.', 'L5.t', 'L5.5~', 'L1234.t0~0');
  for (const id of ids) {
    const r = people.residentOfId(id, townOf);
    if (r) askName(townOf(r.town), r, /~(\d+)$/.exec(id)?.[1] != null ? Number(/~(\d+)$/.exec(id)[1]) : null);
  }
  const regards = Object.fromEntries(ids.map((id) => [id, (R() - 0.5) * 220]));
  const entries = ids.map((id) => ({ id, seen: int(-5, 30) }));
  const died = new Map(),
    slain = new Map();
  for (const id of ids.slice(0, 40)) {
    const r = people.residentOfId(id, townOf);
    if (!r) continue;
    if (R() < 0.3) died.set(`${lives.placeKeyOf(r)}@${int(0, 9)}`, { t: 1, who: R() < 0.9 ? r.name : '' });
    if (R() < 0.2) slain.set(`${lives.placeKeyOf(r)}@${int(0, 9)}`, { t: 1, who: r.name });
  }
  died.set('noat', { who: 'x' });
  const rel = { entries: () => entries, regard: (id) => regards[id], turns: () => ({ died, slain }) };
  const page = people.peoplePage(rel, 20, townOf);
  const rowOut = (p) => [p.id, p.name, p.town, p.standing, p.regard, p.days, p.fate, p.words, p.company];
  const minted = ids.map((id) => {
    const r = people.residentOfId(id, townOf);
    return [id, r ? resRow(r) : null];
  });
  const badges = [45.7, 39.5, -0.4, -40, -70.2, 100, NaN, Infinity, 0, -99.9].flatMap((r) =>
    ['friend', 'neutral', 'enemy', 'hostile', 'toString', ''].map((s) => [Number.isFinite(r) ? r : String(r), s, people.regardBadge({ regard: r, standing: s })]),
  );
  const words = [];
  for (const fate of ['slain', 'died', null])
    for (const standing of ['friend', 'hostile', 'enemy', 'neutral'])
      for (const days of [0, 1, 2, 17]) words.push([fate, standing, days, people.personWords({ fate, standing, days })]);
  const cards = fw.friendCards(ids.slice(0, 30), townOf, (p) => (p.living.res.slot % 3 === 0 ? [{ topic: 'court' }] : [{ topic: 'x' }]));
  const lines = [['Ada Lark', true], ['Bo', false], ['{name}', true]].map(([name, court]) => [name, court, fw.friendLine({ name, court })]);
  write('people.json', {
    ids,
    regards: Object.entries(regards),
    entries: entries.map((e) => [e.id, e.seen]),
    died: [...died].map(([k, v]) => [k, v.who ?? '']),
    slain: [...slain].map(([k, v]) => [k, v.who ?? '']),
    page: { friends: page.friends.map(rowOut), enemies: page.enemies.map(rowOut), known: page.known.map(rowOut), companies: page.companies },
    minted,
    badges,
    words,
    cards: cards.map((c) => [c.name, c.court]),
    lines,
  });
}

write('world.json', world);
