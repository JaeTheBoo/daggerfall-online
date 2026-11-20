// The living world's roads (crates/dfo-society lw_trips, lw_trouble, lw_outlaws, lw_caravan_door, lw_wagons,
// lw_deep_route, lw_carried, lw_relations_full): each case runs through the real JS and is written down for
// tests/trips.rs to match exactly. The towns, rosters, roads and ground are a small world generated here from a seeded
// stream (tests/trips.rs builds the same world from world.json and the same rules); nothing here reads ARENA2. The
// provinces' picture and the name banks the outlaws read are written as tables of the questions asked and the answers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as tr from '../../src/systems/livingWorld/trips.js';
import * as tb from '../../src/systems/livingWorld/trouble.js';
import * as ol from '../../src/systems/livingWorld/outlaws.js';
import * as cd from '../../src/systems/livingWorld/caravanDoor.js';
import * as wg from '../../src/systems/livingWorld/wagons.js';
import * as dr from '../../src/systems/livingWorld/deepRoute.js';
import * as ca from '../../src/systems/livingWorld/carried.js';
import { createRelations } from '../../src/systems/livingWorld/relations.js';
import { characterRelations } from '../../src/systems/livingWorld/regardClock.js';
import { lwSeed, textSeed } from '../../src/systems/livingWorld/seed.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { REGION_COUNT } from '../../src/systems/region/regionConditions.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { GENDERS } from '../../src/characters/nameHelper.js';
import { theatreAt, areaOfDistrict, districtOf, AREA_COUNT, DISTRICTS_ACROSS, WORLD_PIXEL_KEYS } from '../../src/world/worldWide/worldGrid.js';
import { nameBankOfArea } from '../../src/characters/areaNameBank.js';
import { seededPersonName } from '../../src/characters/personNames.js';
import { RANDOM_RECORD } from '../../src/characters/dungeonEnemies.js';
import { RANDOM_TREASURE_MARKER_RECORD } from '../../src/systems/loot/loot.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_trips');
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
const R = caseRng(0x7219);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (list) => list[Math.floor(R() * list.length)];

write('tables.json', {
  nativePerM: tr.NATIVE_PER_M,
  hitchN: wg.HITCH_N,
  cartFoot: wg.CART_FOOT_N,
  horseFoot: wg.HORSE_FOOT_N,
  regionCount: REGION_COUNT,
  crimes: Object.values(CRIMES),
  generalStore: BUILDING_TYPES.GeneralStore,
  pawnShop: BUILDING_TYPES.PawnShop,
  outlawClasses: ol.OUTLAW_CLASSES,
  leaderClasses: [MOBILE_TYPES.Nightblade, MOBILE_TYPES.Barbarian, MOBILE_TYPES.Rogue],
  genders: GENDERS,
  worldPixelKeys: WORLD_PIXEL_KEYS,
  areaCount: AREA_COUNT,
  districtsAcross: DISTRICTS_ACROSS,
  stopFoe: RANDOM_RECORD,
  stopTreasure: RANDOM_TREASURE_MARKER_RECORD,
  calendarMpm: tr.CALENDAR_MPM,
});

// ─── THE WORLD ─────────────────────────────────────────────────────────────────────────────────────────────────────────
// Two clusters: one on the Bay, one past its east edge (TAMRIEL-WIDE: the province picture's own theatre and area).
const towns = [];
const dungeons = [];
const NAMES = ['Ald', 'Bre', 'Cor', 'Dun', 'Eld', 'Fal', 'Gor', 'Hal', 'Ive', 'Jor', 'Kel', 'Lor'];
const place = (mapId, px, py, past) => {
  const roll = R();
  const type = roll < 0.3 ? 0 : roll < 0.75 ? 2 : roll < 0.88 ? 3 : 6;
  const blocks = type === 0 ? int(16, 40) : type === 2 ? int(4, 9) : type === 3 ? int(1, 3) : 1;
  const t = { mapId, name: `${pick(NAMES)}${pick(NAMES).toLowerCase()}`, px, py, type, blocks };
  if (past) {
    t.region = -1;
    const th = theatreAt(px, py);
    const [cx, cy] = districtOf(px, py);
    t.area = areaOfDistrict(th, cx, cy);
  } else t.region = t.area = px < 216 ? 17 : 18;
  if (type !== 6 && R() < 0.35) t.port = true;
  if (R() < 0.6) {
    t.w = Math.ceil(Math.sqrt(blocks));
    t.h = Math.max(1, Math.round(blocks / t.w));
  }
  return t;
};
for (let i = 0; i < 16; i++) towns.push(place(1000 + i, int(200, 232), int(150, 176), false));
for (let i = 0; i < 11; i++) towns.push(place(900000 + i, int(1125, 1158), int(172, 200), true));
// market towns a morning's walk from a few towns, for the carters
for (let i = 0; i < 4; i++) {
  const base = towns[i * 3];
  const m = place(1100 + i, base.px + 1, base.py + int(0, 1), false);
  towns.push({ ...m, type: 2, blocks: int(4, 8) });
}
for (let i = 0; i < 6; i++) dungeons.push({ mapId: 5000 + i, name: `Deep ${i}`, px: int(202, 230), py: int(152, 174), type: 7, blocks: 1, dungeonType: int(0, 17) });
for (let i = 0; i < 3; i++) dungeons.push({ mapId: 950000 + i, name: `Far deep ${i}`, px: int(1127, 1156), py: int(174, 198), type: 7, blocks: 1, dungeonType: int(0, 17) });

const CLASSES = [128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145];
const ARMED = new Set(['mercenary', 'adventurer', 'patrol', 'retainer', 'hunter', 'courier']);
const rosterJobs = (t) => {
  if (t.type === 6) return [];
  if (t.type === 0)
    return ['merchant', 'merchant', 'merchant', 'mercenary', 'mercenary', 'mercenary', 'mercenary', 'adventurer', 'adventurer',
      'adventurer', 'adventurer', 'adventurer', 'sailor', 'pilgrim', 'pilgrim', 'pilgrim', 'courier', 'courier', 'pedlar', 'carter',
      'carter', 'hunter', 'patrol', 'patrol', 'patrol', 'noble', 'noble', 'retainer', 'retainer', 'retainer', 'minstrel',
      'pedlar', 'pilgrim', 'adventurer', 'adventurer'];
  if (t.type === 2)
    return ['merchant', 'mercenary', 'adventurer', 'adventurer', 'pilgrim', 'courier', 'pedlar', 'carter', 'hunter', 'minstrel', 'adventurer'];
  return ['pedlar', 'pilgrim', 'hunter', 'merchant', 'adventurer'];
};
const rosters = new Map();
for (const t of towns) {
  const jobs = rosterJobs(t);
  const list = jobs.map((job, slot) => ({
    id: `T${t.mapId}.${slot}`,
    town: t.mapId >>> 0,
    slot,
    job,
    name: `${pick(NAMES)}a ${pick(NAMES)}son`,
    ...(ARMED.has(job) ? { cls: pick(CLASSES) } : {}),
    level: int(1, 12),
  }));
  // the last two adventurers of a city, and the last of a village, are the divers' wide rank
  const wideFrom = t.type === 0 ? jobs.length - 2 : t.type === 2 ? jobs.length - 1 : jobs.length;
  rosters.set(t.mapId, Object.assign(list, { wideFrom }));
}

const cheb = (a, px, py) => Math.max(Math.abs(a.px - px), Math.abs(a.py - py));
const KINDS = ['road', 'track', 'open'];
let pendingPair = null;
let waitingTown = null;
const routeOf = (a, b) => {
  if (pendingPair && a.mapId === pendingPair[0] && b.mapId === pendingPair[1]) return undefined;
  const dx = b.px - a.px, dy = b.py - a.py;
  const n = Math.max(Math.abs(dx), Math.abs(dy));
  if (n === 0 || n > 20 || (a.mapId + b.mapId) % 7 === 3) return null;
  const pixels = [], kinds = [];
  for (let i = 0; i <= n; i++) {
    const x = a.px + Math.floor((dx * i) / n + 0.5), y = a.py + Math.floor((dy * i) / n + 0.5);
    pixels.push({ x, y });
    kinds.push(KINDS[(((x + 2 * y) % 3) + 3) % 3]);
  }
  return { pixels, kinds };
};
const dryAt = (nx, nz) => {
  const gx = nx / 32768, gz = nz / 32768;
  const px = Math.floor(gx), pz = Math.floor(gz);
  const wet = (px * 7 + pz * 13) % 11 === 0 || (px % 4 === 1 && gx - px < 0.08);
  return !wet;
};
const lwfated = (res, k) => lwSeed(res.town, res.slot, k, 0x46415445) % 19 === 0;
const marketBands = ['Booming', 'Destitute', null, null];
const hideoutsKept = new Map();
const routs = new Map([['O17.0@0.0', { t: 155 * 1440 }], ['O18.0@0.0', { t: 120 * 1440 }], ['O18.0@0.1', { t: 135 * 1440 }]]);
const bandsSeen = new Map();
const keepBand = (b) => { if (b) bandsSeen.set(b.key, b); return b; };
const outlawWorld = {
  townsIn: (area) => towns.filter((t) => t.area === area),
  routeOf,
  townsNear: (px, py, r) => towns.filter((t) => cheb(t, px, py) <= r),
  dryAt,
};
const hideoutsFor = (area) => {
  if (!hideoutsKept.has(area)) hideoutsKept.set(area, ol.hideoutsOf(area, outlawWorld) ?? []);
  return hideoutsKept.get(area);
};
let book; // the trips' book of the run (`o`)
const troubleWorld = (cover) => ({
  climateAt: (px, py) => (((px + py * 2) % 5) + 5) % 5,
  foesOf: (q) => {
    if (q.climateIndex === 0) return null;
    const outFoes = [];
    for (let i = 0; i < q.size; i++) outFoes.push(Math.floor(q.rolls() * 30) + (q.dungeonType ?? 0));
    return outFoes;
  },
  foeLevel: (type, level) => level + (type % 3),
  dies: (m, trip) => lwfated(m, trip.k) && textSeed(m.id) % 3 !== 0,
  diced: (m, trip) => lwfated(m, trip.k),
  turnOf: (id) => (textSeed(id) % 6 === 0 ? 'won' : textSeed(id) % 6 === 1 ? 'lost' : null),
  covered: () => cover,
  bandAt: (trip, px, py, t) => {
    const b = ol.bandTrouble(trip, px, py, t, hideoutsFor(trip.from.area), routs);
    if (b) keepBand(b.band);
    return b;
  },
});
const world = {
  townsNear: (px, py, r) => {
    if (waitingTown != null && towns.some((t) => t.mapId === waitingTown && cheb(t, px, py) <= 0)) return [];
    return towns.filter((t) => cheb(t, px, py) <= r);
  },
  routeOf,
  rosterOf: (t) => rosters.get(t.mapId) ?? Object.assign([], { wideFrom: 0 }),
  templeTown: (t) => t.mapId % 3 === 0,
  holderOf: (res, k) => (lwSeed(res.town, res.slot, k, 0x484f4c44) % 13 === 0 ? null : res),
  dungeonsNear: (px, py, r) => dungeons.filter((d) => cheb(d, px, py) <= r),
  fated: lwfated,
  fate: (trip) => {
    const cover = tr.patrolCover(trip, world, book);
    if (cover === undefined) return undefined;
    return tb.troubledTrip(trip, tb.troubleOf(trip, troubleWorld(cover)));
  },
  lanesFrom: (t) => {
    if (!t.port) return [];
    return towns
      .filter((p) => p.port && p.mapId !== t.mapId)
      .map((p) => ({ to: p, len: Math.floor(Math.hypot(p.px - t.px, p.py - t.py) * 819.2 * 1.3), key: `${t.mapId}>${p.mapId}`, far: (t.px >= 1000) !== (p.px >= 1000) }));
  },
  dryAt,
  marketBandOf: (t, day) => marketBands[(((t.mapId + day) % 4) + 4) % 4],
  waiting: (t) => t.mapId === waitingTown,
  longPassages: true,
};
write('world.json', {
  towns,
  dungeons,
  rosters: [...rosters].map(([id, list]) => [id, list, list.wideFrom]),
  routs: [...routs].map(([k, v]) => [k, v.t]),
});

// ─── THE PURE LAWS ─────────────────────────────────────────────────────────────────────────────────────────────────────
const laws = [];
for (let i = 0; i < 120; i++) {
  const a = R() * 300000 - 2000, b = a + R() * 8000;
  laws.push({ walked: [a, b, tr.walkedMinutes(a, b)], when: [a, b - a, tr.whenWalked(a, b - a)] });
}
const paces = [0.05, 1, 3.25, 6.5, 10].map((m) => [m, tr.paceScale(m)]);
const nearKeys = [[100, 200, 3], [1140, 190, 18], [-300, 4000, 0], [8000, -8000, 6]].map(([x, y, r]) => [x, y, r, tr.livingNearKey(x, y, r)]);
const marketDays = [];
for (const t of towns) for (let d = 90; d < 104; d++) for (const band of ['Booming', 'Destitute', null]) marketDays.push([t.mapId, d, band, tr.marketDay(t, d, band)]);
const cycles = [];
const leaders = [];
for (const t of towns) {
  const roster = rosters.get(t.mapId);
  for (const res of roster) {
    for (const [day, scale] of [[100, 1], [117, 2], [-3, 1.5]]) cycles.push([res.id, day, scale, tr.cycleOf(res, day, scale)]);
    leaders.push([res.id, tr.leaderOf(res, roster)?.id ?? null, tr.contractOf(res, roster)?.id ?? null, tr.placeCycle(res, roster, 120, 2)]);
    leaders.push([res.id, 'voyage', tr.voyageBlock(res, t, 30, world, 2), tr.cyclesAbout(res, t, 30, world, 2), tr.seaRolled(res, 30)]);
  }
}
const bounds = [];
for (const job of ['patrol', 'noble', 'minstrel', 'merchant']) for (const a of towns.slice(0, 6)) for (const b of towns.slice(10, 20)) bounds.push([job, a.mapId, b.mapId, tr.roadBound(job, a, b)]);
write('laws.json', { laws, paces, nearKeys, marketDays, cycles, leaders, bounds });

// ─── THE WAYS ──────────────────────────────────────────────────────────────────────────────────────────────────────────
const wayCases = [];
for (let i = 0; i < 40; i++) {
  const a = pick(towns), b = pick(towns);
  const plan = routeOf(a, b);
  if (!plan) continue;
  const way = tr.innsAlong(tr.wayOf(plan, dryAt), plan, world, a, b);
  const samples = [];
  for (let j = 0; j < 8; j++) {
    const s = R() * (way.len + 4000) - 2000, side = R() * 300 - 150;
    const dir = R() < 0.5 ? 1 : -1;
    samples.push([s, side, tr.wayAt(way, s), tr.laneAt(way, s, side), dir, tr.dryStop(way, s, dir, 3000, way.len - 3000), tr.nightStop(way, s, dir, 3000, way.len - 3000)]);
  }
  wayCases.push({ a: a.mapId, b: b.mapId, pts: way.pts, cum: way.cum, len: way.len, inns: (way.inns ?? []).map((x) => [x.s, x.town.mapId]),
    exit: [tr.townExit(a, way), tr.townExit(b, way, true), tr.townTrim(a)], trims: tr.wayTrims(a, b, way), trimsWild: tr.wayTrims(a, null, way), samples });
}
write('ways.json', wayCases);

// ─── THE TRIPS ─────────────────────────────────────────────────────────────────────────────────────────────────────────
const encOut = (e) => ({ id: e.id, leg: e.leg, camp: e.camp, t0: e.t0, t1: e.t1, fightEnd: e.fightEnd, s: e.s, x: e.x, z: e.z, px: e.px, py: e.py,
  foes: e.foes, level: e.level, kind: e.kind, shape: e.shape ?? null, dead: e.dead, band: e.band ?? null, bandName: e.bandName ?? null,
  inside: !!e.inside, atSea: !!e.atSea });
const tripOut = (t) => ({
  id: t.id, k: t.k, kind: t.kind, leader: t.leader.id, party: t.party.map((p) => p.id), from: t.from.mapId, to: t.to.mapId,
  pace: t.pace, t: [t.outT0, t.outT1, t.backT0, t.backT1], trim: [t.trim0, t.trim1],
  way: { n: t.way.pts.length, len: t.way.len, inns: (t.way.inns ?? []).map((i) => [i.s, i.town.mapId]), dry: !!t.way.dry },
  enc: t.enc ? encOut(t.enc) : null, halt: t.halt ?? null,
  fallen: (t.fallen ?? []).map((f) => [f.res.id, f.t, f.s, !!f.inside, !!f.hand, !!f.atSea]), turned: !!t.turned,
  dive: t.dive ? [t.dive.t0, t.dive.t1] : null, sea: t.sea ? [t.sea.key, t.sea.len, t.sea.cycles ?? null] : null, market: !!t.market,
  wild: t.wild ? [t.wild.x, t.wild.z] : null, company: t.company ? [t.company.key, t.company.name] : null,
  holy: t.holy ? [t.holy.day, t.holy.id] : null, hiredBy: t.hiredBy ?? null, robbed: t.robbed ? [t.robbed.t, t.robbed.by ?? null] : null,
  toWild: !!t.to.wild,
});
const atOut = (p) => ({ ...p, inn: p.inn ? p.inn.mapId : undefined });
const runs = [];
const allTrips = new Map();
for (const mpm of [3.25, 6.5]) {
  book = { mpm, memo: new Map() };
  const o = book;
  const run = { mpm, towns: [], parties: [], visitors: [], inns: [], news: [], away: [], deep: [], cover: [], setsOut: [], voyage: [] };
  const times = mpm === 3.25 ? [100.5, 104.95, 109.3, 114.6, 119.75] : [101.4, 108.9];
  for (const t of towns) {
    if (t.type === 6) continue;
    for (const day of times) {
      const m = Math.round(day * 1440);
      const got = tr.townTrips(t, m, world, o);
      run.towns.push([t.mapId, m, got === undefined ? null : got.map((x) => x.id)]);
      for (const x of got ?? []) if (!allTrips.has(`${mpm}|${x.id}|${x.party.length}|${x.backT1}`)) allTrips.set(`${mpm}|${x.id}|${x.party.length}|${x.backT1}`, { mpm, t: x });
      if (got) run.news.push([t.mapId, m, tr.newsOf(got, m + 2000)]);
      if (got) for (const res of rosters.get(t.mapId).slice(0, 6)) run.away.push([t.mapId, m, res.id, tr.awayOf(res, got)]);
    }
    for (const day of [102, 111]) {
      const v = tr.visitorsOf(t, day, world, o);
      run.visitors.push([t.mapId, day, v === undefined ? null : v.map((x) => [x.res.id, x.trip.id, x.inT, x.outT, x.yaw, x.dock])]);
    }
  }
  for (const t of towns.filter((x) => x.type === 6)) for (const day of [103, 106, 110, 115]) {
    const g = tr.innGuestsOf(t, day, world, o);
    run.inns.push([t.mapId, day, g === undefined ? null : g.map((x) => [x.res.id, x.trip.id, x.inT, x.outT, x.yaw])]);
  }
  for (const day of times) {
    const m = Math.round(day * 1440) + 600;
    for (const [px, py] of [[210, 160], [225, 170], [1140, 185]]) {
      const p = tr.partiesNear(px, py, m, world, o, 6);
      const r = tr.remainsNear(px, py, m, world, o, 8);
      run.parties.push([px, py, m, p.pending, p.parties.map((x) => [x.trip.id, atOut(x.at)]), r.pending, r.remains.map((x) => [x.key, x.res.id, x.x, x.z, x.yaw, x.trip.id])]);
    }
  }
  for (const d of dungeons) for (const day of times) {
    const m = Math.round(day * 1440) + 300;
    const dv = tr.diversAt(d, m, world, o), fi = tr.fallenIn(d, m, world, o), di = tr.divesIn(d, m - 3000, m + 3000, world, o);
    run.deep.push([d.mapId, m, dv.pending, dv.divers.map((x) => [x.trip.id, x.members.map((y) => y.id)]), fi.pending, fi.remains.map((x) => [x.key, x.res.id, x.t, x.trip.id]),
      di.pending, di.dives.map((x) => x.id)]);
  }
  for (const t of towns.filter((x) => x.type !== 6)) for (const res of rosters.get(t.mapId).slice(0, 10)) for (const k of [14, 15, 16]) {
    run.setsOut.push([t.mapId, res.id, k, tr.setsOut(res, t, k, world, o) ?? null]);
    const vo = tr.voyageOver(res, t, k, world, o);
    run.voyage.push([res.id, k, vo === undefined ? 'wait' : vo ? vo.id : null]);
  }
  runs.push(run);
}
// a way still asked: its town's trips wait (`undefined`); a town past the Bay still being laid waits too
const pendingCases = [];
{
  const t = towns.find((x) => x.type === 0) ?? towns[0];
  pendingPair = null;
  const first = tr.townTrips(t, 105 * 1440, world, (book = { mpm: 3.25, memo: new Map() }));
  const target = first?.find((x) => x.way.pts.length)?.to;
  if (target) pendingPair = [t.mapId, target.mapId];
  pendingCases.push([t.mapId, pendingPair, tr.townTrips(t, 105 * 1440, world, (book = { mpm: 3.25, memo: new Map() }))?.map((x) => x.id) ?? null]);
  pendingPair = null;
  waitingTown = towns.find((x) => x.area !== 17 && x.area !== 18 && x.type !== 6)?.mapId ?? null;
  const w = towns.find((x) => x.mapId === waitingTown);
  pendingCases.push([waitingTown, null, tr.townTrips(w, 105 * 1440, world, (book = { mpm: 3.25, memo: new Map() }))?.map((x) => x.id) ?? null,
    tr.visitorsOf(w, 105, world, (book = { mpm: 3.25, memo: new Map() }))?.length ?? null]);
  waitingTown = null;
}

// each trip's place on its road, and what the door and the train make of it
const trips = [];
let ti = 0;
for (const [key, { mpm, t }] of allTrips) {
  ti++;
  const span = t.backT1 - t.outT0;
  const at = [];
  const mins = [t.outT0 - 30, t.outT0, t.backT1 - 1, t.backT1];
  for (let i = 0; i < 3; i++) mins.push(t.outT0 + R() * span);
  if (t.halt) mins.push(t.halt.t0 + 1, t.halt.t1 - 1, t.halt.t1 + 30, t.halt.fightEnd);
  for (const m of mins) at.push([m, atOut(tr.partyAt(t, m))]);
  const door = {
    counter: cd.counterOf(t),
    keeps: mins.slice(4, 10).map((m) => cd.keepsCounter(t, t.leader, m)),
    reportAt: mins.slice(4, 8).map((m) => cd.reportAt(t, m)),
    yields: mins.slice(4, 8).map((m) => cd.yields(t, m, (r) => textSeed(r.id) % 2 === 0)),
    offer: [t.outT0 - 2000, t.outT0 - 100, t.outT1 - 1, t.outT1].map((m) => cd.escortOffer(t, m)),
    pay: [[3, 0, -Infinity], [7.9, 2, t.outT0 + span / 4], [1, 1, t.outT0 - 5]].map(([lv, f, from]) => cd.escortPay(t, lv, f, from)),
  };
  if (ti % 3 === 0) {
    const m = t.outT0 + span / 3, p = tr.partyAt(t, m);
    const near = p.x != null ? { x: p.x + 2000, z: p.z - 1000 } : { x: 0, z: 0 };
    door.near = [m - 200, m + 120, cd.escortNear(t, near, m - 200, m + 120)];
  }
  const wag = { team: wg.teamOf(t), cargo: mins.slice(0, 6).map((m) => wg.cargoOf(t, m)), turn: wg.campTurn(t),
    span: [wg.fileSpan(t, t.party.length), wg.fileSpan(t, 2, 150, 60)] };
  const onRoad = at.find(([, p]) => p.phase === 'out' || p.phase === 'back');
  if (onRoad) {
    const p = tr.partyAt(t, onRoad[0]);
    const members = tr.membersAt(t, onRoad[0]);
    const train = wg.trainOf(t, p, members, onRoad[0], ti % 2 ? wg.HITCH_N : 152, ti % 3 ? wg.LANE_N : 0);
    wag.train = [onRoad[0], ti % 2 ? wg.HITCH_N : 152, ti % 3 ? wg.LANE_N : 0, train.people.map((x) => [x.res.id, x.x, x.z, x.yaw, x.moving]), train.horses, train.wagons];
    const camp = wg.campTeam(t, p.x, p.z, 180, onRoad[0], ti % 2 ? { k0: 1, n: 4, turn: 0.7 } : null);
    wag.camp = [p.x, p.z, ti % 2 ? { k0: 1, n: 4, turn: 0.7 } : null, camp];
    const team = { wagons: [...train.wagons, ...camp.wagons], horses: [...train.horses, ...camp.horses] };
    wag.clear = [];
    for (const q of [...team.wagons, ...team.horses].slice(0, 4)) {
      const x = q.x + R() * 120 - 60, z = q.z + R() * 120 - 60;
      wag.clear.push([x, z, wg.clearOfTeam(x, z, team)]);
    }
  }
  wag.wheel = [[0, 0.5], [1234.5, 0.42], [-800, 0.3], [5, 0]].map(([s, r]) => [s, r, wg.wheelAngleAt(s, r)]);
  // the door and the train of half the trips, and of every troubled one
  trips.push({ key, mpm, trip: tripOut(t), at, ...(ti % 2 === 0 || t.enc ? { door, wag } : {}) });
}
const robbed = [...allTrips.values()].map((x) => x.t).filter((t) => t.enc?.kind === 'robbed').map((t) => t.id);

// ─── THE TROUBLE, ALONE ────────────────────────────────────────────────────────────────────────────────────────────────
// each own trip of a few travellers, troubled under worlds that cover and that do not, and each party's hand deaths
const troubles = [];
book = { mpm: 3.25, memo: new Map() };
for (const t of towns.filter((x) => x.type !== 6).slice(0, 12)) {
  for (const res of rosters.get(t.mapId).slice(0, 10)) {
    for (const k of [15, 16]) {
      const own = tr.ownTrip(res, t, k, world, book);
      if (!own) { troubles.push([res.id, k, own === undefined ? 'wait' : null]); continue; }
      const party = { ...own, party: [own.leader, ...rosters.get(t.mapId).filter((r) => r.slot % 5 === res.slot % 5 && r.slot !== res.slot)] };
      const e0 = tb.troubleOf(party, troubleWorld(false)), e1 = tb.troubleOf(party, troubleWorld(true));
      const hands = tr.handsOn(party, (m) => (textSeed(m.id) % 4 === 0 ? party.outT0 + 500 : textSeed(m.id) % 4 === 1 ? party.backT1 + 10 : null));
      troubles.push([res.id, k, tripOut(own), party.party.map((p) => p.id), e0 ? encOut(e0) : null, e1 ? encOut(e1) : null,
        tripOut(tb.troubledTrip(party, e0)), hands.fallen?.map((f) => [f.res.id, f.t, !!f.hand]) ?? null, tr.membersAt(hands, party.outT0 + 600).map((m) => m.id)]);
    }
  }
}

// ─── THE OUTLAWS ───────────────────────────────────────────────────────────────────────────────────────────────────────
const outlaws = { counts: [0, 1, 2, 39, 40, 80, 119, 120, 200].map((n) => [n, ol.bandCount(n)]), areas: [] };
const areas = [...new Set(towns.map((t) => t.area))];
for (const area of areas) {
  const hs = hideoutsFor(area);
  const rows = [];
  for (const h of hs) {
    const gens = [];
    for (const day of [0, 59, 61, 130, 150, 158, 200, 333, 420, 777]) {
      const m = day * 1440 + 17;
      const band = keepBand(ol.outlawBandAt(h, m, routs));
      gens.push([m, ol.genAt(h, m), band ? { key: band.key, gen: band.gen, heir: band.heir, formedT: band.formedT, name: band.name, level: band.level, people: band.people } : null]);
    }
    rows.push({ h, eras: [0, 1, 2, 3, 7].map((e) => ol.routOfEra(h, e)), gens });
  }
  outlaws.areas.push([area, rows]);
}
outlaws.names = [['O17.0~0', 'Brena Stout'], ['O1.2~3h1', ''], ['k', 'Al Bo Cy']].map(([k, l]) => [k, l, ol.outlawBandName(k, l)]);
// a hold-up near each hideout, and the take of the robbed trips
outlaws.holdups = [];
for (const [area] of outlaws.areas) for (const h of hideoutsFor(area)) for (let i = 0; i < 6; i++) {
  const fake = { id: `F${h.key}.${i}` };
  const px = h.px + int(-3, 3), py = h.py + int(-3, 3), m = int(100, 200) * 1440;
  const b = ol.bandTrouble(fake, px, py, m, hideoutsFor(area), routs, i % 2 ? 6 : 3);
  if (b) keepBand(b.band);
  outlaws.holdups.push([area, fake.id, px, py, m, i % 2 ? 6 : 3, b ? [b.band.key, b.foes, b.level] : null]);
}
outlaws.takes = [];
const troubledAll = [...allTrips.values()].map((x) => x.t);
for (const b of bandsSeen.values()) for (const day of [110, 125, 180]) {
  const tk = ol.takeOf(b, troubledAll, day * 1440);
  outlaws.takes.push([b.key, b.formedT, day * 1440, tk.robbed.map((x) => x.id), tk.gold, tk.goods]);
}
outlaws.bandRows = [...bandsSeen.values()].map((b) => [b.key, b.hideout.key, b.hideout.area]);

// ─── THE DEEP ──────────────────────────────────────────────────────────────────────────────────────────────────────────
const deep = [];
const dives = [...allTrips].filter(([, x]) => x.t.dive).map(([key, x]) => [key, x.t]);
for (let i = 0; i < 24; i++) {
  const side = 2048;
  const n = int(1, 6);
  const blocks = [];
  for (let b = 0; b < n; b++) {
    const markers = [];
    for (let m = 0; m < int(0, 7); m++)
      markers.push({ archive: R() < 0.15 ? 216 : 0, record: pick([15, 19, 16, 11, 18, 15, 19]), position: int(0, 400), x: int(0, side), y: R() < 0.1 ? NaN : int(-300, 300), z: int(0, side), ...(R() < 0.8 ? { loadID: int(1, 9999) } : {}) });
    blocks.push({ originX: int(-2, 2) * side, originZ: int(-2, 2) * side, isStartingBlock: b === n - 1 && R() < 0.5, layout: { markers } });
  }
  const entry = R() < 0.5 ? null : { x: int(-side, side), z: int(-side, side) };
  const stops = dr.stopsOf(blocks, side, entry);
  const [tripKey, trip] = dives.length ? dives[i % dives.length] : [null, null];
  const ent = { x: entry?.x ?? 100, z: entry?.z ?? 100, ...(R() < 0.5 ? { y: 12 } : {}) };
  const route = trip ? dr.routeOf(stops, ent, trip) : null;
  const samples = [];
  if (route) for (let j = 0; j < 14; j++) {
    const m = route.t0 - 10 + R() * (route.out.t1 - route.t0 + 20);
    samples.push([m, dr.stopAt(route, m), dr.pointAt(route, m), dr.stopOfMinute(route, m)?.key ?? null]);
  }
  deep.push({ tripKey, blocks: blocks.map((b) => ({ ...b, layout: { markers: b.layout.markers.map((mk) => ({ ...mk, y: Number.isNaN(mk.y) ? 'NaN' : mk.y })) } })), entry, stops, trip: trip?.id ?? null, ent, route,
    fight: trip ? dr.deepFightOf(trip) : null, dwell: stops.map(dr.stopDwellOf), samples,
    cleared: route ? [route.t0 + 300, [...dr.clearedOf([route, null], route.t0 + 300)]] : null, beat: dr.fightBeat(`beat${i}`) });
}

// ─── THE WORD CARRIED ──────────────────────────────────────────────────────────────────────────────────────────────────
const deedsAt = (from, minute) => {
  const id = from?.mapId ?? 0;
  if (id % 3 === 0) return [];
  return [{ kind: ['home', 'routed', 'held', 'slain', 'won'][id % 5], who: `Deed${id}`, t: minute - 100 * (id % 4), seen: id % 2 === 0, helped: id % 7 === 0, place: 'x' }];
};
const itemOf = () => {
  const r = R();
  const it = { t: int(1000, 9000), who: pick(NAMES), kind: pick(['home', 'routed', 'held', 'slain', 'fell', 'won', 'fled']) };
  if (r < 0.3) it.id = `trip${int(1, 9)}`;
  else if (r < 0.45) it.key = `k${int(1, 5)}`;
  if (R() < 0.3) it.seen = true;
  if (R() < 0.2) it.helped = 1;
  if (R() < 0.1) it.kin = true;
  if (R() < 0.15) it.from = pick(['Wayrest', '']);
  return it;
};
const visitOf = (relay) => ({
  from: R() < 0.9 ? { mapId: int(1, 12), name: pick(['Wayrest', 'Daggerfall', '']) } : null,
  inT: int(2000, 9000), outT0: int(500, 8500), courier: R() < 0.4,
  news: Array.from({ length: int(0, 4) }, itemOf),
  ...(relay ? { relay: Array.from({ length: int(0, 3) }, () => visitOf(false)) } : {}),
});
const carried = [];
for (let i = 0; i < 60; i++) {
  const visits = Array.from({ length: int(0, 5) }, () => visitOf(true));
  const t = int(3000, 10000);
  const own = Array.from({ length: int(0, 3) }, itemOf);
  const hereId = R() < 0.5 ? int(1, 12) : null;
  const got = ca.carriedNews(visits, t, { own, deedsAt, here: hereId });
  const rep = ca.reputeOf([...own, ...got]);
  const seed = int(0, 0xffffffff);
  carried.push({ visits, t, own, here: hereId, got, repute: rep, kinds: [...own, ...got].map(ca.reputeKind), keys: [...own, ...got].map(ca.carriedKey),
    heard: [seed, ca.heardOf(rep.deeds, seed) ?? null], with: [ca.regardWithRepute(true, 12, 3), ca.regardWithRepute(false, 12, 3)] });
}

// ─── THE RECORD ────────────────────────────────────────────────────────────────────────────────────────────────────────
const IDS = ['L1.1', 'L1.2', 'L2.7', 'L3.3', 'T1000.4', 'x'.repeat(41), ''];
const KEYS = ['P1@4', 'P2@5', 'enc:a', 'k'.repeat(81), 'deep:1:2', 'O17.0~0', 'R17.1000', ''];
const relRecord = () => {
  const r = R();
  if (r < 0.15) return null;
  if (r < 0.2) return 'not json';
  const rec = { v: R() < 0.9 ? 1 : 2, people: {} };
  for (let i = 0; i < int(0, 4); i++) rec.people[pick(IDS)] = { r: int(-90, 90), met: int(0, 30), seen: int(0, 40), talked: R() < 0.5 ? int(0, 40) : 'x', ...(R() < 0.3 ? { polite: int(0, 40) } : {}) };
  if (R() < 0.6) rec.turns = { spared: [pick(KEYS), pick(KEYS), 5], won: [pick(KEYS)], slain: [[pick(KEYS), int(0, 9000), R() < 0.5 ? 1 : 0, pick(NAMES)], 'bad', [pick(KEYS), 'x']], heard: [pick(KEYS)], home: [[pick(KEYS), int(0, 900), 'Bo'], [pick(KEYS), null, 7]] };
  if (R() < 0.6)
    rec.road = {
      wares: [[pick(KEYS), [1, 2, 2, [3, 4], [3, 9], 1000, -1, 2.5, [5, 0]], int(0, 400)], [pick(KEYS), [7], 'x', 55], ['bad', 3]],
      reports: [[5, 17, 900, 'Al', 'L1.1,L1.2,,' + 'y'.repeat(41)], [0, 17, 1, 'B', 'L1.1'], [13, 70, '7', 7, 'L2.7', pick(KEYS)], [4, 71, 1, 'C', 'L1.1'], [4.5, 3, 1, 'D', 'L1.1'], ['5', 3, 1, 'E', 'x']],
      escort: R() < 0.5 ? [pick(KEYS), int(0, 9000), int(-5, 300), 2.7, pick(IDS), '12', R() < 0.5 ? null : int(0, 9000)] : ['t', 'x', 1, 1, 'L1.1', 1],
    };
  return rec;
};
const relations = [];
for (let c = 0; c < 10; c++) {
  const rec = relRecord();
  const json = rec === 'not json' ? 'not json' : JSON.stringify(rec);
  const rel = createRelations(rec === 'not json' ? null : rec);
  const ops = [];
  const res = (x) => (x === undefined ? null : x);
  for (let i = 0; i < 160; i++) {
    const r = R();
    const day = int(0, 60);
    let op;
    if (r < 0.2) { op = ['note', pick(IDS), pick(['talk', 'polite', 'gift', 'helped', 'struck', 'crime', 'insulted', 'poached', 'kiss', 'nope']), day, R() < 0.2 ? int(-30, 30) : null]; op.push(rel.note(op[1], op[2], op[3], op[4] ?? undefined)); }
    else if (r < 0.3) { op = ['turn', pick(['spared', 'fallen', 'won', 'lost', 'slain', 'died', 'killed', 'laid', 'heard', 'looted', 'home', 'routed', 'held', 'nope']), pick(KEYS), R() < 0.8 ? { t: R() < 0.9 ? int(0, 9000) : NaN, seen: R() < 0.5, who: R() < 0.8 ? pick(NAMES) + 'z'.repeat(int(0, 70)) : undefined } : null]; op.push(rel.turn(op[1], op[2], op[3] ?? undefined)); if (op[3] && Number.isNaN(op[3].t)) op[3].t = 'NaN'; }
    else if (r < 0.4) { op = ['setWares', pick(KEYS), [int(0, 5), int(0, 5), [int(0, 5), int(0, 3)], 2000], R() < 0.5 ? int(-10, 300) : NaN, R() < 0.3 ? int(0, 9000) : null]; rel.setWares(op[1], op[2], op[3], op[4]); if (Number.isNaN(op[3])) op[3] = 'NaN'; op.push(null); }
    else if (r < 0.5) { op = ['report', pick([5, 13, 0, 16, 4]), pick([17, 70, 71, -1]), R() < 0.9 ? int(0, 9000) : NaN, pick(NAMES), [pick(IDS), pick(IDS)], R() < 0.5 ? pick(KEYS) : null, R() < 0.5]; op.push(rel.report({ crime: op[1], region: op[2], at: op[3], who: op[4], witnesses: op[5], ...(op[6] != null ? { trip: op[6] } : {}) }, op[7] ? (x) => x.witnesses.length === 0 : null)); if (Number.isNaN(op[3])) op[3] = 'NaN'; }
    else if (r < 0.55) { const i = int(0, 3); op = ['dropReport', i]; const rr = rel.reports()[i]; if (rr) rel.dropReport(rr); op.push(null); }
    else if (r < 0.6) { op = ['setEscort', R() < 0.8 ? { trip: pick(KEYS), t: int(0, 9000), pay: int(-5, 500), fights: R() * 4, leader: pick(IDS), to: int(0, 2000) + 0.5, near: R() < 0.5 ? int(0, 9000) : null } : null]; rel.setEscort(op[1]); op.push(null); }
    else if (r < 0.66) { op = ['inherit', pick(IDS), R() < 0.9 ? int(-40, 40) : 0, day]; op.push(rel.inherit(op[1], op[2], op[3])); }
    else if (r < 0.7) { op = ['seen', pick(IDS), day]; rel.seen(op[1], op[2]); op.push(null); }
    else if (r < 0.78) { const id = pick(IDS); op = ['read', id, day, [rel.regard(id, day), rel.standing(id, day), rel.known(id), res(rel.deedDay(id, pick(['kiss', 'gift', 'nope'])))]]; }
    else if (r < 0.84) { const v = int(-2, rel.turnsVersion() + 1); const s = rel.turnsSince(v); op = ['since', v, rel.turnsVersion(), s === null ? null : s === 0 ? 'zero' : s.map((x) => [x.v, x.kind, x.key])]; }
    else if (r < 0.9) { const id = pick(KEYS); const w = rel.wares(id); op = ['wares', id, w ? [[...w.gone], [...w.left], w.coin, w.robbed] : null]; }
    else { op = ['snapshot', rel.snapshot(), rel.size(), rel.reports().length, rel.escort()]; }
    ops.push(op);
  }
  relations.push({ json, ops });
}
const clocks = [];
for (let c = 0; c < 14; c++) {
  const own0 = int(-2000, 900000);
  let own = own0;
  const sky = int(0, 2000000);
  const rec = relRecord();
  if (rec && typeof rec === 'object' && R() < 0.4) rec.clock = 'own';
  if (rec && typeof rec === 'object' && R() < 0.3) rec.people = R() < 0.5 ? [{ r: -50, seen: 3000 }] : 'x';
  const online = R() < 0.5;
  const json = rec === 'not json' ? 'not json' : JSON.stringify(rec);
  const rel = characterRelations(rec === 'not json' ? null : rec, () => own, online, () => sky);
  const ops = [['start', rel.snapshot(), rel.today()]];
  for (let i = 0; i < 70; i++) {
    const r = R();
    const id = pick(IDS);
    if (r < 0.35) {
      const kind = pick(['talk', 'gift', 'helped', 'saved', 'struck', 'kiss']);
      const amt = R() < 0.2 ? int(-30, 60) : null;
      ops.push(['note', id, kind, amt, rel.note(id, kind, 5, amt ?? undefined)]);
    } else if (r < 0.45) {
      const amt = int(-40, 50);
      ops.push(['inherit', id, amt, rel.inherit(id, amt)]);
    } else if (r < 0.55) {
      own += int(0, 4) * 1440;
      ops.push(['advance', own]);
    } else if (r < 0.65) {
      rel.seen(id);
      ops.push(['seen', id]);
    } else if (r < 0.8) ops.push(['read', id, rel.regard(id), rel.standing(id), rel.today()]);
    else if (r < 0.9) ops.push(['friends', rel.friendsMade()]);
    else ops.push(['snapshot', rel.snapshot()]);
  }
  clocks.push({ json, own0, online, sky, ops });
}

// ─── THE NAMES THE OUTLAWS ASKED ───────────────────────────────────────────────────────────────────────────────────────
const names = [];
for (const b of bandsSeen.values())
  b.people.forEach((p, i) => names.push([lwSeed(textSeed(b.key), i, 0x6e6d), nameBankOfArea(b.hideout.area), p.gender, b.hideout.area, p.name]));
const theatre = [];
for (let py = 140; py <= 232; py++) for (let px = 1095; px <= 1190; px++) theatre.push(theatreAt(px, py));
write('cases.json', { runs, pendingCases, trips, robbed, troubles, outlaws, deep, carried, relations, clocks });
write('names.json', { names, banks: areas.map((a) => [a, nameBankOfArea(a)]), theatre: { x0: 1095, x1: 1190, y0: 140, y1: 232, rows: theatre } });
