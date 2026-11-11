// A forged foe's own moves in play: it breathes standing, cries once when it first moves on its target (held still
// while it cries), parries a missed blow of the player's, and draws its class records wherever the studio draws none
// of its own moves or an attack, a hurt or a cast plays.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ownMoveFrame, playOwnMove, OWN_MOVES } from '../../src/characters/enemy/foeOwnMoves.js';
import { MobileUnit } from '../../src/characters/mobile/mobileUnit.js';
import { MOBILE_TYPES as M } from '../../src/characters/mobile/mobileTypes.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { FORGE_MOVES, FORGE_MOVES_ARCHIVE } from '../../src/systems/studioArt/forgeMoves.js';
import { registerAttackResolutionListener } from '../../src/combat/formulas.js';

const CLASS = 488, OWN = FORGE_MOVES_ARCHIVE + CLASS;
/** The studio's pictures: every own move's front view of 488. */
const WORN = Object.values(FORGE_MOVES).map((record) => ({ archive: OWN, record }));
const TEX = { recordCount: 25, getSize: () => ({ width: 60, height: 90 }), getScale: () => ({ width: -70, height: -70 }) };
const texOf = (a) => (a === OWN ? TEX : null);
const foe = () => ({ mobile: new MobileUnit(M.Knight, ENEMY_BASICS[M.Knight], () => 8, () => 0.99), batch: { archive: CLASS }, entity: {} });
const CLASS_OUT = { record: 3, frame: 0, flip: false };

test('OWN1: a forged foe standing breathes, its frames on the own archive; its class records anywhere it draws none', () => {
  const f = foe();
  const out = ownMoveFrame(f, CLASS_OUT, WORN, 1000, texOf);
  assert.equal(f.batch.archive, OWN);
  assert.equal(out.record, FORGE_MOVES.breathe);
  assert.equal(out.tex, TEX, 'sized by its own pictures');
  const frames = new Set([0, 1, 2, 3].map((i) => ownMoveFrame(f, CLASS_OUT, WORN, 1000 + (i * 1000) / OWN_MOVES.breathe.fps, texOf).frame));
  assert.equal(frames.size, OWN_MOVES.breathe.frames, 'the breath runs round its frames');
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, [], 1000, texOf), CLASS_OUT, 'no own moves drawn: the class records');
  assert.equal(f.batch.archive, CLASS, 'and the class archive back');
  assert.deepEqual(ownMoveFrame(foe(), CLASS_OUT, WORN, 1000, () => null), CLASS_OUT, 'not loaded yet: the class records');
  f.mobile.state = 'attack';
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, WORN, 1000, texOf), CLASS_OUT, 'a swing draws itself');
  assert.equal(f.batch.archive, CLASS);
});

test('OWN2: the first move on its target is a war cry, held still while it plays; once only', () => {
  const f = foe();
  f.mobile.state = 'move';
  const out = ownMoveFrame(f, CLASS_OUT, WORN, 5000, texOf);
  assert.equal(out.record, FORGE_MOVES.warcry);
  assert.equal(f.mobile.ownHolding(5100), true);
  f.mobile.ownHoldUntil = globalThis.performance.now() + 10_000;
  assert.equal(f.mobile.isPlayingOneShot() && f.mobile.oneShotPauseActionsWhilePlaying(), true, 'the motor and the attack wait');
  const end = 5000 + (OWN_MOVES.warcry.frames / OWN_MOVES.warcry.fps) * 1000;
  assert.equal(ownMoveFrame(f, CLASS_OUT, WORN, end - 1, texOf).frame, OWN_MOVES.warcry.frames - 1);
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, WORN, end + 1, texOf), CLASS_OUT, 'cried: it moves as its class records do');
  f.mobile.ownHoldUntil = 0;
  assert.equal(f.mobile.isPlayingOneShot(), false);
  f.mobile.state = 'idle';
  ownMoveFrame(f, CLASS_OUT, WORN, end + 2, texOf);
  f.mobile.state = 'move';
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, WORN, end + 3, texOf), CLASS_OUT, 'never a second cry');
});

test('OWN3: a missed blow of the player\'s at a drawn foe is parried; a hit, another\'s miss or a swing in flight is not', async () => {
  const f = foe();
  ownMoveFrame(f, CLASS_OUT, WORN, 1000, texOf);   // drawn: its entity known
  const { _resolutionListenerOf } = await import('../../src/combat/formulas.js').then((m) => ({ _resolutionListenerOf: m.attackResolutionListener }));
  const tell = _resolutionListenerOf?.('foeOwnMoves');
  assert.equal(typeof tell, 'function', 'the parry listens to every resolution');
  tell({ hit: true, attacker: { isPlayer: true }, target: f.entity });
  assert.equal(f.mobile.ownMove ?? null, null, 'a hit: no parry');
  tell({ hit: false, attacker: { isPlayer: false }, target: f.entity });
  assert.equal(f.mobile.ownMove ?? null, null, 'a foe\'s miss: none');
  tell({ hit: false, attacker: { isPlayer: true }, target: f.entity });
  assert.equal(f.mobile.ownMove?.move, 'parry');
  const now = f.mobile.ownMove.at;
  assert.equal(ownMoveFrame(f, CLASS_OUT, WORN, now + 1, texOf).record, FORGE_MOVES.parry);
  f.mobile.ownMove = null;
  f.mobile.state = 'attack';
  tell({ hit: false, attacker: { isPlayer: true }, target: f.entity });
  assert.equal(f.mobile.ownMove ?? null, null, 'mid-swing: no parry');
  playOwnMove(f.mobile, 'parry', 1);
  assert.equal(f.mobile.ownHoldUntil, 0, 'a parry never holds the foe');
  registerAttackResolutionListener('test-noop', null);
});

test('OWN4: the street\'s and the dungeon\'s foes draw their frames through it, sized by what they draw', () => {
  const ext = readFileSync(new URL('../../src/scenes/exteriorFoes.js', import.meta.url), 'utf8');
  assert.match(ext, /const o = ownMoveFrame\(f, f\._mout, studioPaints\(\)\);/);
  assert.match(ext, /mobileBillboardSize\(o\.tex \?\? f\.tex, o\.record\)/);
  const dun = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.match(dun, /const out = ownMoveFrame\(f, f\._mout, studioPaints\(\)\);/);
  assert.match(dun, /mobileBillboardSize\(out\.tex \?\? f\.mobileTex, out\.record\)/);
  assert.match(dun, /f\.mobileArchive === 475 && !out\.tex &&/, 'a cast\'s grown records never grow an own move');
});
