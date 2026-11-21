// The small uncited files' rules against the Rust (crates/dfo-rulesj): src/world/locationKey.js,
// src/world/imperialFabricBuildings.js fabricSliceSites (src/world/imperialFabricSites.js's tables),
// src/world/immersiveTravelGates.js, src/world/billboardXml.js, src/world/tamrielAtlas.js, src/scenes/staffTp.js and
// src/scenes/brokerInsignia.js insigniaRowOf.
import * as LK from '../../../src/world/locationKey.js';
import { BUILDING_TYPES } from '../../../src/world/buildingNames.js';
import { FABRIC_DONOR_MARKED, FABRIC_SLICE_SETS } from '../../../src/world/imperialFabricSites.js';
import { fabricSliceSites } from '../../../src/world/imperialFabricBuildings.js';
import * as G from '../../../src/world/immersiveTravelGates.js';
import * as B from '../../../src/world/billboardXml.js';
import { createTamrielAtlas, ATLAS_TILE, ATLAS_TILES_KEPT } from '../../../src/world/tamrielAtlas.js';
import { parseStaffLine, staffHelpLines, staffTpPlaces } from '../../../src/scenes/staffTp.js';
import { insigniaRowOf } from '../../../src/scenes/brokerInsignia.js';
import { TITLE_TEXT, AURA_TEXT } from '../../../src/ui/playerBadge.js';
import { armoryPieceName } from '../../../src/ui/armoryText.js';
import { armoryPieceOf } from '../../../src/net/armoryLaw.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(171);
const ri = (n) => Math.floor(rng() * n);
const pick = (a) => a[ri(a.length)];

// ── locationKey ──
add('locationKeyConsts', [], { divine: LK.DIVINE_KEY_BITS, order: LK.TEMPLE_ORDER_DIVINE, building: LK.BUILDING_KEY_BITS, guild: LK.GUILD_KEY_BITS, temple: BUILDING_TYPES.Temple, guildHall: BUILDING_TYPES.GuildHall });
const FACTIONS = [-1, 0, 21, 22, 24, 26, 27, 29, 33, 35, 36, 82, 84, 88, 92, 94, 98, 106, 40, 41, 368, 408, 417, 999];
for (let k = 0; k < 40; k++) {
  const bs = Array.from({ length: ri(9) }, () => (rng() < 0.05 ? null : { buildingType: ri(25), ...(rng() < 0.8 ? { factionId: pick(FACTIONS) } : {}) }));
  add('locationKeyOf', [bs], LK.locationKeyOf(bs));
}
add('locationKeyOf', [null], LK.locationKeyOf(null));

// ── the Imperial City's fabric sites ──
add('fabricTables', [], { marked: FABRIC_DONOR_MARKED, slices: FABRIC_SLICE_SETS.length });
for (let s = -1; s < FABRIC_SLICE_SETS.length + 2; s += 1) add('fabricSliceSites', [s], fabricSliceSites(s));

// ── Immersive Travel's gates ──
add('gateFrames', [], G.IT_GATE_FRAMES);
for (const names of [[], ['WALLAA08.RMB'], ['wallaa09.rmb', 'X'], ['WALLAA08.FARMAA00.RMB'], ['WALLAA12.RMB'], [null, 'TESWALL1.RMB'], ['TESWALLN.RMB'], ['FOO.RMB', 'WALLAA11'], ['WALLAA10.RMB.RMB']])
  add('hasCarriageGate', [names], G.hasCarriageGate({ exterior: { exteriorData: { blockNames: names } } }));
add('hasCarriageGate', [null], G.hasCarriageGate(null));
for (const f of ['WALLAA08.RMB.json', 'WALLAA09.FARMAA00.RMB.json', 'WALLAA12.RMB.json', 'wallaa08.RMB.json', 'WALLAA08.x.RMB.json', 'WALLAA11.RMB.jsonx'])
  add('gateFile', [f], G.IT_GATE_FILE.exec(f)?.[1] ?? null);
const ARR = ['Misc3dObjectRecords', 'MiscFlatObjectRecords', 'Other'];
for (let k = 0; k < 12; k++) {
  const ops = Array.from({ length: ri(8) }, (_, i) => {
    const kind = rng() < 0.8 ? 'i' : pick(['r', 'd']);
    const path = rng() < 0.85 ? ['RmbBlock', pick(ARR), ri(12)] : rng() < 0.5 ? ['RmbBlock', 'Misc3dObjectRecords'] : ['FldHeader', 'Misc3dObjectRecords', 3];
    return [kind, path, { ModelId: String(40000 + i), XPos: ri(100) }];
  });
  const counts = k % 3 === 0 ? null : { Misc3dObjectRecords: ri(8), ...(k % 3 === 2 ? { MiscFlatObjectRecords: ri(8) } : {}) };
  const apps = G.gateAppends({ ops }, counts);
  add('gateAppends', [ops, counts], apps);
  const json = k % 4 === 3 ? { Other: 1 } : { Name: 'W', RmbBlock: { ...(k % 2 ? { Misc3dObjectRecords: [{ ModelId: 'a' }] } : {}), MiscFlatObjectRecords: k % 5 ? [] : 'nope', Keep: 1 } };
  add('layGateRecords', [json, apps], G.layGateRecords(json, apps));
}

// ── billboardXml: a registry run ──
{
  const flags = { a: true, b: true, c: true };
  const tables = { a: { 210: { 1: [2, 3], 2: [0.5, 0.5] } }, b: { 210: { 1: [4, 4] }, 500: { 0: [1.5, 2] } }, c: { 500: { 0: [9, 9] }, 210: { 2: null } } };
  // the generation from the run's start (an import may have registered a table before it)
  const gen0 = B.billboardXmlGeneration();
  const log = [];
  const ops = [];
  for (let k = 0; k < 60; k++) {
    const r = rng();
    let op;
    if (r < 0.2) op = ['register', pick(['a', 'b', 'c'])];
    else if (r < 0.3) op = ['unregister', pick(['a', 'b', 'c', 'd'])];
    else if (r < 0.4) op = ['flip', pick(['a', 'b', 'c'])];
    else op = ['ask', pick([210, 500, 7, null]), pick([0, 1, 2, 3, null])];
    ops.push(op);
    if (op[0] === 'register') { const v = op[1]; B.registerBillboardXml(v, tables[v], () => flags[v]); log.push(B.billboardXmlGeneration() - gen0); }
    else if (op[0] === 'unregister') { B.unregisterBillboardXml(op[1]); log.push(B.billboardXmlGeneration() - gen0); }
    else if (op[0] === 'flip') { flags[op[1]] = !flags[op[1]]; log.push(null); }
    else log.push([B.billboardXmlScaleOf(op[1], op[2]), B.billboardXmlScale(op[1], op[2]), B.applyBillboardXml(op[1], op[2], { w: 10, h: 4 }), B.applyBillboardXml(op[1], op[2], null)]);
  }
  add('billboardRun', [ops, tables], log);
}

// ── the Tamriel atlas over a stub roll ──
{
  let ver = 0, asked = 0;
  const placeAt = (x, y) => { asked++; const h = (Math.imul(x, 73856093) ^ Math.imul(y, 19349663)) >>> 0; return h % 41 === 0 ? { type: h % 8, name: `P${x}_${y}` } : null; };
  const atlas = createTamrielAtlas(placeAt, () => [ver, 'fit']);
  const queries = [];
  for (let k = 0; k < 24; k++) {
    if (k % 9 === 8) ver++;
    const x0 = ri(1400) - 200, y0 = ri(900) - 200;
    queries.push([x0, y0, x0 + ri(80) - 5, y0 + ri(70) - 5, ver]);
  }
  const qs = [];
  for (const q of queries) {
    ver = q[4];
    const before = asked;
    const out = atlas.placesIn(q[0], q[1], q[2], q[3]);
    qs.push([out, atlas.tilesKept(), asked - before]);
  }
  add('atlasRun', [ATLAS_TILE, ATLAS_TILES_KEPT, queries], qs);
}

// ── staffTp ──
for (const line of ['/tp 10 20', '/TP -5 7', '/tp 5000 2', '/tp 1 99999', '/tp Daggerfall', '/tp @someone', '/tp', '/god', '/god off', '/fly on', '/heal', '/pos x', '/glow fire3', '/glow fire 3', '/glow frost', '/glow off', '/glow nope', '/relay', '/relay foo 1', 'hello', '  /tp   3   4  ', '/tp 3.5 4', '/staff'])
  add('parseStaffLine', [line, false, true], parseStaffLine(line, { god: false, fly: true }));
add('staffHelpLines', [], staffHelpLines());
{
  const index = [['10,20', { name: 'Daggerfall' }], ['5,5', { name: 'Wayrest' }]];
  const stood = [{ name: 'Old Hold', bx: 10, by: 20 }, { name: 'New Hold', bx: 1200, by: 30 }, { name: 'Twice', bx: 1200, by: 30 }];
  const reg = [{ name: 'Bay town', px: 1, py: 1, theatre: 0 }, { name: 'Far', px: 2000, py: 900, theatre: 3 }, { name: 'Dup', px: 1200, py: 30, theatre: 2 }, { name: 'Dup2', px: 5, py: 5, theatre: 4 }];
  add('staffTpPlaces', [index, stood, reg], staffTpPlaces({ locationIndex: new Map(index), stood, registry: { all: () => reg } }));
  add('staffTpPlaces', [index, null, null], staffTpPlaces({ locationIndex: new Map(index) }));
}

// ── the Broker's insignia rows ──
{
  const titles = Object.keys(TITLE_TEXT).slice(0, 4), auras = Object.keys(AURA_TEXT).slice(0, 3);
  const offers = [
    ...titles.map((k, i) => ({ id: `t${i}`, kind: 'title', key: k, price: 10 })),
    ...auras.map((k, i) => ({ id: `a${i}`, kind: 'aura', key: k })),
    { id: 'x1', kind: 'title', key: 'nosuchtitle' }, { id: 'x2', kind: 'aura', key: 'nosuchaura' },
    ...['burningcrown', 'emberheart', 'eternalhalo', 'nosuchpiece'].map((k, i) => ({ id: `r${i}`, kind: 'armory', key: k })),
  ];
  for (let k = 0; k < 10; k++) {
    const ins = { held: offers.filter(() => rng() < 0.5).map((o) => o.id), title: pick([null, ...titles]), aura: pick([null, ...auras]), armory: pick([null, '', 'a', 'aa', 'ba', 'b', 'zz', 'aaaaa']) };
    for (const o of offers) {
      const words = o.kind === 'title' ? (TITLE_TEXT[o.key] ?? null) : armoryPieceOf(o.key) ? armoryPieceName(o.key) : (AURA_TEXT[o.key] ?? null);
      add('insigniaRowOf', [o, ins, words], insigniaRowOf(o, ins));
    }
  }
}
console.log(`dfo-rulesj i_small: ${write('i_small.json')} cases`);
