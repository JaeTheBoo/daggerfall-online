// A transformed player drawn as the forge's own beast (src/player/eyeOfTheBeholder/eotbWere.js) where the studio wears
// it: the beast tables answered from the foe's archive and the forge's own moves beside it.
//
//   WERE1  moving: the lope from the foe's own records, a view each; running: the gallop on all fours, its six frames
//          by the clock; a claw swing: the swipe; standing: the breath
//   WERE2  the curse picks the beast: the werewolf's archive, the wereboar's
//   WERE3  the death, a beast the studio does not wear, or no curse: the mod's own sheets (null)
//   WERE4  the key is the picture's own address; its pixels stand at the forge's forty a metre
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { wereSprite, wereArtScale, isWereSpriteKey, wereSpriteUrl, WERE_ART_SCALE, WERE_RUN_FPS } from '../../src/player/eyeOfTheBeholder/eotbWere.js';
import { BEAST_MOVES, FORGE_MOVES, FORGE_MOVES_ARCHIVE } from '../../src/systems/studioArt/forgeMoves.js';

const all = () => true;
const wolf = { lycanthropyType: 1 };

test('WERE1: the lope, the gallop, the swipe and the breath', () => {
  const lope = wereSprite('MoveLycan', 2, 3, false, wolf, 0, all);
  assert.deepEqual([lope.archive, lope.record, lope.frame], [264, 2, 3]);
  const melee = wereSprite('MoveMeleeLycan', 4, 1, true, wolf, 0, all);
  assert.deepEqual([melee.archive, melee.record, melee.mirror], [264, 4, true]);
  const frames = [0, 1, 2, 3, 4, 5, 6].map((k) => wereSprite('MoveLycan', 1, 0, false, { ...wolf, lycanRun: true }, (k * 1000) / WERE_RUN_FPS + 1, all));
  assert.ok(frames.every((s) => s.archive === FORGE_MOVES_ARCHIVE + 264 && s.record === 41), 'its own archive, the run at the record the beast forge draws it');
  assert.deepEqual(frames.map((s) => s.frame), [0, 1, 2, 3, 4, 5, 0], 'six frames by the clock');
  const swipe = wereSprite('AttackMeleeLycan', 3, 2, false, wolf, 0, all);
  assert.deepEqual([swipe.archive, swipe.record, swipe.frame], [264, 8, 2]);
  const idle = wereSprite('IdleLycan', 0, 0, false, wolf, 0, all);
  assert.deepEqual([idle.archive, idle.record], [FORGE_MOVES_ARCHIVE + 264, 20]);
  const noRun = wereSprite('MoveLycan', 1, 2, false, { ...wolf, lycanRun: true }, 0, (a) => a === 264);
  assert.deepEqual([noRun.archive, noRun.record, noRun.frame], [264, 1, 2], 'no gallop drawn: the lope');
  assert.deepEqual(BEAST_MOVES, { warcry: 15, breathe: 20, run: 40 }, 'the beast forge\'s own numbers (beasts/specs/264.json)');
  assert.ok(FORGE_MOVES.run > BEAST_MOVES.run, 'a class look\'s run follows its attacks and strokes; a beast\'s stays');
});

test('WERE2: the curse picks the beast', () => {
  assert.equal(wereSprite('MoveLycan', 0, 0, false, { lycanthropyType: 2 }, 0, all).archive, 269);
  assert.equal(wereSprite('IdleLycan', 0, 0, false, { lycanthropyType: 2 }, 0, all).archive, FORGE_MOVES_ARCHIVE + 269);
});

test('WERE3: the death, an unworn beast or no curse keeps the mod\'s sheets', () => {
  assert.equal(wereSprite('DeathLycan', 0, 0, false, wolf, 0, all), null);
  assert.equal(wereSprite('MoveLycan', 0, 0, false, wolf, 0, () => false), null);
  assert.equal(wereSprite('MoveLycan', 0, 0, false, {}, 0, all), null);
});

test('WERE4: the key is its own address; the pixels stand at forty a metre', () => {
  const s = wereSprite('MoveLycan', 2, 1, false, wolf, 0, all);
  assert.ok(isWereSpriteKey(s.key));
  assert.equal(wereSpriteUrl(s.key, (p) => `/art/studio/${p}`), '/art/studio/forge/264/264_2-1.png');
  assert.ok(Math.abs(WERE_ART_SCALE - 0.029 / 0.025) < 1e-12);
  assert.equal(wereArtScale(264), WERE_ART_SCALE);
  assert.equal(wereArtScale(FORGE_MOVES_ARCHIVE + 269), WERE_ART_SCALE);
  assert.equal(wereArtScale(112380), 1, 'the mod\'s own sheets');
});
