// The living town (crates/dfo-society lw_living_*): src/systems/livingWorld/livingTown.js run over generated towns
// frame by frame - the street laid, its words, the player's deeds among its people - and written down for
// tests/living.rs to replay against the same hooks. Three towns: one on the Bay, one past it (a map id past 2^31),
// and a capital's slice past it (a town of quarters). Their navgrids come from a seeded stream; nothing reads
// ARENA2. The census's names come in as the questions asked and the JS's answers (world.json), as in
// society_town.fixture.mjs.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as census from '../../src/systems/livingWorld/census.js';
import * as lt from '../../src/systems/livingWorld/livingTown.js';
import { createRelations } from '../../src/systems/livingWorld/relations.js';
import { placeKeyOf } from '../../src/systems/livingWorld/lives.js';
import { mintKeepsake } from '../../src/systems/livingWorld/keepsake.js';
import { lwSeed, textSeed } from '../../src/systems/livingWorld/seed.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { NAV_CELL } from '../../src/world/city/cityNavigation.js';
import { POP_RECYCLE_DISTANCE, POP_VISIBLE_RANGE, POP_PER_16_BLOCKS, maxPopulationFor, popAllowChange } from '../../src/systems/town/townPopulation.js';
import { PERSON_MOVE_SPEED } from '../../src/characters/mobile/mobilePerson.js';
import { isCapitalPlaceId, CAPITAL_LANE } from '../../src/world/capitalLane.js';
import { DIVINES } from '../../src/systems/guild/guildFactions.js';
import { areaRace, theatreOfArea, areaAt } from '../../src/world/worldWide/worldGrid.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { nameBankOfArea } from '../../src/characters/areaNameBank.js';
import { seededPersonName } from '../../src/characters/personNames.js';
import { folkOfArea, folkOfRegion, withZone, folkKeyOf, folkNameBank } from '../../src/characters/provinceFolk.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_living');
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
const R = caseRng(0x11fe7);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];
const B = BUILDING_TYPES;
const num = (x) => (Number.isFinite(x) ? x : Number.isNaN(x) ? 'NaN' : x > 0 ? 'Infinity' : '-Infinity');

// ─── THE OUTSIDE LAWS THE PORT KEEPS AS CONSTANTS ─────────────────────────────────────────────────────────────────────
const capital = ((CAPITAL_LANE << 20) | 0x80000 | 5) >>> 0;
write('tables.json', {
  recycle: POP_RECYCLE_DISTANCE,
  visible: POP_VISIBLE_RANGE,
  per16: POP_PER_16_BLOCKS,
  speed: PERSON_MOVE_SPEED,
  lane: CAPITAL_LANE,
  navCell: NAV_CELL,
  divines: Object.entries(DIVINES),
  maxPop: [0, 1, 15, 16, 31, 32, 48, 64, 65, 200, 3.5].map((b) => [b, maxPopulationFor(b)]),
  cap: [0, 1, 9, 15, 16, 20, 30, 53, 54, 70, 200, 16.7].map((b) => [b, lt.livingStreetCap(b)]),
  allow: Array.from({ length: 40 }, () => {
    const dx = (R() - 0.5) * 300, dz = (R() - 0.5) * 300, yaw = (R() - 0.5) * 12;
    return [dx, dz, yaw, popAllowChange(dx, dz, yaw)];
  }),
  capital: [0, capital, capital ^ 0x80000, 874512384, 4000000123, -1, 0x34180000 + 0x7ffff].map((id) => [id, isCapitalPlaceId(id)]),
  gap: Array.from({ length: 30 }, () => {
    const e = { from: { x: R() * 100, z: R() * 100 }, to: { x: R() * 100, z: R() * 100 }, t0: int(0, 100), t1: int(0, 200) };
    const p = [R() * 120 - 10, 0, R() * 120 - 10], t = int(-20, 220);
    return [e.from.x, e.from.z, e.to.x, e.to.z, e.t0, e.t1, p[0], p[2], t, lt.walkGap(e, p), lt.walkNear(e, t, p)];
  }),
  household: [[{ household: 'Lark', home: 3 }, 'Lark'], [{ home: 12 }, 'H12'], [{ home: null }, null], [{}, null], [{ home: 0 }, 'H0']].map(([r, w]) => {
    if (lt.householdKeyOf(r) !== w) throw new Error('householdKeyOf');
    return [r.household ?? null, r.home ?? null, w];
  }),
});

// ─── THE WORLD THE CENSUS ASKS ────────────────────────────────────────────────────────────────────────────────────────
const world = { areaRace: {}, theatre: {}, bank: {}, biome: {}, names: {}, full: {} };
const askArea = (a) => {
  if (a == null) return;
  if (Number.isInteger(a)) world.areaRace[a] = areaRace(a) ?? null;
  world.theatre[a] = theatreOfArea(a);
  world.bank[a] = nameBankOfArea(a);
};
const askTown = (town) => {
  askArea(town.area ?? town.region ?? -1);
  if (town.area != null) askArea(town.area);
  if (Number.isFinite(town.px) && Number.isFinite(town.py))
    world.biome[`${Math.floor(town.px)},${Math.floor(town.py)}`] = tamrielBiomeAt(Math.floor(town.px), Math.floor(town.py))?.key ?? null;
};
const askName = (town, r, gen = null) => {
  const seed = gen == null ? lwSeed(town.mapId >>> 0, r.roll.charCodeAt(0), r.slot) : lwSeed(town.mapId >>> 0, r.roll.charCodeAt(0), r.slot, 0x67656e, gen);
  const folk = withZone(town.area != null ? folkOfArea(town.area) : folkOfRegion(town.region ?? -1), town.px, town.py);
  const region = town.area ?? town.region ?? -1;
  const bank = folk ? folkNameBank(r.race) : nameBankOfArea(region);
  const home = folkKeyOf(folk);
  const srand = (seed ^ 0x5eed1e55) >>> 0 || 1;
  const name = seededPersonName(seed ^ 0x5eed1e55, bank, r.gender, { race: r.race, region, home });
  if (name !== r.name) throw new Error(`name read again differs: ${name} vs ${r.name}`);
  world.names[`${srand}|${bank}|${r.gender}|${r.race}|${region}|${home ?? ''}`] = name;
};
const resRow = (r) => [
  r.id, r.town, r.slot, r.roll, r.name, r.gender, r.sex, r.race, r.variant, r.archive, r.face, r.guard, r.job,
  r.home, r.work, r.temper, r.social, r.pious, r.drink, r.cls, r.level, r.faction, r.civvies ?? null,
];
const townRow = (t) => ({
  mapId: t.mapId, name: t.name ?? null, px: t.px ?? null, py: t.py ?? null, type: t.type ?? null, region: t.region ?? null,
  area: t.area ?? null, people: t.people ?? null, blocks: t.blocks, port: !!t.port,
});

// ─── THE TOWNS' GRIDS ─────────────────────────────────────────────────────────────────────────────────────────────────
/** A town's navgrid: streets, buildings (their footprints shut, a door on one side), water, and where asked a wall
 *  that splits it in two (a town of quarters). */
function makeTown(bw, bh, { wall = false, water = true, lots = 11 } = {}) {
  const W = 64 * bw, H = 64 * bh;
  const grid = new Uint8Array(W * H).fill(1 << 4);
  const shut = (x0, y0, x1, y1) => {
    for (let y = Math.max(0, y0); y <= Math.min(H - 1, y1); y++) for (let x = Math.max(0, x0); x <= Math.min(W - 1, x1); x++) grid[y * W + x] = 0;
  };
  if (water) shut(0, 0, W - 1, int(2, 6));
  if (wall) shut(Math.floor(W / 2), 0, Math.floor(W / 2) + 1, H - 1);
  const doors = [], buildings = [];
  const kinds = [B.Tavern, B.Tavern, B.Temple, B.GuildHall, B.GuildHall, B.Palace, B.Alchemist, B.Armorer, B.Bank, B.Bookseller, B.GeneralStore,
    B.Library, B.WeaponSmith, B.GemStore, B.PawnShop, B.ClothingStore, B.FurnitureStore];
  let key = 100;
  for (let ly = 10; ly < H - 8; ly += lots) {
    for (let lx = 3; lx < W - 8; lx += lots) {
      if (R() < 0.2) continue;
      const w = int(3, 6), h = int(3, 6);
      if (wall && lx <= W / 2 + 2 && lx + w >= W / 2 - 1) continue;
      shut(lx, ly, lx + w - 1, ly + h - 1);
      const type = R() < 0.5 ? int(B.House1, B.House6) : pick(kinds);
      const k = (key += int(1, 9));
      const factionId = type === B.GuildHall ? pick([40, 41, 411]) : type === B.Temple ? pick([21, 22, 24, 26]) : 0;
      buildings.push({ key: k, type, quality: int(0, 20), factionId });
      const side = int(0, 3);
      const mx = (lx + w / 2) * NAV_CELL, mz = (ly + h / 2) * NAV_CELL;
      const d = side === 0 ? { x: mx, z: ly * NAV_CELL, nx: 0, nz: -1 } : side === 1 ? { x: mx, z: (ly + h) * NAV_CELL, nx: 0, nz: 1 }
        : side === 2 ? { x: lx * NAV_CELL, z: mz, nx: -1, nz: 0 } : { x: (lx + w) * NAV_CELL, z: mz, nx: 1, nz: 0 };
      doors.push({ key: k, x: d.x + R() * 0.2, z: d.z + R() * 0.2, nx: d.nx, nz: d.nz });
    }
  }
  const nav = { width: W, height: H, grid, weightAt: (gx, gy) => grid[gy * W + gx] >> 4 };
  return { nav, doors, buildings };
}
const walkBits = (nav) => Array.from(nav.grid, (g) => (g >> 4 > 0 ? '1' : '0')).join('');

// ─── A BODY (the scene's ResidentWalker as far as the town sets it) ───────────────────────────────────────────────────
const groundY = (x, z) => 0.01 * x - 0.02 * z;
class Body {
  constructor(archive, guard) {
    this.pos = [0, 0, 0]; this.yaw = 0; this.moving = false; this.pace = 1; this.archive = archive; this.ownArchive = archive;
    this.classArchive = archive; this.guard = guard; this.gender = 0; this.nameNPC = ''; this.personFaceRecordId = 0;
    this._talkSeed = undefined; this.cls = null; this.armed = false; this.stillLook = null; this.stillRole = null;
    this.attending = false; this.living = null; this.pickpocketAttempted = false;
  }
  setIdentity(archive, guard) {
    this.archive = archive; this.guard = guard; this.ownArchive = archive; this.classArchive = archive;
    this.armed = false; this.cls = null; this.stillLook = null; this.stillRole = null;
  }
  arm(look) {
    if (look) { this.classArchive = look.archive; this.cls = look.mobileType; this.armed = true; }
    else if (this.armed) { this.classArchive = this.ownArchive; this.cls = null; this.armed = false; }
    if (!this.stillLook) this.archive = this.classArchive;
  }
  still(look, role = null) {
    this.stillRole = look ? role : null;
    if (look) { this.stillLook = look; this.archive = look.archive; }
    else if (this.stillLook) { this.stillLook = null; this.archive = this.classArchive; }
  }
  groundY(x, z) { return groundY(x, z); }
  update() { return null; }
}
const bodyRow = (p) => [p.pos[0], p.pos[1], p.pos[2], p.yaw, p.moving, p.pace, p.archive, p.guard, p.cls, p.stillLook?.archive ?? null,
  p.stillLook?.record ?? null, p.stillRole, p.attending, p._talkSeed ?? null, p.nameNPC, p.personFaceRecordId, p.gender];
const rowRow = (r, i) => [i, r.res?.id ?? null, r.active, r.visible, r.scheduleEnable, r.scheduleRecycle, r.arrival, !!r.paused, !!r.halt,
  r.side ?? 0, r.flee ? [r.flee.at, r.flee.left, r.flee.from] : null, bodyRow(r.person)];

// ─── THE TOWNS ────────────────────────────────────────────────────────────────────────────────────────────────────────
const specs = [
  { name: 'Baytown', def: { mapId: 4242, name: 'Baytown', region: 17, people: 3, blocks: 20, type: 0, port: true, px: 300.4, py: 200.9 }, grid: [2, 2, {}], region: 'Daggerfall', crews: true, roads: true },
  { name: 'Colovia', def: { mapId: 4000000123, name: 'Colovia', area: areaAt(1500, 900, () => -1), region: -1, people: 2, blocks: 12, type: 2, px: 1500.5, py: 900.5, port: true }, grid: [2, 2, { lots: 12 }], region: 'Colovia', harbour: true, roads: true },
  { name: 'Capital', def: { mapId: capital, name: 'Imperial Slice', area: areaAt(1800, 1800, () => -1), region: -1, people: 3, blocks: 9, type: 0, px: 1800.2, py: 1800.7 }, grid: [3, 2, { wall: true, lots: 12, water: false }], region: 'Cyrodiil', roads: false },
];

const towns = [];
for (const spec of specs) {
  const town = spec.def;
  askTown(town);
  const made = makeTown(...spec.grid);
  // the hooks' live state, the frames move it
  const live = { clock: 0, rate: 0.2, player: [0, 0, 0], dangers: null, patrons: null };
  const dead = new Map();
  const asked = new Set();
  /** @type {Map<number, any>} */
  const roadsByDay = new Map();
  const roadsLog = {};
  let rel = null;
  const stranger = census.townCensus({ mapId: 777, name: 'Wayrest', region: 18, people: 3, blocks: 30, type: 0 }, made.buildings, null);
  askTown({ mapId: 777, region: 18 });
  for (const r of stranger) askName({ mapId: 777, region: 18 }, r);
  const visitorsOf = (day, town0) => {
    const out = [];
    const exitsYaw = [0, Math.PI / 2, Math.PI, -Math.PI / 2, 2.5];
    for (let k = 0; k < 6; k++) {
      const res = stranger[(day * 7 + k * 13) % stranger.length];
      const inT = day * 1440 + 240 + 200 + k * 55, outT = inT + 300 + k * 40;
      out.push({ res, inT, outT, yaw: exitsYaw[k % exitsYaw.length], dock: k === 5 && town0.port, trip: { from: { name: 'Wayrest', mapId: 777 }, party: [] } });
    }
    for (const v of out) v.trip.party = out.map((w) => w.res);
    return out;
  };
  const townRef = { residents: [] };
  const roadsOf = (day) => {
    if (!roadsByDay.has(day)) {
      const travellers = townRef.residents.filter((r) => r.roll === 't');
      const away = new Map();
      travellers.slice(0, 8).forEach((r, k) => {
        const t0 = day * 1440 + 240 + 120 + k * 70;
        away.set(r.id, [{ t0, t1: t0 + 240 + k * 15, yaw: k * 0.9 - 3, armed: k % 2 === 0, dock: k === 3 && !!town.port }]);
      });
      const holders = new Map();
      if (travellers[8]) holders.set(travellers[8].id, null);
      if (travellers[9]) holders.set(travellers[9].id, { ...travellers[9], id: `${travellers[9].id}~${day}`, name: 'Newcomer Hale' });
      const news = [
        { kind: 'won', who: 'Ada Lark', foe: 'Orc', place: 'Wayrest', t: day * 1440 + 240 + 300 },
        { kind: 'fled', who: 'Bo Tamm', foe: 'Harpy', place: 'Sentinel', t: day * 1440 + 240 + 900, id: `trip${day}` },
      ];
      roadsByDay.set(day, { away, visitors: visitorsOf(day, town), holders, news, places: ['Wayrest', 'Sentinel', 'Glenpoint'] });
      const w = roadsByDay.get(day);
      roadsLog[day] = {
        away: [...w.away].map(([id, l]) => [id, l.map((x) => [x.t0, x.t1, x.yaw, x.armed, x.dock])]),
        visitors: w.visitors.map((v) => [resRow(v.res), v.inT, v.outT, v.yaw, v.dock, v.trip.from.name]),
        holders: [...w.holders].map(([id, x]) => [id, x ? resRow(x) : null]),
        news: w.news,
        places: w.places,
      };
    }
    // ROADS-MISS: the first ask of a day finds its ways still being asked
    if (!asked.has(day)) { asked.add(day); return undefined; }
    return roadsByDay.get(day);
  };
  const crews = spec.crews ? stranger.slice(20, 24).map((res, k) => ({ res, inT: 3 * 1440 + 240 + 100 + k * 30, outT: 3 * 1440 + 240 + 900 + k * 20, berth: { lane: { key: k < 2 ? 'L1' : 'L2' }, k: k % 2 } })) : [];
  const extraRes = census.mintResident(town, 'h', 9000, 'labourer', { home: made.buildings.find((b) => b.type >= B.House1 && b.type <= B.House6)?.key ?? null });
  askName(town, extraRes);
  const extra = [{ ...extraRes, household: 'Lark' }];
  const family = [{ kind: 'born', kin: true, house: 'Lark', who: 'Tam', foe: '', place: '', t: 3 * 1440 + 400 }];
  const carried = [{ from: { mapId: 777, name: 'Wayrest', region: 18 }, inT: 3 * 1440 + 240 + 100, outT0: 3 * 1440 + 100, courier: false,
    news: [{ kind: 'won', who: 'Cal Reed', foe: 'Giant', place: 'Wayrest', t: 3 * 1440 }], relay: [] }];
  const hooks = {
    town, buildings: made.buildings, doors: made.doors,
    makePerson: (archive, guard) => new Body(archive, guard),
    clock: () => live.clock, rate: () => live.rate, mpm: 6.5,
    relations: () => rel, playerName: () => 'Ada Lark', weather: () => 'rain', townName: town.name, regionName: spec.region,
    armOf: (res) => ({ mobileType: res.cls, basics: null, archive: 500 + (res.cls % 7), frameCount: () => 4 }),
    flatOf: (flat) => ({ archive: flat.archive, record: flat.record, frameCount: 4 }),
    ashore: (res) => (res.job === 'sailor' ? ['home', 'sea', 'abroad'][textSeed(res.id) % 3] : null),
    holderOf: (res, day) => {
      const k = (textSeed(res.id) + day) % 29;
      return k === 0 ? null : k === 1 ? { ...res, id: `${res.id}~${day}`, name: 'Newcomer Vane' } : res;
    },
    deadAt: (res, t) => dead.has(res.id) && t >= dead.get(res.id),
    slay: (res, t, seen) => { dead.set(res.id, t); rel.turn('slain', `${placeKeyOf(res)}@0`, { t, seen, who: res.name }); },
    killed: (res, t) => { dead.set(res.id, t); rel.turn('killed', `${placeKeyOf(res)}@0`, { t, seen: false, who: res.name }); },
    sees: (a, b) => ((Math.floor(a[0]) + Math.floor(b[2])) & 3) !== 0,
    legalStanding: (region) => ({ rep: region === 17 ? 15 : 5, known: false }),
    keepsakes: () => keepsakes, takeKeepsake: (item) => { keepsakes = keepsakes.filter((x) => x !== item); },
    extraPeople: () => (spec.crews ? extra : null),
    familyNews: () => family,
    chapterOf: (f) => ({ band: ['failing', 'steady', 'thriving', 'ascendant'][f % 4], name: `the Guild ${f}`, event: f % 5 === 0 ? 'feast' : null, shut: f % 7 === 0 }),
    econBandOf: () => 'Booming',
    dangers: () => live.dangers,
    patronsOf: () => live.patrons,
    carriedOf: () => carried,
  };
  if (spec.roads) hooks.tripsOf = (day) => roadsOf(day);
  if (spec.crews) hooks.crews = () => crews;
  if (spec.harbour) hooks.harbour = () => ({ x: 40, z: 1 });
  let keepsakes = [];
  const lt0 = new lt.LivingTown(made.nav, hooks);
  townRef.residents = lt0.residents;
  for (const r of lt0.residents) askName(town, r, /~(\d+)$/.exec(r.id)?.[1] != null ? Number(/~(\d+)$/.exec(r.id)[1]) : null);
  // the relations: some of the town friends, some enemies, deeds of its region and of its own
  const ids = lt0.residents.map((r) => r.id);
  const record = { v: 1, people: {}, turns: {} };
  for (let k = 0; k < 30; k++) record.people[ids[(k * 37) % ids.length]] = { r: k % 3 === 0 ? 60 : k % 3 === 1 ? -70 : 10, met: 1, seen: 2 };
  const region = town.area ?? town.region;
  record.turns.routed = [[`O${region >>> 0}.band1`, 3 * 1440 + 100, 'the Red Hand']];
  record.turns.held = [[`R${(town.region ?? -1) >>> 0}.trip9`, 3 * 1440 + 50, 'Mira Holt']];
  record.turns.home = [[`L${town.mapId >>> 0}.h3@home`, 3 * 1440 + 10, 'Old Tess']];
  record.turns.died = [[`${placeKeyOf(lt0.residents[5])}@0`, 3 * 1440 + 20, 1, '']];
  const recordJson = JSON.stringify(record);
  rel = createRelations(JSON.parse(recordJson));
  // a keepsake of one of a household's own, for the moment it is carried home
  const homed = lt0.residents.filter((r) => r.roll === 'h' && r.home != null);
  const kin = homed.find((r) => homed.some((o) => o !== r && o.home === r.home));
  if (kin) {
    const fallen = homed.find((o) => o !== kin && o.home === kin.home);
    keepsakes = [{ templateIndex: 5 }, mintKeepsake({ ...fallen, id: `${fallen.id}~3` })];
  }
  const keepsakesRow = keepsakes.map((x) => [x.templateIndex, x.livingKeepsake ? [x.livingKeepsake.id, x.livingKeepsake.name, x.livingKeepsake.town, x.livingKeepsake.home ?? null] : null]);

  // ─── THE VISITS ─────────────────────────────────────────────────────────────────────────────────────────────────────
  const places = lt0.places;
  const start = places.square ?? places.social[0] ?? [...places.doors.values()][0];
  const tavernKeys = [...places.doors.keys()].filter((k) => places.types.get(k) === B.Tavern);
  const doorKeys = [...places.doors.keys()];
  const visits = [
    { t0: 3 * 1440 + 8 * 60, rate: 6, frames: 22, dt: 0.25, vx: 1.3, vz: 0.4, patrons: { v: 1, told: [{ door: doorKeys[2] ?? 0, t: 1 * 1440 + 700, seed: 99 }, { door: doorKeys[5] ?? 0, t: 1 * 1440 + 800, seed: 12345 }], traders: doorKeys.slice(0, 4) } },
    { t0: 3 * 1440 + 12 * 60 + 7, rate: 0.2, frames: 22, dt: 0.25, vx: -0.6, vz: 1.1, events: true, patrons: { v: 2, told: [{ door: doorKeys[2] ?? 0, t: 1 * 1440 + 700, seed: 99 }], traders: doorKeys.slice(1, 3) } },
    { t0: 3 * 1440 + 18 * 60 + 30, rate: 2, frames: 20, dt: 0.3, vx: 0.2, vz: -1.3, danger: [4, 12], later: true },
    { t0: 4 * 1440 + 3 * 60 + 50, rate: 12, frames: 18, dt: 0.25, vx: 1.0, vz: 1.0 },
  ];
  const visitsOut = [];
  for (const [vi, v] of visits.entries()) {
    live.clock = v.t0;
    live.rate = v.rate;
    live.patrons = v.patrons ?? null;
    const p0 = [start.x + vi * 3, 0, start.z - vi * 2];
    const frames = [];
    for (let f = 0; f < v.frames; f++) {
      const player = [p0[0] + v.vx * f * v.dt * 2, 0, p0[2] + v.vz * f * v.dt * 2];
      live.player = player;
      live.dangers = v.danger && f >= v.danger[0] && f < v.danger[1] ? [[player[0] + 6, player[2] + 3], [player[0] - 40, player[2]]] : null;
      const viewYaw = f * 0.37 + vi;
      const seats = lt0.update(v.dt, player, viewYaw, [player[0], 1.6, player[2]], true, (person) => Math.hypot(person.pos[0] - player[0], person.pos[2] - player[2]) < 2);
      const said = lt0.speech([player[0], 1.6, player[2]]).map((s) => [lt0.pool.findIndex((r) => r.person === s.person), s.text, s.kind]);
      const events = [];
      if (v.events) {
        const vis = lt0.pool.map((r, i) => [r, i]).filter(([r]) => r.visible && r.res);
        const first = (fn) => vis.find(([r]) => fn(r.res))?.[1] ?? null;
        const ev = (op, i, arg, fn) => { if (i != null) events.push([op, i, arg ?? null, fn()]); };
        if (f === 3) {
          const i = first(() => true); ev('talked', i, null, () => lt0.talked(lt0.pool[i].person));
          const j = vis[1]?.[1] ?? null; ev('toned', j, 1, () => lt0.toned(lt0.pool[j].person, 1));
          const k = vis[2]?.[1] ?? null; ev('toned', k, -1, () => lt0.toned(lt0.pool[k].person, -1));
          ev('toned', i, 0, () => lt0.toned(lt0.pool[i].person, 0));
        }
        if (f === 5) { const i = first((r) => !r.guard); ev('caught', i, null, () => lt0.caught(lt0.pool[i].person)); }
        if (f === 7) { const i = first((r) => r.guard); ev('struck', i, null, () => lt0.struck(lt0.pool[i].person)); }
        if (f === 9) { const i = first((r) => !r.guard && r.roll === 'h'); ev('slain', i, null, () => lt0.slain(lt0.pool[i].person)); }
        if (f === 11) { const i = vis[3]?.[1] ?? null; ev('retire', i, null, () => lt0.retire(lt0.pool[i].person)); }
        if (f === 13) { const i = vis[4]?.[1] ?? null; if (i != null) { const res = lt0.pool[i].res; events.push(['lend', i, res.id, (lt0.lend(res), null)]); } }
        if (f === 15) { const i = first((r) => r.guard); ev('killed', i, null, () => lt0.killed(lt0.pool[i].person)); }
        if (f === 17) {
          for (const [r, i] of vis) if (r.visible && r.res) events.push(['moment', i, null, lt0.moment(r.person)]);
          for (const [r, i] of vis.slice(0, 6)) {
            events.push(['card', i, null, lt0.regardCard(r.person)]);
            events.push(['refuses', i, null, lt0.refuses(r.person)]);
          }
        }
        if (f === 19) {
          const lentId = frames.flatMap((x) => x.events).find((e) => e[0] === 'lend')?.[2];
          if (lentId) { const res = lt0.residentOf(lentId); events.push(['back', -1, lentId, res ? (lt0.back(res), res.id) : null]); }
          const ids2 = vis.slice(0, 2).map(([r]) => r.res.id);
          lt0.peerLend(new Set(ids2));
          events.push(['peerLend', -1, ids2, null]);
        }
        if (f === 21) { lt0.peerLend(new Set()); events.push(['peerLend', -1, [], null]); }
      }
      frames.push({
        player, viewYaw, clock: live.clock, dangers: live.dangers,
        seats: seats.map((s) => lt0.pool.findIndex((r) => r.person === s.person)),
        rows: lt0.pool.map(rowRow).filter((r) => r[2] || r[1] != null),
        said, events,
      });
      live.clock += v.dt * v.rate;
    }
    // what the town answers once the street has stood a while
    const t = live.clock;
    const day = lt0.dayOf(t);
    const people = lt0.peopleOf(day).map((r) => r.id);
    const sample = lt0.peopleOf(day).filter((_, k) => k % 11 === 0).slice(0, 24);
    const wheres = sample.map((r) => {
      const w = lt0.where(r, t, false);
      const e = lt0.entryOf(r, t);
      return [r.id, w ? [w.x, w.z, w.yaw, w.moving, !!w.pending, !!w.fromDoor, !!w.run, w.e.kind, w.e.t0] : null, e ? [e.e.kind, e.e.t0, e.e.t1, e.e.at?.key ?? null] : null];
    });
    const inside = doorKeys.slice(0, 12).map((k) => [k, lt0.insideAt(k, t).map((x) => [x.res.id, x.e.kind, x.e.t0])]);
    const lodgers = tavernKeys.map((k) => [k, lt0.lodgersAt(k, day).map((r) => r.id)]);
    const ctx = lt0.lineCtx(t);
    const repute = lt0.reputeAt(t);
    const regards = sample.slice(0, 10).map((r) => [r.id, lt0.regardOf(r, t)]);
    const kin = sample.slice(0, 8).map((r) => [r.id, lt0.kinOf(r).map((x) => x.id)]);
    const greetings = sample.slice(0, 12).map((r, k) => [r.id, lt0.greetingFor(r, t + k, k % 2 === 0)]);
    const sale = [99, 12345, 7, -3].map((s) => [s, lt0.patronOfSale(s, t - 2 * 1440)?.id ?? null]);
    const homes = ['Lark', 'Vane', '', 'x'].map((s) => [s, lt0.homeFor(s)]);
    const resOf = [...people.slice(0, 3), 'nobody', crews[0]?.res.id ?? 'none'].map((id) => [id, lt0.residentOf(id)?.id ?? null]);
    const wit = lt0.witnesses([live.player[0], 0, live.player[2]], null).map((r) => r.id);
    visitsOut.push({
      t0: v.t0, rate: v.rate, dt: v.dt, patrons: v.patrons ?? null, frames, t, day, people, wheres, inside, lodgers,
      ctx: { town: ctx.town ?? null, region: ctx.region ?? null, weather: ctx.weather, hour: ctx.hour, news: ctx.news, places: ctx.places, player: ctx.player },
      chapters: lt0.chapterNews(t), econ: lt0.econNews(t), deeds: lt0.deedNews(t), carried: lt0.carriedAt(t),
      repute: [repute.regard, repute.deeds], regards, kin, greetings, sale, homes, resOf, wit,
      beat: lt0.talkBeat(), types: doorKeys.slice(0, 6).map((k) => [k, lt0.typeOf(k)]).concat([[-5, lt0.typeOf(-5)]]),
    });
  }
  towns.push({
    name: spec.name,
    town: townRow(town),
    width: made.nav.width,
    height: made.nav.height,
    walk: walkBits(made.nav),
    doors: made.doors.map((d) => [d.key, d.x, d.z, d.nx, d.nz]),
    buildings: made.buildings.map((b) => [b.key, b.type, b.quality ?? null, b.factionId ?? null]),
    region: spec.region,
    hasRoads: !!spec.roads,
    hasCrews: !!spec.crews,
    hasHarbour: !!spec.harbour,
    residents: lt0.residents.map((r) => r.id),
    maxPopulation: lt0.maxPopulation,
    quarters: !!lt0.places.quarters,
    record: recordJson,
    roads: roadsLog,
    crews: crews.map((c) => [resRow(c.res), c.inT, c.outT, c.berth.lane.key, c.berth.k]),
    extra: spec.crews ? extra.map((r) => [resRow(r), r.household]) : null,
    family,
    carried,
    keepsakes: keepsakesRow,
    visits: visitsOut,
    rel: rel.snapshot(),
    dead: [...dead],
  });
}
write('towns.json', towns);
write('world.json', world);
