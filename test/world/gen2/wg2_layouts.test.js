// A TOWN LAID OUT BY HAND: the layout model's edits (world/gen2/edit/layoutModel.js), the generator's authored mode
// (settlementGen.js `spec.layout`), a document's towns standing in their prototypes' place (editLayers.js regionTowns),
// and a bake's towns replaced without baking again (bakeCodec.js withTowns).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { decodeBake, bakeHeader, bakePrint, withTowns } from '../../../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../../../src/world/gen2/regionSampler.js';
import { generateBakedTown, PREFABS, RAYS, polyDist } from '../../../src/world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../../../src/world/gen2/settle/settlementValidate.js';
import { TEST_SETTLEMENTS } from '../../../src/world/gen2/settle/testSettlements.js';
import { regionTowns, docTowns, newDoc, addOp } from '../../../src/world/gen2/edit/editLayers.js';
import {
  emptyLayout, layoutOfTown, placeBuilding, moveBuildings, turnBuilding, removeBuildings, changeBuilding, copyBuildings, addWay, removeWay,
  moveWayPoint, wayNear, setPlaza, setSwitch, addField, addDock, removeFeature, facingWay, snapToWays, streetSnap, ghostProblems, layoutSpec,
  layoutDocument, rayOf, nextKey, thinned, PLAZA_MAX, THIN_M,
} from '../../../src/world/gen2/edit/layoutModel.js';
import { TERRAIN_SIZE as P } from '../../../src/world/terrain/terrainSampler.js';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';

const BYTES = {}, S = {};
for (const id of ['hammerfell-test', 'blackmarsh-test']) { BYTES[id] = readBake(`${BAKE_DIR}/${id}.wg2.gz`); S[id] = regionSampler(decodeBake(BYTES[id]), { bare: true }); }
const made = new Map();
const generated = (spec) => { if (!made.has(spec.id)) made.set(spec.id, generateBakedTown(S[spec.region], spec)); return made.get(spec.id); };
const reedford = TEST_SETTLEMENTS.find((spec) => spec.id === 'set-reedford');

test('LAYOUT the edits answer a new layout and leave the old as it was; a key once given names one building (mutants: an edit in place; a key reused after a removal)', () => {
  const empty = emptyLayout(10), one = placeBuilding(empty, { role: 'house', prefab: 'house-small', at: [1, 2], dir: [3, 4] });
  assert.equal(empty.buildings.length, 0, 'the old layout untouched');
  assert.deepEqual(one.buildings[0], { key: '1', role: 'house', prefab: 'house-small', at: [1, 2], dir: [0.6, 0.8] }, 'its door a unit vector');
  const two = placeBuilding(one, { role: 'shop', prefab: 'shop', at: [5, 5], dir: [0, 1], yard: false });
  assert.equal(two.buildings[1].yard, false);
  assert.equal(nextKey(removeBuildings(two, ['1'])), '3', 'one past the highest: a key is never given twice while its building stands');
  assert.deepEqual(moveBuildings(two, ['2'], 1, -1).buildings.map((b) => b.at), [[1, 2], [6, 4]]);
  assert.equal(changeBuilding(two, '1', { role: 'tavern' }).buildings[0].role, 'tavern');
  const copied = copyBuildings(two, ['1', '2'], 0.5, 0);
  assert.deepEqual(copied.keys, ['3', '4']);
  assert.deepEqual(copied.layout.buildings.slice(2).map((b) => [b.prefab, b.at, b.yard]), [['house-small', [1.5, 2], undefined], ['shop', [5.5, 5], false]]);
  assert.equal(setPlaza(empty, 99).plaza.r, PLAZA_MAX); assert.equal(setPlaza(empty, -3).plaza.r, 0);
  assert.equal(setSwitch(empty, 'walls', 1).walls, true);
  assert.deepEqual(addField(empty, [1, 1], [20, 30], [0, 2]).fields, [{ at: [1, 1], size: [20, 30], dir: [0, 1] }]);
  assert.equal(removeFeature(addDock(addDock(empty, [1, 1], [1, 0]), [2, 2], [0, 1]), 'docks', 0).docks[0].at[0], 2);
});

test('LAYOUT a turn is a ray\'s own: 7.5 degrees a step, a quarter twelve, wrapping round (mutants: the wrap unread; a turn off the rays)', () => {
  const at = placeBuilding(emptyLayout(), { role: 'house', prefab: 'house-small', at: [0, 0], dir: RAYS[0] });
  assert.equal(rayOf(turnBuilding(at, '1', 12).buildings[0].dir), 12);
  assert.equal(rayOf(turnBuilding(at, '1', -1).buildings[0].dir), 47, 'back past the first ray');
  assert.deepEqual(turnBuilding(at, '1', 48).buildings[0].dir, [...RAYS[0]], 'a whole turn is home exactly');
});

test('LAYOUT ways: drawn of two points or more and of a kind there is; a corner moved; the nearest found, and a point drawn to a corner first, else along a way (mutants: a one-point way kept; the corner snap after the segment\'s)', () => {
  const empty = emptyLayout();
  assert.equal(addWay(empty, 'road', [[0, 0]]), empty);
  assert.equal(addWay(empty, 'river', [[0, 0], [1, 1]]), empty);
  const ways = addWay(addWay(empty, 'road', [[0, 0], [1, 0]]), 'lane', [[0, 1], [1, 1]]);
  assert.deepEqual(ways.roads.map((way) => way.kind), ['road', 'lane']);
  assert.deepEqual(moveWayPoint(ways, 1, 0, [0, 2]).roads[1].pts, [[0, 2], [1, 1]]);
  assert.equal(removeWay(ways, 0).roads[0].kind, 'lane');
  assert.equal(wayNear(ways, [0.5, 0.9], 0.2), 1); assert.equal(wayNear(ways, [0.5, 0.5], 0.2), -1);
  assert.deepEqual(snapToWays(ways, [0.95, 0.05], 0.1), [1, 0], 'a corner within reach wins');
  assert.deepEqual(snapToWays(ways, [0.5, 0.05], 0.1), [0.5, 0], 'else the nearest point along a way');
  assert.deepEqual(snapToWays(ways, [0.5, 0.5], 0.1), [0.5, 0.5], 'else as it is');
  assert.deepEqual(facingWay(ways, [0.5, 0.2]), [0, -1], 'a door turned to the nearest way');
});

test('LAYOUT a generated town\'s ways thinned to the corners a hand drags, none straying past THIN_M (mutants: the far corner never kept; the ends dropped)', () => {
  const line = Array.from({ length: 21 }, (_, i) => [i / 20, i === 10 ? 0.5 : 0]);
  assert.deepEqual(thinned(line, 0.01), [[0, 0], [0.45, 0], [0.5, 0.5], [0.55, 0], [1, 0]], 'the peak and the corners it stands on');
  assert.deepEqual(thinned([[0, 0], [0.5, 0], [1, 0]], 0.01), [[0, 0], [1, 0]]);
  const town = generated(reedford), layout = layoutOfTown(town);
  for (const [i, way] of layout.roads.entries()) {
    const source = town.roads.filter((one) => one.from !== 'approach' && one.from !== 'gateway')[i];
    assert.ok(way.pts.length <= source.pts.length);
    assert.deepEqual(way.pts[0], source.pts[0].slice(0, 2)); assert.deepEqual(way.pts.at(-1), source.pts.at(-1).slice(0, 2));
  }
  assert.ok(layout.roads.reduce((n, way) => n + way.pts.length, 0) < town.roads.reduce((n, way) => n + way.pts.length, 0) / 2, 'thinned to under half');
  assert.ok(THIN_M <= 0.2);
});

test('LAYOUT AUTHORED every prototype laid out again as its own layout stands every building where it stood, with no problem (mutants: a plot off its building; the door\'s street unread; a role demoted at random)', () => {
  for (const spec of TEST_SETTLEMENTS) {
    const town = generated(spec), layout = layoutOfTown(town), again = generateBakedTown(S[spec.region], layoutSpec(spec, layout));
    assert.equal(again.buildings.length, town.buildings.length, spec.name);
    const byKey = new Map(again.buildings.map((b) => [b.genKey, b]));
    layout.buildings.forEach((b) => {
      const stood = byKey.get(`built:${b.key}`);
      assert.ok(stood, `${spec.name}: ${b.prefab} ${b.key} stands`);
      assert.equal(stood.prefab, b.prefab); assert.ok(Math.abs(stood.at.x - b.at[0]) * P < 1e-6 && Math.abs(stood.at.y - b.at[1]) * P < 1e-6);
      assert.equal(stood.role, b.role, `${spec.name}: ${b.key} keeps its role`);
    });
    assert.deepEqual(settlementProblems(S[spec.region], again), [], spec.name);
    // each door's path runs to its street's edge, measured from its own door
    const local = (point) => [(point[0] - again.centre.x) * P, (point[1] - again.centre.y) * P], ways = again.roads.map((way) => ({ ...way, pts: way.pts.map(local) }));
    for (const f of again.features.filter((one) => one.kind === 'path')) {
      const from = local(f.at), end = [from[0] + f.dir[0] * f.length, from[1] + f.dir[1] * f.length];
      const gap = Math.min(...ways.map((way) => polyDist(way.pts, end[0], end[1]) - way.width / 2));
      assert.ok(Math.abs(gap) < 1, `${spec.name}: a path ends ${gap.toFixed(2)} m from its street's edge`);
    }
  }
});

test('LAYOUT AUTHORED the switches are the designer\'s: no well, no stalls, no walls, and the fields and docks as drawn (mutants: the well always; walls from the type)', () => {
  const layout = { ...layoutOfTown(generated(reedford)), walls: false, stalls: false, well: false, fields: [{ at: [reedford.x + 0.05, reedford.y - 0.05], size: [20, 30], dir: [1, 0] }] };
  const town = generateBakedTown(S[reedford.region], layoutSpec(reedford, layout)), kinds = new Set(town.features.map((f) => f.kind));
  for (const kind of ['well', 'stall', 'wall', 'gate']) assert.ok(!kinds.has(kind), kind);
  assert.deepEqual(town.features.filter((f) => f.kind === 'field').map((f) => [f.size, f.dir]), [[[20, 30], [1, 0]]]);
  assert.equal(town.docks.length, layout.docks.length);
  const walled = generateBakedTown(S[reedford.region], layoutSpec(reedford, { ...layout, walls: true }));
  assert.ok(walled.features.some((f) => f.kind === 'wall') && walled.features.some((f) => f.kind === 'gate'), 'walls, and gates where the roads cross them');
});

test('LAYOUT the ghost: what a building meets before the laws lay it, and a building drawn up to its street (mutants: the overlap unread; the door\'s reach unread; the snap on the far side)', () => {
  const layout = layoutOfTown(generated(reedford)), stand = layout.buildings[0], prefab = PREFABS.find((one) => one.id === stand.prefab);
  assert.deepEqual(ghostProblems(S[reedford.region], reedford, layout, { ...stand, key: '' }), ['overlap'], 'on a building');
  assert.deepEqual(ghostProblems(S[reedford.region], reedford, layout, stand), [], 'itself is no other');
  assert.deepEqual(ghostProblems(S[reedford.region], reedford, layout, { ...stand, prefab: 'nothing' }), ['prefab']);
  assert.ok(ghostProblems(S[reedford.region], reedford, layout, { ...stand, key: '', at: [Math.floor(reedford.x) - 0.01, reedford.y] }).includes('outside'));
  assert.ok(ghostProblems(S[reedford.region], reedford, emptyLayout(), { ...stand, key: '' }).includes('street'), 'no way to reach');
  const across = [-stand.dir[1], stand.dir[0]], through = addWay(emptyLayout(), 'lane', [-1, 1].map((k) => [stand.at[0] + (across[0] * k * 20) / P, stand.at[1] + (across[1] * k * 20) / P]));
  assert.ok(ghostProblems(S[reedford.region], reedford, through, { ...stand, key: '' }).includes('way'), 'a lane through it');
  const way = addWay(emptyLayout(), 'street', [[reedford.x - 0.05, reedford.y], [reedford.x + 0.05, reedford.y]]);
  const snap = streetSnap(reedford, way, prefab, [reedford.x, reedford.y - 4 / P], 1, 20);
  assert.equal(rayOf(snap.dir), rayOf([0, 1]), 'its door turned to the street, south of it as the pointer was north');
  assert.ok(Math.abs((reedford.y - snap.at[1]) * P - (2 + 1 + prefab.footprint[1] / 2)) < 1e-6, 'its front a setback off the street\'s edge');
  assert.equal(streetSnap(reedford, way, prefab, [reedford.x, reedford.y - 40 / P], 1, 20), null, 'none past its reach');
});

test('LAYOUT a document of laid-out towns stands each in place of the prototype of its id and adds the new (mutants: both kept; the new dropped)', () => {
  const laid = { ...reedford, layout: emptyLayout() }, fresh = { ...reedford, id: 'set-ed-x-9', ordinal: 9 };
  const doc = layoutDocument('hammerfell-test', 'base', [laid, fresh]);
  assert.deepEqual(docTowns(doc).specs.map((spec) => spec.id), ['set-reedford', 'set-ed-x-9']);
  const towns = regionTowns(TEST_SETTLEMENTS.filter((spec) => spec.region === 'hammerfell-test'), doc);
  assert.equal(towns.filter((spec) => spec.id === 'set-reedford').length, 1);
  assert.ok(towns.find((spec) => spec.id === 'set-reedford').layout, 'the document\'s in the prototype\'s place');
  assert.ok(towns.some((spec) => spec.id === 'set-ed-x-9'));
  assert.deepEqual(regionTowns([reedford], addOp(newDoc('r', 'b'), 0, { kind: 'raise', x: 0, y: 0, r: 1, strength: 1 })), [reedford], 'a document with no town keeps the prototypes');
});

test('LAYOUT a bake\'s towns replaced, its planes as they were: the same towns the same bytes (mutants: the padding unread; a plane shifted)', () => {
  const bytes = BYTES['hammerfell-test'], header = bakeHeader(bytes);
  assert.equal(bakePrint(withTowns(bytes, header.towns)), bakePrint(bytes));
  const fewer = decodeBake(withTowns(bytes, header.towns.slice(1))), was = decodeBake(bytes);
  assert.deepEqual(fewer.header.towns.map((town) => town.id), header.towns.slice(1).map((town) => town.id));
  for (const name of Object.keys(was.fields)) assert.ok(fewer.fields[name].data.every((value, i) => value === was.fields[name].data[i]), name);
  assert.ok(fewer.climates.every((value, i) => value === was.climates[i]));
  assert.throws(() => withTowns(new Uint8Array(16), []), /not a bake/);
});
