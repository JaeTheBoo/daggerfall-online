// The title screen's picture: the game's mark, the continent's field and the map's words over it, the one still view
// that holds all of Tamriel in its frame with no sky, and the field's build off the page's thread.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { titleCamera, MAP_PITCH, TITLE_ATMOSPHERE } from '../../src/ui/intro/introCue.js';
import { introTerrainGrid } from '../../src/ui/intro/introLandscape.js';
import { startFieldBuild } from '../../src/ui/intro/introBuild.js';
import {
  buildTamrielField, fillRing, pictureToMetres, INTRO_MAP_LABELS, IMPERIAL_CITY_AT, RIVER_SEGMENTS, BAY_RECT, UNIT_M,
} from '../../src/ui/intro/introTamriel.js';
import { BALFIERA, seaDistance } from '../../src/ui/intro/introMap.js';
import { PROVINCES, RIVERS, SEAS, provinceRings } from '../../src/world/tamriel/tamrielGeography.js';
import { lookAt, perspective, multiply } from '../../src/world/mat4.js';
import { brandMark } from '../../src/ui/brandMark.js';

const readBytes = (p) => readFileSync(new URL(`../../${p}`, import.meta.url));

test('the mark is the owner\'s file, byte for byte, with the product\'s name for its words and the file\'s own size', () => {
  // the owner's wordmark, cut to the box its paint covers
  assert.equal(createHash('sha256').update(readBytes('src/assets/branding/daggerfall-online.png')).digest('hex'), '4d43a67a13da48ab06f5209849c95f97d8acdddb55ea873b5178c75bc95309bd');
  const logo = brandMark({ createElement: (tag) => ({ tag }) });
  assert.equal(logo.tag, 'img');
  assert.equal(logo.alt, 'Daggerfall Online', 'the product\'s name alone - the mark names no other game');
  // the element's size is the file's, read from its own IHDR: a new logo without its size reddens here, not in a layout
  const png = readBytes('src/assets/branding/daggerfall-online.png');
  assert.equal(png.toString('latin1', 12, 16), 'IHDR');
  assert.deepEqual([logo.width, logo.height], [png.readUInt32BE(16), png.readUInt32BE(20)]);
  assert.equal(logo.draggable, false);
});

test('the still view holds the whole of Tamriel inside the letterbox, north up, filling it, on wide and narrow screens', () => {
  for (const aspect of [16 / 9, 21 / 9, 4 / 3]) {
    const camera = titleCamera(aspect);
    const viewProjection = multiply(perspective(camera.fov, aspect, 1000, 4e7), lookAt(camera.eye, camera.aim, [0, 1, 0]));
    const toScreen = ([wx, wz]) => {
      const w = viewProjection[3] * wx + viewProjection[11] * wz + viewProjection[15];
      return [(viewProjection[0] * wx + viewProjection[8] * wz + viewProjection[12]) / w, (viewProjection[1] * wx + viewProjection[9] * wz + viewProjection[13]) / w];
    };
    let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity;
    for (const province of provinceRings()) for (const ring of province.rings) for (const point of ring) {
      const [x, y] = toScreen(pictureToMetres(point.x, point.y));
      x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y);
    }
    assert.ok(x0 > -1 && x1 < 1 && y0 > -0.89 && y1 < 0.89, `all of the land in frame at ${aspect.toFixed(2)}: x ${x0.toFixed(2)}..${x1.toFixed(2)}, y ${y0.toFixed(2)}..${y1.toFixed(2)}`);
    assert.ok(Math.max(x1 - x0, y1 - y0) > 1.1, 'filling it, not a speck in the middle');
    // north up: a point north of the land's middle stands higher on the screen than one south of it
    assert.ok(toScreen(pictureToMetres(170, 40))[1] > toScreen(pictureToMetres(170, 160))[1]);
  }
});

test('the view keeps the full width of the frame on a portrait screen and never shows the sky, so it draws none', () => {
  const wide = titleCamera(16 / 9), narrow = titleCamera(0.47);
  assert.ok(Math.abs(Math.tan(wide.fov / 2) * 16 / 9 - Math.tan(narrow.fov / 2) * 0.47) < 1e-9, 'the same width of land on both');
  for (const aspect of [0.3, 0.47, 1, 16 / 9, 21 / 9]) {
    const camera = titleCamera(aspect);
    assert.ok([...camera.eye, ...camera.aim, camera.fov].every(Number.isFinite));
    assert.ok(MAP_PITCH + camera.fov / 2 < 0, `the top of the frame looks below the horizon at ${aspect.toFixed(2)}`);
  }
  const [x, y, z] = TITLE_ATMOSPHERE.sun;
  assert.ok(Math.abs(Math.hypot(x, y, z) - 1) < 1e-9 && y > 0 && x > 0, 'a morning sun, up and in the east');
});

test('the continent - the geography\'s provinces on their own ground, the Imperial City on land, the seas sea, the Bay with Balfiera inside it, borders, rivers, snow on the high ranges', () => {
  const field = buildTamrielField({ w: 640, h: 512 }), scale = field.w / 320;
  const at = (ux, uy) => {
    const x = Math.floor(ux * scale), y = Math.floor(uy * scale), i = y * field.w + x;
    return { height: field.rgba[i * 4 + 3], province: field.province[i], rgb: [field.rgba[i * 4], field.rgba[i * 4 + 1], field.rgba[i * 4 + 2]] };
  };
  PROVINCES.forEach((province, k) => assert.equal(at(...province.label).province, k + 1, `${province.name}'s own ground under its name`));
  assert.ok(at(...IMPERIAL_CITY_AT).height > 0, 'the Imperial City stands on land');
  for (const sea of SEAS) assert.equal(at(...sea.at).height, 0, `${sea.name} is sea`);
  const bay = BAY_RECT;
  assert.ok(seaDistance(BALFIERA.x, BALFIERA.y) > 0, 'Balfiera is land in the Bay\'s own shape');
  assert.ok(at(bay.x0 + BALFIERA.x * (bay.x1 - bay.x0), bay.y0 + BALFIERA.y * (bay.y1 - bay.y0)).height > 0, 'Balfiera, in the Bay');
  assert.equal(at(bay.x0 + 0.3 * (bay.x1 - bay.x0), bay.y0 + 0.49 * (bay.y1 - bay.y0)).height, 0, 'the Bay\'s own water, west of Balfiera');
  assert.ok(field.border.some((value) => value === 255), 'the provinces\' borders are inked');
  const throat = at(165, 93);
  assert.ok(throat.height > 120 && throat.rgb.every((channel) => channel > 180), `the Throat of the World stands high and white (${throat.height}, ${throat.rgb})`);
  assert.equal(RIVER_SEGMENTS.length, RIVERS.reduce((count, river) => count + river.pts.length - 1, 0));
  assert.deepEqual(buildTamrielField({ w: 320, h: 200 }).rgba, buildTamrielField({ w: 320, h: 200 }).rgba, 'the same continent every boot');
  // the scanline fill: a square ring fills exactly its texels
  const out = new Uint8Array(16);
  fillRing(out, 4, 4, [{ x: 1, y: 1 }, { x: 3, y: 1 }, { x: 3, y: 3 }, { x: 1, y: 3 }], 7, 1);
  assert.deepEqual(Array.from(out), [0, 0, 0, 0, 0, 7, 7, 0, 0, 7, 7, 0, 0, 0, 0, 0]);
});

test('the map\'s words are the geography\'s own - the nine provinces at their labels, the seas, and the Imperial City at the view\'s origin', () => {
  const provinces = INTRO_MAP_LABELS.filter((label) => label.kind === 'province'), seas = INTRO_MAP_LABELS.filter((label) => label.kind === 'sea');
  assert.deepEqual(provinces.map((label) => [label.name, ...label.at]), PROVINCES.map((province) => [province.name, ...province.label]));
  assert.deepEqual(seas.map((label) => label.name), SEAS.map((sea) => sea.name));
  const capital = INTRO_MAP_LABELS.filter((label) => label.kind === 'capital');
  assert.deepEqual(capital.map((label) => label.name), ['Imperial City']);
  assert.deepEqual(pictureToMetres(...capital[0].at), [0, 0]);
  assert.ok(Math.abs(UNIT_M - 12663.9611904) < 1e-6, 'a map square is 15.458937 of the Bay’s 819.2 m pixels');
});

test('the terrain mesh\'s indices stay within its grid', () => {
  const grid = introTerrainGrid(8, 5);
  assert.equal(grid.vertices.length, 9 * 6 * 2);
  assert.equal(grid.indices.length, 8 * 5 * 6);
  assert.ok(grid.indices.every((index) => index < 9 * 6));
});

/** A fake worker that runs `script` once it is asked to build. */
function fakeWorker(script) {
  const worker = { terminated: false, posted: [], onmessage: null, onerror: null };
  worker.postMessage = (message) => { worker.posted.push(message); queueMicrotask(() => script(worker)); };
  worker.terminate = () => { worker.terminated = true; };
  return worker;
}

test('the field\'s build - the worker\'s continent; a worker that fails, errors or cannot start falls back to this thread; a disposed build answers nothing', async () => {
  let worker = null;
  const notHere = () => { throw new Error('not on this thread'); };
  const built = startFieldBuild({ factory: () => (worker = fakeWorker((w) => w.onmessage({ data: { t: 'field', field: 'F' } }))), here: notHere });
  assert.equal(await built.field, 'F');
  assert.deepEqual(worker.posted, [{ t: 'build' }]);
  assert.equal(worker.terminated, true, 'let go once the continent is in');
  const here = async () => ({ buildTamrielField: () => 'f' });
  assert.equal(await startFieldBuild({ factory: () => { throw new Error('no Worker'); }, here }).field, 'f');
  assert.equal(await startFieldBuild({ factory: () => fakeWorker((w) => w.onmessage({ data: { t: 'error', message: 'x' } })), here }).field, 'f');
  assert.equal(await startFieldBuild({ factory: () => fakeWorker((w) => w.onerror({ preventDefault() {} })), here }).field, 'f');
  let settled = false;
  const gone = startFieldBuild({ factory: () => fakeWorker(() => {}), here });
  gone.field.then(() => { settled = true; });
  gone.dispose();
  await new Promise((resolve) => setTimeout(resolve, 20));
  assert.equal(settled, false);
});
