// The shop's mount looks on the 3D horse (src/assets/horse/barding.json, tools/sprite-forge/barding.py --bake): each
// look's own pieces skinned to the hide under them, its swatches' glow in the picture's alpha, and the rig wearing a
// look's pieces and its material on that look alone, the character pass lighting its glow (uEmit).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { PNG } from 'pngjs';
import { isBarding, withBarding, withTack, lookOfPart, nearRider, horseSkinStream, bardingMesh } from '../../../src/world/horseModel.js';
import { createHorseRig } from '../../../src/world/horseRig.js';
import { horseLookCode, withMountLook } from '../../../src/systems/horse/horseCoats.js';
import { MOUNT_MATERIALS } from '../../../src/systems/horse/horseTexelDye.js';
import { EL_CHAR_FS } from '../../../src/render/enhancedLighting.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const BAKE = JSON.parse(rd('src/assets/horse/courser.json'));
const BARDING = JSON.parse(rd('src/assets/horse/barding.json'));
const TACK = JSON.parse(rd('src/assets/horse/tack.json'));
const LOOKS = ['warhorse', 'spectral', 'dawnfire', 'automaton'];

test('BARDING3D the bake: a mesh a look, in the bake\'s shape, on the hide, skinned to the bake\'s bones; its swatches glow by their alpha', () => {
  assert.ok(isBarding(BARDING));
  assert.equal(isBarding(TACK), false);
  assert.deepEqual(BARDING.looks, LOOKS);
  assert.deepEqual([...new Set(BARDING.meshes.map((m) => lookOfPart(m.part)))], LOOKS);
  assert.deepEqual(BARDING.meshes.filter((m) => nearRider(m.part)).map((m) => m.part), ['look_spectral_near', 'look_dawnfire_near'], 'the crest\'s wisps and flames that stream at the eye apart');
  const { min: lo, max: hi } = BAKE.frame.bounds;   // the horse, its tail with it
  for (const raw of BARDING.meshes) {
    assert.ok(raw.quant && !raw.normals, `${raw.part}: whole numbers, its normals worked out where it is read`);
    const m = bardingMesh(raw), n = m.positions.length / 3;
    assert.ok(n > (nearRider(m.part) ? 100 : 300), `${m.part}: pieces of its own (${n} vertices)`);
    assert.deepEqual([m.normals.length / 3, m.uvs.length / 2, m.joints.length / 4, m.weights.length / 4], [n, n, n, n], m.part);
    assert.ok(m.indices.every((i) => i >= 0 && i < n));
    assert.ok(m.joints.every((j) => j >= 0 && j < BAKE.bones.length));
    for (let v = 0; v < n; v++) {
      const w = m.weights.slice(v * 4, v * 4 + 4).reduce((s, x) => s + x, 0);
      assert.ok(Math.abs(w - 1) < 0.03, `${m.part}: vertex ${v}'s weights sum to one (${w})`);
    }
    for (let k = 0; k < 3; k++) {
      const vs = m.positions.filter((_, i) => i % 3 === k);
      assert.ok(Math.min(...vs) > lo[k] - 0.4 && Math.max(...vs) < hi[k] + 0.4, `${m.part}: axis ${k} on the horse (${Math.min(...vs).toFixed(2)}..${Math.max(...vs).toFixed(2)})`);
    }
  }
  const pic = PNG.sync.read(readFileSync(new URL('../../../src/assets/horse/barding.png', import.meta.url)));
  assert.equal(pic.width % BARDING.swatches.length, 0, 'a stripe a swatch');
  const stripe = pic.width / BARDING.swatches.length, alphaOf = (name) => pic.data[(Math.floor(pic.height / 2) * pic.width + BARDING.swatches.indexOf(name) * stripe) * 4 + 3];
  assert.equal(alphaOf('daedric'), 255, 'a plate does not glow');
  for (const glow of ['ember', 'aether', 'flame', 'wisp']) assert.ok(alphaOf(glow) < 128, `${glow} glows`);
  assert.ok(Buffer.byteLength(rd('src/assets/horse/barding.json')) < 800_000, 'the bake kept small');
});

test('BARDING3D the rig: a look\'s pieces on that look alone, its body picture its own with its glow in the alpha, its mane its own; a coat wears none (mutants: every look\'s pieces on every horse; the glow unlit)', async () => {
  const made = [];
  const renderer = {
    createSkinnedCharacterMesh: (stream, o) => ({ vao: {}, vbo: {}, count: stream.length / o.floats, floats: o.floats, skin: { tex: {} } }),
    createSkinPalette: () => ({ tex: {} }), releaseCharacterSkin: () => {}, updateSkinPalette: () => {}, releaseCharacterTexture: () => {},
    createCharacterTexture: (mips) => { made.push(mips[0]); return { id: made.length }; },
  };
  const rig = createHorseRig({
    renderer,
    fetchJson: async (u) => JSON.parse(readFileSync(new URL(u))),
    fetchBytes: async (u) => new Uint8Array(readFileSync(new URL(u))),
    decode: async (b) => { const p = PNG.sync.read(Buffer.from(b)); return { width: p.width, height: p.height, data: new Uint8Array(p.data) }; },
  });
  await rig.load();
  const stream = horseSkinStream(withBarding(withTack(BAKE, TACK), BARDING));
  const h = rig.horse(1);
  assert.equal(h.mesh.ranges.length, stream.ranges.length, 'the looks\' pieces in the one stream');
  const rangeOf = (key) => h.mesh.ranges.findIndex((r) => r.part === `look_${key}`);
  for (const key of LOOKS) assert.ok(rangeOf(key) >= 0 && h.mesh.ranges[rangeOf(key)].emit === 1, `${key}: a range, its glow by its alpha`);
  const wear = (look) => { rig.step(h, { feet: [0, 0, 0], yaw: 0, look }); for (let f = 0; f < 40; f++) rig.tick(); rig.step(h, { feet: [0, 0, 0], yaw: 0, look }); };
  wear(horseLookCode({ coat: 1, pattern: 0, legs: 0, seed: 5 }));
  assert.ok(LOOKS.every((key) => h.mesh.ranges[rangeOf(key)].hidden), 'a coat wears no look\'s pieces');
  assert.equal(h.mesh.ranges[0].emit, 0, 'and its hide glows nowhere');
  for (const key of LOOKS) {
    wear(withMountLook(horseLookCode({ coat: 1, pattern: 0, legs: 0, seed: 5 }), key));
    for (const r of h.mesh.ranges) if (lookOfPart(r.part)) assert.equal(r.hidden, lookOfPart(r.part) !== key, `${key}: ${r.part}`);
    assert.equal(h.mesh.ranges[0].emit, 1, `${key}: its hide lights by its picture's alpha`);
    const body = made[h.mesh.ranges[0].tex.id - 1];
    assert.equal(body.width, 256, `${key}: its own body picture`);
    let glowing = 0;
    for (let o = 3; o < body.rgba.length; o += 4) if (body.rgba[o] < 200) glowing++;
    assert.ok(glowing > 20, `${key}: its glow in the alpha (${glowing} texels)`);
    const hair = h.mesh.ranges.find((r) => r.part === 'hair');
    assert.equal(hair.emitFlat, MOUNT_MATERIALS[key].hairGlow, `${key}: its mane's glow`);
  }
  // from the saddle: the crest's pieces that stream at the eye left out of the picture, and back after it
  wear(withMountLook(0, 'dawnfire'));
  let seen = null;
  renderer.renderCharacterSprite = (mesh) => { seen = mesh.ranges.filter((r) => !r.hidden).map((r) => r.part); return {}; };
  renderer.drawScreenOverlayQuad = () => {};
  rig.drawFirstPerson(h, { clientWidth: 640, clientHeight: 400 }, { proj: new Float32Array(16), view: new Float32Array(16) });
  assert.ok(seen.includes('look_dawnfire') && !seen.includes('look_dawnfire_near'), `first person: ${seen.filter((p) => p.startsWith('look_'))}`);
  assert.equal(h.mesh.ranges.find((r) => r.part === 'look_dawnfire_near').hidden, false, 'seen from outside, all of it');
});

test('BARDING3D the pass: both character programs light a range\'s glow, by its picture\'s alpha or flat, and the draw hands each range its own then none', () => {
  const src = rd('src/render/renderer.js');
  assert.match(src, /uniform vec2 uEmit;/);
  assert.match(src, /lit \+= texel\.rgb \* \(uEmit\.x \* \(1\.0 - texel\.a\) \+ uEmit\.y\);/);
  assert.match(src, /gl\.uniform2f\(c\.emit, r\.emit \|\| 0, r\.emitFlat \|\| 0\);/);
  assert.match(src, /gl\.uniform2f\(c\.emit, 0, 0\);/);
  assert.match(EL_CHAR_FS, /uniform vec2 uEmit;/);
  assert.match(EL_CHAR_FS, /lit \+= elDecode\(texel\.rgb\) \* \(uEmit\.x \* \(1\.0 - texel\.a\) \+ uEmit\.y\);/);
});
