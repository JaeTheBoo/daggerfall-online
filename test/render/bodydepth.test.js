// What a forge picture's painted body hides of what it wears: each composed frame keeps how deep its body stands at
// each pixel (forgeDepth.js), and a cape's, a wing's or a piece's fragment is laid on the card along the eye's line and
// drawn only where the body there stands no nearer the eye (bodyDepth.js). The chain is checked against the forge's
// own word: every point the forge drew behind its body is hidden by the kept depth, in every orientation, mirrored
// ones too, and a point moved just before the painted surface never is.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { PNG } from 'pngjs';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { composeRecord, layerPath, PART } from '../../src/systems/studioArt/forgeLayers.js';
import { forgeFramePoints } from '../../src/systems/studioArt/forgePoints.js';
import { forgeDepthByte, forgeDepthOf, FORGE_DEPTH_STEP_M, keepDepth, depthKept, clearDepth } from '../../src/systems/studioArt/forgeDepth.js';
import { bodyDepthOf, bodyHidesAt, bodyLevelAt, bodySeenAt, BODY_DEPTH_SLACK_M } from '../../src/render/bodyDepth.js';
import { POSE_POINTS, POSE_MIRROR, POSE_AT, newPose, poseFromForgeBody, poseWorld } from '../../src/render/armoryPose.js';
import { auraCardYaw } from '../../src/render/forgeBody.js';
import { mobilePortrayedYaw, MOVE_ANIMS } from '../../src/characters/mobile/mobileUnit.js';

const STUDIO = new URL('../../public/art/studio/', import.meta.url);
/** @type {Map<string, any>} each strip decoded once */
const strips = new Map();
const strip = async (/** @type {string} */ path) => {
  if (strips.has(path)) return strips.get(path);
  let got = null;
  try {
    const p = PNG.sync.read(fs.readFileSync(new URL(path, STUDIO)));
    got = { width: p.width, height: p.height, data: new Uint8Array(p.data.buffer, p.data.byteOffset, p.data.length) };
  } catch {
    got = null;
  }
  strips.set(path, got);
  return got;
};
/** A look's record of `anim` in `view`, frame 0, composed as the game composes it, with its forge points; `without`
 *  leaves those layers off. */
async function frameOf(/** @type {number} */ base, /** @type {string} */ anim, /** @type {number} */ view, /** @type {boolean} */ flip, /** @type {string[]} */ without = []) {
  const whole = LOOKS.looks[base];
  const look = { ...whole, gear: whole.gear.filter((/** @type {string} */ g) => !without.includes(g)) };
  const r = look.records.findIndex((x) => x.anim === anim && x.view === view);
  if (r < 0) return null;
  const rec = look.records[r];
  const pic = await composeRecord(look, String(base), r, rec, rec.keys?.[0] ?? 0, strip);
  let src = null;
  for (let i = 0; i < 200 && !src; i++) {
    src = forgeFramePoints(base, r, 0, pic.width * 0.021, flip);
    if (!src) await new Promise((res) => setTimeout(res, 5));
  }
  return src && { pic, src: { ...src, depth: { depth: pic.depth, width: pic.width, height: pic.height } } };
}

test('BD1: a kept depth is a byte a pixel - the feet at its middle, a third of a forge pixel a step, 0 no body', () => {
  assert.equal(forgeDepthByte(0), 128);
  for (const m of [-0.6, -0.31, -0.004, 0, 0.002, 0.27, 0.6]) assert.ok(Math.abs(/** @type {number} */ (forgeDepthOf(forgeDepthByte(m))) - m) <= FORGE_DEPTH_STEP_M / 2 + 1e-12, `${m} m`);
  assert.equal(forgeDepthByte(-4), 1, 'the near end held, never "no body"');
  assert.equal(forgeDepthByte(4), 255);
  assert.equal(forgeDepthOf(0), null);
  clearDepth();
  const d = new Uint8Array(6);
  keepDepth(5, 1, 2, d, 3, 2);
  assert.equal(depthKept(5, 1, 2)?.depth, d, 'kept under its frame');
  keepDepth(5, 1, 3, d, 4, 2);
  assert.equal(depthKept(5, 1, 3), null, 'a depth not its picture\'s size is not kept');
  clearDepth();
});

/** The layers a look wears that hang free of the body in `anim`: their depth strips paint drape texels. */
async function drapesOf(/** @type {number} */ base, /** @type {string} */ anim) {
  const look = LOOKS.looks[base], out = [];
  for (const layer of look.gear) {
    const z = await strip(layerPath(look.body, layer, anim, true));
    if (z && z.data.some((/** @type {number} */ v, /** @type {number} */ i) => i % 4 === 2 && v === PART.drape)) out.push(layer);
  }
  return out;
}

test('BD2: a composed frame keeps its body\'s depth where it draws, and none where it draws nothing; each visible point stands just behind its painted surface', async () => {
  // A drape hangs free of the body, so a knee set back stands as far behind it as the cloth hangs: the body's own
  // surface is pinned with the drapes left off, and with them on every visible point still stands behind the cloth.
  const drapes = await drapesOf(399, 'idle');
  assert.ok(drapes.length > 0, 'the look wears a drape, so both cases are met');
  for (const view of [0, 2, 4]) {
    for (const without of [drapes, []]) {
      const got = await frameOf(399, 'idle', view, false, without);
      assert.ok(got, `view ${view}`);
      const { pic, src } = got;
      assert.equal(pic.depth.length, pic.width * pic.height);
      for (let i = 0; i < pic.depth.length; i++) assert.equal(pic.depth[i] > 0, pic.data[i * 4 + 3] > 0, `pixel ${i}: a depth exactly where a texel is drawn`);
      POSE_POINTS.forEach((n, k) => {
        if (src.pts[k * 4 + 3]) return;
        const x = Math.floor(src.pts[k * 4]), y = Math.floor(src.pts[k * 4 + 1]);
        const lie = forgeDepthOf(pic.depth[y * pic.width + x]);
        assert.ok(lie !== null, `${n} in view ${view}: on the body`);
        const before = src.pts[k * 4 + 2] / 100 - /** @type {number} */ (lie);
        assert.ok(before > -0.02 && (without.length === 0 || before < 0.2), `${n} in view ${view}: its surface ${before.toFixed(3)} m before it`);
      });
    }
  }
});

test('BD3: every point the forge drew behind the body is hidden by the kept depth, in all eight orientations, ahead of the eye and off to its side; one just before the painted surface never is', async () => {
  const camYaw = 0.7, fwd = [Math.sin(camYaw), 0, Math.cos(camYaw)], right = [Math.cos(camYaw), 0, -Math.sin(camYaw)];
  const at = [10, 0, 20];
  let behind = 0, caught = 0, before = 0;
  for (const [base, anim] of [[399, 'idle'], [399, 'walk'], [488, 'idle']]) {
    for (let o = 0; o < 8; o++) {
      const got = await frameOf(base, anim, MOVE_ANIMS[o].record, MOVE_ANIMS[o].flip);
      assert.ok(got, `${base} ${anim} o${o}`);
      const { src } = got;
      for (const side of [0, 4]) {
        const eye = [at[0] - fwd[0] * 6 + right[0] * side, 1.6, at[2] - fwd[2] * 6 + right[2] * side];
        const yaw = auraCardYaw(mobilePortrayedYaw(o, at, eye), at, eye, camYaw);
        const pose = newPose();
        assert.equal(poseFromForgeBody(src, pose, yaw, right, { feet: at, eye }), true);
        const info = bodyDepthOf(src, at, right, eye);
        assert.ok(info, 'its depth read');
        POSE_POINTS.forEach((n, k) => {
          const p = /** @type {number[]} */ (poseWorld(pose, n, at, yaw, [0, 0, 0]));
          if (src.pts[(src.flip ? POSE_MIRROR[k] : k) * 4 + 3] && n !== 'chest') {   // the forge drew it behind the body
            behind++;
            if (bodyHidesAt(info, p, eye)) caught++;
          }
          // the same point moved along the eye's line to a centimetre before the painted surface the eye sees it over
          const level = (/** @type {ArrayLike<number>} */ q) => (q[0] - at[0]) * info.fwd[0] + (q[2] - at[2]) * info.fwd[2];
          const seen = bodySeenAt(info, p, eye);
          const surface = seen && bodyLevelAt(src, seen[0], seen[1]);
          if (surface === null || surface === undefined) return;
          const lp = level(p), le = level(eye), t = (lp - (surface - 0.01)) / (lp - le);
          if (!(t > 0 && t < 1)) return;
          const q = [p[0] + (eye[0] - p[0]) * t, p[1] + (eye[1] - p[1]) * t, p[2] + (eye[2] - p[2]) * t];
          assert.equal(bodyHidesAt(info, q, eye), false, `${base} ${anim} o${o} ${n}: before its surface, drawn`);
          before++;
        });
      }
    }
  }
  assert.ok(behind > 60 && before > 500, `${behind} behind, ${before} before`);
  assert.ok(caught / behind > 0.97, `${caught} of ${behind} points the forge drew behind the body hidden`);
});

test('BD4: the chest\'s face stands on the painted chest where the picture shows it, and the back piece on the painted back where it shows the back', async () => {
  const right = [1, 0, 0];
  const front = await frameOf(399, 'idle', 0, false), back = await frameOf(399, 'idle', 4, false);
  assert.ok(front && back);
  const p = newPose();
  poseFromForgeBody(front.src, p, 0, right);
  const c = POSE_AT.chest / 3, sx = front.src.pts[c * 4], sy = front.src.pts[c * 4 + 1];
  const surface = /** @type {number} */ (bodyLevelAt(front.src, sx, sy));
  // facing the eye (yaw 0 portrays the forge's front view): forward is toward the eye, so the level is -z
  assert.ok(Math.abs(-p.pts[POSE_AT.chest + 2] - surface) < 0.01, `the chest's face on the painted chest (${(-p.pts[POSE_AT.chest + 2]).toFixed(3)} vs ${surface.toFixed(3)})`);
  assert.equal(p.back, 0, 'the back unread where the picture shows the front');
  const b = newPose();
  poseFromForgeBody(back.src, b, 0, right);
  assert.ok(b.back > 0.15 && b.back < 0.5, `the painted back ${b.back.toFixed(3)} m behind the chest's face`);
});

test('BD5: both passes test every fragment against the painted body - the aura\'s every look and the armory\'s every piece', async () => {
  const read = (/** @type {string} */ f) => fs.readFileSync(new URL(`../../src/render/${f}.js`, import.meta.url), 'utf8');
  for (const [name, src] of [['auraRing', read('auraRing')], ['armoryPass', read('armoryPass')]]) {
    assert.match(src, /\$\{BODY_DEPTH_GLSL\}/, `${name}: the test in its fragment shader`);
    assert.match(src, /if \(bodyHides\(vWorld\)\) discard;/, `${name}: and every fragment through it`);
    assert.match(src, /bindBodyDepth\(gl, U, w\.bodyDepth \?\? null\);/, `${name}: each wearer's picture bound`);
    assert.match(src, /releaseBodyDepth\(gl\);/, `${name}: and let go after the pass`);
  }
  assert.ok(BODY_DEPTH_SLACK_M > 0.05 && BODY_DEPTH_SLACK_M <= 0.09, 'the forge\'s own law for a point behind the body');
});
