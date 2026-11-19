// A forged strip's key must not move with what else its process built:
//
//   RK1  Blender gives a taken name `.001`, and the keys strip only a trailing suffix (rendercache.py `plain`), so an
//        object named after another object takes that name plain: a gauntlet is named by its hand's plain name
//   RK2  the stage checks each render: a frame whose drawn pixels are no brighter than the world alone lights them is
//        drawn again with the scene synced whole, and a frame that stays so is kept as its own
//
// Reads the forge's own sources: no game data.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const source = (name) => readFileSync(new URL(`../../../tools/sprite-forge/${name}`, import.meta.url), 'utf8');

test('RK1: a gauntlet is named by its hand\'s plain name, so a run that built another set first keys it the same', () => {
  const armour = source('armour.py');
  assert.match(armour, /hand = rendercache\.plain\(ob\.name\)/, 'the hand\'s name taken plain');
  assert.match(armour, /f'armour_gauntlets\.\{hand\}'/, 'the cover named by it');
  assert.match(armour, /f'armour_gauntlets\.\{hand\}\.plates'/, 'the plates named by it');
  assert.doesNotMatch(armour, /armour_gauntlets\.\{ob\.name\}/, 'no raw Blender name inside a gauntlet\'s name');
  assert.match(source('rendercache.py'), /_SUFFIX = re\.compile\(r'\(\\\.\\d\{3,\}\)\+\$'\)/, 'plain strips a trailing suffix');
});

test('RK2: a frame drawn with no lamp is drawn again with the scene synced whole, and a dark of its own is kept', () => {
  const stage = source('stage.py');
  assert.match(stage, /def unlit\(out\):[\s\S]*?return bool\(on\.any\(\)\) and int\(out\[\.\.\., :3\]\[on\]\.max\(\)\) <= WORLD_ONLY/,
    'unlit: alpha drawn, colour no brighter than the world alone');
  // a lost lamp left the bare body flat at the world's 19; the darkest lit strip reaches 33
  const worldOnly = Number(stage.match(/^WORLD_ONLY = (\d+)$/m)?.[1]);
  assert.ok(worldOnly >= 19 && worldOnly < 33, `the world's light, under the darkest lamp-lit strip: ${worldOnly}`);
  const guard = stage.slice(stage.indexOf('def render_rgba('), stage.indexOf('def _render_rgba('));
  assert.match(guard, /if unlit\(out\) and sc\.render\.use_persistent_data:/, 'only a kept scene is suspected');
  assert.match(guard, /sc\.render\.use_persistent_data = False\n\s+again = _render_rgba\(tmp_path\)/, 'drawn again synced whole');
  assert.match(guard, /if not unlit\(again\):[\s\S]*?return again/, 'the lit frame kept, the scene left unkept');
  assert.match(guard, /sc\.render\.use_persistent_data = True/, 'a frame black of its own keeps the scene kept');
});

