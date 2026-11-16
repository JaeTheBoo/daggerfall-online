// A forged foe's own moves in play: it breathes standing, cries once when it first moves on its target (held still
// while it cries), runs while it pursues, parries a missed blow of the player's, and draws its class records wherever
// the studio draws none of its own moves or an attack, a hurt or a cast plays.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ownMoveFrame, playOwnMove, OWN_MOVES, foePursues } from '../../src/characters/enemy/foeOwnMoves.js';
import { MobileUnit } from '../../src/characters/mobile/mobileUnit.js';
import { MOBILE_TYPES as M } from '../../src/characters/mobile/mobileTypes.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { BEAST_MOVES, FORGE_MOVES, FORGE_MOVES_ARCHIVE } from '../../src/systems/studioArt/forgeMoves.js';
import { dressedArchive, foeRunLook, _resetDressed } from '../../src/systems/studioArt/forgeDressed.js';
import { forgeLayerPaths } from '../../src/systems/studioArt/forgeLayers.js';
import { BODY_MOVES } from '../../src/systems/studioArt/forgeBodyMoves.js';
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

test('OWN5: every second swing is the forge\'s own attack for the weapon held, laid over the class swing\'s timing', async () => {
  const { attackOfWeapon } = await import('../../src/characters/enemy/foeOwnMoves.js');
  assert.deepEqual(['sword', 'dagger_steel', 'axe', 'mace_iron', 'warhammer_ebony', 'battleaxe_steel', 'staff', 'bow', null]
    .map(attackOfWeapon), ['thrust', 'thrust', 'chop', 'chop', 'chop', 'swing2h', 'swing2h', null, null]);
  const GUARD = 399, own = FORGE_MOVES_ARCHIVE + GUARD;   // the guard's class look holds an axe
  const worn = ['breathe', 'chop'].map((m) => ({ archive: own, record: FORGE_MOVES[m] }));
  const tex = { ...TEX, recordCount: 40 };
  const f = { mobile: new MobileUnit(M.Knight, ENEMY_BASICS[M.Knight], () => 8, () => 0.99), batch: { archive: GUARD }, entity: {} };
  const swing = () => {
    f.mobile.state = 'idle';
    ownMoveFrame(f, CLASS_OUT, worn, 1000, () => tex);
    f.mobile.state = 'attack';
    f.mobile._attackFrames = [0, 1, -1, 2, 3, 4];
    const seen = [];
    for (let iter = 1; iter <= 6; iter++) {
      f.mobile._iter = iter;
      seen.push(ownMoveFrame(f, CLASS_OUT, worn, 1000, () => tex));
    }
    return seen;
  };
  assert.ok(swing().every((o) => o === CLASS_OUT), 'the first swing: the class attack');
  const second = swing();
  assert.ok(second.every((o) => o.record === FORGE_MOVES.chop), 'the second: the chop');
  assert.deepEqual(second.map((o) => o.frame), [0, 2, 2, 3, 4, 5], 'its frames follow the swing through, the strike as the blow lands');
  assert.equal(f.batch.archive, own);
  assert.ok(swing().every((o) => o === CLASS_OUT), 'the third: the class attack again');
  const bare = { ...f, mobile: new MobileUnit(M.Knight, ENEMY_BASICS[M.Knight], () => 8, () => 0.99), batch: { archive: GUARD } };
  f.mobile = bare.mobile;
  swing();
  assert.ok(swing().every((o) => o.record !== FORGE_MOVES.thrust), 'an axe never thrusts');
});

test('OWN5b: an own attack meets its target as the class swing\'s blow lands, and a swing of two blows stays the class\'s', async () => {
  const { ownAttackFrame, OWN_STRIKE, OWN_ATTACKS } = await import('../../src/characters/enemy/foeOwnMoves.js');
  // the step that takes the blow shows the frame after it (mobileUnit.js _stepFrame), so `iter` passes the mark
  const play = (seq) => {
    const out = [];
    for (let iter = 1; iter <= seq.length;) {
      out.push({ iter, struck: seq[iter - 1] === -1 });
      iter += seq[iter] === -1 ? 2 : 1;
    }
    return out;
  };
  for (const attack of /** @type {const} */ (['thrust', 'chop', 'swing2h'])) {
    for (const seq of [[0, 1, -1, 2, 3, 4, 5], [0, 1, 2, -1, 3, 4, 5], [0, 1, -1, 2, 3, 4], [0, 0, 1, -1, 2, 2, 1, 0]]) {
      const frames = play(seq).map(({ iter }) => ownAttackFrame(seq, iter, attack));
      const landed = seq.indexOf(-1) + 2;   // the iter after the step that took the blow
      assert.equal(ownAttackFrame(seq, landed, attack), OWN_STRIKE[attack], `${attack} ${seq}: the strike as the blow lands`);
      assert.equal(frames[0], 0, `${attack} ${seq}: from the ready`);
      assert.equal(frames.at(-1), OWN_ATTACKS[attack] - 1, `${attack} ${seq}: to the ready`);
      assert.ok(frames.every((f, i) => i === 0 || f >= frames[i - 1]), `${attack} ${seq}: never back (${frames})`);
    }
    assert.equal(ownAttackFrame([0, 1, -1, 2, 3, 4, -1, 5, 0], 1, attack), null, 'two blows: the class swing');
    assert.equal(ownAttackFrame([0, 1, 2, 3], 1, attack), null, 'no blow: the class swing');
    assert.equal(ownAttackFrame(null, 1, attack), null);
  }
  const GUARD = 399, own = FORGE_MOVES_ARCHIVE + GUARD;
  const worn = ['breathe', 'chop'].map((m) => ({ archive: own, record: FORGE_MOVES[m] }));
  const tex = { ...TEX, recordCount: 40 };
  const f = { mobile: new MobileUnit(M.Knight, ENEMY_BASICS[M.Knight], () => 8, () => 0.99), batch: { archive: GUARD }, entity: {} };
  for (let n = 0; n < 2; n++) {   // the second swing would be the chop, but it lands two blows
    f.mobile.state = 'idle';
    ownMoveFrame(f, CLASS_OUT, worn, 1000, () => tex);
    f.mobile.state = 'attack';
    f.mobile._attackFrames = [0, 1, -1, 2, 3, 4, -1, 5, 0];
    f.mobile._iter = 1;
    assert.equal(ownMoveFrame(f, CLASS_OUT, worn, 1000, () => tex), CLASS_OUT, `swing ${n + 1}: the class swing`);
  }
});

test('OWN6: a foe pursuing its target runs where the studio draws the run, round its four frames at the run\'s pace; walking up, or with no run drawn, its class records', () => {
  const RUN_TEX = { ...TEX, recordCount: FORGE_MOVES.run + 5 };
  const runTex = (a) => (a === OWN ? RUN_TEX : null);
  const f = foe();
  f.mobile.ownEngaged = true;   // its war cry given
  f.mobile.state = 'move';
  f.ai = { moving: true, giveUpTimer: 5 };
  const out = ownMoveFrame(f, CLASS_OUT, WORN, 1000, runTex);
  assert.equal(out.record, FORGE_MOVES.run);
  assert.equal(f.batch.archive, OWN, 'on the own archive');
  const step = 1000 / OWN_MOVES.run.fps;
  assert.deepEqual([0, 1, 2, 3, 4].map((i) => ownMoveFrame(f, CLASS_OUT, WORN, 1000 + i * step + 1, runTex).frame), [0, 1, 2, 3, 0], 'round its frames');
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, WORN, 1000, texOf), CLASS_OUT, 'its pictures hold no run: the walk');
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, WORN.filter((e) => e.record !== FORGE_MOVES.run), 1000, runTex), CLASS_OUT, 'the run undrawn: the walk');
  f.ai.giveUpTimer = 0;
  assert.deepEqual(ownMoveFrame(f, CLASS_OUT, WORN, 1000, runTex), CLASS_OUT, 'given up: it walks');
  f.ai = { moving: true, giveUpTimer: 5 };
  f.mobile.state = 'attack';
  assert.notEqual(ownMoveFrame(f, CLASS_OUT, WORN, 1000, runTex)?.record, FORGE_MOVES.run, 'a swing never runs');
  const fresh = foe();
  fresh.mobile.state = 'move';
  fresh.ai = { moving: true, giveUpTimer: 5 };
  assert.equal(ownMoveFrame(fresh, CLASS_OUT, WORN, 1000, runTex).record, FORGE_MOVES.warcry, 'its first move on its target the war cry, then the run');
  assert.equal(foePursues({ ai: { moving: false, giveUpTimer: 5 } }), false, 'standing');
  assert.equal(foePursues({}), false);
  assert.deepEqual(Object.entries(FORGE_MOVES).at(-1), ['run', 55], 'the run last in the own archive, past the strokes');
});

test('OWN6b: a were-creature pursuing gallops on all fours, round its own record\'s six frames', () => {
  const WOLF = 264, WOLF_OWN = FORGE_MOVES_ARCHIVE + WOLF;
  const worn = Object.values(BEAST_MOVES).map((record) => ({ archive: WOLF_OWN, record }));
  const tex = { ...TEX, recordCount: BEAST_MOVES.run + 5, getScale: () => ({ width: 0, height: 0 }),
    getFrameCount: (r) => (r >= BEAST_MOVES.run ? 6 : 4) };
  const f = { mobile: new MobileUnit(M.Werewolf, ENEMY_BASICS[M.Werewolf], () => 4, () => 0.99), batch: { archive: WOLF }, entity: {} };
  f.mobile.ownEngaged = true;
  f.mobile.state = 'move';
  f.ai = { moving: true, giveUpTimer: 5 };
  const step = 1000 / OWN_MOVES.run.fps;
  const seen = [0, 1, 2, 3, 4, 5, 6].map((i) => ownMoveFrame(f, CLASS_OUT, worn, 1000 + i * step + 1, (a) => (a === WOLF_OWN ? tex : null)));
  assert.equal(seen[0].record, BEAST_MOVES.run, 'its run where the beast forge numbers it, not where a class look\'s stands');
  assert.equal(f.batch.archive, WOLF_OWN, 'on its own archive');
  const first = seen[0].frame;   // the run keeps the world's clock: any frame may come first
  assert.deepEqual(seen.map((o) => o.frame), [0, 1, 2, 3, 4, 5, 6].map((i) => (first + i) % 6), 'all six frames, then round');
});

test('OWN7: a dressed foe pursuing runs where its look draws the run after its class moves; where a gun\'s reload stands there, it walks', () => {
  _resetDressed();
  const all = ['idle', ...BODY_MOVES];
  const cell = (frames) => ({ frames, cell: [2, 1], root: [0, 0] });
  const looks = { bodies: { male: { anims: { idle: cell(1), ...Object.fromEntries(BODY_MOVES.map((anim) => [anim, cell(4)])) },
    layers: { body: all, shirt: all, sword: all } } }, looks: { 482: { body: 'male', gear: ['shirt'], weapon: 'sword', records: [{ anim: 'idle', view: 0, frames: 1 }], own: [] } } };
  const listed = new Set(forgeLayerPaths(looks));
  const look = { base: 482, body: 'male', gear: ['shirt'], dyes: {}, weapon: 'sword', records: looks.looks[482].records,
    own: Array.from({ length: FORGE_MOVES.run }, () => ({ anim: 'idle', view: 0, frames: 1 })) };
  const strips = { listed, strip: async () => null };
  const runs = dressedArchive(foeRunLook(look, listed, looks), { strips, register: () => {}, looks });
  const reload = dressedArchive({ ...look, own: [...look.own, ...[0, 1, 2, 3, 4].map((view) => ({ anim: 'jump', view, frames: 4 }))] }, { strips, register: () => {}, looks });
  assert.ok(runs != null && reload != null && runs !== reload, 'two dressed looks');
  const RUN_TEX = { ...TEX, recordCount: FORGE_MOVES.run + 5 };
  const pursuing = (archive) => {
    const f = { ...foe(), batch: { archive } };
    Object.assign(f.mobile, { ownEngaged: true, state: 'move' });
    f.ai = { moving: true, giveUpTimer: 5 };
    return ownMoveFrame(f, CLASS_OUT, [], 1000, (a) => (a === archive + 1 ? RUN_TEX : null));
  };
  assert.equal(pursuing(runs).record, FORGE_MOVES.run, 'its run');
  assert.deepEqual(pursuing(reload), CLASS_OUT, 'another move at the run\'s record: the walk');
  _resetDressed();
});

test('OWN8: a foe whose look draws its hold\'s blows swings them every second blow, the strokes in turn, on the swing\'s own clock, all nine frames, the landing one on the blow; else the older attack', async () => {
  const { blowSwingFrame, swingShare, foeBlowOf } = await import('../../src/characters/enemy/foeOwnMoves.js');
  const { blowRecords } = await import('../../src/systems/studioArt/forgeMoves.js');
  _resetDressed();
  const blows = ['over1h', 'side1h', 'thrust1h'];
  const anims = ['idle', 'breathe', 'thrust', ...blows];
  const cell = (frames) => ({ frames, cell: [2, 1], root: [0, 0] });
  const looks = { bodies: { male: { anims: { idle: cell(1), breathe: cell(4), thrust: cell(6), ...Object.fromEntries(blows.map((b) => [b, cell(9)])) },
    layers: { body: anims, shirt: anims, sword: anims } } }, looks: { 482: { body: 'male', gear: ['shirt'], weapon: 'sword', records: [{ anim: 'idle', view: 0, frames: 1 }], own: [] } } };
  const own = blowRecords(Array.from({ length: FORGE_MOVES.run }, (_, i) => ({ anim: i < 25 ? 'breathe' : 'thrust', view: i % 5, frames: 4 })), '1h');
  const look = { base: 482, body: 'male', gear: ['shirt'], dyes: {}, weapon: 'sword', hold: '1h', records: looks.looks[482].records, own };
  const all = new Set(forgeLayerPaths(looks));
  const strips = (listed) => ({ listed, strip: async () => null });
  const drawn = dressedArchive(look, { strips: strips(all), register: () => {}, looks });
  const unlisted = new Set([...all].filter((p) => !p.includes('_side1h')));
  const standing = dressedArchive({ ...look, gear: [] }, { strips: strips(unlisted), register: () => {}, looks });
  assert.deepEqual(['over', 'side', 'thrust'].map((stroke) => foeBlowOf(drawn, stroke)), ['blowover', 'blowside', 'blowthrust'], 'its blows drawn');
  assert.deepEqual(['over', 'side'].map((stroke) => foeBlowOf(standing, stroke)), ['blowover', null], 'a blow not listed: the thrust stands in for that stroke alone');
  const tex = { ...TEX, recordCount: FORGE_MOVES.run };
  const seq = [0, 1, 2, -1, 3, 4, 5];
  const swing = (archive, swings = 2) => {
    const f = { mobile: new MobileUnit(M.Knight, ENEMY_BASICS[M.Knight], () => 8, () => 0.99), batch: { archive }, entity: {} };
    const out = [];
    for (let n = 0; n < swings; n++) {
      f.mobile.state = 'idle';
      ownMoveFrame(f, CLASS_OUT, [], 1000, () => tex);
      f.mobile.state = 'attack';
      f.mobile._attackFrames = seq;
      f.mobile._stepEvery = 0.1;
      const blow = [];
      for (let iter = 1; iter <= seq.length; iter += seq[iter] === -1 ? 2 : 1) {
        for (const share of [0, 0.5]) {
          Object.assign(f.mobile, { _iter: iter, _timer: share * 0.1 });
          blow.push(ownMoveFrame(f, CLASS_OUT, [], 1000, () => tex));
        }
      }
      out.push(blow);
    }
    return out;
  };
  const struck = swing(drawn, 6);
  assert.ok(struck[0].every((o) => o === CLASS_OUT), 'the first swing: the class\'s');
  assert.deepEqual([1, 3, 5].map((n) => struck[n][0].record), [FORGE_MOVES.blowover, FORGE_MOVES.blowside, FORGE_MOVES.blowthrust], 'every second: the overhead, the side cut, the thrust');
  assert.ok(struck[1].every((o) => o.record === FORGE_MOVES.blowover), 'the whole swing the one blow');
  assert.deepEqual(struck[1].map((o) => o.frame), [0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 7, 8], 'all nine in the swing\'s time, by its clock between steps');
  assert.equal(struck[1][6].frame, 4, 'the landing frame as the blow lands');
  assert.equal(swing(standing, 4)[3][0].record, FORGE_MOVES.thrust, 'its side cut not drawn: the older attack');
  assert.equal(blowSwingFrame(seq, 3, swingShare({ _underHold: true, _hold: true })), 3, 'a held swing stands on the frame before the landing one');
  assert.equal(swingShare({ _heldSwing: true, _struck: true, _hold: 'spent', _timer: 0.05, _stepEvery: 0.1 }), 0, 'its follow-through stands');
  assert.equal(blowSwingFrame([0, 1, -1, 2, -1, 3], 1, 0), null, 'two blows: the class swing');
  _resetDressed();
});
