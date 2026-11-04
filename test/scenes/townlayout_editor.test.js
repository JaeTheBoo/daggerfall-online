// THE TOWN LAYOUT EDITOR, IN THE WORLD (scenes/townLayoutEditor.js, townLayoutLive.js, townLayoutMount.js): its camera,
// its pointer and keys, the town stood in the live world as it is laid out, and its mount on the host's editor slot.
// Driven on the real prototype bake with a fake frame: the scene's ground is the bake's own, rays come from a real
// camera's matrices.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { perspective, lookAt, mirrorProjectionX } from '../../src/world/mat4.js';
import { decodeBake, bakeHeader } from '../../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../../src/world/gen2/regionSampler.js';
import { sceneOf, settle2BlockName } from '../../src/world/settle2/settle2Towns.js';
import { createTownLayoutLive } from '../../src/scenes/townLayoutLive.js';
import { createTownLayoutEditor, LAYOUT_EYE, LAYOUT_TIMING } from '../../src/scenes/townLayoutEditor.js';
import { emptyLayout } from '../../src/world/gen2/edit/layoutModel.js';
import { TEST_SETTLEMENTS } from '../../src/world/gen2/settle/testSettlements.js';
import { lookDir } from '../../src/scenes/decor/decorTool.js';
import { registerPortBlockFamily, forgetPortBlocks, portBlockFamilyHas, getDFBlockReplacementData } from '../../src/formats/worldData/worldDataReplacement.js';
import { readBake, BAKE_DIR } from '../../tools/wg2Bake.mjs';
import { hostText } from '../hostText.mjs';

const SERVED = readBake(`${BAKE_DIR}/hammerfell-test.wg2.gz`), P = 819.2, W = 1200, H = 800;
/** A town's buildings as its bake serves it. */
const SERVED_COUNT = (id) => bakeHeader(SERVED).towns.find((town) => town.id === id).buildings.length;
const REED = SERVED_COUNT('set-reedford'), TAVA = SERVED_COUNT('set-tava-wells');

/** A world over the bake: its ground, a camera, the relay's install and rebuild recorded, a store in memory. */
function rig(clock = { now: 0 }) {
  let installed = [SERVED], ground = regionSampler(decodeBake(SERVED));
  const rebuilt = [], forgot = [], mem = {}, hovers = [];
  const live = createTownLayoutLive({
    install: (bakes) => { installed = bakes; ground = regionSampler(decodeBake(bakes[0])); }, rebuild: (pixels) => rebuilt.push(...pixels),
    shipped: () => installed.map((bytes) => bytes.slice()), forget: (match) => { forgot.push(match); return 0; }, now: () => clock.now,
  });
  const zero = [-1046 * P, 0, 452 * P], translation = (px, py, out = [0, 0, 0]) => { out[0] = zero[0] + px * P; out[1] = 0; out[2] = zero[2] - py * P; return out; };
  const surfaceAt = (x, z) => sceneOf(ground.heightAt((x - zero[0]) / P, 1 - (z - zero[2]) / P));
  const store = { read: (region) => JSON.parse(JSON.stringify(mem[region] ?? {})), write: (region, towns) => { mem[region] = JSON.parse(JSON.stringify(towns)); } };
  const cam = { pos: [0, 0, 0], yaw: 0, pitch: 0 };
  const view = () => { const ahead = lookDir(cam.yaw, cam.pitch); return { proj: mirrorProjectionX(perspective(1, W / H, 0.2, 6000)), view: lookAt(cam.pos, cam.pos.map((v, k) => v + ahead[k]), [0, 1, 0]), eye: cam.pos, fovY: 1, w: W, h: H, rect: null, canvasRect: { left: 0, top: 0 } }; };
  const editor = createTownLayoutEditor({ view, translation, surfaceAt, live, store, towns: () => TEST_SETTLEMENTS, held: (px, py) => (px === 1000 && py === 400 ? 'Somewhere' : null), ordinals: () => [1, 2, 3, 4, 5], onHover: (why) => hovers.push(why), now: () => clock.now });
  const settle = (frames = 120) => { for (let i = 0; i < frames; i++) editor.cameraFrame(1 / 60, cam); };
  const later = (ms = 5000) => { clock.now += ms; editor.frame(); };
  return { editor, live, cam, settle, later, clock, rebuilt, forgot, mem, hovers, installed: () => installed };
}
/** The pointer moved over the screen until the ghost is green; then a click there. */
function placeGreen(editor) {
  for (let gy = 0.3; gy < 0.8; gy += 0.03) for (let gx = 0.2; gx < 0.8; gx += 0.03) {
    editor.pointerMove({ clientX: W * gx, clientY: H * gy });
    if (editor.snapshot().ghostWhy.length) continue;
    editor.pointerDown({ button: 0, clientX: W * gx, clientY: H * gy }); editor.pointerUp({ button: 0 });
    return [gx, gy];
  }
  return null;
}

test('TOWN LAYOUT the editor opens over a town the world holds: the camera framed on it, looking down, and nothing heard while it is shut (mutants: the camera unaimed; a press taken while shut)', () => {
  const { editor, cam, settle } = rig();
  assert.equal(editor.pointerDown({ button: 0, clientX: 1, clientY: 1 }), false, 'shut: the world keeps its presses');
  assert.equal(editor.enter('set-reedford'), true);
  settle();
  const reed = TEST_SETTLEMENTS.find((spec) => spec.id === 'set-reedford');
  assert.ok(Math.hypot(editor.eye.focus[0] - reed.x, editor.eye.focus[1] - reed.y) * P < 1, 'the focus on its square');
  assert.ok(cam.pitch < -LAYOUT_EYE.pitchLo && cam.pitch > -LAYOUT_EYE.pitchHi, 'looking down');
  assert.ok(editor.eye.dist >= LAYOUT_EYE.near && editor.eye.dist <= LAYOUT_EYE.far);
  const snap = editor.snapshot();
  assert.equal(snap.spec.id, 'set-reedford'); assert.equal(snap.counts.buildings, REED, 'its bake\'s town');
  assert.deepEqual(snap.towns.map((spec) => spec.name), ['Tava Wells', 'Hollowstone', 'Sentry Hold', 'Reedford'], 'the region in the world, its towns');
});

test('TOWN LAYOUT a ghost placed where it is green, stood by the laws once the edits settle: the bake holds it, its pixel built again, its blocks let go (mutants: the stand never run; the old bake installed; another town\'s blocks dropped)', () => {
  const { editor, settle, later, rebuilt, forgot, installed, mem, hovers } = rig();
  editor.enter('set-reedford'); settle();
  editor.pick('house-small');
  assert.equal(editor.snapshot().tool, 'place');
  assert.ok(placeGreen(editor), 'a green spot under the camera');
  assert.ok(hovers.length > 1 && hovers.some((why) => why.length) && hovers.at(-1).length === 0, 'the ghost\'s verdict told as the pointer moves, red then green');
  assert.equal(editor.snapshot().layout.buildings.length, REED + 1);
  assert.equal(editor.snapshot().pending, true, 'waiting for the edits to settle');
  later(LAYOUT_TIMING.settle - 1);
  assert.equal(rebuilt.length, 0, 'not before they settle');
  later(LAYOUT_TIMING.between);
  const snap = editor.snapshot();
  assert.equal(snap.counts.buildings, REED + 1); assert.equal(snap.counts.dropped, 0); assert.deepEqual(snap.problems, []);
  assert.deepEqual(rebuilt, [{ px: 1101, py: 408 }]);
  assert.equal(bakeHeader(installed()[0]).towns.find((town) => town.id === 'set-reedford').buildings.length, REED + 1);
  assert.equal(forgot.length, 1);
  assert.equal(forgot[0](settle2BlockName(4, 3, 3)), true, 'its own blocks');
  assert.equal(forgot[0](settle2BlockName(1, 3, 3)), false, 'never another town\'s');
  assert.ok(mem['hammerfell-test']['set-reedford'].layout.buildings.length === REED + 1, 'kept in the browser\'s store');
});

test('TOWN LAYOUT the keys: select all, take away, undo, copy, the camera turned and zoomed to the pointer (mutants: undo unread; the copies unpicked; the zoom about the screen\'s middle)', () => {
  const { editor, settle, later } = rig();
  editor.enter('set-tava-wells'); settle();
  editor.keyDown({ key: 'a', ctrlKey: true });
  assert.equal(editor.snapshot().picked.length, TAVA);
  editor.keyDown({ key: 'Delete' }); later();
  assert.equal(editor.snapshot().counts.buildings, 0);
  editor.keyDown({ key: 'z', ctrlKey: true }); later();
  assert.equal(editor.snapshot().counts.buildings, TAVA, 'undone');
  editor.keyDown({ key: 'a', ctrlKey: true }); editor.keyDown({ key: 'd', ctrlKey: true }); later();
  assert.equal(editor.snapshot().layout.buildings.length, 2 * TAVA, 'copied');
  assert.deepEqual(editor.snapshot().picked.map((b) => b.key), Array.from({ length: TAVA }, (_, i) => String(TAVA + 1 + i)), 'the copies picked');
  editor.keyDown({ key: 'z', ctrlKey: true }); later();
  editor.keyDown({ key: 'Escape' });
  const yaw = editor.eye.aim.yaw;
  editor.keyDown({ key: 'c' });
  assert.ok(Math.abs(editor.eye.aim.yaw - yaw - Math.PI / 4) < 1e-9);
  const was = editor.eye.aim, under = [W * 0.8, H * 0.5];
  editor.wheel({ deltaY: -100, clientX: under[0], clientY: under[1] });
  assert.ok(editor.eye.aim.dist < was.dist, 'nearer');
  assert.notDeepEqual(editor.eye.aim.focus, was.focus, 'toward the pointer, not the middle');
});

test('TOWN LAYOUT a lane: points clicked, a second click soon and near ends it (mutants: the second click a point of its own)', () => {
  const clock = { now: 0 }, { editor, settle } = rig(clock);
  editor.enter('set-tava-wells'); settle();
  const roads = editor.snapshot().layout.roads.length;
  editor.setTool('lane');
  for (const [gx, gy, at] of [[0.4, 0.5, 1000], [0.6, 0.55, 2000], [0.6, 0.55, 2100]]) { clock.now = at; editor.pointerDown({ button: 0, clientX: W * gx, clientY: H * gy }); editor.pointerUp({ button: 0 }); }
  const snap = editor.snapshot();
  assert.equal(snap.layout.roads.length, roads + 1); assert.equal(snap.layout.roads.at(-1).kind, 'lane'); assert.equal(snap.layout.roads.at(-1).pts.length, 2);
  assert.equal(snap.drawing, false);
});

test('TOWN LAYOUT a new town founded on a free pixel of a region the world holds, refused on a held one; a prototype put back as its bake serves it (mutants: a held pixel taken; the restore unread)', () => {
  const { editor, settle, later, installed, live } = rig();
  editor.enter('set-tava-wells'); settle();
  editor.beginNewTown({ name: 'Newfold', type: 'hamlet', style: 'breton' });
  assert.equal(editor.snapshot().newTown, true);
  editor.pointerMove({ clientX: W / 2, clientY: H / 2 });
  const spot = editor.snapshot().spec;
  // a click founds where it lands: driven at a free pixel's middle through the probe's own hand is not possible here, so
  // the found is asked of the pixel under the camera, the town's own - refused, it holds it
  editor.pointerDown({ button: 0, clientX: W / 2, clientY: H / 2 });
  assert.equal(editor.snapshot().note.key, 'held', 'its pixel is the open town\'s');
  assert.equal(editor.snapshot().spec.id, spot.id);
  // zoomed out to the farthest, a click at the screen's east edge lands on the free pixel east of the town
  for (let i = 0; i < 30; i++) editor.wheel({ deltaY: 100, clientX: W / 2, clientY: H / 2 });
  settle(240);
  editor.beginNewTown({ name: 'Newfold', type: 'hamlet', style: 'breton' });
  editor.pointerDown({ button: 0, clientX: W * 0.99, clientY: H * 0.5 });
  const fold = editor.snapshot().spec;
  assert.equal(fold.name, 'Newfold'); assert.equal(fold.id, 'set-ed-hammerfell-test-6'); assert.equal(fold.ordinal, 6);
  assert.deepEqual([fold.x, fold.y], [1047.5, 452.5], 'its square on its pixel\'s middle');
  later();
  assert.ok(bakeHeader(installed()[0]).towns.some((town) => town.id === 'set-ed-hammerfell-test-6'), 'stood in the world with the rest');
  assert.ok(editor.snapshot().towns.some((spec) => spec.id === fold.id), 'listed with the region\'s');
  editor.open('set-tava-wells');
  // the open prototype edited, then put back
  editor.keyDown({ key: 'a', ctrlKey: true }); editor.keyDown({ key: 'Delete' }); later();
  assert.equal(bakeHeader(installed()[0]).towns.find((town) => town.id === 'set-tava-wells').buildings.length, 0);
  editor.fromGenerator();
  assert.equal(bakeHeader(installed()[0]).towns.find((town) => town.id === 'set-tava-wells').buildings.length, TAVA, 'its bake\'s town again');
  assert.equal(live.basePrint('hammerfell-test'), decodeBake(SERVED).print);
});

test('TOWN LAYOUT the region\'s document holds every town laid out here, on the served bake\'s print; a file of a region not in the world refused (mutants: the live print as base; a stranger\'s layout taken)', () => {
  const { editor, settle, later } = rig();
  editor.enter('set-reedford'); settle();
  editor.pick('house-small'); placeGreen(editor); later();
  const doc = editor.regionDocument();
  assert.equal(doc.base, decodeBake(SERVED).print);
  assert.deepEqual(doc.layers[0].ops.map((op) => op.spec.id), ['set-reedford']);
  assert.equal(doc.layers[0].ops[0].spec.layout.buildings.length, REED + 1);
  assert.equal(editor.takeIn([{ id: 'x', region: 'nowhere', layout: emptyLayout(10) }]), false, 'a good layout of a region not in the world');
  assert.equal(editor.snapshot().note.key, 'refused');
  assert.equal(editor.layoutFile().spec.layout.buildings.length, REED + 1);
});

test('TOWN LAYOUT a layout file the editor cannot read is refused before it reaches the store, and a store an older page wrote one to opens its town from the bake (mutants: the file stored unread; the stored layout trusted)', () => {
  const { editor, settle, mem } = rig(), reed = TEST_SETTLEMENTS.find((spec) => spec.id === 'set-reedford');
  editor.enter('set-reedford'); settle();
  const before = JSON.stringify(mem), broken = { id: 'set-reedford', region: reed.region, name: 'Broken', layout: { plaza: { r: 10 } } };
  assert.equal(editor.takeIn([broken]), false, 'refused');
  assert.equal(JSON.stringify(mem), before, 'the store as it was');
  assert.equal(editor.takeIn([{ ...broken, layout: { ...emptyLayout(10), buildings: [{ key: '1', at: [null, 3] }] } }]), false, 'a building with no point refused');
  editor.exit();
  const later = rig();
  later.mem[reed.region] = { 'set-reedford': { spec: broken, layout: broken.layout } };
  assert.equal(later.editor.enter('set-reedford'), true, 'it opens');
  assert.equal(later.editor.snapshot().layout.buildings.length, REED, 'as its bake serves it');
});

test('TOWN LAYOUT the made blocks of a family let go by name, the rest kept (mutants: every block dropped)', () => {
  registerPortBlockFamily({ indexOf: (name) => (/^TLE\d\.RMB$/.test(name) ? 1 : -1), nameOf: () => null, make: (name) => ({ name }), keep: 8 });
  for (const name of ['TLE1.RMB', 'TLE2.RMB']) getDFBlockReplacementData(null, name);
  assert.ok(portBlockFamilyHas('TLE1.RMB') && portBlockFamilyHas('TLE2.RMB'), 'made and kept');
  assert.equal(forgetPortBlocks((name) => name === 'TLE1.RMB'), 1);
  assert.equal(portBlockFamilyHas('TLE1.RMB'), false);
  assert.equal(portBlockFamilyHas('TLE2.RMB'), true);
});

test('TOWN LAYOUT the mount: on the POI editor\'s bag, the terrain client and the swap its own, behind `?layout` and never online (mutants: mounted online; mounted beside the POI editor)', () => {
  const host = hostText('src/scenes/world.js'), mount = readFileSync(new URL('../../src/scenes/townLayoutMount.js', import.meta.url), 'utf8');
  assert.match(host, /const \{ mountPoiEditor, host: editorBag \} = createPoiEditorMount\(\{/);
  assert.match(host, /createTownLayoutMount\(editorBag, params, terrainGen, swap\);/);
  assert.match(mount, /if \(isOnlinePage\(globalThis\.location\?\.search \?\? ''\)\) return;/);
  assert.match(mount, /if \(params\?\.has\?\.\('layout'\) && !params\.has\('editor'\)\) mountTownLayout/);
  assert.match(mount, /host\.poiEditor = editor;/, 'the frame drives it as it drives the POI editor');
});
