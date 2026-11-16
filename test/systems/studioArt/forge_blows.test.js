// The owner's blows in the forge (tools/sprite-forge/blows.py), read by Blender's Python:
//
//   BL1  twelve moves, three strokes for each hold, nine frames each: the approved keys at 0, 2, 4, 6 and 8, a haft and
//        a claymore's hilt on the same keys, the in-betweens a blend would get wrong as keyed
//   BL2  a held layer is drawn in its own holds' blows alone, a pair's left in the pair's; a stroke not drawn stands in
//   BL3  one hand's edge turns from the carried flat to lead the overhead and the side cut; the thrust keeps the flat
//
// No game data. Skipped where Blender's Python module is not installed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const FORGE = fileURLToPath(new URL('../../../tools/sprite-forge/', import.meta.url));
const blender = spawnSync('python3', ['-I', '-c', 'import bpy'], { encoding: 'utf8' }).status === 0;
const skip = !blender && 'Blender\'s Python module (bpy) is not installed';

/** What blows.py makes of `expr`, as JSON. @param {string} expr */
function blows(expr) {
  const code = `import sys, json\nsys.path.insert(0, '.')\nimport bpy\nimport blows\nprint(json.dumps(${expr}))`;
  const run = spawnSync('python3', ['-I', '-c', code], { cwd: FORGE, encoding: 'utf8' });
  assert.equal(run.status, 0, run.stderr);
  return JSON.parse(run.stdout.trim().split('\n').at(-1));
}

/** Alike to Blender's single precision. */
const close = (/** @type {number[]} */ a, /** @type {number[]} */ b) => a.length === b.length && a.every((x, i) => Math.abs(x - b[i]) < 1e-6);

test('BL1: twelve blows, three strokes a hold, nine frames each; the keys as approved at the even frames, the hit on the fifth', { skip }, () => {
  const got = blows('{n: len(blows.POSES[n]) for n in blows.BLOWS}');
  assert.deepEqual(Object.keys(got).sort(), ['over', 'side', 'thrust'].flatMap((s) => ['1h', 'haft', 'hilt', 'pair'].map((h) => `${s}${h}`)).sort());
  assert.ok(Object.values(got).every((n) => n === 9), JSON.stringify(got));
  assert.deepEqual(blows('[blows.FRAMES, blows.AT]'), [9, 4]);
  // the approved hits (design/attacks k1h, k2h, k2w): one hand's side cut, both hands' overhead chop, a pair's crossing
  const [side, chop, cross] = blows("[blows.POSES['side1h'][4][0], blows.POSES['overhaft'][4][:2], blows.POSES['overpair'][4][:2]]");
  assert.ok(close(side.flat(), [-0.06, -0.62, 1.28, 0.80, -0.58, 0.05]), `side cut's hit ${side}`);
  assert.ok(close(chop.flat(2), [-0.08, -0.58, 1.30, 0.18, -0.92, -0.34, 0.0, 0.34, -0.92]), `chop's hit ${chop}`);
  assert.ok(close(cross.flat(2), [-0.13, -0.55, 1.36, 0.40, -0.88, -0.25, 0.13, -0.55, 1.34, -0.40, -0.88, -0.25]), `crossing ${cross}`);
  assert.deepEqual(blows("[blows.POSES[f'{s}haft'] == blows.POSES[f'{s}hilt'] for s in blows.STROKES]"), [true, true, true], 'a haft and a hilt on the same keys');
  assert.deepEqual(blows('blows.TWO_HANDS'), { haft: [0.28, 0.28], hilt: [0.0, 0.1] }, 'the haft slid up through the right fist, the hilt held just under it');
  // the side cut's swing round the right side keyed, not blended over the top
  const between = blows("blows.POSES['side1h'][3][0]");
  assert.ok(close(between.flat(), [-0.38, -0.45, 1.36, -0.75, -0.55, 0.20]), `the side cut's in-between ${between}`);
  const guard = blows("[blows.POSES[n][0][0] for n in ('over1h', 'side1h', 'thrust1h')]");
  assert.ok(guard.every((g) => close(g.flat(), [-0.22, -0.36, 1.06, 0.1, -0.62, 0.78])), 'every one-hand stroke from the same guard');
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

test('BL3: one hand\'s edge turns from the carried flat to lead its overhead and its side cut; the thrust keeps the flat', { skip }, () => {
  const [flat, overHit, overGuard, sideHit, thrustHit] = blows(`[list(blows.onehand.BLADE),
    list(blows.one_edge('over', 4, blows.POSES['over1h'][4][0][1])), list(blows.one_edge('over', 0, blows.POSES['over1h'][0][0][1])),
    list(blows.one_edge('side', 4, blows.POSES['side1h'][4][0][1])), list(blows.one_edge('thrust', 4, blows.POSES['thrust1h'][4][0][1]))]`);
  const unit = (/** @type {number[]} */ v) => v.map((x) => x / Math.hypot(...v));
  assert.ok(close(overGuard, unit(flat)), 'the guard: the carried flat');
  assert.deepEqual(thrustHit, flat, 'the thrust: the flat level');
  assert.ok(overHit[2] < -0.9, `the overhead's edge leads it down at the hit (${overHit})`);
  assert.ok(sideHit[0] > 0.5 && Math.abs(sideHit[2]) < 1e-6, `the side cut's edge leads it across to the left (${sideHit})`);
});
