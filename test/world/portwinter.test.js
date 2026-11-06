// The port's own pictures in winter (world/portWinter.js): a grown town's roofs and the grounds turned up take a winter
// twin as Daggerfall's exterior sets take their winter archive - never in a desert, never on a wall - painted from their
// summer pictures (world/winterArt.js), and a grown town is drawn through its built pixel's climate table
// (scenes/settlementHost.js askSeason), whose recipe the snow's re-skin asks again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applyClimate, SEASON } from '../../src/world/climateSwaps.js';
import { CAPITAL_ARCHIVE, CAPITAL_WINTER_ARCHIVE, CAPITAL_ART, CAPITAL_TOP, topArt } from '../../src/world/capitalShapes.js';
import { URBAN_ARCHIVE, URBAN_WINTER_ARCHIVE, URBAN_KINDS, URBAN_ART } from '../../src/world/urban/urbanRecords.js';
import { CAPITAL_ROOFS, CAPITAL_TOPS, URBAN_PAVING, winterRecords, portWinterOf, isPortWinterArchive } from '../../src/world/portWinter.js';
import { winterPicture, SNOW_STOPS, WINTER_LAWS } from '../../src/world/winterArt.js';
import { capitalArt, installCapitals, _resetCapitals } from '../../src/world/capitalModels.js';
import { installUrbanArt, _resetUrbanArt } from '../../src/world/urban/urbanArt.js';
import { groundModel } from '../../src/world/settlement/settlementModels.js';
import { MeshBuilder } from '../../src/world/detStandIns.js';
import { facePicture, TOP_FACING } from '../../src/world/portWinter.js';
import { art } from '../../src/world/capitalShapes.js';
import { featuresModel } from '../../src/world/settlement/settlementFeatures.js';
import { askSeason } from '../../src/scenes/settlementHost.js';
import { markRemapLaw, reskinRemap } from '../../src/world/texRemap.js';
import { isClimateFreeModel } from '../../src/world/customModels.js';
import { CAPITAL_MODELS } from '../../src/world/tamrielCapitals.js';
import { layoutSettlement } from '../../src/world/settlement/settlementLayout.js';
import { dressSettlement } from '../../src/world/settlement/settlementGen.js';
import { SETTLEMENT_ROWS, settlementInput } from '../../src/world/settlement/settlementPlaces.js';
import { SYNTHETIC } from '../../tools/settlementProbe.mjs';
import { hostText } from '../hostText.mjs';

const TEMPERATE = 300, DESERT = 0, SWAMP = 400;

test('PORT-WINTER the swap: a roof and a top record turn to the twin in winter, in every climate but the desert; a wall, a door, a summer and a desert keep their own; Daggerfall\'s own archives as before (mutants: the desert unread; the season unread; every record swapped; the rule unwired)', () => {
  for (const record of [CAPITAL_ART.thatch, CAPITAL_ART.woodShingle, CAPITAL_ART.roof, CAPITAL_TOP + CAPITAL_ART.mossStone, CAPITAL_TOP + CAPITAL_ART.earth]) {
    assert.equal(applyClimate(CAPITAL_ARCHIVE, record, TEMPERATE, SEASON.Winter), CAPITAL_WINTER_ARCHIVE, `record ${record} in winter`);
    assert.equal(applyClimate(CAPITAL_ARCHIVE, record, SWAMP, SEASON.Winter), CAPITAL_WINTER_ARCHIVE, 'a swamp has its winter, as Daggerfall\'s sets have');
    assert.equal(applyClimate(CAPITAL_ARCHIVE, record, TEMPERATE, SEASON.Summer), CAPITAL_ARCHIVE, 'its own in summer');
    assert.equal(applyClimate(CAPITAL_ARCHIVE, record, DESERT, SEASON.Winter), CAPITAL_ARCHIVE, 'no winter in a desert');
  }
  for (const record of [CAPITAL_ART.wallStone, CAPITAL_ART.mossStone, CAPITAL_ART.facadeTimber, CAPITAL_ART.gold, CAPITAL_ART.grahtSpray]) assert.equal(applyClimate(CAPITAL_ARCHIVE, record, TEMPERATE, SEASON.Winter), CAPITAL_ARCHIVE, `a wall's record ${record} keeps its picture`);
  const setts = URBAN_KINDS.setts, wall = URBAN_KINDS.wall;
  assert.equal(applyClimate(URBAN_ARCHIVE, setts, TEMPERATE, SEASON.Winter), URBAN_WINTER_ARCHIVE, 'the towns\' paving');
  assert.equal(applyClimate(URBAN_ARCHIVE, 8 + URBAN_KINDS.cobbles, TEMPERATE, SEASON.Winter), URBAN_WINTER_ARCHIVE, 'every style\'s');
  assert.equal(applyClimate(URBAN_ARCHIVE, wall, TEMPERATE, SEASON.Winter), URBAN_ARCHIVE, 'a style\'s wall its own');
  assert.equal(applyClimate(URBAN_ARCHIVE, URBAN_ART.brick, TEMPERATE, SEASON.Winter), URBAN_ARCHIVE, 'a shared wall its own');
  assert.equal(applyClimate(2, 0, TEMPERATE, SEASON.Winter), 303, 'Daggerfall\'s terrain as DFU swaps it');
  assert.equal(applyClimate(2, 0, TEMPERATE, SEASON.Summer), 302);
  assert.ok(isPortWinterArchive(CAPITAL_ARCHIVE) && isPortWinterArchive(URBAN_ARCHIVE) && !isPortWinterArchive(CAPITAL_WINTER_ARCHIVE) && !isPortWinterArchive(302));
  assert.equal(portWinterOf(CAPITAL_ARCHIVE, CAPITAL_ART.timber), CAPITAL_ARCHIVE, 'timber a wall; its top record the ground');
  assert.equal(portWinterOf(CAPITAL_ARCHIVE, CAPITAL_TOP + CAPITAL_ART.timber), CAPITAL_WINTER_ARCHIVE);
});

test('PORT-WINTER the records: every roof\'s and every ground\'s, each painted from a summer picture the capitals paint; the top records past every picture (mutants: a roof left off; a ground left off)', () => {
  const art = capitalArt(), records = Object.values(CAPITAL_ART);
  assert.ok(Math.max(...records) < CAPITAL_TOP, 'a top record never a picture of its own');
  const winter = winterRecords(CAPITAL_WINTER_ARCHIVE);
  for (const name of ['roof', 'blueSlate', 'terracotta', 'hide', 'thatch', 'woodShingle', 'leaves']) assert.ok(winter.some((w) => w.record === CAPITAL_ART[name] && w.law === 'roof'), `${name} a roof`);
  for (const name of ['mossStone', 'bridgeStone', 'nordStone', 'sandstone', 'rock', 'marble', 'earth', 'timber', 'wallStone', 'planterBed']) assert.ok(winter.some((w) => w.record === CAPITAL_TOP + CAPITAL_ART[name] && w.law === 'ground' && w.from === CAPITAL_ART[name]), `${name}'s top a ground`);
  for (const w of winter) assert.ok(art.get(w.from), `record ${w.record} painted from ${w.from}`);
  assert.equal(winter.length, CAPITAL_ROOFS.length + CAPITAL_TOPS.length);
  const urban = winterRecords(URBAN_WINTER_ARCHIVE);
  assert.deepEqual(urban.map((w) => w.record), [...URBAN_PAVING]);
  assert.ok(urban.every((w) => w.law === 'ground' && w.from === w.record && w.record % 8 < URBAN_KINDS.wall));
  assert.deepEqual(winterRecords(302), []);
});

test('PORT-WINTER the pictures: a roof all snow in Daggerfall\'s colours, its relief kept; a ground snow over its law\'s share and its own picture in the rest; pure, the summer\'s alpha (mutants: the cover unread; the relief unread; the picture left summer)', () => {
  const art = capitalArt(), thatch = art.get(CAPITAL_ART.thatch), moss = art.get(CAPITAL_ART.mossStone);
  const snowy = (pic, i) => pic.data[i] >= SNOW_STOPS[0][0] - 2 && Math.abs(pic.data[i] - pic.data[i + 1]) <= 12 && pic.data[i + 2] >= pic.data[i] - 2;
  const share = (pic) => { let n = 0; for (let i = 0; i < pic.data.length; i += 4) if (snowy(pic, i)) n++; return n / (pic.data.length / 4); };
  const roof = winterPicture(thatch, 'roof', 48);
  assert.deepEqual([roof.width, roof.height], [thatch.width, thatch.height]);
  assert.equal(share(roof), 1, 'every texel the snow\'s');
  assert.ok(share(thatch) < 0.05, 'the summer thatch none');
  const shades = new Set();
  for (let i = 0; i < roof.data.length; i += 4) shades.add(roof.data[i]);
  assert.ok(shades.size >= 6, `its shades (${shades.size})`);
  // its relief: where the summer thatch is dark (a course's shadow) the snow lies darker than where it is light
  const lum = (pic, i) => pic.data[i] + pic.data[i + 1] + pic.data[i + 2], order = [];
  for (let i = 0; i < thatch.data.length; i += 4) order.push(i);
  order.sort((a, b) => lum(thatch, a) - lum(thatch, b));
  const quarter = order.length >> 2, meanOf = (list) => list.reduce((sum, i) => sum + lum(roof, i), 0) / list.length;
  assert.ok(meanOf(order.slice(-quarter)) - meanOf(order.slice(0, quarter)) > 40, 'the summer relief read through the snow');
  const ground = winterPicture(moss, 'ground', 118);
  assert.ok(Math.abs(share(ground) - WINTER_LAWS.ground.cover) < 0.06, `a ground's snow its law's share (${share(ground).toFixed(2)})`);
  for (let i = 3; i < ground.data.length; i += 4) assert.equal(ground.data[i], moss.data[i]);
  assert.deepEqual(winterPicture(moss, 'ground', 118).data, ground.data, 'the same on every client');
  assert.notDeepEqual(winterPicture(moss, 'ground', 119).data, ground.data, 'its seed its own');
  assert.equal(moss.data.length, 64 * 64 * 4, 'the summer picture untouched');
});

test('PORT-WINTER the install: the capitals put each top record up with its own picture and every winter twin painted; the towns their paving\'s twins (mutants: the tops unregistered; the twin unregistered)', async () => {
  _resetCapitals();
  const entries = [];
  installCapitals({ addTextures: (e) => { entries.push(...e); return e.length; } });
  const art = capitalArt();
  for (const record of CAPITAL_TOPS) {
    const e = entries.find((x) => x.archive === CAPITAL_ARCHIVE && x.record === CAPITAL_TOP + record);
    assert.ok(e?.standIn && e.cutout === false, `top ${record} registered`);
    const pic = await e.build();
    assert.deepEqual(pic.data, art.get(record).data, 'its summer the record\'s own');
    assert.notEqual(pic.data, art.get(record).data, 'a copy of its own');
  }
  for (const w of winterRecords(CAPITAL_WINTER_ARCHIVE)) {
    const e = entries.find((x) => x.archive === CAPITAL_WINTER_ARCHIVE && x.record === w.record);
    assert.ok(e?.standIn, `winter ${w.record} registered`);
  }
  const thatch = await entries.find((x) => x.archive === CAPITAL_WINTER_ARCHIVE && x.record === CAPITAL_ART.thatch).build();
  assert.deepEqual(thatch.data, winterPicture(art.get(CAPITAL_ART.thatch), 'roof', CAPITAL_ART.thatch).data);
  assert.ok(Object.values(CAPITAL_MODELS).every((id) => !isClimateFreeModel(id)), 'the capitals\' landmarks take the swap: it turns only their roofs');
  _resetCapitals();
  _resetUrbanArt();
  const urban = [];
  installUrbanArt({ addTextures: (e) => { urban.push(...e); return e.length; } });
  for (const record of URBAN_PAVING) {
    const e = urban.find((x) => x.archive === URBAN_WINTER_ARCHIVE && x.record === record);
    assert.ok(e?.standIn, `paving ${record}'s winter`);
  }
  const setts = await urban.find((x) => x.archive === URBAN_WINTER_ARCHIVE && x.record === URBAN_KINDS.setts).build();
  assert.equal(setts.width, 64);
  _resetUrbanArt();
});

test('PORT-WINTER a builder that lays tops lays a ground\'s stone turned up in its top record, its sides in its own; a roof and Daggerfall\'s own pictures as handed; a builder that lays none (a city\'s fabric: its draws kept) every face as handed (mutants: the tops unlaid; the facing unread; the opt-in unread)', () => {
  const plain = new MeshBuilder();
  plain.box(art(CAPITAL_ART.mossStone), [0, 1, 0], [2, 2, 2]);
  assert.deepEqual(plain.build().subMeshes.map((sm) => sm.textureRecord), [CAPITAL_ART.mossStone], 'no tops: one picture, one draw');
  const mb = new MeshBuilder({ tops: true });
  mb.box(art(CAPITAL_ART.mossStone), [0, 1, 0], [2, 2, 2]);
  mb.box(art(CAPITAL_ART.thatch), [5, 1, 0], [2, 2, 2]);
  mb.box([302, 3], [9, 1, 0], [2, 2, 2]);
  const m = mb.build(), worn = new Map();
  for (const sm of m.subMeshes) worn.set(`${sm.textureArchive}_${sm.textureRecord}`, sm.primitiveCount);
  assert.equal(worn.get(`${CAPITAL_ARCHIVE}_${CAPITAL_TOP + CAPITAL_ART.mossStone}`), 2, 'the plinth\'s top');
  assert.equal(worn.get(`${CAPITAL_ARCHIVE}_${CAPITAL_ART.mossStone}`), 10, 'its sides and its foot its own');
  assert.equal(worn.get(`${CAPITAL_ARCHIVE}_${CAPITAL_ART.thatch}`), 12, 'a roof\'s picture as handed');
  assert.equal(worn.get('302_3'), 12, 'Daggerfall\'s own as handed');
  assert.deepEqual(facePicture(art(CAPITAL_ART.mossStone), [0, TOP_FACING + 0.01, 0.7]), [CAPITAL_ARCHIVE, CAPITAL_TOP + CAPITAL_ART.mossStone], 'a slope turned up enough');
  assert.deepEqual(facePicture(art(CAPITAL_ART.mossStone), [0, TOP_FACING - 0.01, 0.71]), art(CAPITAL_ART.mossStone), 'a steeper face its own');
});

test('PORT-WINTER a grown town\'s ground: every face turned up in a top record, every rim, riser and side in its own - so the snow lies on a pad and never on its wall (mutants: the ground\'s tops off; the features\' tops off)', () => {
  for (const [province, kind] of [['Hammerfell', 'oasis'], ['Skyrim', 'mining']]) {
    const row = SETTLEMENT_ROWS.find((r) => r.province === province), env = SYNTHETIC[kind];
    const input = { ...settlementInput(row, 1084, 241), env }, layout = layoutSettlement(input, env), { plan } = dressSettlement(input, layout);
    const m = groundModel(plan, layout.datum, new Map(layout.cells.map((c) => [c.id, c])), row.style);
    let tops = 0;
    for (const sm of m.subMeshes) {
      const top = sm.textureRecord >= CAPITAL_TOP;
      for (let t = 0; t < sm.primitiveCount; t++) {
        const ny = m.normals[m.indices[sm.startIndex + t * 3] * 3 + 1];
        if (top) { tops++; assert.ok(ny > 0.7, `${province}: a top record on a face turned up (${ny})`); }
        else assert.ok(ny < 0.7, `${province}: record ${sm.textureRecord} on a face turned up`);
      }
    }
    assert.ok(tops > 50, `${province}: its pads, streets and treads (${tops})`);
    const features = featuresModel(plan, layout.datum, row.style);
    assert.ok(features.subMeshes.some((sm) => sm.textureRecord >= CAPITAL_TOP), `${province}: its features' stone turned up in its tops (a plinth, a kerb, a wall's walk)`);
    assert.ok(m.subMeshes.some((sm) => sm.textureArchive === topArt(CAPITAL_ART.bridgeStone)[0] && sm.textureRecord === topArt(CAPITAL_ART.bridgeStone)[1]), `${province}: its links' paving turned up`);
  }
});

test('PORT-WINTER a grown town drawn by its pixel\'s table: each model asked once a table under its pixel\'s climate and season, a new table asked afresh, the re-skin\'s recipe carrying it into the winter (mutants: drawn by no table; asked every frame; the new table unasked; the climate unread)', async () => {
  const asks = [];
  const deps = { getTexture: async () => ({ recordCount: 200 }), uploadRecord: (a, r) => asks.push(`${a}_${r}`) };
  const summer = markRemapLaw(new Map(), 'climate:300.0');
  const town = { entry: { texRemap: summer, townClimate: TEMPERATE, season: SEASON.Summer, placeHold: deps }, table: null, asked: new Set() };
  const mesh = { subMeshes: [{ textureArchive: CAPITAL_ARCHIVE, textureRecord: CAPITAL_ART.thatch }, { textureArchive: CAPITAL_ARCHIVE, textureRecord: CAPITAL_ART.wallStone }] };
  assert.equal(askSeason({ entry: null }, 1, mesh, deps), null, 'no pixel, no table');
  assert.equal(askSeason(town, 1, mesh, null), summer, 'its pixel\'s own table');
  await new Promise((r) => setImmediate(r));
  assert.equal(summer.size, 0, 'nothing swapped in summer');
  // the snow turns: the pixel re-skinned in place by the table's recipe, the town's model in it
  const winter = await reskinRemap(summer, 'climate:300.1', (c) => (a, r) => applyClimate(a, r, c, SEASON.Winter), deps);
  assert.equal(winter.get(`${CAPITAL_ARCHIVE}_${CAPITAL_ART.thatch}`), `${CAPITAL_WINTER_ARCHIVE}_${CAPITAL_ART.thatch}`, 'its thatch under the snow');
  assert.equal(winter.has(`${CAPITAL_ARCHIVE}_${CAPITAL_ART.wallStone}`), false, 'its walls their own');
  town.entry = { ...town.entry, texRemap: winter, season: SEASON.Winter };
  assert.equal(askSeason(town, 1, mesh, null), winter, 'the new table drawn');
  assert.ok(town.asked.has(1) && town.table === winter, 'asked afresh of it');
  let reads = 0;
  const counted = { get subMeshes() { reads++; return mesh.subMeshes; } };
  askSeason(town, 3, counted, null);
  askSeason(town, 3, counted, null);
  assert.equal(reads, 2, 'a model read once a table (the guard and the ask), never each frame after');
  const desert = { entry: { texRemap: markRemapLaw(new Map(), 'climate:0.1'), townClimate: DESERT, season: SEASON.Winter, placeHold: deps }, table: null, asked: new Set() };
  askSeason(desert, 2, mesh, null);
  await new Promise((r) => setImmediate(r));
  assert.equal(desert.entry.texRemap.size, 0, 'a desert town\'s climate read: no snow');
});

test('PORT-WINTER the wiring: the host draws each model by its pixel\'s table and keeps its pixel\'s entry; a grown town\'s pixel keeps its season on the snow lane (mutants: the entry unkept; the lane unread)', () => {
  const host = hostText('src/scenes/settlementHost.js'), build = hostText('src/scenes/pixelBuild.js');
  assert.match(host, /\.drawMesh\(mesh, matrix, askSeason\(town, id, mesh, pipeline\)\);/);
  assert.match(host, /if \(town\) town\.entry = pixel;/);
  assert.match(build, /const snowSeen = snowRec\?\.done\(models\.length > 0 \|\| dfLocation != null \|\| settlement != null\) \?\? null;/);
  assert.match(build, /usesSeason: models\.length > 0 \|\| dfLocation != null \|\| settlement != null,/);
});
