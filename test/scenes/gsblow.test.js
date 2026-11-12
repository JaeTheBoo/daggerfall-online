// On a foe the game server rolls, the page's swing rolls nothing and plays no hit of its own: it reaches the foe,
// sends the blow with a number, and plays the hit or the miss when the server's verdict comes (scenes/gsBlowHost.js).
// The page had rolled the blow itself and played blood and a cry for it, while the server rolled again: a hit could
// show on a foe whose health never moved.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { servedSwings, servedSwingHeld, sendServedSwing, landServedBlow, _resetServedSwings, SERVED_SWING_KEPT_MS } from '../../src/scenes/gsBlowHost.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';
import { PlayerWeapon } from '../../src/combat/playerWeapon.js';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { audio } from '../../src/systems/audio.js';
import { SOUND, ENEMY_HIT_VOLUME } from '../../src/systems/soundClips.js';
import { setPlayerAttackHook } from '../../src/combat/formulas.js';

/** Whether `clip` is one of a weapon's five hit sounds. */
const isHitSound = (clip) => clip >= SOUND.Hit1 && clip < SOUND.Hit1 + 5;

const SABER = { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' };
/** A layout foe of the room, at place `i` of `foes`. */
const foeAt = (x) => ({ mobileType: 0, entity: { health: 20, maxHealth: 20 }, ai: { feet: [x, 0, 0], height: 1.8 } });
/** A weapon whose swing reaches `reach`, rolling `rolled` for each foe it is left to roll. */
function weaponOver(reach, rolled = 5) {
  const results = [];
  return {
    strikingWeapon: { ...SABER, poisonType: 130 },
    machine: { state: 2 },
    results,
    onAttackResult: (r) => results.push(r),
    resolveHit(live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) {
      return reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: rolled }));
    },
  };
}
/** The sounds, the blood and the harm a verdict plays, kept. */
function stage(t) {
  const played = [];
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = (clip, at, volume) => played.push(['3d', clip, at, volume]);
  audio.playOneShot = (clip, volume) => played.push(['one', clip, volume]);
  t.after(() => Object.assign(audio, was));
  const blood = [];
  const harm = [];
  const numbers = [];
  setPlayerAttackHook((r) => numbers.push([r.hit, r.damage]));
  t.after(() => setPlayerAttackHook(null));
  _resetServedSwings();
  return { played, blood, harm, numbers, hitEffects: { showBloodSplash: (...args) => blood.push(args) }, hurt: (n) => harm.push(n) };
}
const isRoomFoe = (foes) => (f) => foes.indexOf(f) >= 0;
const swing = (weapon, foes, from, s, now, own = isRoomFoe(foes)) => [...servedSwings(weapon, [foes, null, null, Math.random, null, null, null], from, own, foes, [0, 0, 1], s.hitEffects, s.hurt, 10, now)];

test('gs blow: a swing at a foe the server rolls rolls nothing and waits; its hit sounds, bleeds and flashes at the verdict, and its miss sounds there', (t) => {
  const s = stage(t);
  const foes = [foeAt(1), foeAt(2)];
  const weapon = weaponOver(foes);
  const hits = swing(weapon, foes, GS_FOE_OWNER, s, 1000);
  assert.deepEqual(hits.map((h) => [foes.indexOf(h.foe), h.damage, h.served]), [[0, 0, true], [1, 0, true]], 'each reached, none rolled');
  assert.deepEqual([servedSwingHeld(foes[0]), servedSwingHeld(foes[1]), servedSwingHeld(foeAt(3))], [true, true, false]);
  assert.deepEqual([s.played, s.blood], [[], []], 'nothing played at the swing');
  // the blows go up numbered, each by its own foe
  const sent = [];
  const send = (frame) => sent.push(frame) > 0;
  assert.equal(sendServedSwing({ t: 'hit', i: 1, kind: 'melee' }, send), true);
  assert.equal(sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send), true);
  assert.deepEqual(sent, [{ t: 'hit', i: 1, kind: 'melee', q: 1 }, { t: 'hit', i: 0, kind: 'melee', q: 2 }]);
  assert.equal(sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send), true);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 0, kind: 'melee' }, 'a blow no swing waits for goes with no number');
  // the verdicts: a hit on the second foe, a miss on the first
  assert.equal(landServedBlow({ i: 1, d: 6, no: false, pz: false, q: 1 }, 1050), true);
  assert.deepEqual(s.played.map((p) => [p[0], isHitSound(p[1]), p[2], p[3]]), [['3d', true, foes[1].ai.feet, ENEMY_HIT_VOLUME]], 'one of the weapon\'s hit sounds, at the foe');
  assert.equal(s.blood.length, 1, 'and its blood');
  assert.ok(Math.abs(foes[1]._ecvHit - 10.05) < 1e-9, 'a concealed foe flashes at the foe pass\'s clock, moved on by the wait');
  assert.deepEqual(weapon.results, [{ foe: foes[1], damage: 6 }], 'the weapon hears what the blow did');
  assert.equal(weapon.strikingWeapon.poisonType, 130, 'a dose the server did not spend stays on the blade');
  assert.deepEqual(s.numbers, [[true, 6]], 'the HUD\'s number is the server\'s');
  s.played.length = 0;
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: 2 }, 1060), true);
  assert.deepEqual(s.played.map((p) => [p[0], isHitSound(p[1])]), [['one', false]], 'a miss sounds once, as the swing\'s own sound and no hit');
  assert.equal(s.blood.length, 1, 'with no blood');
  assert.deepEqual(s.numbers.at(-1), [false, 0], 'and the HUD says a miss');
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: 2 }, 1070), false, 'a verdict is played once');
  assert.equal(landServedBlow({ i: 0, d: 3, no: false, pz: false, q: null }, 1070), false, 'and one that names no swing plays nothing');
});

test('gs blow: a refused blow plays as a miss, a dose the server spent comes off the blade, a frame the socket refused keeps its swing for the next try, and a swing unanswered is forgotten', (t) => {
  const s = stage(t);
  const foes = [foeAt(1)];
  const weapon = weaponOver(foes);
  swing(weapon, foes, GS_FOE_OWNER, s, 0);
  let up = false;
  const sent = [];
  const send = (frame) => up && sent.push(frame) > 0;
  assert.equal(sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send), false, 'the socket is down');
  up = true;
  assert.equal(sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send), true);
  assert.deepEqual(sent, [{ t: 'hit', i: 0, kind: 'melee', q: 1 }], 'the next try carries the swing\'s number');
  assert.equal(landServedBlow({ i: 0, d: 0, no: true, pz: false, q: 1 }, 40), true);
  assert.deepEqual([s.played.length, s.blood.length], [1, 0], 'refused: the miss\'s sound');
  swing(weapon, foes, GS_FOE_OWNER, s, 100);
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
  landServedBlow({ i: 0, d: 4, no: false, pz: true, q: 2 }, 140);
  assert.equal(weapon.strikingWeapon.poisonType, -1, 'the dose is spent on the page\'s blade when the server says so');
  // a rest encounter's foe is named by the room's number for it
  const enc = Object.assign(foeAt(1), { _encId: 4 });
  swing(weaponOver([enc]), [enc], GS_FOE_OWNER, s, 200);
  sendServedSwing({ t: 'hit', i: 4, kind: 'melee', xs: 1 }, send);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 4, kind: 'melee', xs: 1, q: 3 });
  // an unanswered swing is let go
  swing(weapon, foes, GS_FOE_OWNER, s, 1000);
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
  assert.equal(landServedBlow({ i: 0, d: 5, no: false, pz: false, q: 4 }, 1000 + SERVED_SWING_KEPT_MS), false, 'too late: forgotten');
});

test('gs blow: a foe this page rolls is left to the weapon - no server stream, another player\'s foe, or one the room does not share', (t) => {
  const s = stage(t);
  const foes = [foeAt(1), Object.assign(foeAt(2), { _ownFrom: 'peer0001' })];
  const loose = foeAt(3);
  const weapon = weaponOver([...foes, loose]);
  for (const from of [null, 'relay0002']) {
    const hits = swing(weapon, foes, from, s, 0);
    assert.deepEqual(hits.map((h) => h.damage), [5, 5], `${from}: rolled here`);
    assert.equal(servedSwingHeld(foes[0]), false);
  }
  const all = [...foes, loose];
  const hits = swing(weapon, all, GS_FOE_OWNER, s, 0, (f) => f !== loose);
  assert.deepEqual(hits.map((h) => [h.damage, !!h.served]), [[0, true], [5, false], [5, false]], 'the room\'s own alone waits for the server');
});

test('gs blow: the real weapon reaches a served foe without a roll, a backstab read or a dose', () => {
  const pw = new PlayerWeapon({ weapon: SABER, liveSpeed: 50 });
  const never = () => {
    throw new Error('rolled');
  };
  const foes = [foeAt(1), foeAt(2)];
  const hits = pw.resolveHit(foes, null, () => ({ dist: 1, inView: true, losClear: true }), never, never, never, never, { served: () => true });
  assert.deepEqual(hits.map((h) => [foes.indexOf(h.foe), h.damage, h.served]), [[0, 0, true], [1, 0, true]]);
});

test('gs blow, the foes host: a melee blow goes up through the swings\' door and a blow frame lands only while the server runs the foes in a dungeon', (t) => {
  const s = stage(t);
  const foes = [foeAt(1)];
  const modes = { mode: 'dungeon', dungeonCtx: { foes }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const session = { sendHit: () => true };
  const sent = [];
  const host = createGsFoesHost(() => session, modes, { send: (f) => sent.push(f) > 0, log: () => {} });
  host.route(session);
  host.welcome(true);
  swing(weaponOver(foes), foes, GS_FOE_OWNER, s, 0);
  assert.equal(session.sendHit({ i: 0, dmg: 0, kind: 'melee' }), true);
  assert.deepEqual(sent, [{ t: 'hit', i: 0, kind: 'melee', q: 1 }]);
  assert.equal(host.blow({ t: 'blow', i: 0, d: -1, q: 1 }), false, 'a malformed frame');
  modes.mode = 'exterior';
  assert.equal(host.blow({ t: 'blow', i: 0, d: 2, q: 1 }), false, 'out of the dungeon');
  modes.mode = 'dungeon';
  assert.equal(host.blow({ t: 'blow', i: 0, d: 2, q: 1 }), true);
  assert.equal(s.blood.length, 1);
  host.stop();
  assert.equal(host.blow({ t: 'blow', i: 0, d: 2, q: 1 }), false, 'stopped');
});
