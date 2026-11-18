// The blows in the forge (tools/sprite-forge/blows.py), read by Blender's Python:
//
//   BL1  fifteen moves, three strokes for each hold, nine frames each: each stroke Quaternius's captured clip in every
//        hold, the whole body in it - the hips drop into the blow, a lunge's travel comes home by the last frame
//   BL2  a held layer is drawn in its own holds' blows alone, a pair's left in the pair's; a stroke not drawn stands in
//   BL3  the captured edge leads the overhead and the side cut at the hit; the thrust's point drives straight ahead
//
// No game data. Skipped where Blender's Python module is not installed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const FORGE = fileURLToPath(new URL('../../../tools/sprite-forge/', import.meta.url));
const blender = spawnSync('python3', ['-I', '-c', 'import bpy'], { encoding: 'utf8' }).status === 0;
const skip = !blender && 'Blender\'s Python module (bpy) is not installed';

/** What blows.py makes of `expr`, as JSON, after the lines `prelude`. @param {string} expr @param {string} [prelude] */
function blows(expr, prelude = '') {
  const code = `import sys, json\nsys.path.insert(0, '.')\nimport bpy\nimport blows\n${prelude}\nprint(json.dumps(${expr}))`;
  const run = spawnSync('python3', ['-I', '-c', code], { cwd: FORGE, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout.trim().split('\n').at(-1));
}

/** Alike to Blender's single precision. */
const close = (/** @type {number[]} */ a, /** @type {number[]} */ b) => a.length === b.length && a.every((x, i) => Math.abs(x - b[i]) < 1e-6);

test('BL1: fifteen blows, three strokes a hold, nine frames each, the hit on the fifth; each stroke Quaternius\'s clip in every hold, the whole body in it', { skip }, () => {
  const got = blows("{n: len(blows.poses.moves()[blows.CAPTURED[n]]['keys']) for n in blows.BLOWS}");
  assert.deepEqual(Object.keys(got).sort(), ['over', 'side', 'thrust'].flatMap((s) => ['1h', 'haft', 'hilt', 'pair', 'staff'].map((h) => `${s}${h}`)).sort());
  assert.ok(Object.values(got).every((n) => n === 9), JSON.stringify(got));
  assert.deepEqual(blows('[blows.FRAMES, blows.AT]'), [9, 4]);
  assert.deepEqual(blows('sorted(set(blows.CAPTURED.values()))'), ['over1h', 'side1h', 'thrust1h'], 'a stroke plays its clip in every hold');
  // the captured: Quaternius's sword clips (CC0), each key with both hands' blade and edge
  const caught = blows("[[blows.poses.moves()[k]['clip'], blows.poses.moves()[k]['source'], all(f'{w}_{s}' in f for f in blows.poses.moves()[k]['keys'] for w in ('blade', 'edge') for s in 'LR')] for k in ('over1h', 'side1h', 'thrust1h')]");
  assert.deepEqual(caught.map((c) => c[0]), ['Sword_Attack', 'Sword_Regular_A+Sword_Regular_A_Rec', 'Sword_Dash_RM']);
  assert.ok(caught.every((c) => /Quaternius.*CC0/.test(c[1]) && c[2]), JSON.stringify(caught));
  assert.deepEqual(blows('blows.TWO_HANDS'), { haft: [0.28, 0.28], hilt: [0.0, 0.1], staff: [0.0, 0.5] }, 'the haft slid up through the right fist, the hilt held just under it, a staff\'s fists half a metre apart');
  // the whole body: the hips drop into the blow; a lunge's travel kept ahead at the hit and home by the last frame
  const hips = blows("{k: [blows.poses.captured(k, f, 0).world()['pelvis'].translation.z for f in (0, blows.AT)] for k in ('over1h', 'side1h', 'thrust1h')}");
  for (const [k, [guard, hit]] of Object.entries(hips)) assert.ok(hit < guard - 0.1, `${k}: the hips drop into the blow (${guard} to ${hit})`);
  const travel = blows("{k: [blows.poses.moves()[k]['keys'][blows.AT]['travel'], blows.poses.moves()[k]['keys'][-1]['travel']] for k in ('side1h', 'thrust1h')}");
  for (const [k, [hit, end]] of Object.entries(travel)) {
    assert.ok(hit[1] < -0.3, `${k}: lunges ahead at the hit (${hit})`);
    assert.ok(end.every((v) => Math.abs(v) < 1e-9), `${k}: home by the last frame (${end})`);
  }
});

test('BL2: a held layer is drawn in its own holds\' blows alone, a pair\'s left in the pair\'s; a stroke not drawn has the thrust stand in', { skip }, () => {
  const layers = ['sword_steel', 'sword_steel_short', 'dagger_iron', 'mace_iron', 'axe_iron', 'flail_iron', 'warhammer_iron', 'sword_steel_l', 'staff_iron', 'sword', 'axe'];
  const holds = blows(`{l: blows.holds_of(l) for l in ${JSON.stringify(layers)}}`);
  assert.deepEqual(holds, {
    sword_steel: ['1h', 'hilt', 'pair'], sword_steel_short: ['1h', 'pair'], dagger_iron: ['1h', 'pair'], mace_iron: ['1h', 'pair'],
    axe_iron: ['1h', 'haft'], flail_iron: ['haft'], warhammer_iron: ['haft'], sword_steel_l: ['pair'], staff_iron: ['staff'], sword: ['1h', 'hilt', 'pair'], axe: ['1h', 'haft'],
  });
  assert.deepEqual(blows("blows.blows_of('flail_iron')"), ['overhaft', 'sidehaft', 'thrusthaft']);
  const recs = blows("blows.blow_records('1h', lambda a: a != 'side1h')");
  assert.equal(recs.length, 15, 'three strokes, five views each');
  assert.deepEqual(recs[0], { anim: 'over1h', view: 0, frames: 9 });
  assert.deepEqual(recs[6], { anim: 'thrust', view: 1, frames: 6, stands: 'blowside' }, 'the side cut not drawn: the thrust stands in');
  assert.ok(blows('blows.blow_records(None, lambda a: True)').every((r) => r.stands), 'no hold: every stroke stood in for');
});

// a captured blade's tip, 0.8 m out along it from the fist, in body space; how well the edge leads its motion at the hit
const TIP = `from mathutils import Vector
P = blows.poses
def tip(n, f):
    p = P.captured(n, f, 0)
    H = p.world()['hand_R']
    fist = P.root_matrix(p).inverted() @ (H.translation + H.to_3x3() @ Vector((0, 0, -P.FIST)))
    return fist + Vector(P.captured_blade(n, f)[0]) * 0.8
def lead(n):
    way = (tip(n, blows.AT + 1) - tip(n, blows.AT - 1)).normalized()
    return Vector(P.captured_blade(n, blows.AT)[1]).dot(way)`;

test('BL3: the captured edge leads the overhead and the side cut at the hit; the thrust\'s point drives straight ahead of the shoulder', { skip }, () => {
  const [over, side] = blows("[lead('over1h'), lead('side1h')]", TIP);
  assert.ok(over > 0.5, `the overhead's edge leads it (${over})`);
  assert.ok(side > 0.5, `the side cut's edge leads it (${side})`);
  const [way, reach] = blows(`[list(blows.thrust_arm(p, blows.AT)[0]), list(fist(p) - P.root_matrix(p).inverted() @ p.world()['uarm_R'].translation)]`, `${TIP}
p = P.captured('thrust1h', blows.AT, 0)
def fist(p):
    H = p.world()['hand_R']
    return P.root_matrix(p).inverted() @ (H.translation + H.to_3x3() @ Vector((0, 0, -P.FIST)))`);
  assert.ok(way[1] < -0.99, `the thrust's point straight ahead (${way})`);
  assert.ok(reach[1] < -0.4, `the fist driven out ahead of the shoulder (${reach})`);
});
