// THE VISTA: the living backdrop of the front door, the wizard, the Ascension, the loading screen and the website
// (src/ui/vista/). Its art is a shader no node can run, so what is pinned here is everything around it: the grid a
// screen gets, where each landmark stands at every shape of screen, the clock everyone shares, the palette, the
// shader and renderer agreeing on their uniforms, the frame loop's laws, and the fallbacks a browser without WebGL2
// takes. tools/vistaProbe.mjs looks at the pictures in a real browser.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  vistaGrid, vistaLayout, vistaClock, vistaNoise, VISTA_ROWS, VISTA_FPS, VISTA_HOUR, SHIP_PERIOD, NOISE_TILE, VISTA_DRIFT,
} from '../../src/ui/vista/vistaLayout.js';
import { VISTA_PALETTE, VISTA_FS, VISTA_VS, oklab } from '../../src/ui/vista/vistaShader.js';
import { createVistaLoop, FRAME_MS, PARALLAX_EASE } from '../../src/ui/vista/vistaLoop.js';
import { createVista, VISTA_CSS, vistaAsk } from '../../src/ui/vista/vista.js';
import { VISTA_UNIFORMS } from '../../src/ui/vista/vistaGl.js';
import { siteVeil, SITE_VEIL_MAX } from '../../src/ui/vista/siteVista.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

test('VISTA the grid: every art pixel is a whole number of device pixels, the art near VISTA_ROWS tall, the canvas covering its box by under a pixel (mutants: a fractional pixel; the rows unaimed; the box left bare)', () => {
  assert.deepEqual(vistaGrid(1440, 900, 1), { w: 480, h: 300, dev: 3, cssW: 1440, cssH: 900 });
  assert.deepEqual(vistaGrid(1920, 1080, 1), { w: 480, h: 270, dev: 4, cssW: 1920, cssH: 1080 });
  assert.deepEqual(vistaGrid(390, 844, 3), { w: 147, h: 317, dev: 8, cssW: 392, cssH: 845.3333333333334 });
  assert.equal(VISTA_ROWS, 300);
  for (const [w, h, r] of [[1280, 720, 1], [1280, 720, 1.25], [2560, 1440, 1], [390, 844, 3], [844, 390, 3], [3440, 1440, 1], [800, 600, 2], [360, 640, 1.5]]) {
    const g = vistaGrid(w, h, r);
    assert.ok(Number.isInteger(g.dev) && g.dev >= 2, `${w}x${h}@${r}: whole device pixels`);
    assert.ok(g.h >= VISTA_ROWS * 0.6 && g.h <= VISTA_ROWS * 1.3, `${w}x${h}@${r}: ${g.h} rows`);
    assert.ok(g.cssW >= w && g.cssH >= h, `${w}x${h}@${r}: the box covered`);
    assert.ok((g.cssW - w) * r < g.dev && (g.cssH - h) * r < g.dev, `${w}x${h}@${r}: by under one art pixel`);
  }
});

test('VISTA the layout at 480x300, and at every shape of screen the castle, the moons and the lighthouse stand whole on it, the moons clear of the hills and the castle, the waterlines nearest-lowest (mutants: a landmark pushed off a phone; a moon in the hills; the island behind the horizon)', () => {
  assert.deepEqual(vistaLayout(480, 300), {
    hz: 108, isle: [366, 98, 121], masser: [130, 223, 19], secunda: [169, 253, 7], head: [62, 90, 106], shipRow: 103,
    fg: [163, 60, 106, 33],
  });
  for (const [cw, ch, r] of [[1440, 900, 1], [1920, 1080, 1], [390, 844, 3], [844, 390, 3], [3440, 1440, 1], [1024, 768, 1], [768, 1024, 2], [5120, 1440, 1]]) {
    const { w, h } = vistaGrid(cw, ch, r);
    const L = vistaLayout(w, h);
    const at = `${cw}x${ch}@${r} (${w}x${h})`;
    assert.ok(L.isle[0] - 28 >= 0 && L.isle[0] + 28 <= w, `${at}: the castle's towers on screen`);
    for (const [name, m] of [['Masser', L.masser], ['Secunda', L.secunda]]) {
      assert.ok(m[0] - m[2] >= 0 && m[0] + m[2] <= w && m[1] + m[2] <= h, `${at}: ${name} whole`);
      assert.ok(m[1] - m[2] > L.hz + h * 0.22, `${at}: ${name} above the hills`);
      assert.ok(m[0] + m[2] < L.isle[0] - 28 || m[1] - m[2] > L.isle[2] + 66, `${at}: ${name} clear of the castle`);
    }
    assert.ok(L.head[0] - 4 >= 0 && L.head[0] + 4 <= w, `${at}: the lighthouse on screen`);
    assert.ok(L.head[1] < L.isle[1] && L.isle[1] < L.shipRow && L.shipRow < L.hz, `${at}: nearer stands lower on the water`);
    assert.ok(L.isle[2] > L.isle[1], `${at}: a cliff under the castle`);
  }
});

test('VISTA the clock: everyone sees the same sky at the same instant - the shader\'s hour, each drift wrapped to the noise tile in double precision, the ship\'s crossing (mutants: a drift unwrapped; the ship off its period; the hour unkept)', () => {
  const ms = 1_700_000_123_456;
  const k = vistaClock(ms);
  assert.equal(k.time, (ms / 1000) % VISTA_HOUR);
  assert.deepEqual(k.drift, [0, 1, 2, 3].map((i) => (((ms / 1000) * Object.values(VISTA_DRIFT)[i]) % NOISE_TILE)));
  assert.deepEqual(k.drift2, [4, 5, 6].map((i) => (((ms / 1000) * Object.values(VISTA_DRIFT)[i]) % NOISE_TILE)).concat(0));
  assert.equal(k.ship, ((ms / 1000) % SHIP_PERIOD) / SHIP_PERIOD);
  assert.deepEqual(vistaClock(ms), k, 'the same instant, the same sky');
  for (const t of [0, 1, 59.9, 3599.99, 3600, 86_400_123, 1e12]) {
    const c = vistaClock(t * 1000);
    assert.ok(c.time >= 0 && c.time < VISTA_HOUR, `${t}: the hour`);
    for (const d of [...c.drift, ...c.drift2]) assert.ok(d >= 0 && d < NOISE_TILE, `${t}: a drift inside the tile`);
    assert.ok(c.ship >= 0 && c.ship < 1);
  }
  // the fbm's octave matrix is whole numbers, so a wrap of one tile wraps every octave: no seam when a drift wraps
  assert.match(VISTA_FS, /const mat2 OCT = mat2\(2\.0, -1\.0, 1\.0, 2\.0\);/);
  assert.equal(NOISE_TILE, 256);
  assert.equal(SHIP_PERIOD, 900);
  assert.ok(VISTA_DRIFT.cloudHigh < VISTA_DRIFT.cloudLow && VISTA_DRIFT.fogFar < VISTA_DRIFT.fogNear, 'nearer drifts faster');
});

test('VISTA the noise tile is the same every load: four channels of one seeded stream (mutants: the seed; the LCG\'s step)', () => {
  const n = vistaNoise();
  assert.equal(n.length, NOISE_TILE * NOISE_TILE * 4);
  assert.deepEqual([...n.slice(0, 8)], [88, 82, 11, 223, 58, 213, 107, 56]);
  assert.deepEqual(vistaNoise(), n);
  let sum = 0;
  for (const v of n) sum += v;
  assert.ok(Math.abs(sum / n.length - 127.5) < 1, 'evenly spread');
});

test('VISTA the palette: the scene\'s colours, each once, the brand\'s brass and ruby among them, matched in Oklab; every colour the shader names lands on one (mutants: a duplicate; the brand dropped; the Oklab matrix)', () => {
  assert.equal(new Set(VISTA_PALETTE).size, VISTA_PALETTE.length);
  for (const c of VISTA_PALETTE) assert.match(c, /^#[0-9a-f]{6}$/);
  assert.ok(VISTA_PALETTE.includes('#c08a3e') && VISTA_PALETTE.includes('#b91309'), 'brass and ruby');
  const [L, a, b] = oklab('#ffffff');
  assert.ok(Math.abs(L - 1) < 1e-6 && Math.abs(a) < 1e-6 && Math.abs(b) < 1e-6, 'white is L 1');
  assert.ok(oklab('#000000').every((v) => Math.abs(v) < 1e-9), 'black is the origin');
  assert.deepEqual(oklab('#b91309').map((v) => +v.toFixed(4)), [0.4997, 0.1707, 0.0969]);
  assert.match(VISTA_FS, new RegExp(`const int NPAL = ${VISTA_PALETTE.length};`));
  // the dither's threshold: the 4x4 Bayer the enhanced skin's ground uses
  assert.match(VISTA_FS, /float bayer4\(vec2 a\) \{ return bayer2\(0\.5 \* a\) \* 0\.25 \+ bayer2\(a\); \}/);
});

test('VISTA the shader and its renderer agree: every uniform the renderer sets is one the shader declares, and back; the triangle needs no buffer (mutants: a uniform renamed on one side)', () => {
  const declared = [...VISTA_FS.matchAll(/^uniform \w+ (\w+);/gm)].map((m) => m[1]).sort();
  assert.deepEqual([...VISTA_UNIFORMS].sort(), declared);
  assert.match(VISTA_VS, /gl_VertexID/);
  assert.doesNotMatch(VISTA_FS + VISTA_VS, /ARENA2|\.BSA|TEXTURE\.|\.IMG|\.CIF/i, 'no game data named in the art');
  const gl = read('src/ui/vista/vistaGl.js');
  assert.match(gl, /return gl instanceof Ctx \? gl : null;/, 'a context that only looks like WebGL2 is none');
  assert.match(gl, /compiledPass\(/, 'the compile is asked for, never waited on');
  assert.match(gl, /gl\.getExtension\('WEBGL_lose_context'\)\?\.loseContext\(\);/, 'dispose lets the context go');
});

function fakeRenderer() {
  const r = { frames: [], sizes: [], failed: null, disposed: 0, draws: true };
  return Object.assign(r, {
    size: (w, h) => r.sizes.push([w, h]),
    frame: (ms, par) => { if (!r.draws) return false; r.frames.push({ ms, par: [...par] }); return true; },
    dispose: () => { r.disposed++; },
  });
}
function fakeClock() {
  const q = [];
  let t = 0;
  return {
    raf: (f) => q.push(f),
    step(ms) { t += ms; const fs = q.splice(0); for (const f of fs) f(t); return fs.length; },
    get queued() { return q.length; },
  };
}

test('VISTA the loop: at most VISTA_FPS frames a second, none while paused, ready told once; a still vista draws once a size and rests (mutants: the cap; a paused loop still asking; still redrawing)', () => {
  assert.equal(VISTA_FPS, 30);
  assert.ok(FRAME_MS > 1000 / 60 && FRAME_MS < 1000 / VISTA_FPS, 'a 60 Hz beat lands a frame on every other');
  const r = fakeRenderer(), c = fakeClock();
  let ready = 0;
  const loop = createVistaLoop(r, { raf: c.raf, clock: () => 5000, onReady: () => ready++ });
  loop.size(480, 300);
  for (let i = 0; i < 60; i++) c.step(1000 / 60);
  assert.equal(r.frames.length, 30, 'a second of 60 Hz beats, 30 frames');
  assert.equal(ready, 1);
  const n = r.frames.length;
  loop.run(false);
  c.step(40);
  assert.equal(r.frames.length, n, 'a beat already asked for draws nothing once paused');
  assert.equal(c.queued, 0, 'paused, nothing asked for');
  c.step(1000);
  assert.equal(r.frames.length, n);
  loop.run(true);
  c.step(40);
  assert.equal(r.frames.length, n + 1, 'awake again');
  loop.dispose();
  assert.equal(r.disposed, 1);
  c.step(40);
  assert.equal(r.frames.length, n + 1, 'disposed, done');

  const s = fakeRenderer(), sc = fakeClock();
  const still = createVistaLoop(s, { raf: sc.raf, still: true, clock: () => 1 });
  still.size(480, 300);
  for (let i = 0; i < 10; i++) sc.step(40);
  assert.equal(s.frames.length, 1, 'still: one frame');
  assert.equal(sc.queued, 0, 'and rests');
  still.size(500, 300);
  for (let i = 0; i < 10; i++) sc.step(40);
  assert.equal(s.frames.length, 2, 'one more for a new size');
  // a frozen instant is still, and draws that instant
  const f = fakeRenderer(), fc = fakeClock();
  createVistaLoop(f, { raf: fc.raf, at: 1_234_000, clock: () => 99 }).size(10, 10);
  fc.step(40);
  assert.deepEqual(f.frames.map((x) => x.ms), [1_234_000]);
});

test('VISTA the loop: the parallax eases toward the aim and never past it, clamped to -1..1; a still vista never looks around; a compile still under way keeps asking; a failed renderer is told once and stops (mutants: the ease; the clamp; a still that follows the pointer; a fault asked about forever)', () => {
  assert.equal(PARALLAX_EASE, 2.2);
  const r = fakeRenderer(), c = fakeClock();
  const loop = createVistaLoop(r, { raf: c.raf, clock: () => 0 });
  loop.size(100, 100);
  c.step(40);
  loop.aim(5, -0.5);
  let last = 0;
  for (let i = 0; i < 90; i++) {
    c.step(1000 / 30);
    const p = r.frames.at(-1).par;
    assert.ok(p[0] >= last && p[0] <= 1, 'toward the aim, never past it');
    last = p[0];
  }
  assert.ok(last > 0.99 && Math.abs(r.frames.at(-1).par[1] + 0.5) < 0.01, `arrived: ${r.frames.at(-1).par}`);
  const s = fakeRenderer(), sc = fakeClock();
  const still = createVistaLoop(s, { raf: sc.raf, still: true });
  still.aim(1, 1);
  still.size(10, 10);
  sc.step(40);
  assert.deepEqual(s.frames[0].par, [0, 0], 'still: it does not look around');
  // compiling: frames return false, and the loop keeps asking until one lands
  const k = fakeRenderer(), kc = fakeClock();
  k.draws = false;
  let ready = 0;
  createVistaLoop(k, { raf: kc.raf, onReady: () => ready++, still: true }).size(10, 10);
  for (let i = 0; i < 5; i++) kc.step(40);
  assert.equal(ready, 0);
  assert.equal(kc.queued, 1, 'still asking while it compiles');
  k.draws = true;
  kc.step(40);
  assert.equal(ready, 1);
  // a fault: told once, then nothing
  const bad = fakeRenderer(), bc = fakeClock();
  const why = [];
  createVistaLoop(bad, { raf: bc.raf, onFail: (w) => why.push(w) });
  bad.failed = 'vista: 0:1: syntax error';
  bc.step(40);
  bc.step(40);
  assert.deepEqual(why, ['vista: 0:1: syntax error']);
  assert.equal(bad.frames.length, 0, 'a failed renderer is never asked to draw');
  assert.equal(bc.queued, 0);
});

test('VISTA the loop through a lost context: nothing asked for while it is gone; back, a frame is owed even to a still vista resting on its last (mutants: the restore forgotten; asking on while lost)', () => {
  const r = fakeRenderer(), c = fakeClock();
  let lost = false;
  Object.defineProperty(r, 'lost', { get: () => lost });
  r.onRestored = null;
  const loop = createVistaLoop(r, { raf: c.raf, still: true });
  loop.size(10, 10);
  c.step(40);
  assert.equal(r.frames.length, 1);
  assert.equal(c.queued, 0, 'still: resting');
  lost = true;
  r.draws = false;
  lost = false;
  r.draws = true;
  assert.equal(typeof r.onRestored, 'function', 'the loop listens for the context coming back');
  r.onRestored(); // no resize in between: the restore alone owes the frame
  c.step(40);
  assert.equal(r.frames.length, 2, 'the blank canvas drawn again');
  assert.equal(c.queued, 0, 'and resting once more');
  lost = true;
  loop.size(12, 12);
  assert.equal(c.queued, 0, 'a resize while lost asks for nothing');
  lost = false;
  r.onRestored();
  c.step(40);
  assert.equal(r.frames.length, 3, 'the restore draws the new size');
  // a moving vista stops asking while lost and starts again on the restore
  const m = fakeRenderer(), mc = fakeClock();
  let gone = false;
  Object.defineProperty(m, 'lost', { get: () => gone });
  createVistaLoop(m, { raf: mc.raf }).size(10, 10);
  mc.step(40);
  gone = true;
  mc.step(40);
  assert.equal(mc.queued, 0, 'moving, lost: the beat stops');
  gone = false;
  m.onRestored();
  assert.equal(mc.queued, 1, 'back: the beat again');
});

test('VISTA the URL\'s doors: ?vista= forces a mode anywhere; ?vistaat= freezes an instant on the dev server alone, as the intro\'s ?introat; the site\'s handle stands behind ?shot (mutants: the freeze on a shipped page; a bogus mode taken; the handle ungated)', () => {
  assert.deepEqual(vistaAsk('?vista=off', false), { mode: 'off', at: null });
  assert.deepEqual(vistaAsk('?vista=main&vistaat=5', true), { mode: 'main', at: 5000 });
  assert.deepEqual(vistaAsk('?vistaat=5', false), { mode: null, at: null }, 'a shipped page never freezes');
  assert.deepEqual(vistaAsk('?vista=bogus', true), { mode: null, at: null });
  assert.deepEqual(vistaAsk('', true), { mode: null, at: null });
  assert.match(read('src/ui/vista/siteVista.js'), /if \(query\.has\('shot'\)\) globalThis\.__vista = vista;/, 'the probes\' handle, behind the shot gate');
});

test('VISTA the shader\'s clock: every oscillator and scroll goes through turns() or slide(), whole turns and whole tiles an hour, so the hourly wrap lands on the phase it left; every slot divides the hour (mutants: a raw oscillator; a slot off the hour)', () => {
  assert.match(VISTA_FS, /float turns\(float t, float rate\) \{ return mod\(t \* \(floor\(rate \/ TURN_HOUR \+ 0\.5\) \* TURN_HOUR\), TAU\); \}/);
  assert.match(VISTA_FS, /float slide\(float t, float rate\) \{ return mod\(t \* \(floor\(rate \/ TILE_HOUR \+ 0\.5\) \* TILE_HOUR\), 256\.0\); \}/);
  assert.doesNotMatch(VISTA_FS, /(sin|cos)\(uTime|tex1\(vec2\(uTime|\btq \* |uTime \* \d[\d.]* \/|- uTime \*/, 'no oscillator reads the raw clock');
  // the law, in numbers: a rate snapped to whole turns an hour comes back to its phase at the wrap
  const TURN = (2 * Math.PI) / VISTA_HOUR;
  for (const rate of [0.53, 13, 2.4, 0.15 + 0.25 * 0.37, Math.PI / 9]) {
    const q = Math.round(rate / TURN) * TURN;
    const off = (q * VISTA_HOUR) % (2 * Math.PI);
    assert.ok(Math.min(off, 2 * Math.PI - off) < 1e-9, `${rate}: whole turns an hour`);
    assert.ok(Math.abs(q - rate) <= TURN / 2, `${rate}: moved by under half a turn an hour`);
  }
  for (const [, period] of VISTA_FS.matchAll(/float (?:period|T) = ([\d.]+);/g)) assert.equal(VISTA_HOUR % Number(period), 0, `a ${period} s slot divides the hour`);
});

test('VISTA with no WebGL2 (this node) it stands in as the pixel ground, or as nothing where the caller asks; it carries .px-ground so every theme\'s backdrop rule reaches it; dispose takes it out and lets its listeners go (mutants: a fake context taken for WebGL2; the class dropped; a listener left behind)', () => {
  const host = document.createElement('div');
  document.body.append(host);
  const held = new Map();
  const [add, remove] = [globalThis.addEventListener, globalThis.removeEventListener];
  globalThis.addEventListener = (t, f, o) => { held.set(f, t); return add(t, f, o); };
  globalThis.removeEventListener = (t, f, o) => { held.delete(f); return remove(t, f, o); };
  const v = createVista();
  assert.ok([...held.values()].includes('pointermove') && [...held.values()].includes('resize'), 'it listens for the aim and the size');
  host.append(v.el);
  assert.equal(v.mode, 'ground', 'the pixel ground stands in');
  assert.ok(v.el.className.split(' ').includes('px-ground') && v.el.className.split(' ').includes('px-vista'));
  assert.equal(v.el.children.length, 1);
  assert.ok(v.el.children[0].className.includes('px-vista-still'));
  v.pause(true);
  v.pause(false);
  v.dispose();
  globalThis.addEventListener = add;
  globalThis.removeEventListener = remove;
  assert.deepEqual([...held.values()], [], 'every listener it laid, let go');
  assert.equal(v.mode, 'none');
  assert.equal(host.children.length, 0, 'out of the page');
  v.dispose();
  const none = createVista({ ground: 'none' });
  assert.equal(none.mode, 'none', 'the website keeps its CSS night instead');
  assert.equal(none.el.children.length, 0);
  none.dispose();
  const off = createVista({ search: '?vista=off' });
  assert.equal(off.mode, 'none');
  off.dispose();
  let drawn = 0;
  const kept = document.createElement('canvas');
  const own = createVista({ groundFor: () => { drawn++; return kept; } });
  assert.equal(own.mode, 'ground');
  assert.equal(drawn, 1, 'the caller\'s own still, asked once');
  assert.equal(own.el.children[0], kept);
  own.resize();
  own.resize();
  assert.equal(drawn, 1, 'a resize at the same size asks for nothing');
  const w0 = globalThis.innerWidth;
  globalThis.innerWidth = w0 + 1;
  own.resize();
  globalThis.innerWidth = w0;
  assert.equal(drawn, 2, 'a new size asks once more');
  own.dispose();
  // the worker's spelling is the one Vite bundles
  assert.match(read('src/ui/vista/vista.js'), /new Worker\(new URL\('\.\/vistaWorker\.js', import\.meta\.url\), \{ type: 'module' \}\)/);
  assert.match(VISTA_CSS, /\.px-ground\.px-vista \{ left: 0; top: 0; width: 100%; height: 100%; animation: none; \}/, 'the old ground\'s 150% drift does not reach it');
});

test('VISTA the screens it stands behind: one a mount in the menu and the wizard, moved into every rebuild, disposed at unmount; the Ascension and the loading screen each own theirs; no screen redraws a sky on its own thread (mutants: a vista made per click; one left running)', () => {
  const menu = read('src/ui/enhanced/enhancedMenu.js');
  assert.match(menu, /function backdrop\(\) \{\n  vista \?\?= createVista\(\);\n  vista\.pause\(false\);\n  return vista\.el;\n\}/);
  assert.equal((menu.match(/backdrop\(\)/g) || []).length, 3, 'the home and the boot shell draw it, and it is defined once');
  const chargen = read('src/ui/enhanced/enhancedChargen.js');
  assert.match(chargen, /vista \?\?= createVista\(\);\n  host\.append\(vista\.el, el\('div', 'px-vignette'\)\);/);
  assert.match(chargen, /vista\?\.dispose\(\); vista = null;/);
  const lv = read('src/ui/enhanced/enhancedLevelUp.js');
  assert.match(lv, /const vista = createVista\(\);\n  root\.append\(vista\.el, el\('div', 'px-vignette'\)\);/);
  assert.match(lv, /vista\.dispose\(\);/);
  assert.match(lv, /resize: \(\) => \{ if \(!dead\) vista\.resize\(\); \},/, 'the Growth stage\'s resize reaches it');
  const ld = read('src/ui/loadingScreen.js');
  assert.match(ld, /const vista = \(keptVista \?\?= createVista\(\{ ground: 'still', groundFor, pageThread: false \}\)\);/,
    'one for the session, never on the page\'s thread under a load, its fallback a still ground');
  assert.match(ld, /keptVista\?\.dispose\(\);\n  keptVista = null;/, 'let go by the reset');
  assert.match(ld, /node\._vista\?\.pause\(hidden \|\| !node\._skyShown\);/, 'it rests aside, and until the screen knows no shot covers it');
  for (const f of ['src/ui/enhanced/enhancedMenu.js', 'src/ui/enhanced/enhancedChargen.js', 'src/ui/enhanced/enhancedLevelUp.js']) {
    assert.doesNotMatch(read(f), /drawPixelGround|groundTimer/, `${f}: no sky drawn on the page's thread`);
  }
});

test('VISTA the website\'s veil: none at the top of the door, SITE_VEIL_MAX a screen down, rising in between (mutants: the veil inverted; uncapped)', () => {
  assert.equal(SITE_VEIL_MAX, 0.55);
  assert.equal(siteVeil(0, 900), 0);
  assert.equal(siteVeil(900 * 0.9, 900), SITE_VEIL_MAX);
  assert.equal(siteVeil(10_000, 900), SITE_VEIL_MAX);
  assert.equal(siteVeil(-50, 900), 0);
  let last = -1;
  for (let y = 0; y <= 900; y += 50) {
    const v = siteVeil(y, 900);
    assert.ok(v >= last);
    last = v;
  }
  const page = read('index.html');
  assert.match(page, /<div class="night" aria-hidden="true"><i class="hush"><\/i><i class="veil"><\/i><\/div>/);
  assert.match(page, /\.night\.live::before, \.night\.live::after \{ opacity: 0;/, 'the CSS stars step aside once the vista is up');
});
