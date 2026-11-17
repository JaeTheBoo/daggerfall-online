// The blows in the forge (tools/sprite-forge/blows.py), read by Blender's Python:
//
//   BL1  twelve moves, three strokes for each hold, nine frames each: one hand's, both hands' drive and a pair's side and
//        thrust KayKit's captured clips, the others the approved keys at 0, 2, 4, 6 and 8, a haft and a hilt alike
//   BL2  a held layer is drawn in its own holds' blows alone, a pair's left in the pair's; a stroke not drawn stands in
//   BL3  one hand's captured edge leads the overhead and the side cut at the hit; the thrust's point drives ahead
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

test('BL1: twelve blows, three strokes a hold, nine frames each; one hand\'s captured, the keys as approved at the even frames, the hit on the fifth', { skip }, () => {
  const got = blows("{n: len(blows.POSES[n] if n in blows.POSES else blows.poses.moves()[blows.CAPTURED[n]]['keys']) for n in blows.BLOWS}");
  assert.deepEqual(Object.keys(got).sort(), ['over', 'side', 'thrust'].flatMap((s) => ['1h', 'haft', 'hilt', 'pair'].map((h) => `${s}${h}`)).sort());
  assert.ok(Object.values(got).every((n) => n === 9), JSON.stringify(got));
  assert.deepEqual(blows('[blows.FRAMES, blows.AT]'), [9, 4]);
  // the captured: KayKit's clips (CC0), each key with the blade's way and its edge
  const caught = blows("[[blows.poses.moves()[k]['clip'], blows.poses.moves()[k]['source'], all('blade_R' in f and 'edge_R' in f for f in blows.poses.moves()[k]['keys'])] for k in blows.CAPTURED.values()]");
  assert.deepEqual(caught.map((c) => c[0]), ['Melee_1H_Attack_Chop', 'Melee_1H_Attack_Slice_Horizontal', 'Melee_1H_Attack_Stab', 'Melee_2H_Attack_Stab', 'Melee_2H_Attack_Stab', 'Melee_Dualwield_Attack_Chop', 'Melee_Dualwield_Attack_Stab']);
  assert.ok(blows("[all('blade_L' in f for f in blows.poses.moves()[k]['keys']) for k in ('sidepair', 'thrustpair')]").every(Boolean), 'a pair\'s left blade captured too');
  assert.ok(caught.every((c) => c[1].includes('CC0') && c[2]), JSON.stringify(caught));
  // the approved hits (design/attacks k2h, k2w): both hands' overhead chop, a pair's crossing
  const [chop, cross] = blows("[blows.POSES['overhaft'][4][:2], blows.POSES['overpair'][4][:2]]");
  assert.ok(close(chop.flat(2), [-0.08, -0.58, 1.30, 0.18, -0.92, -0.34, 0.0, 0.34, -0.92]), `chop's hit ${chop}`);
  assert.ok(close(cross.flat(2), [-0.13, -0.55, 1.36, 0.40, -0.88, -0.25, 0.13, -0.55, 1.34, -0.40, -0.88, -0.25]), `crossing ${cross}`);
  assert.deepEqual(blows("[blows.POSES[f'{s}haft'] == blows.POSES[f'{s}hilt'] for s in ('over', 'side')]"), [true, true], 'a haft and a hilt on the same keys');
  assert.deepEqual(blows('blows.TWO_HANDS'), { haft: [0.28, 0.28], hilt: [0.0, 0.1] }, 'the haft slid up through the right fist, the hilt held just under it');
  // both hands' side sweep round the right side keyed, not blended over the top
  const between = blows("blows.POSES['sidehaft'][3][0]");
  assert.ok(close(between.flat(), [-0.34, -0.36, 1.14, -0.80, -0.55, 0.10]), `the side sweep's in-between ${between}`);
});

test('BL2: a held layer is drawn in its own holds\' blows alone, a pair\'s left in the pair\'s; a stroke not drawn has the thrust stand in', { skip }, () => {
  const layers = ['sword_steel', 'sword_steel_short', 'dagger_iron', 'mace_iron', 'axe_iron', 'flail_iron', 'warhammer_iron', 'sword_steel_l', 'staff_iron', 'sword', 'axe'];
  const holds = blows(`{l: blows.holds_of(l) for l in ${JSON.stringify(layers)}}`);
  assert.deepEqual(holds, {
    sword_steel: ['1h', 'hilt', 'pair'], sword_steel_short: ['1h', 'pair'], dagger_iron: ['1h', 'pair'], mace_iron: ['1h', 'pair'],
    axe_iron: ['1h', 'haft'], flail_iron: ['haft'], warhammer_iron: ['haft'], sword_steel_l: ['pair'], staff_iron: [], sword: ['1h', 'hilt', 'pair'], axe: ['1h', 'haft'],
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

test('BL3: one hand\'s captured edge leads the overhead and the side cut at the hit; the thrust\'s point drives ahead', { skip }, () => {
  const [over, side, point] = blows("[lead('over1h'), lead('side1h'), P.captured_blade('thrust1h', blows.AT)[0]]", TIP);
  assert.ok(over > 0.5, `the overhead's edge leads it (${over})`);
  assert.ok(side > 0.8, `the side cut's edge leads it (${side})`);
  assert.ok(point[1] < -0.95, `the thrust's point ahead (${point})`);
});
