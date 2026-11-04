// WG2 PHASE 4: THE WORLD EDITOR'S MODEL - edits as data in named layers over a bake,
// never in it; undo and redo; what an edit makes stale; the road from draft to published with its gates (validation, a
// second pair of eyes, staging, protected property) and an atomic publication a rollback restores; packages that refuse
// a change on the way; the artist's prefabs held to their budgets. Pins mutation-checked (tools/mutants/wg2.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../../../src/world/gen2/regionSampler.js';
import { newDoc, addOp, addLayer, withLayer, editedSampler, docStale, opProblems } from '../../../src/world/gen2/edit/editLayers.js';
import { historyOf, commitEdit, undo, redo } from '../../../src/world/gen2/edit/editHistory.js';
import { newHistory, saveDraft, advanceRevision, published, rollback, rollbackTarget, docDiff } from '../../../src/world/gen2/edit/revisions.js';
import { propertyConflicts, retiredBy } from '../../../src/world/gen2/edit/propertyGuard.js';
import { exportPackage, importPackage } from '../../../src/world/gen2/edit/contentPackage.js';
import { prefabProblems, gltfProblems } from '../../../src/world/gen2/edit/prefabCheck.js';
import { PREFABS } from '../../../src/world/gen2/settle/settlementGen.js';

const D = decodeBake(readBake(`${BAKE_DIR}/blackmarsh-test.wg2.gz`)), S = regionSampler(D), R = D.header.rect;
const P = [R.x + 40.5, R.y + 40.5], FAR = [R.x + 70.5, R.y + 70.5];

test('WG2 EDIT: a brush is data over the bake - it raises its circle by its strength at the heart and nothing past its radius; a flatten levels what the raise left; a hidden layer is the bake again (mutants: the falloff, the order, the visibility)', () => {
  let doc = newDoc(D.header.id, D.print);
  doc = addOp(doc, 0, { kind: 'raise', x: P[0], y: P[1], r: 2400, strength: 12, falloff: 'smooth' });
  const E = editedSampler(S, doc);
  assert.ok(Math.abs(E.heightAt(...P) - S.heightAt(...P) - 12) < 1, 'the heart raised by its strength (to the bake\'s cell)');
  assert.equal(E.heightAt(...FAR), S.heightAt(...FAR), 'nothing past the radius');
  for (const t of [0.25, 0.6, 0.75]) {   // a smooth falloff: 1 less the cubic step of the distance over the radius
    const Q = [P[0] + (t * 2400) / 819.2, P[1]];
    assert.ok(Math.abs(E.heightAt(...Q) - S.heightAt(...Q) - 12 * (1 - t * t * (3 - 2 * t))) < 0.5, `the raise at ${t} of its radius`);
  }
  const flat = addOp(addLayer(doc, 'levels'), 1, { kind: 'flatten', x: P[0], y: P[1], r: 300, level: 50, falloff: 'flat' });
  assert.ok(Math.abs(editedSampler(S, flat).heightAt(...P) - (S.heightAt(...P) - S.fields.elev.cubicAt(...P)) - 50) < 1.5, 'levelled over the raise');
  const hidden = withLayer(flat, 0, { ...flat.layers[0], visible: false });
  const Q = [P[0] + 0.8, P[1]];
  assert.equal(editedSampler(S, hidden).heightAt(...Q), S.heightAt(...Q), 'the raise hidden, past the flatten');
  assert.ok(editedSampler(S, flat).heightAt(...Q) > S.heightAt(...Q) + 5);
  assert.equal(editedSampler(S, withLayer(hidden, 1, { ...hidden.layers[1], visible: false })).heightAt(...P), S.heightAt(...P));
  assert.throws(() => addOp(withLayer(doc, 0, { ...doc.layers[0], locked: true }), 0, { kind: 'raise', x: 1, y: 1, r: 10, strength: 1 }), /locked/);
  assert.deepEqual(opProblems({ kind: 'raise', x: 1, y: 1, r: 0, strength: 1 }), ['radius']);
  assert.deepEqual(opProblems({ kind: 'teleport' }), ['kind']);
});

test('WG2 EDIT: the edited ground\'s slope is its own - the gradient of the bake\'s land and the patches together, so a flatten on a hillside reads flat (mutant: the slopes summed)', () => {
  let steep = null, best = 0;
  for (let y = R.y + 20; y < R.y + R.h - 20; y += 2) for (let x = R.x + 20; x < R.x + R.w - 20; x += 2) {
    const s = S.slopeAt(x + 0.5, y + 0.5);
    if (s > best) { best = s; steep = [x + 0.5, y + 0.5]; }
  }
  const doc = addOp(newDoc(D.header.id, D.print), 0, { kind: 'flatten', x: steep[0], y: steep[1], r: 1500, level: S.fields.elev.cubicAt(...steep), falloff: 'flat' });
  const E = editedSampler(S, doc), e = 0.5 / D.header.res, M = 819.2;
  const land = (x, y) => S.fields.elev.cubicAt(x, y) + E.heightAt(x, y) - S.heightAt(x, y);   // the bake's land with the patches, as slopeAt reads land
  for (const [dx, dy] of [[0, 0], [0.3, 0], [0, 0.3], [-0.3, 0.2], [0.7, 0.7]]) {
    const x = steep[0] + dx, y = steep[1] + dy;
    const gx = (land(x + e, y) - land(x - e, y)) / (2 * e * M), gy = (land(x, y + e) - land(x, y - e)) / (2 * e * M);
    assert.ok(Math.abs(E.slopeAt(x, y) - Math.sqrt(gx * gx + gy * gy)) < 1e-3, `(${x}, ${y}): ${E.slopeAt(x, y)} against ${Math.sqrt(gx * gx + gy * gy)}`);
  }
  assert.ok(E.slopeAt(...steep) < S.slopeAt(...steep) / 4, 'flattened, it reads flat');
  assert.equal(editedSampler(S, newDoc(D.header.id, D.print)).slopeAt(...steep), S.slopeAt(...steep), 'no edit, the bake\'s own');
});

test('WG2 EDIT: undo and redo walk frozen documents; a change after an undo drops the steps undone; what an edit makes stale is its stages downstream - a biome\'s paint never re-erodes (mutants: the redo drop, the stale stages)', () => {
  const a = newDoc('r', 'p'), b = addOp(a, 0, { kind: 'raise', x: P[0], y: P[1], r: 100, strength: 1 }), c = addOp(b, 0, { kind: 'lower', x: P[0], y: P[1], r: 100, strength: 1 });
  let h = commitEdit(commitEdit(historyOf(a), b), c);
  h = undo(h); assert.equal(h.now, b); h = undo(h); assert.equal(h.now, a); h = redo(h); assert.equal(h.now, b);
  const d = addOp(b, 0, { kind: 'noise', x: P[0], y: P[1], r: 100, strength: 1 });
  h = commitEdit(h, d); assert.equal(h.now, d); assert.deepEqual(h.future, []); assert.equal(redo(h), h);
  assert.ok(Object.isFrozen(c) && Object.isFrozen(c.layers[0].ops));
  const stale = docStale(b, R);
  assert.ok(stale.has('erosion') && stale.has('hydrology') && stale.has('biome') && !stale.has('geology'));
  const paint = docStale(addOp(a, 0, { kind: 'biome', x: P[0], y: P[1], r: 100, biome: 9 }), R);
  assert.ok(stale.has('erosion') && !paint.has('erosion') && !paint.has('hydrology') && paint.has('vegetation'));
});

test('WG2 PUBLISHING: draft, review, staging, published - each gate holds (clean, another\'s approval, staged, no protected property in the way); a publication retires the last; a rollback publishes the one before; a diff names what changed (mutants: each gate, the retire, the rollback, the unchecked change, the rollback\'s check)', () => {
  const a = addOp(newDoc('r', 'p'), 0, { kind: 'raise', x: 1, y: 1, r: 10, strength: 1 }), b = addOp(a, 0, { kind: 'lower', x: 2, y: 2, r: 10, strength: 1 });
  let h = saveDraft(newHistory(), a, { author: 'ana', note: 'a hill', at: '2026-10-31' });
  assert.deepEqual(advanceRevision(h, 1, { by: 'ana', at: 't', problems: ['road 2 is cut off'] }).refused, ['invalid: road 2 is cut off']);
  h = advanceRevision(h, 1, { by: 'ana', at: 't', problems: [] }).history;
  assert.deepEqual(advanceRevision(h, 1, { by: 'ana', at: 't' }).refused, ['a revision is approved by someone other than its author']);
  h = advanceRevision(h, 1, { by: 'bo', at: 't' }).history;
  assert.deepEqual(advanceRevision(h, 1, { by: 'bo', at: 't', staged: false, conflicts: [] }).refused, ['its staging checks have not passed']);
  assert.deepEqual(advanceRevision(h, 1, { by: 'bo', at: 't', staged: true, conflicts: [{ why: 'home of Cy stands under a raise' }] }).refused, ['protected: home of Cy stands under a raise']);
  h = advanceRevision(h, 1, { by: 'bo', at: 't', staged: true, conflicts: [] }).history;
  assert.equal(published(h).n, 1);
  h = saveDraft(h, b, { author: 'ana', note: 'a dale', at: 't' });
  for (const step of [{ by: 'ana', problems: [] }, { by: 'bo' }]) h = advanceRevision(h, 2, { at: 't', ...step }).history;
  assert.deepEqual(advanceRevision(h, 2, { by: 'bo', at: 't', staged: true }).refused, ['protected: the change was not checked against the protected property'], 'an unchecked change never passes');
  h = advanceRevision(h, 2, { by: 'bo', at: 't', staged: true, conflicts: [] }).history;
  assert.equal(published(h).n, 2); assert.equal(h.revisions[0].state, 'retired');
  assert.equal(rollbackTarget(h).n, 1);
  assert.deepEqual(rollback(h, { by: 'bo', at: 't' }).refused, ['protected: the change was not checked against the protected property'], 'a rollback is checked too');
  assert.deepEqual(rollback(h, { by: 'bo', at: 't', conflicts: [{ why: 'home of Cy stands where a lower is taken away' }] }).refused, ['protected: home of Cy stands where a lower is taken away']);
  h = rollback(h, { by: 'bo', at: 't', conflicts: [] }).history;
  assert.equal(published(h).n, 3); assert.equal(published(h).print, h.revisions[0].print, 'the first one\'s ground again');
  assert.deepEqual(docDiff(a, b), [{ layer: 'Base edits', added: [{ kind: 'lower', x: 2, y: 2, r: 10, strength: 1 }], removed: [], layerAdded: false, layerRemoved: false }]);
});

test('WG2 PROTECTED PROPERTY: a home under a brush, a protected building moved or retired is a conflict, past the Bay as on it; a brush elsewhere is none (mutants: the reach, the legacy id, the retire)', () => {
  const home = { kind: 'home', owner: 'Cy', at: { x: P[0], y: P[1] }, mapId: 1234, key: 66051, layout: 'classic' };
  const doc = addOp(newDoc('r', 'p'), 0, { kind: 'raise', x: P[0] + 0.3, y: P[1], r: 400, strength: 2 });
  assert.equal(propertyConflicts(null, doc, [home]).length, 1);
  assert.deepEqual(propertyConflicts(null, addOp(newDoc('r', 'p'), 0, { kind: 'raise', x: FAR[0], y: FAR[1], r: 400, strength: 2 }), [home]), []);
  const moved = addOp(newDoc('r', 'p'), 0, { kind: 'building', id: 'rmb:1234:66051@classic', at: { x: 0, y: 0 } });
  assert.match(propertyConflicts(null, moved, [home])[0].why, /moved/);
  assert.match(propertyConflicts(null, newDoc('r', 'p'), [{ kind: 'room', owner: 'Di', building: 'set-tava-wells/b4' }], { retired: ['set-tava-wells/b4'] })[0].why, /retires/);
});

test('WG2 PROTECTED PROPERTY: the gate judges the change from the live publication - what stood untouched is no conflict; a layer hidden takes its edits and its town away; a town drawn again round a home it keeps is none, but a bare point in it is; brushes laid in another order move the ground (mutants: the live document unread, a hidden layer\'s edits kept, the town\'s ground over a named building, the order)', () => {
  const town = { id: 'set-ed-r-6', ordinal: 6, name: 'Six', type: 'village', style: 'redguard', x: P[0], y: P[1], seed: 1 };
  const v1 = addOp(addLayer(newDoc('r', 'p'), 'Towns'), 1, { kind: 'settlement', spec: town });
  const home = { kind: 'home', owner: 'Cy', building: `${town.id}/b4`, at: { x: P[0] + 0.02, y: P[1] } };
  const anchor = { kind: 'recall', owner: 'Di', at: { x: P[0] + 0.03, y: P[1] } };
  const brushed = addOp(v1, 0, { kind: 'raise', x: FAR[0], y: FAR[1], r: 300, strength: 5 });
  assert.deepEqual(propertyConflicts(v1, brushed, [home, anchor]), [], 'the town stood before and stands after');
  assert.equal(propertyConflicts(null, v1, [anchor]).length, 1, 'over the bake as it ships, the town is new ground');
  const hidden = withLayer(v1, 1, { ...v1.layers[1], visible: false });
  const before = [{ buildings: [{ id: `${town.id}/b4` }, { id: `${town.id}/b5` }] }];
  assert.deepEqual(retiredBy(before, []), [`${town.id}/b4`, `${town.id}/b5`]);
  const gone = propertyConflicts(v1, hidden, [home, anchor], { retired: retiredBy(before, []) }).map((c) => c.why);
  assert.ok(gone.some((why) => /b4, which the change retires/.test(why)), 'the home\'s building stands no more');
  assert.ok(gone.some((why) => /recall of Di stands where a settlement is taken away/.test(why)), 'nor the ground under the anchor');
  const redrawn = withLayer(v1, 1, { ...v1.layers[1], ops: Object.freeze([{ kind: 'settlement', spec: { ...town, variant: 1, regenerate: ['residential-0'] } }]) });
  assert.deepEqual(propertyConflicts(v1, redrawn, [home], { retired: retiredBy(before, before) }), [], 'its building kept: the home is judged by it');
  assert.match(propertyConflicts(v1, redrawn, [anchor])[0].why, /recall of Di stands under a settlement/);
  const a = { kind: 'raise', x: P[0], y: P[1], r: 300, strength: 5 }, b = { kind: 'flatten', x: P[0], y: P[1], r: 300, level: 40 };
  const ab = addOp(addOp(newDoc('r', 'p'), 0, a), 0, b), ba = addOp(addOp(newDoc('r', 'p'), 0, b), 0, a);
  assert.deepEqual(propertyConflicts(ab, ab, [anchor]), []);
  assert.match(propertyConflicts(ab, ba, [anchor])[0].why, /laid in another order/);
  const shown = withLayer(ab, 0, { ...ab.layers[0], visible: false });
  assert.equal(propertyConflicts(ab, shown, [anchor]).length, 2, 'a hidden layer\'s brushes are taken away');
});

test('WG2 PACKAGES AND PREFABS: a package round-trips, and is refused changed on the way or against another bake; every shipped prefab is whole, and an artist\'s glTF over its budgets or without a licence is refused (mutants: the print, the base, a budget)', () => {
  const doc = addOp(newDoc(D.header.id, D.print), 0, { kind: 'biome', x: P[0], y: P[1], r: 200, biome: 9 });
  const pkg = exportPackage(doc);
  assert.deepEqual(importPackage(JSON.parse(JSON.stringify(pkg)), D.print).doc, JSON.parse(JSON.stringify(doc)));
  assert.ok(importPackage({ ...pkg, doc: { ...pkg.doc, revision: 9 } }, D.print).refused.includes('its print does not match: changed on the way'));
  assert.ok(importPackage(pkg, 'ffffffff').refused.includes('made against another bake of the region'));
  for (const p of PREFABS) assert.deepEqual(prefabProblems(p), [], p.id);
  const gltf = (tris, licence) => ({ asset: { extras: licence ? { licence: 'CC-BY 4.0, Ana' } : {} }, materials: [{}], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], accessors: [{ count: 8, min: [-4, 0, -4], max: [4, 6, 4] }, { count: tris * 3 }] });
  assert.deepEqual(gltfProblems(gltf(1200, true), PREFABS.find((p) => p.id === 'house-small')), []);
  assert.deepEqual(gltfProblems(gltf(9000, false), PREFABS.find((p) => p.id === 'house-small')), ['9000 triangles, over 6000', 'no licence in asset.extras']);
});

test('WG2 ROADS AND RIVERS: a road eases the ground to its level across its width and shoulder; a hand-drawn river cuts a channel under a surface that never rises and is water; nothing past their reach moves (mutants: the ease, the surface\'s hold, the channel)', () => {
  const a = [P[0] - 3, P[1]], b = [P[0] + 3, P[1] + 1];
  const road = editedSampler(S, addOp(newDoc('r', 'p'), 0, { kind: 'road', pts: [a, b], width: 6 }));
  const n = road.ways.roads[0], mid = n.pts[Math.floor(n.pts.length / 2)];
  assert.ok(Math.abs(road.heightAt(mid[0], mid[1]) - mid[2]) < 1e-9, 'on its level at the centre line');
  assert.equal(road.heightAt(P[0], P[1] + 5), S.heightAt(P[0], P[1] + 5), 'untouched past the shoulder');
  const river = editedSampler(S, addOp(newDoc('r', 'p'), 0, { kind: 'river', pts: [a, b], width: 12, depth: 2 }));
  const rv = river.ways.rivers[0];
  for (let i = 1; i < rv.pts.length; i++) assert.ok(rv.pts[i][2] <= rv.pts[i - 1][2], 'its surface never rises');
  const at = rv.pts[Math.floor(rv.pts.length / 2)];
  assert.equal(river.waterAt(at[0], at[1])?.kind, 'river');
  assert.ok(river.heightAt(at[0], at[1]) <= at[2] - 1.99, 'its bed under its surface by its depth');
  assert.deepEqual(opProblems({ kind: 'river', pts: [a, b], width: 12 }), ['width or depth']);
});

test('WG2 AUTHORED OVERRIDES: a bake made with a document stands its hand river as a river, its paint as the biome, its roads in the file, its document\'s print in its header - and the same document bakes the same bytes (mutants: the forced cells, the paint, the brushes unapplied)', async () => {
  const { canonReady } = await import('../../../src/world/gen2/canon.js');
  const { bakeRegion } = await import('../../../src/world/gen2/regionBake.js');
  const { encodeBake, decodeBake: decode, bakePrint } = await import('../../../src/world/gen2/bakeCodec.js');
  const { docPrint } = await import('../../../src/world/gen2/edit/revisions.js');
  await canonReady();
  const spec = { id: 'law-edits', rect: { x: R.x + 20, y: R.y + 20, w: 32, h: 32 }, res: 1, seed: D.header.seed, fit: D.header.fit, springs: [], erosion: { steps: 10 } };
  let doc = newDoc('law-edits', 'base');
  doc = addOp(doc, 0, { kind: 'river', pts: [[R.x + 24.5, R.y + 30.5], [R.x + 44.5, R.y + 34.5]], width: 10, depth: 2 });
  doc = addOp(doc, 0, { kind: 'biome', x: R.x + 30, y: R.y + 46, r: 1500, biome: 12 });
  doc = addOp(doc, 0, { kind: 'raise', x: R.x + 40, y: R.y + 45, r: 2000, strength: 40 });
  doc = addOp(doc, 0, { kind: 'road', pts: [[R.x + 26, R.y + 40], [R.x + 46, R.y + 41]], width: 6 });
  const plain = bakeRegion(spec), edited = bakeRegion(spec, { doc });
  const cellAt = (x, y) => (Math.floor(y - spec.rect.y)) * 32 + Math.floor(x - spec.rect.x);
  assert.ok(edited.fields.water.data[cellAt(R.x + 34.5, R.y + 32.5)] & 1, 'the hand river is a river');
  assert.equal(edited.fields.biome.data[cellAt(R.x + 30.5, R.y + 46.5)], 12, 'the paint stands');
  assert.ok(edited.fields.elev.data[cellAt(R.x + 40.5, R.y + 45.5)] > plain.fields.elev.data[cellAt(R.x + 40.5, R.y + 45.5)] + 20, 'the brush raised the worked land');
  const bytes = encodeBake(edited), back = decode(bytes);
  assert.equal(back.header.edits, docPrint(doc));
  assert.equal(back.header.roads.length, 1);
  assert.equal(bakePrint(bytes), bakePrint(encodeBake(bakeRegion(spec, { doc }))));
  const S2 = regionSampler(back), rd = back.header.roads[0].pts[3];
  assert.ok(Math.abs(S2.heightAt(rd[0], rd[1]) - rd[2]) < 0.5, 'the sampler eases the ground to the road');
});
