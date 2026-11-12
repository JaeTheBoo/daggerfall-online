// The Aura Armory and the auras on a class sprite the forge drew: the forge wrote where each of the body's points
// stands in every frame it drew (forgePoints-<body>.json), so the pieces and the cape sit on the picture as drawn.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { forgeFramePoints, isForgeArchive, REST_CROWN_M } from '../../src/systems/studioArt/forgePoints.js';
import { forgeMovesArchive } from '../../src/systems/studioArt/forgeMoves.js';
import { recordCanvas, lookCell } from '../../src/systems/studioArt/forgeLayers.js';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { POSE_POINTS, POSE_AT, POSE_MIRROR, SPRITE_ROWS, newPose, poseFromForge, poseAtRest, limbHidden } from '../../src/render/armoryPose.js';
import { armSide, armWornSide } from '../../src/render/armoryPass.js';
import { auraForgeBones, auraForgeAcross, CLOAK_BONES, FORGE_SPINE_AT } from '../../src/render/auraRing.js';
import { forgeBodyPoint } from '../../src/render/forgeBody.js';

const NAME = Object.fromEntries(POSE_POINTS.map((n, i) => [n, i]));
/** Wait for a body's table to be read, as the first frame that asks it does. */
async function pointsOf(...args) {
  for (let i = 0; i < 200; i++) {
    const got = forgeFramePoints(...args);
    if (got) return got;
    await new Promise((r) => setTimeout(r, 5));
  }
  return null;
}

test('FP1: a forge frame\'s points are its record\'s forge canvas\'s, top to toe, in its pixels; its size the standing crown\'s; none for an archive the forge did not draw', async () => {
  assert.ok(isForgeArchive(488) && isForgeArchive(forgeMovesArchive(488)) && !isForgeArchive(210));
  assert.equal(forgeFramePoints(210, 0, 0, 0.8), null);
  const got = await pointsOf(488, 0, 0, 0.8);
  assert.ok(got, 'the table is read');
  const rec = recordCanvas(LOOKS, 488, 0);   // Daggerfall's canvas grown so no layer is cut
  assert.deepEqual([got.w, got.h], rec.canvas);
  assert.ok(rec.canvas[0] >= LOOKS.looks[488].records[0].canvas[0], 'never narrower than Daggerfall\'s');
  assert.equal(got.pts.length, POSE_POINTS.length * 4);
  const y = (n) => got.pts[NAME[n] * 4 + 1];
  for (const [hi, lo] of [['crown', 'head'], ['head', 'neck'], ['neck', 'chest'], ['chest', 'pelvis'], ['pelvis', 'knL'], ['knL', 'ftL']]) {
    assert.ok(y(hi) < y(lo), `${hi} over ${lo}`);
  }
  assert.ok(Math.abs(got.pts[NAME.ftL * 4 + 1] - rec.place[1]) < 12, 'the feet at the record\'s root');
  assert.ok(Math.abs(got.mpp - 0.8 / got.w) < 1e-9);
  const standPx = (got.scale * REST_CROWN_M) / got.mpp;   // the size: the standing crown's height over the rest pose's
  assert.ok(standPx > 95 && standPx < 115, `a man stands most of his canvas tall: ${standPx} px`);
  assert.equal(forgeFramePoints(488, 0, 0, -0.8, true).flip, true, 'mirrored as drawn');
  assert.equal(forgeFramePoints(488, 0, 0, 0), null, 'no width: none');
  const own = await pointsOf(forgeMovesArchive(488), 0, 0, 0.8);
  assert.deepEqual([own.w, own.h], lookCell(LOOKS.looks[488], LOOKS.looks[488].own[0].anim).cell, 'the forge\'s own record: its look\'s cell');
  const her = await pointsOf(481, 0, 0, 0.8);
  assert.deepEqual([her.w, her.h], recordCanvas(LOOKS, 481, 0).canvas, 'the woman\'s table');
});

/** A picture 100 x 200 at a centimetre a pixel: every point on the middle line, a pixel down for each. */
const SRC = (o = {}) => {
  const pts = new Float32Array(POSE_POINTS.length * 4);
  POSE_POINTS.forEach((n, k) => { pts[k * 4] = 50 + k; pts[k * 4 + 1] = 10 + k * 10; });
  for (const n of o.hidden ?? []) pts[NAME[n] * 4 + 3] = 1;
  return { pts, w: 100, h: 200, mpp: 0.01, flip: !!o.flip, scale: 1.1 };
};

test('FP2: the pose off a forge frame stands each point at its height over the feet and across the card, mirrored as drawn with its sides swapped; it is a card with its own limbs', () => {
  const p = newPose();
  assert.equal(poseFromForge(SRC(), p), true);
  POSE_POINTS.forEach((n, k) => {
    assert.ok(Math.abs(p.pts[POSE_AT[n] + 1] - (200 - (10 + k * 10)) * 0.01) < 1e-6, `${n} height`);
    assert.ok(Math.abs(p.dx[k] - k * 0.01) < 1e-6, `${n} across`);
  });
  assert.ok(Math.abs(p.pts[POSE_AT.chest + 2] - SPRITE_ROWS.chestFwd * 1.1) < 1e-6, 'the chest on the card\'s face, at its size');
  assert.deepEqual([p.card, p.limbs, p.armsTurned, p.scale, p.hidden, p.bands], [true, 'full', true, 1.1, 0, null]);
  const m = newPose();
  poseFromForge(SRC({ flip: true }), m);
  assert.ok(Math.abs(m.dx[NAME.shL] + NAME.shR * 0.01) < 1e-6, 'mirrored: its left shoulder its source\'s right, drawn across');
  assert.ok(Math.abs(m.dx[NAME.head] + NAME.head * 0.01) < 1e-6, 'the middle its own');
  assert.equal(poseFromForge(null, newPose()), false);
  assert.equal(poseFromForge({ ...SRC(), mpp: 0 }, newPose()), false);
  assert.equal(poseFromForge({ ...SRC(), pts: new Float32Array(8) }, newPose()), false);
});

test('FP3: a limb is behind the body where the forge hid both its joints; the head and the chest never count; any other pose hides none', () => {
  const pose = (hidden) => { const p = newPose(); poseFromForge(SRC({ hidden }), p); return p; };
  assert.equal(limbHidden(pose(['shR', 'elR']), 'armR'), true);
  assert.equal(limbHidden(pose(['shR']), 'armR'), false, 'the shoulder alone: the arm shows past the body');
  assert.equal(limbHidden(pose(['shR', 'elR']), 'armL'), false);
  assert.equal(limbHidden(pose(['knL', 'ftL']), 'legL'), true);
  assert.equal(pose(['head', 'neck', 'chest', 'pelvis']).hidden, 0, 'only the limbs\' points');
  const rest = poseAtRest(newPose());
  for (const limb of ['armL', 'armR', 'legL', 'legR']) assert.equal(limbHidden(rest, limb), false);
  assert.equal(limbHidden(null, 'armL'), false);
  // poseAtRest and the others clear it: a forge pose's bits never carry over
  const was = pose(['shR', 'elR']);
  poseAtRest(was);
  assert.equal(was.hidden, 0);
});

test('FP4: on a forge pose an arm wears its own side wherever the eye stands, and none where the forge drew it behind the body; a painting\'s arms still read the eye', () => {
  const fwd = [0, 0, 1], chest = [0, 1.3, 0];
  const front = [0, 1.6, 5], side = [5, 1.6, 0];
  const seen = newPose(); poseFromForge(SRC(), seen);
  const far = newPose(); poseFromForge(SRC({ hidden: ['shR', 'elR'] }), far);
  for (const eye of [front, side]) {
    assert.equal(armSide(seen, fwd, chest, eye, 'left'), 'L');
    assert.equal(armSide(seen, fwd, chest, eye, 'right'), 'R');
    assert.equal(armWornSide(seen, fwd, chest, eye, 'right'), 'R');
  }
  assert.equal(armSide(far, fwd, chest, side, 'right'), null, 'behind the body: none');
  assert.equal(armWornSide(far, fwd, chest, side, 'right'), null);
  assert.equal(armSide(far, fwd, chest, side, 'left'), 'L');
  // a painting's card (its limbs the upper arms alone): its arms by the eye, as before
  const card = { ...poseAtRest(newPose()), card: true, limbs: 'upper', armsTurned: true };
  const past = [5, 1.6, 0.2];
  assert.equal(armSide(card, fwd, chest, past, 'left'), null, 'a painting\'s far arm, seen from the other side');
  assert.equal(armSide(seen, fwd, chest, past, 'left'), 'L', 'the forge\'s: as it drew it');
});

test('FP5: a forge picture\'s cape hangs from the bones the forge drew - each where the body held it (forgeBody.js), the upper spine on the line from the pelvis to the neck - and stands across at the picture\'s painted feet', () => {
  const src = { ...SRC(), view: 0, rootX: 40, rootY: 200 };
  const b = auraForgeBones(src);
  for (const [bone, n] of [['bip01 l upperarm', 'shL'], ['bip01 r upperarm', 'shR'], ['bip01 neck', 'neck'], ['bip01 head', 'head'], ['bip01 l calf', 'knL'], ['bip01 r calf', 'knR']]) {
    const want = forgeBodyPoint(src, NAME[n], POSE_MIRROR[NAME[n]], [0, 0, 0]);
    b[bone].forEach((v, i) => assert.ok(Math.abs(v - want[i]) < 1e-9, `${bone} the body's own`));
    assert.ok(Math.abs(b[bone][1] - (200 - src.pts[NAME[n] * 4 + 1]) * 0.01) < 1e-9, `${bone} at its height`);
  }
  const neck = b['bip01 neck'], pelvis = forgeBodyPoint(src, NAME.pelvis, NAME.pelvis, [0, 0, 0]);
  b['bip01 spine2'].forEach((v, i) => assert.ok(Math.abs(v - (pelvis[i] + (neck[i] - pelvis[i]) * FORGE_SPINE_AT)) < 1e-9, 'the upper spine'));
  for (const bone of CLOAK_BONES) assert.ok(bone in b, `${bone} named`);
  assert.equal(auraForgeBones(null), null);
  assert.ok(Math.abs(auraForgeAcross(src) - (40 - 50) * 0.01) < 1e-9, 'at the painted feet');
  assert.ok(Math.abs(auraForgeAcross({ ...src, flip: true }) - (50 - 40) * 0.01) < 1e-9, 'mirrored');
  assert.equal(auraForgeAcross(SRC()), 0, 'no feet said: the card\'s own');
  assert.equal(auraForgeAcross(null), 0);
});
