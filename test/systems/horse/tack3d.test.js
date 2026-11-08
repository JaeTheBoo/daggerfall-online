// The Courser's tack on the 3D horse (src/assets/horse/tack.json, tools/sprite-forge/tack.py --bake): the saddle, its
// blanket, girth, saddlebags and stirrups and the bridle as one mesh, the reins as another, skinned to the bake's bones.
//
//   - the bake: two meshes in the bake's own shape, each vertex on the swatches' stripes and weighted to the bake's bones
//   - the fit: the saddle on the seat, the bags behind it and over the flanks, the reins from the rider's fists to the bit
//   - the stream: the tack after the body, so the body is still the first range, and the mane's cards over both
//   - the rig: the tack in its swatches' picture on every horse; the reins only under a rider; a horse without its tack
//     is still a horse
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PNG } from 'pngjs';
import { horseSkinStream, isTack, withTack, HORSE_TACK_URLS } from '../../../src/world/horseModel.js';
import { createHorseRig, HORSE_SEAT } from '../../../src/world/horseRig.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const BAKE = JSON.parse(rd('src/assets/horse/courser.json'));
const TACK = JSON.parse(rd('src/assets/horse/tack.json'));
const part = (name) => TACK.meshes.find((m) => m.part === name);
const points = (m) => Array.from({ length: m.positions.length / 3 }, (_, i) => m.positions.slice(i * 3, i * 3 + 3));

test('TACK3D the bake: two meshes in the bake\'s shape, on the swatches\' stripes, weighted to the bake\'s bones', () => {
  assert.ok(isTack(TACK));
  assert.equal(isTack(BAKE), false, 'the horse\'s own bake is not tack');
  assert.deepEqual(TACK.meshes.map((m) => [m.part, m.texture, m.alpha]), [['tack', 'tack', false], ['reins', 'tack', false]]);
  assert.deepEqual(TACK.swatches, ['strap', 'seat', 'iron', 'cloth', 'trim']);
  for (const m of TACK.meshes) {
    const n = m.positions.length / 3;
    assert.deepEqual([m.normals.length / 3, m.uvs.length / 2, m.joints.length / 4, m.weights.length / 4], [n, n, n, n], m.part);
    assert.ok(m.indices.every((i) => i >= 0 && i < n), `${m.part}: triangles on its own vertices`);
    assert.ok(m.joints.every((j) => j >= 0 && j < BAKE.bones.length), `${m.part}: the bake's bones`);
    for (let v = 0; v < n; v++) {
      const w = m.weights.slice(v * 4, v * 4 + 4).reduce((s, x) => s + x, 0);
      assert.ok(Math.abs(w - 1) < 0.01, `${m.part}: vertex ${v}'s weights sum to one (${w})`);
      const u = m.uvs[v * 2] * TACK.swatches.length;
      assert.ok(Math.abs(u - Math.floor(u) - 0.5) < 1e-3, `${m.part}: a swatch's middle`);
    }
  }
  const pic = PNG.sync.read(readFileSync(new URL('../../../src/assets/horse/tack.png', import.meta.url)));
  assert.equal(pic.width, pic.height * TACK.swatches.length, 'a square stripe a swatch');
});

test('TACK3D the fit: the saddle on the seat, the bags behind it and out over the flanks, the reins from the fists to the bit', () => {
  const tack = points(part('tack')), reins = points(part('reins'));
  const body = points(BAKE.meshes.find((m) => m.part === 'body'));
  const span = (ps, k) => [Math.min(...ps.map((p) => p[k])), Math.max(...ps.map((p) => p[k]))];
  const seat = tack.filter((p) => Math.abs(p[0]) < 0.08 && Math.abs(p[1] - HORSE_SEAT[1]) < 0.12);
  assert.ok(seat.length > 20, 'the saddle over the seat');
  const top = Math.max(...seat.map((p) => p[2]));
  assert.ok(top > 1.5 && top < HORSE_SEAT[2], `under the rider's hips (${top.toFixed(3)} m)`);
  const flank = span(body, 0)[1];
  const out = tack.filter((p) => Math.abs(p[0]) > flank);
  assert.ok(out.some((p) => p[1] < HORSE_SEAT[1] - 0.2), 'the bags hang out over the flanks behind the seat');
  assert.ok(out.some((p) => p[2] < 1.0), 'the stirrups hang down the sides');
  const [back, ahead] = span(reins, 1);
  assert.ok(back < HORSE_SEAT[1] + 0.5 && ahead > span(body, 1)[1] - 0.2, `the reins from the fists to the bit (${back.toFixed(2)}..${ahead.toFixed(2)})`);
  for (const k of [0, 1, 2]) {
    const [lo, hi] = span(body, k), [tlo, thi] = span([...tack, ...reins], k);
    assert.ok(tlo > lo - 0.15 && thi < hi + 0.15, `axis ${k}: on the horse`);
  }
});

test('TACK3D the stream: the tack after the body, the body still the first range, the mane\'s cards over both', () => {
  const plain = horseSkinStream(BAKE);
  const worn = horseSkinStream(withTack(BAKE, TACK));
  assert.equal(withTack(BAKE, null), BAKE);
  assert.equal(withTack(BAKE, BAKE), BAKE, 'only the tack\'s bake is worn');
  assert.deepEqual(worn.ranges.map((r) => r.part), ['body', 'tack', 'reins', 'hair']);
  assert.deepEqual(worn.ranges[0], plain.ranges[0], 'the body as it was');
  const corners = TACK.meshes.reduce((n, m) => n + m.indices.length, 0);
  assert.equal(worn.stream.length - plain.stream.length, corners * worn.floats);
});

const recordingRenderer = () => {
  const r = { textures: [] };
  Object.assign(r, {
    createSkinnedCharacterMesh: (stream, o) => ({ vao: {}, vbo: {}, count: stream.length / o.floats, floats: o.floats, skin: r.createSkinPalette(o) }),
    createSkinPalette: (o) => ({ tex: {}, ...o }),
    releaseCharacterSkin: (m) => { if (m?.skin) m.skin.tex = null; },
    createCharacterTexture: (mips) => { const t = { mips: mips.length, id: r.textures.length + 1 }; r.textures.push(t); return t; },
    releaseCharacterTexture: () => {},
    updateSkinPalette: () => {},
  });
  return r;
};
const deps = (tackToo = true) => ({
  fetchJson: async (u) => {
    if (u === HORSE_TACK_URLS.model && !tackToo) throw new Error('404');
    return JSON.parse(rd(u === HORSE_TACK_URLS.model ? 'src/assets/horse/tack.json' : 'src/assets/horse/courser.json'));
  },
  fetchBytes: async (u) => new Uint8Array(readFileSync(new URL(u))),
  decode: async (b) => { const p = PNG.sync.read(Buffer.from(b)); return { width: p.width, height: p.height, data: new Uint8Array(p.data) }; },
});

test('TACK3D the rig: the tack in its swatches on every horse; the reins only under a rider; no tack, still a horse', async () => {
  const r = recordingRenderer();
  const rig = createHorseRig({ renderer: r, ...deps() });
  await rig.load();
  assert.equal(rig.failure(), null);
  assert.equal(r.textures.length, 3, 'the bay\'s, the cards\' and the tack\'s pictures');
  const h = rig.horse(1);
  const ranges = Object.fromEntries(h.mesh.ranges.map((x) => [x.part, x]));
  assert.equal(ranges.tack.tex, r.textures[2]);
  assert.equal(ranges.reins.tex, r.textures[2]);
  assert.equal(ranges.tack.alphaCut, 0);
  assert.equal(ranges.reins.hidden, true, 'no rider, no reins held up');
  rig.step(h, { feet: [0, 0, 0], yaw: 0, ridden: true });
  assert.equal(ranges.reins.hidden, false, 'under a rider, to the fists');
  assert.equal(ranges.tack.hidden, false);
  rig.step(h, { feet: [0, 0, 0], yaw: 0 });
  assert.equal(ranges.reins.hidden, true);

  const bare = recordingRenderer();
  const plain = createHorseRig({ renderer: bare, ...deps(false) });
  await plain.load();
  assert.equal(plain.failure(), null, 'the tack missing fails nothing');
  assert.deepEqual(plain.horse(1).mesh.ranges.map((x) => x.part), ['body', 'hair']);
});

test('TACK3D the wiring: the player\'s own horse and every other rider\'s are ridden', () => {
  assert.match(rd('src/player/mwView.js'), /horseRig\.step\(ownHorse, \{[^}]*ridden: true,/);
  assert.match(rd('src/net/peer/peerBodies.js'), /rig\.step\(b\.horse, \{[^}]*ridden: true,/);
});
