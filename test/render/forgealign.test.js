// A forge picture's cape bones land on its own pixels in every view: the forge wrote where each point stands
// (forgePoints-<body>.json), forgeBody.js undoes its eye's tilt and its view's turn, and the bones, turned by the yaw the
// card portrays (auraCardYaw), stand across and up the camera-flat card exactly where the picture painted them - every
// record, frame and orientation, mirrored ones with their sides swapped, the peer ahead of the eye or off to its side.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { forgeFramePoints } from '../../src/systems/studioArt/forgePoints.js';
import { POSE_POINTS, POSE_MIRROR, newPose, poseFromForge } from '../../src/render/armoryPose.js';
import { auraForgeBones, auraForgeAcross } from '../../src/render/auraRing.js';
import { auraCardYaw, forgeBodyPoint, forgeMirrorOf, cardForward } from '../../src/render/forgeBody.js';
import { poseFromForgeBody, poseWorld } from '../../src/render/armoryPose.js';
import { mobilePortrayedYaw, MOVE_ANIMS } from '../../src/characters/mobile/mobileUnit.js';

const AT = Object.fromEntries(POSE_POINTS.map((n, i) => [n, i]));
async function pointsOf(...args) {
  for (let i = 0; i < 200; i++) {
    const got = forgeFramePoints(...args);
    if (got) return { ...got };   // the frame's answer is shared: kept, it is copied
    await new Promise((r) => setTimeout(r, 5));
  }
  return null;
}
/** A body-frame point [right, up, forward] at `at`, turned by `yaw` as poseWorld turns it (forward (sin, cos)). */
const world = (b, at, yaw) => [at[0] + Math.cos(yaw) * b[0] + Math.sin(yaw) * b[2], at[1] + b[1], at[2] - Math.sin(yaw) * b[0] + Math.cos(yaw) * b[2]];
/** Where the picture painted point `n` across and up its card (m from the card's feet), as drawn (mirrored or not). */
const painted = (src, n) => {
  const k = src.flip ? POSE_MIRROR[AT[n]] : AT[n];
  return [(src.pts[k * 4] - src.w / 2) * src.mpp * (src.flip ? -1 : 1), (src.h - src.pts[k * 4 + 1]) * src.mpp];
};
const BONE = { 'bip01 l upperarm': 'shL', 'bip01 r upperarm': 'shR', 'bip01 neck': 'neck', 'bip01 head': 'head', 'bip01 l calf': 'knL', 'bip01 r calf': 'knR' };

test('FA1: a mirrored picture\'s sides are swapped - each point\'s partner across the body, the middle its own', () => {
  assert.deepEqual(POSE_POINTS.map((n, i) => POSE_POINTS[POSE_MIRROR[i]]),
    ['head', 'crown', 'neck', 'chest', 'pelvis', 'shR', 'shL', 'elR', 'elL', 'waR', 'waL', 'hipR', 'hipL', 'knR', 'knL', 'ftR', 'ftL']);
  assert.deepEqual(forgeMirrorOf(['a', 'xL', 'xR', 'yL']), [0, 2, 1, 3], 'a side with no partner stands as itself');
});

test('FA2: every forge picture\'s cape bones land on its own painted points, in all eight orientations, ahead of the eye or off to its side', async () => {
  const camYaw = 0.7, fwd = [Math.sin(camYaw), 0, Math.cos(camYaw)], right = [Math.cos(camYaw), 0, -Math.sin(camYaw)];
  const at = [10, 0, 20];
  let checked = 0, worst = 0;
  for (const archive of [488, 481]) {
    const look = LOOKS.looks[archive];
    for (let r = 0; r < look.records.length; r++) {
      const rec = look.records[r];
      for (let o = 0; o < 8; o++) {
        if (MOVE_ANIMS[o].record !== rec.view) continue;   // the record that orientation shows, mirrored as it is drawn
        for (let f = 0; f < rec.frames; f++) {
          const src = await pointsOf(archive, r, f, 1.3, MOVE_ANIMS[o].flip);
          assert.ok(src, `${archive} record ${r} frame ${f}`);
          for (const side of [0, 4]) {   // the peer straight ahead of the eye, and off to its side
            const eye = [at[0] - fwd[0] * 6 + right[0] * side, 1.6, at[2] - fwd[2] * 6 + right[2] * side];
            const yaw = auraCardYaw(mobilePortrayedYaw(o, at, eye), at, eye, camYaw);
            const bones = auraForgeBones(src), across = auraForgeAcross(src);
            for (const [bone, n] of Object.entries(BONE)) {
              const p = world(bones[bone], at, yaw);
              const got = [(p[0] - at[0]) * right[0] + (p[2] - at[2]) * right[2] + across, p[1] - at[1]];
              const want = painted(src, n);
              const off = Math.hypot(got[0] - want[0], got[1] - want[1]);
              worst = Math.max(worst, off);
              assert.ok(off < 1e-4, `${archive} rec ${r} (${rec.anim} view ${rec.view}) o${o} f${f} ${bone}: ${off.toFixed(4)} m off the picture`);
              checked++;
            }
          }
        }
      }
    }
  }
  assert.ok(checked > 2000, `checked ${checked} bones (worst ${worst.toExponential(1)} m)`);
});

test('FA3: a forge point stands where the body held it - the shoulders across the chest, the far one behind the near in a side view, and a mirror the body turned the other way', async () => {
  const front = await pointsOf(488, LOOKS.looks[488].records.findIndex((x) => x.anim === 'idle' && x.view === 0), 0, 1.3, false);
  const side = await pointsOf(488, LOOKS.looks[488].records.findIndex((x) => x.anim === 'idle' && x.view === 2), 0, 1.3, false);
  const pt = (src, n) => forgeBodyPoint(src, AT[n], POSE_MIRROR[AT[n]], [0, 0, 0]);
  assert.ok(pt(front, 'shL')[0] < -0.1 && pt(front, 'shR')[0] > 0.1, 'facing the eye: the left shoulder its left, the right its right');
  assert.ok(Math.abs(pt(front, 'shL')[2]) < 0.08 && Math.abs(pt(front, 'shR')[2]) < 0.08, 'and neither far before or behind');
  assert.ok(pt(side, 'shL')[0] < -0.1 && pt(side, 'shR')[0] > 0.1, 'turned side on: still across the body, in its own frame');
  assert.ok(pt(front, 'chest')[2] > 0.05, 'the chest\'s face stands before the spine');
  const mirrored = { ...side, flip: true };
  for (const n of ['shL', 'shR', 'head', 'knL']) {
    const a = pt(side, n), b = pt(mirrored, n);
    assert.ok(Math.abs(a[1] - b[1]) < 0.06, `${n}: the mirror's at the partner's height`);
  }
});

test('FA4: the armory\'s forge pose, mirrored, wears each arm\'s pieces on that arm as drawn', async () => {
  const r = LOOKS.looks[488].records.findIndex((x) => x.anim === 'walk' && x.view === 1);
  const src = await pointsOf(488, r, 0, 1.3, true), p = newPose();
  assert.equal(poseFromForge(src, p), true);
  const want = painted(src, 'shL');
  assert.ok(Math.abs(p.dx[AT.shL] - want[0]) < 1e-6, 'the left shoulder where the mirrored picture draws the left');
  assert.ok(Math.abs(p.pts[AT.shL * 3 + 1] - want[1]) < 1e-6);
});

test('FA5: stood on its eye rays, every bone and every armory point is seen on its own painted pixel through the eye\'s perspective, at its own depth past the card', async () => {
  const camYaw = -2.1, fwd = [Math.sin(camYaw), 0, Math.cos(camYaw)], right = [Math.cos(camYaw), 0, -Math.sin(camYaw)];
  const at = [-40, 3, 7];
  let checked = 0, worst = 0;
  for (const archive of [488, 481]) {
    const look = LOOKS.looks[archive];
    for (let r = 0; r < look.records.length; r++) {
      const rec = look.records[r];
      for (let o = 0; o < 8; o++) {
        if (MOVE_ANIMS[o].record !== rec.view) continue;
        for (let f = 0; f < rec.frames; f += 2) {
          const src = await pointsOf(archive, r, f, 1.3, MOVE_ANIMS[o].flip);
          for (const [back, side, high] of [[3, 0, 1.7], [5, 3, 2.6]]) {   // a third-person eye close behind, and one off and over
            const eye = [at[0] - fwd[0] * back + right[0] * side, at[1] + high, at[2] - fwd[2] * back + right[2] * side];
            const yaw = auraCardYaw(mobilePortrayedYaw(o, at, eye), at, eye, camYaw), n = cardForward(right, at, eye);
            const across = auraForgeAcross(src), feet = [at[0] + right[0] * across, at[1], at[2] + right[2] * across];
            const bones = auraForgeBones(src, { feet, yaw, eye, fwd: n }), plain = auraForgeBones(src);
            const pose = newPose();
            poseFromForgeBody(src, pose, yaw, right, { feet: at, eye });
            /** where the eye sees world point p on the card: across and up it from the card's feet (m) */
            const onCard = (/** @type {number[]} */ p) => {
              const t = ((at[0] - eye[0]) * n[0] + (at[2] - eye[2]) * n[2]) / ((p[0] - eye[0]) * n[0] + (p[2] - eye[2]) * n[2]);
              const q = [eye[0] + (p[0] - eye[0]) * t, eye[1] + (p[1] - eye[1]) * t, eye[2] + (p[2] - eye[2]) * t];
              return [(q[0] - at[0]) * right[0] + (q[2] - at[2]) * right[2], q[1] - at[1]];
            };
            const depth = (/** @type {number[]} */ p) => (p[0] - at[0]) * n[0] + (p[2] - at[2]) * n[2];
            for (const [bone, name] of Object.entries(BONE)) {
              const p = world(bones[bone], feet, yaw), want = painted(src, name);
              const got = onCard(p), off = Math.hypot(got[0] - want[0], got[1] - want[1]);
              worst = Math.max(worst, off);
              assert.ok(off < 1e-6, `${archive} rec ${r} o${o} f${f} ${bone}: seen ${off.toExponential(2)} m off its pixel`);
              assert.ok(Math.abs(depth(p) - depth(world(plain[bone], feet, yaw))) < 1e-9, `${bone}: at its own depth past the card`);
              const q = /** @type {number[]} */ (poseWorld(pose, name, at, yaw, [0, 0, 0])), seen = onCard(q);
              assert.ok(Math.hypot(seen[0] - want[0], seen[1] - want[1]) < 1e-6 || name === 'chest', `${archive} rec ${r} o${o} ${name}: the armory's point on its pixel`);
              checked++;
            }
          }
        }
      }
    }
  }
  assert.ok(checked > 1000, `checked ${checked} (worst ${worst.toExponential(1)} m)`);
});

test('FA6: my own sprite and a walker in the forge\'s dress - the record and mirror Eye of the Beholder picks for each orientation, faced as it portrays - wear every bone on its own painted pixel', async () => {
  const { spriteFor } = await import('../../src/player/eyeOfTheBeholder/eotbSprite.js');
  const { portrayedYaw } = await import('../../src/player/eyeOfTheBeholder/eotbBillboard.js');
  const { dressedLook } = await import('../../src/systems/studioArt/forgeDressed.js');
  const { addForgeArchive } = await import('../../src/systems/studioArt/forgePoints.js');
  const ARCH = 79990;   // a dressed archive of the test's own, past any the game makes here
  for (const base of [488, 481]) {
    addForgeArchive(ARCH, dressedLook(base, []), false);
    const camYaw = 1.2, right = [Math.cos(camYaw), 0, -Math.sin(camYaw)], fwd = [Math.sin(camYaw), 0, Math.cos(camYaw)];
    const feet = [3, 1, -8];
    for (const table of ['Idle', 'Move']) {
      for (let o = 0; o < 8; o++) {
        const s = spriteFor(table, o, 1, { dressed: ARCH, dressedBase: base });
        assert.equal(s?.archive, ARCH, `${base} ${table} o${o}: the dressed picture`);
        const src = await pointsOf(ARCH, s.record, s.frame, 1.3, s.mirror);
        assert.ok(src, `${base} ${table} o${o}: its points`);
        for (const [back, side] of [[3, 0], [4, 2]]) {
          const eye = [feet[0] - fwd[0] * back + right[0] * side, feet[1] + 1.7, feet[2] - fwd[2] * back + right[2] * side];
          const face = portrayedYaw(o, [eye[0] - feet[0], 0, eye[2] - feet[2]]);
          const yaw = auraCardYaw(face, feet, eye, camYaw), n = cardForward(right, feet, eye);
          const across = auraForgeAcross(src), painted0 = [feet[0] + right[0] * across, feet[1], feet[2] + right[2] * across];
          const bones = auraForgeBones(src, { feet: painted0, yaw, eye, fwd: n });
          for (const [bone, name] of Object.entries(BONE)) {
            const p = world(bones[bone], painted0, yaw);
            const t = ((feet[0] - eye[0]) * n[0] + (feet[2] - eye[2]) * n[2]) / ((p[0] - eye[0]) * n[0] + (p[2] - eye[2]) * n[2]);
            const q = [eye[0] + (p[0] - eye[0]) * t, eye[1] + (p[1] - eye[1]) * t, eye[2] + (p[2] - eye[2]) * t];
            const got = [(q[0] - feet[0]) * right[0] + (q[2] - feet[2]) * right[2], q[1] - feet[1]], want = painted(src, name);
            assert.ok(Math.hypot(got[0] - want[0], got[1] - want[1]) < 1e-6, `${base} ${table} o${o} ${bone}: on its pixel`);
          }
        }
      }
    }
  }
});
