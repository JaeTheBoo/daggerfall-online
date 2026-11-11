// The ground has two programs - the plain one, and the clip one for a pixel the carved sea patched - and a frame that
// draws both swaps between them. A swap to a program its set has had in before moves the ground's own fields alone.
// These hold that such a swap leaves each ground program holding, draw for draw, what a whole install would have told
// it; that the fields it moves are every field the install reads off the ground program; and that it runs no install,
// moves no other program's block and forgets no texture unit.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { Renderer, TERRAIN_OWN } from '../../src/render/renderer.js';
import { EL_LANE } from '../../src/render/enhancedLighting.js';

const I = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
const UP = new Float32Array([0, 1, 0]);

/** A fake GL whose uniform locations are their program's own ({ p, name }; null where no shader of the program
 *  declares the name), as a driver's are. Every upload is logged with its location. */
function driverGl() {
  const log = [];
  const enums = new Map();
  let cur = null, ids = 0;
  const declares = (p, name) => (p?.shaders ?? []).some((s) => new RegExp(`^\\s*uniform\\b[^;]*\\b${name}\\b`, 'm').test(s.src ?? ''));
  const gl = new Proxy({}, {
    get(_, k) {
      if (typeof k !== 'string') return undefined;
      if (k === 'drawingBufferWidth') return 320;
      if (k === 'drawingBufferHeight') return 200;
      if (k.toUpperCase() === k) { if (!enums.has(k)) enums.set(k, 0x9000 + enums.size); return enums.get(k); }
      switch (k) {
        case 'getProgramParameter': case 'getShaderParameter': return () => true;
        case 'getAttribLocation': return () => 0;
        case 'getParameter': return () => new Float32Array(4);
        case 'getExtension': return () => null;
        case 'createShader': return (type) => ({ id: ++ids, type });
        case 'shaderSource': return (sh, src) => { sh.src = src; };
        case 'attachShader': return (p, sh) => { (p.shaders ??= []).push(sh); };
        case 'useProgram': return (p) => { cur = p; };
        case 'getUniformLocation': return (p, name) => (declares(p, name) ? { p, name } : null);
        case 'drawElements': return () => { log.push({ k, prog: cur }); };
        default:
          if (k.startsWith('create')) return () => ({ id: ++ids });
          if (k.startsWith('uniform')) return (loc, ...args) => { if (loc) log.push({ k, prog: cur, loc, args: args.map((a) => (ArrayBuffer.isView(a) ? Array.from(a) : a)) }); };
          return () => {};
      }
    },
  });
  /** what a program holds: every upload made to its own locations so far, the last value each */
  const heldBy = (prog) => [...new Map(log.filter((e) => e.k.startsWith('uniform') && e.loc.p === prog).map((e) => [e.loc.name, e.args]))].sort();
  return { gl, log, heldBy, canvas: { getContext: () => gl, clientWidth: 320, clientHeight: 200, width: 320, height: 200 } };
}

const ECO = { tex: [{ id: 'east' }, null, null], side: new Int32Array([0, 1, 0, 0]), corner: new Int32Array([0, 1, 0, 1]), origin: new Int32Array([640, 512, 1]) };
const SNOW = () => ({ lines: new Float32Array(4 * 4 * 4), side: 4, origin: [600, 500], spacing: 32, altitude: 12, anchor: [0, 0], gen: 1 });
/** Three frames of ground: plain and clipped pixels, a border pixel of each, the tile size moved, the deck's shadow
 *  moved, and a frame with the snow's lines. Each step is [what the host does before the draw, the draw's arguments]. */
const FRAMES = [
  [[null, [6.4, false]], [null, [6.4, false]], [null, [6.4, true]], [null, [6.4, true, ECO]]],
  [[null, [6.4, false, ECO]], [null, [3.2, false]], [(r) => r.setCloudShadow({ map: { id: 'deck' }, rect: [1, 2, 3, 4] }), [3.2, true]], [null, [6.4, true]], [null, [6.4, false]], [null, [6.4, true]]],
  [[(r) => r.setSnowFrame(SNOW()), [6.4, false, null, new Int32Array([610, 505])]], [null, [6.4, true, null, new Int32Array([642, 505])]], [null, [6.4, true]], [null, [6.4, false, ECO]]],
];

/** Draw FRAMES on a fresh renderer; answers, draw by draw, the bound ground program's kind and what it then holds. */
function run({ lane = null, kept = true } = {}) {
  const rig = driverGl();
  const r = new Renderer(rig.canvas);
  if (lane) r.setLightingLane(lane);
  if (!kept) r.keptSwap = false;
  let installs = 0;
  const install = r._installWorldSet.bind(r);
  r._installWorldSet = (set) => { installs++; return install(set); };
  const plain = r.terrainProgram, out = [];
  for (const frame of FRAMES) {
    r.beginFrame(I, I, UP);
    for (const [before, [tile, clip, eco = null, snow = null]] of frame) {
      before?.(r);
      const from = rig.log.length, at = installs;
      r.drawTerrain({ vao: {}, indexCount: 6 }, I, { id: 'tiles' }, { id: 'tilemap' }, tile, clip, eco, snow);
      const draw = rig.log.slice(from).find((e) => e.k === 'drawElements');
      const uploads = rig.log.slice(from).filter((e) => e.k.startsWith('uniform'));
      out.push({ clip, kind: draw.prog === plain ? 'plain' : 'clip', prog: draw.prog, held: rig.heldBy(draw.prog), uploads, installs: installs - at });
    }
  }
  return { r, rig, out };
}

for (const [name, lane] of [['the classic set', null], ['the lighting lane', EL_LANE]]) {
  test(`${name}: a swap to a ground program the set has had in before leaves it holding what a whole install would have told it, draw for draw`, () => {
    const on = run({ lane }), off = run({ lane, kept: false });
    assert.equal(on.out.length, off.out.length);
    for (let n = 0; n < on.out.length; n++) {
      const a = on.out[n], b = off.out[n];
      assert.equal(a.kind, a.clip ? 'clip' : 'plain', `draw ${n}: the program asked for`);
      assert.equal(a.kind, b.kind);
      assert.deepEqual(a.held, b.held, `draw ${n} (${a.kind}): the program holds the same values either way`);
      for (const e of a.uploads) assert.equal(e.loc.p, a.prog, `draw ${n}: ${e.loc.name} goes to the bound program's own location`);
    }
    // the set's two ground programs are each installed whole once; every swap after is the kept table's
    const swaps = on.out.filter((d, n) => n > 0 && d.clip !== on.out[n - 1].clip).length;
    assert.ok(swaps >= 7, 'the frames swap often');
    assert.equal(on.out.reduce((n, d) => n + d.installs, 0), 2, 'two whole installs: each program\'s first swap in');
    assert.equal(off.out.reduce((n, d) => n + d.installs, 0), swaps, 'the off arm installs the set at every swap');
  });
}

test('a kept swap moves the ground\'s fields to what a whole install gives, and touches nothing else', () => {
  const { r } = run({ lane: EL_LANE });
  const read = () => ({ own: TERRAIN_OWN.map((n) => r[n]), cs: r._csLoc.terrain, el: r._el.terrain });
  for (const clip of [true, false, true]) {
    const was = { stamp: r._frameStamp, bb: r._bbFrameStamp, program: r._lastProgram, unit: r._activeUnit, tiles: r._tArrayTex, mesh: r.uProj, el: r._el.mesh };
    r._terrainVariant(clip);
    const swapped = read();
    assert.deepEqual({ stamp: r._frameStamp, bb: r._bbFrameStamp, program: r._lastProgram, unit: r._activeUnit, tiles: r._tArrayTex, mesh: r.uProj, el: r._el.mesh }, was,
      'no other program\'s block, table or bound unit is forgotten');
    assert.equal(r._tFrameStamp, -1, 'the ground\'s own block goes up again');
    assert.deepEqual([r._tTileSize, r._tEcoOn, r._tSnowOn, r._tFade, [...r._tSnowArr], r._csUploaded.terrain === r._csStamp], [null, null, null, -1, [-1, -1, -1, -1], false],
      'and what the last ground program was told is forgotten');
    r._installWorldSet(r._worldSet);
    const whole = read();
    assert.equal(swapped.own[0], whole.own[0], 'the same program');
    assert.deepEqual(swapped, whole, `${clip ? 'clip' : 'plain'}: every field as the whole install leaves it`);
    for (const loc of swapped.own.slice(1, 11)) assert.equal(loc?.p ?? swapped.own[0], swapped.own[0], 'a location of the swapped-in program');
  }
});

test('the fields a swap moves are every field the install reads off the ground program', () => {
  const src = readFileSync(new URL('../../src/render/renderer.js', import.meta.url), 'utf8');
  const from = src.indexOf('\n  _installWorldSet(set) {');
  const body = src.slice(from, src.indexOf('\n  }\n', from));
  const lines = body.split('\n'), names = new Set();
  let owner = null;
  for (const line of lines) {
    const m = /^ {4}this\.([\w.]+) = /.exec(line);
    if (m) owner = m[1];
    if (/^ {4}\S/.test(line) && !m) owner = null;
    if (line.includes('this.terrainProgram')) { assert.ok(owner, `a read of the ground program outside an assignment: ${line.trim().slice(0, 80)}`); names.add(owner); }
  }
  assert.deepEqual([...names].sort(), [...TERRAIN_OWN, '_csLoc.terrain', '_el'].sort(),
    'a field the install takes from the ground program is one the swap moves (TERRAIN_OWN, and the ground\'s row of the deck\'s and the lane\'s tables)');
  const at = src.indexOf('\n  _terrainKept(clip) {'), swap = src.slice(at, src.indexOf('\n  }\n', at));
  for (const n of TERRAIN_OWN) assert.ok(swap.includes(`this.${n} = k.${n};`), `the swap moves ${n} by its name`);
  assert.equal(swap.split(' = k.').length - 1, TERRAIN_OWN.length + 2, 'and nothing that is not the ground\'s');
});
