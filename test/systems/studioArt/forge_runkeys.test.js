// A forged strip's key must not move with what else its process built:
//
//   RK1  Blender gives a taken name `.001`, and the keys strip only a trailing suffix (rendercache.py `plain`), so an
//        object named after another object takes that name plain: a gauntlet is named by its hand's plain name
//   RK2  the stage checks each render: a frame whose drawn pixels are all black is drawn again with the scene synced
//        whole, and a run stops rather than keep a frame that stays black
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
