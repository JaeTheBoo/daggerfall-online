// The world's shared rule files against the Rust (crates/dfo-rulesg): campShared.js, wodShared.js, foeHandover.js,
// haulSpecies.js, tamrielPeople.js, townTable.js, bayPlaces.js, pastBayRows.js and worldPorts.js. Cases past the Bay
// (negative and far pixels, the capitals) sit beside the Bay's own.
import * as camp from '../../../src/world/campShared.js';
import * as wod from '../../../src/world/worldOfDaggerfall/wodShared.js';
import { foeHandoverFrames } from '../../../src/world/foeHandover.js';
import { keyRng, speciesOfHaul } from '../../../src/world/haulSpecies.js';
import { provinceNameBank } from '../../../src/world/tamrielPeople.js';
import { createTownTable } from '../../../src/world/worldWide/townTable.js';
import { bayPlaceRows } from '../../../src/world/worldWide/bayPlaces.js';
import { pastBayPlaceRows, pastBaySites } from '../../../src/world/pastBayRows.js';
import { createWorldPorts, portIdOf, portIdOfLocation, beyondPorts } from '../../../src/world/worldWide/worldPorts.js';
import {
  CAPITALS, capitalPin, capitalDims, capitalSliceName, capitalHarbourSlice, capitalCanalOpen, capitalOnPixel,
} from '../../../src/world/tamrielCapitals.js';
import { theatreAt } from '../../../src/world/worldWide/worldGrid.js';
import { rulesgCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesgCases();
const rng = mulberry32(27);

// ── campShared ──
for (const k of ['camp', 'pack', 'band', 'x', null]) add('campKindCode', [k], camp.campKindCode(k));
for (const c of [1, 2, 3, 0, 4, 1.5, '1', null, -1]) add('campKindOf', [c], camp.campKindOf(c));
{
  const recs = [];
  for (let i = 0; i < 80; i++) {
    const foe = i % 7 === 0 ? null : { campId: [3, 0, 2.5, 0x80000000, 7, 12][i % 6], campKind: ['camp', 'pack', 'band', 'odd', null][i % 5] };
    recs.push({ i, d: i % 9 === 0 ? 1 : 0, foe });
  }
  add('campTagsOf', [recs.slice(0, 20)], camp.campTagsOf(recs.slice(0, 20), (r) => r.foe));
  add('campTagsOf', [recs], camp.campTagsOf(recs, (r) => r.foe));
}
for (const raw of [
  null, 'x', [], [[1, 2, 1], [1, 3, 2], [2, 4, 3], [3, 5], [4, 0, 1], [5, 6, 4], [-1, 2, 1], [1e9, 2, 1], [1e9 + 1, 2, 1], [6, 2.5, 1], ['7', 2, 1], [8, 9, 2, 0]],
  Array.from({ length: 70 }, (_, i) => [i, i + 1, 1 + (i % 3)]),
])
  add('validCampTags', [raw], [...camp.validCampTags(raw).entries()].map(([i, v]) => [i, v.id, v.kind]));
{
  const names = { 1: 'Orc', 2: '  ', 3: 'Wolf' };
  const members = [];
  for (let i = 0; i < 24; i++) {
    members.push({ camp: ['a', 'b', 'c', '', 'd'][i % 5], kind: ['camp', 'pack', 'band', 'camp', 'x'][i % 5], type: 1 + (i % 4),
      feet: i % 11 === 10 ? null : i % 13 === 12 ? [1, 2] : [rng() * 100 - 50, rng() * 10, -3000 + rng() * 9000] });
  }
  members.push({ camp: 'z', kind: 'pack', type: 3, feet: [1, 2, 3] });
  add('groupCamps', [members, names], camp.groupCamps(members, (t) => names[t]));
}
for (const [n, k, c] of [['Orc', 'camp', 4], ['Wolf', 'pack', 3], ['Orc', 'band', 5], [' ', 'camp', 2], [null, 'x', 2], ['Rat', 'camp', 1], ['Rat', 'band', 1.5]])
  add('campLabel', [n, k, c], camp.campLabel(n, k, c));

// ── wodShared ──
for (const a of [[12, 34, 5], [-4000, 2500, 77], [0, 0, 0]]) {
  add('riteSiteId', a, wod.riteSiteId(...a));
  add('starSiteId', [...a, 2, ''], wod.starSiteId(...a, 2, ''));
  add('starSiteId', [...a, 1, 'm'], wod.starSiteId(...a, 1, 'm'));
  add('brassSiteId', [...a, 3, 'h'], wod.brassSiteId(...a, 3, 'h'));
  add('wodSiteId', [a[0], a[1], String(a[2]), 0], wod.wodSiteId(a[0], a[1], a[2], 0));
  add('wodSiteId', [a[0], a[1], 'hold', 2], wod.wodSiteId(a[0], a[1], 'hold', 2));
}
const sites = ['1,2:3', '1,2:3.4', '-12345,-6:hold', '123456,1:3', '1,2:rite.5', '1,2:rite', '1,2:star.3.2', '1,2:star.3.3', '1,2:star.3.0.m',
  '1,2:star.3.1.c', '1,2:brass.2.4', '1,2:brass.2.4.h', '1,2:brass.3.4', '1,2:3.1234', '1,2:12345678901', 'x', '1,2:hold ', '1,2:١', '-4000,2500:rite.12'];
for (const s of sites) {
  add('wodSiteOk', [s], wod.WOD_SITE_RE.test(s));
  add('isRiteSite', [s], wod.isRiteSite(s));
  add('isBrassSite', [s], wod.isBrassSite(s));
  add('isColossusSite', [s], wod.isColossusSite(s));
  add('isStarSite', [s], wod.isStarSite(s));
}
for (const raw of [null, {}, [['1,2:3', 5], ['1,2:3', 9], ['bad', 1], ['2,2:hold', -5], ['3,3:4', 1e12], ['4,4:5', null], ['5,5:6'], ['-9000,40:rite.3', 12.5]],
  Array.from({ length: 70 }, (_, i) => [`${i},${-i}:${i}`, i * 1000])])
  add('validSites', [raw], wod.validSites(raw));
for (const raw of [null, [[1, '1,2:3'], [1, '1,2:4'], [2, 'bad'], [-1, '1,2:3'], [2.5, '1,2:3'], [3, '-500,-2:hold'], ['4', '1,2:3'], [5]],
  Array.from({ length: 70 }, (_, i) => [i, `${i},1:hold`])])
  add('validSiteTags', [raw], [...wod.validSiteTags(raw).entries()]);
for (const a of [['b', 'a', 1000, 2000], ['a', 'b', 1000, 2000], ['b', 'a', 1000, 9000], ['a', 'b', 9000, 1000], ['a', 'a', 1, 2], ['', 'b', 1, 2],
  ['a', 'b', 1, null], ['a', 'b', NaN, 1], ['B', 'a', 0, 0], ['a', 'B', 0, 5000], ['a', 'B', 0, 5001]])
  add('yieldsTo', a, wod.yieldsTo(...a));

// ── foeHandover ──
{
  const pad = (n) => 'x'.repeat(n);
  const f = [];
  for (let i = 0; i < 40; i++) f.push({ i: i + 1, e: i % 6 === 5 ? 0 : 1, it: i % 8 === 7 ? undefined : [pad(1500 + (i % 5) * 400)], hp: i * 1.5 });
  f.push({ i: 99, e: 1, it: [pad(70000)] }); // too big for any frame: stays home
  const frame = { k: 'cell:3,4', f, st: f.map((r) => [r.i, `${r.i},1:hold`]), qf: [[2, 1], [3, 1], [77, 1]], rz: [[4, 'r']], cz: [[5, 3, 1], [6, 3, 1]],
    dz: [1, 2, 3, 99], al: [10], cw: [11, 12], cp: [1, 13, 50], cn: ['Ann', null] };
  let n = 7;
  const out = foeHandoverFrames(JSON.parse(JSON.stringify(frame)), () => n++);
  add('foeHandoverFrames', [JSON.parse(JSON.stringify(frame)), 7], out);
  let m = 1;
  const small = { f: [{ i: 1, e: 1, it: [] }, { i: 2, e: 1, it: null }, { i: 3, e: 1 }] };
  add('foeHandoverFrames', [small, 1], foeHandoverFrames(small, () => m++));
  // a record with no `i`: the JS Set holds undefined, so a tag with no first element goes with it
  const noId = { f: [{ e: 1, it: [] }, { i: 4, e: 1, it: [] }], st: [[], [4, 'a'], [5, 'b']], qf: [[]], dz: [4, 5] };
  m = 1;
  add('foeHandoverFrames', [JSON.parse(JSON.stringify(noId)), 1], foeHandoverFrames(noId, () => m++));
  const withId = { f: [{ i: 4, e: 1, it: [] }], st: [[], [4, 'a']] };
  m = 1;
  add('foeHandoverFrames', [JSON.parse(JSON.stringify(withId)), 1], foeHandoverFrames(withId, () => m++));
  add('foeHandoverFrames', [null, 1], foeHandoverFrames(null, () => 1));
}

// ── haulSpecies ──
for (const key of ['', 'haul:1', 'haul:éé', 'a'.repeat(40), '🐟']) {
  const r = keyRng(key);
  add('keyRng', [key], [r(), r(), r()]);
  for (const climate of [0, 223, 226, 230, 231, 232, NaN, 'x'])
    add('speciesOfHaul', [key, Number(climate) || 0], speciesOfHaul(key, climate)?.templateIndex ?? null);
}

// ── tamrielPeople ──
for (const k of ['HighRock', 'Hammerfell', 'Skyrim', 'Morrowind', 'Imperial', 'BlackMarsh', 'Elsweyr', 'Valenwood', 'Sumurset', 'IliacBay', ''])
  add('provinceNameBank', [k], provinceNameBank(k));

// ── townTable ──
{
  const places = { 70: { name: 'Solitude', px: 1728, py: -545, region: 64, type: 0, location: -41000001 }, 71: { name: 'Far', px: -3000, py: 4000, region: 70, type: 2 } };
  const sets = [[5, { name: 'Daggerfall', px: 200, py: 300, region: 17, type: 0 }], [-1, { name: 'Wrap', px: 1, py: 1, region: 0, type: 1, location: 4 }]];
  const t = createTownTable(() => ({ byMapId: (id) => places[id] ?? null }));
  for (const [id, row] of sets) t.set(id, row);
  const queries = [5, 4294967295, -1, 70, 71, 72, 5.7];
  add('townTable', [sets, places, queries], { got: queries.map((q) => [t.get(q) ?? null, t.has(q)]), size: t.size });
}

// ── bayPlaces ──
{
  const locs = [];
  for (let i = 0; i < 12; i++)
    locs.push({ name: i === 3 ? undefined : `Place ${i}`, regionIndex: i % 62, hasDungeon: i % 2 === 0,
      mapTableData: { mapId: 1000 + i * 977, longitude: 1000 + i * 9000, latitude: 2000 + i * 4000, locationType: i % 14, dungeonType: i % 4 === 0 ? undefined : i % 3 },
      exterior: i % 5 === 0 ? null : { exteriorData: { width: i % 4, height: 1 + (i % 3) } } });
  locs.push({ name: 'No table' });
  add('bayPlaceRows', [locs], bayPlaceRows(locs, { hasPort: (id) => id % 3 === 0 }));
}

// ── pastBayRows ──
const capIn = CAPITALS.map((c, k) => {
  const D = capitalDims(c);
  return { name: c.name, province: c.province, pin: capitalPin({ name: c.name, province: c.province }) ?? null, w: D.w, h: D.h, mx: D.mx, my: D.my,
    sliceNames: Array.from({ length: D.w * D.h }, (_, s) => capitalSliceName(c, s)), plan: c.plan ? [c.plan[0].length, c.plan.length] : null,
    harbourSlice: capitalHarbourSlice(c), canalOpen: capitalCanalOpen(k), shore: !!c.shore };
});
{
  const stood = [
    { name: 'Riverwood', bx: 1800, by: -500, kind: 'village', port: false, pinned: false, provinceIndex: 3, id: 7 },
    { name: 'Solitude', bx: capIn[1].pin.px, by: capIn[1].pin.py, kind: 'city-state', port: true, pinned: true, provinceIndex: 3, id: 0 },
    { name: 'Senchal', bx: 2100, by: 2400, kind: 'city-state', port: true, pinned: false, provinceIndex: 7, id: 2 },
    { name: 'Nowhere', bx: -2000, by: 100, kind: 'town', port: false, pinned: false, provinceIndex: 1, id: 47 },
  ];
  const byPixel = new Map(stood.map((p) => [`${p.bx},${p.by}`, p]));
  const templateOf = (p) => (p.name === 'Nowhere' ? null : p.kind === 'village' ? { exterior: null } : { exterior: { exteriorData: { width: 3, height: 4 } } });
  const tpl = Object.fromEntries(stood.map((p) => [p.name, templateOf(p) ? [templateOf(p).exterior?.exteriorData?.width ?? null, templateOf(p).exterior?.exteriorData?.height ?? null] : null]));
  const pixels = { stood, byPixel };
  for (const capitals of [true, false]) {
    add('pastBayPlaceRows', [capIn, stood, tpl, capitals], pastBayPlaceRows({ pixels, templateOf, capitals }));
    add('pastBaySites', [capIn, stood, tpl, capitals], pastBaySites({ pixels, templateOf, capitals }).map((s) => [s.px, s.py, s.loc.exterior?.exteriorData?.width ?? null, s.loc.exterior?.exteriorData?.height ?? null, s.loc.mapTableData ? 'capital' : 'template']));
  }
  add('pastBayPlaceRows', [capIn, [], tpl, true], pastBayPlaceRows({ pixels: null, templateOf, capitals: true }).length);
}

// ── worldPorts ──
{
  const openSea = (x, y) => ((x * 31 + y * 17) % 5 + 5) % 5 === 0;
  const crownAt = (x, y) => (x > 1500 ? 'Wayrest' : x < -1000 ? null : 'Daggerfall');
  const regionAt = (x, y) => (x + y) % 62;
  const places = [];
  const ic = capIn[0].pin;
  for (let i = 0; i < 30; i++)
    places.push({ mapId: 5000 + i * 131, name: i % 9 === 8 ? '' : `Port ${i}`, px: i === 4 ? ic.px : -2500 + i * 233, py: i === 4 ? ic.py : (i * 197) % 3000 - 900,
      type: [0, 1, 2, 3, 13][i % 5], region: 62 + (i % 9), area: 200 + i, theatre: 1 + (i % 9), port: i % 4 !== 3 });
  places.push({ mapId: 7, name: 'Bay port', px: 200, py: 300, type: 0, region: 5, area: 5, theatre: 0, port: true });
  let gen = 1;
  const reg = { all: () => places, at: (px, py) => places.find((p) => p.px === px && p.py === py) ?? null, generation: () => gen };
  const wp = createWorldPorts({ places: reg, openSea, land: () => 3, regionAt, crownAt });
  const capAt = places.map((p) => [p.px, p.py, capitalOnPixel(p.px, p.py)?.cap ? [capitalOnPixel(p.px, p.py).cap.name, !!capitalOnPixel(p.px, p.py).cap.harbour] : null]);
  const probes = [[0, 0], [200, 300], [-2500, -900], [1000, 1000], [-8000, 50], [3000, -2000], [ic.px + 3, ic.py - 2], [499, 499], [500, 499], [-1, 0],
    [-0.5, 10], [-3.25, -7.5], [1000.5, 20.75]];
  // A fractional pixel past the Bay: the Rust reads the theatre at its floor's pixel, so the probes sit where the two agree.
  const theatre = probes.map(([x, y]) => {
    const t = theatreAt(x, y);
    if (t !== theatreAt(Math.floor(x), Math.floor(y))) throw new Error(`worldPorts probe ${x},${y} sits on a province edge`);
    return [Math.floor(x), Math.floor(y), t];
  });
  const bayPorts = [{ name: 'Daggerfall', px: 210, py: 340 }, { name: null, px: -2400, py: -850 }, { name: 'Sentinel', px: 100, py: 420 }];
  add('worldPorts', [places, capAt, theatre, bayPorts, probes], {
    list: wp.list(), version: wp.version(),
    beyond: beyondPorts(reg, openSea, crownAt).length,
    named: probes.map(([x, y]) => wp.nearestNamed({ x, y }, bayPorts)),
    at: probes.map(([x, y]) => wp.at(x, y)).concat(places.map((p) => wp.at(p.px, p.py))),
    nearestPx: probes.map(([x, y]) => wp.nearestPx(x, y)),
    seaArea: probes.map(([x, y]) => wp.seaAreaAt(x, y)),
  });
  for (const p of [[5, 200, 300], [0x12345678, 200, 300], [9, -1, 0], [9, 8191, -8192], [9, 3000, 499], [9, -0.5, 10], [9, 3000.25, 499], [9, NaN, 3]]) add('portIdOf', p, portIdOf({ mapId: p[0], px: p[1], py: p[2] }));
  for (const l of [[17, 30000, 40000], [null, 640000, 12800], [3, -128, -129]])
    add('portIdOfLocation', l, portIdOfLocation({ mapTableData: { mapId: l[0] ?? undefined, longitude: l[1], latitude: l[2] } }));
  add('portIdOfLocation', [null, null, null, 'none'], portIdOfLocation({}));
}

console.log(`rulesg a_world: ${write('a_world.json')} cases`);
