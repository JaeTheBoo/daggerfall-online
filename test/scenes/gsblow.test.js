// On a foe the game server rolls, the page's swing rolls nothing and plays no hit of its own: it reaches the foe,
// sends the blow with a number, and plays the hit or the miss when the server's verdict comes (scenes/gsBlowHost.js).
// The page had rolled the blow itself and played blood and a cry for it, while the server rolled again: a hit could
// show on a foe whose health never moved.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { servedSwings, servedSwingHeld, sendServedSwing, sendServedShot, servedShaftHit, landServedBlow, _resetServedSwings, SERVED_SWING_KEPT_MS, SERVED_SHOTS_KEPT } from '../../src/scenes/gsBlowHost.js';
import { createGsFoesHost, serverOwnsFoe } from '../../src/scenes/gsFoesHost.js';
import { PlayerWeapon } from '../../src/combat/playerWeapon.js';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { audio } from '../../src/systems/audio.js';
import { SOUND, ENEMY_HIT_VOLUME } from '../../src/systems/soundClips.js';
import { setPlayerAttackHook, successfulBackstabText } from '../../src/combat/formulas.js';
import { numberFor } from '../../src/ui/hitNumbers.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { midScreenText } from '../../src/ui/midScreenText.js';
import { GS_BLOW_REFUSED_TEXT } from '../../src/systems/gsWords.js';
import { backstabSkillOf } from '../../src/scenes/hostCombat.js';
import { SKILLS } from '../../src/systems/skills.js';
import { challengeTier } from '../../src/systems/skillSoftcap.js';
import { playerEntity } from './ledPoolRig.mjs';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';

/** Whether `clip` is one of a weapon's five hit sounds. */
const isHitSound = (clip) => clip >= SOUND.Hit1 && clip < SOUND.Hit1 + 5;

const SABER = { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' };
/** The saber as a melee hit names the piece its swing struck with (gsWire.js hitHand). */
const W = [120, 0];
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
  assert.deepEqual(sent, [{ t: 'hit', i: 1, kind: 'melee', w: W, q: 1 }, { t: 'hit', i: 0, kind: 'melee', w: W, q: 2 }]);
  assert.equal(sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send), true);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 0, kind: 'melee' }, 'a blow no swing waits for goes with no number');
  // the verdicts: a hit on the second foe, a miss on the first
  assert.equal(landServedBlow({ i: 1, d: 6, no: false, pz: false, q: 1 }, [], 1050), true);
  assert.deepEqual(s.played.map((p) => [p[0], isHitSound(p[1]), p[2], p[3]]), [['3d', true, foes[1].ai.feet, ENEMY_HIT_VOLUME]], 'one of the weapon\'s hit sounds, at the foe');
  assert.equal(s.blood.length, 1, 'and its blood');
  assert.ok(Math.abs(foes[1]._ecvHit - 10.05) < 1e-9, 'a concealed foe flashes at the foe pass\'s clock, moved on by the wait');
  assert.deepEqual(weapon.results, [{ foe: foes[1], damage: 6 }], 'the weapon hears what the blow did');
  assert.equal(weapon.strikingWeapon.poisonType, 130, 'a dose the server did not spend stays on the blade');
  assert.deepEqual(s.numbers, [[true, 6]], 'the HUD\'s number is the server\'s');
  s.played.length = 0;
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: 2 }, [], 1060), true);
  assert.deepEqual(s.played.map((p) => [p[0], isHitSound(p[1])]), [['one', false]], 'a miss sounds once, as the swing\'s own sound and no hit');
  assert.equal(s.blood.length, 1, 'with no blood');
  assert.deepEqual(s.numbers.at(-1), [false, 0], 'and the HUD says a miss');
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: 2 }, [], 1070), false, 'a verdict is played once');
  assert.equal(landServedBlow({ i: 0, d: 3, no: false, pz: false, q: null }, [], 1070), false, 'and one that names no swing plays nothing');
});

test('gs blow: a blow the server refused plays neither a hit nor a miss, and the first of each run of them is said', (t) => {
  const s = stage(t);
  const foes = [foeAt(1)];
  const weapon = weaponOver(foes);
  const send = () => true;
  /** A swing that reaches the foe, and the server's verdict on it. */
  const judged = (q, verdict, now) => {
    swing(weapon, foes, GS_FOE_OWNER, s, now);
    sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
    midScreenText.text = '';
    return landServedBlow({ i: 0, pz: false, q, ...verdict }, [], now + 40);
  };
  assert.equal(judged(1, { d: 0, no: true }, 0), true);
  assert.deepEqual([s.played.length, s.blood.length, weapon.results.length, s.numbers.length], [0, 0, 0, 0], 'no sound, no blood, no recoil, no number');
  assert.equal(midScreenText.text, GS_BLOW_REFUSED_TEXT, 'the player is told the blow did not count');
  judged(2, { d: 0, no: true }, 100);
  assert.deepEqual([midScreenText.text, s.played.length], ['', 0], 'the next of the run says nothing more');
  // a blow the server judged, a miss: its sound plays, and the run is over
  judged(3, { d: 0, no: false }, 200);
  assert.deepEqual([midScreenText.text, s.played.length, s.numbers.length], ['', 1, 1]);
  judged(4, { d: 0, no: true }, 300);
  assert.equal(midScreenText.text, GS_BLOW_REFUSED_TEXT, 'a new run is said again');
  assert.ok(GS_BLOW_REFUSED_TEXT.split(/\s+/).length <= 25);
});

test('gs blow: the critical strike and the backstab a verdict names show on the hit numbers, and a backstab is said on the HUD line, for a swing and a shaft', (t) => {
  const s = stage(t);
  const shown = [];
  setPlayerAttackHook((r) => shown.push(numberFor(r)));
  const lines = [];
  t.after(registerPresenter({ hudText: (line) => lines.push(line) > 0 }));
  const foes = [foeAt(1)];
  const weapon = weaponOver(foes);
  const judged = (q, verdict, now) => {
    swing(weapon, foes, GS_FOE_OWNER, s, now);
    sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, () => true);
    return landServedBlow({ i: 0, no: false, pz: false, q, ...verdict }, [], now + 40);
  };
  assert.equal(judged(1, { d: 6, cr: true }, 0), true);
  assert.equal(judged(2, { d: 18, bs: true }, 100), true);
  assert.equal(judged(3, { d: 5 }, 200), true);
  assert.deepEqual(shown, [
    { kind: 'crit', text: '6', tag: null },
    { kind: 'backstab', text: '18', tag: 'Backstab' },
    { kind: 'hit', text: '5', tag: null },
  ], 'gold for a critical strike, gold and tagged for a backstab, white for a plain hit');
  assert.deepEqual(lines, [successfulBackstabText()], 'the backstab alone is said');
  const bow = { name: 'Long Bow', templateIndex: 130, material: 0, group: 'Weapons' };
  sendServedShot({ weapon: bow }, { t: 'shot', n: 5 }, () => true, 300);
  assert.equal(landServedBlow({ i: 0, d: 9, no: false, pz: false, q: null, sh: 5, cr: true, bs: true }, foes, 310), true);
  assert.deepEqual([shown.at(-1), lines.length], [{ kind: 'backstab', text: '9', tag: 'Backstab' }, 2], 'a shaft\'s, the same');
});

test('gs blow: what a verdict\'s strike spells took shows on the hit numbers before the blow\'s own, for a hit, a miss and a shaft', (t) => {
  const s = stage(t);
  const foes = [foeAt(1)];
  const weapon = weaponOver(foes);
  const judged = (q, verdict, now) => {
    swing(weapon, foes, GS_FOE_OWNER, s, now);
    sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, () => true);
    return landServedBlow({ i: 0, no: false, pz: false, q, ...verdict }, [], now + 40);
  };
  assert.equal(judged(1, { d: 4, ss: [1, 12.6] }, 0), true);
  assert.deepEqual(s.numbers, [[true, 1], [true, 13], [true, 4]], 'each spell\'s number in the order it landed, rounded as the page\'s own strike shows it, then the blow\'s');
  assert.equal(judged(2, { d: 0, ss: [3] }, 100), true);
  assert.deepEqual(s.numbers.slice(3), [[true, 3], [false, 0]], 'a spell that landed shows its number on a blow that took nothing');
  const bow = { name: 'Long Bow', templateIndex: 130, material: 0, group: 'Weapons' };
  sendServedShot({ weapon: bow }, { t: 'shot', n: 5 }, () => true, 300);
  assert.equal(landServedBlow({ i: 0, d: 9, no: false, pz: false, q: null, sh: 5, ss: [2] }, foes, 310), true);
  assert.deepEqual(s.numbers.slice(5), [[true, 2], [true, 9]], 'a shaft\'s, the same');
  assert.equal(judged(3, { d: 5 }, 400), true);
  assert.deepEqual(s.numbers.slice(7), [[true, 5]], 'a verdict with no strike spell shows the blow alone');
});

test('gs blow: a dose the server spent comes off the blade, a frame the socket refused keeps its swing for the next try, and a swing unanswered is forgotten', (t) => {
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
  assert.deepEqual(sent, [{ t: 'hit', i: 0, kind: 'melee', w: W, q: 1 }], 'the next try carries the swing\'s number');
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: 1 }, [], 40), true);
  assert.deepEqual([s.played.length, s.blood.length], [1, 0], 'a miss: the miss\'s sound');
  swing(weapon, foes, GS_FOE_OWNER, s, 100);
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
  landServedBlow({ i: 0, d: 4, no: false, pz: true, q: 2 }, [], 140);
  assert.equal(weapon.strikingWeapon.poisonType, -1, 'the dose is spent on the page\'s blade when the server says so');
  // a rest encounter's foe is named by the room's number for it
  const enc = Object.assign(foeAt(1), { _encId: 4 });
  swing(weaponOver([enc]), [enc], GS_FOE_OWNER, s, 200);
  sendServedSwing({ t: 'hit', i: 4, kind: 'melee', xs: 1 }, send);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 4, kind: 'melee', xs: 1, w: W, q: 3 });
  // an unanswered swing is let go
  swing(weapon, foes, GS_FOE_OWNER, s, 1000);
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
  assert.equal(landServedBlow({ i: 0, d: 5, no: false, pz: false, q: 4 }, [], 1000 + SERVED_SWING_KEPT_MS), false, 'too late: forgotten');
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

test('gs blow: the real weapon reaches a served foe without a roll or a dose, and still reads its back and notes the foe', () => {
  const pw = new PlayerWeapon({ weapon: SABER, liveSpeed: 50 });
  const never = () => {
    throw new Error('rolled');
  };
  const tough = Object.assign(foeAt(2), { entity: { health: 20, maxHealth: 20, level: 30 } });
  const foes = [foeAt(1), tough];
  const backsRead = [];
  const readBack = (foe) => {
    backsRead.push(foes.indexOf(foe));
    return 0;
  };
  const player = { isPlayer: true };
  const hits = pw.resolveHit(foes, player, () => ({ dist: 1, inView: true, losClear: true }), never, readBack, never, never, { served: () => true });
  assert.deepEqual(hits.map((h) => [foes.indexOf(h.foe), h.damage, h.served]), [[0, 0, true], [1, 0, true]]);
  assert.deepEqual(backsRead, [0, 1], 'each back is read, for the Backstabbing its read counts');
  assert.equal(player._skillChallenge?.tier, challengeTier(tough.entity), 'the foe struck is the fight\'s, for the uses past 100');
});

test('gs blow: a swing from behind at a served foe counts Backstabbing as the page\'s own roll counts it', () => {
  const pw = new PlayerWeapon({ weapon: SABER, liveSpeed: 50 });
  const never = () => {
    throw new Error('rolled');
  };
  const player = playerEntity();
  const foes = [foeAt(1), foeAt(2)];
  const fromBehind = (foe) => backstabSkillOf(player, true, foe);
  pw.resolveHit(foes, player, () => ({ dist: 1, inView: true, losClear: true }), never, fromBehind, never, never, { served: () => true });
  assert.equal(player.skillUses[SKILLS.Backstabbing], 2);
  const fromFront = (foe) => backstabSkillOf(player, false, foe);
  pw.resolveHit(foes, player, () => ({ dist: 1, inView: true, losClear: true }), never, fromFront, never, never, { served: () => true });
  assert.equal(player.skillUses[SKILLS.Backstabbing], 2, 'a foe that faces me counts none');
});

test('gs blow: while the home holds every skill slot, a served swing from behind leaves Backstabbing to the server\'s count', () => {
  const pw = new PlayerWeapon({ weapon: SABER, liveSpeed: 50 });
  const never = () => {
    throw new Error('rolled');
  };
  const player = playerEntity();
  setPracticeHome(true);
  holdAllSkills(true);
  try {
    pw.resolveHit([foeAt(1)], player, () => ({ dist: 1, inView: true, losClear: true }), never, (foe) => backstabSkillOf(player, true, foe), never, never, { served: () => true });
    assert.equal(player.skillUses[SKILLS.Backstabbing], 0, 'the home saves the server\'s count, so the page counts none');
  } finally {
    holdAllSkills(false);
    setPracticeHome(false);
  }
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
  // the host reads the real clock, and a swing it dates to the start is dropped once the run is five seconds old
  swing(weaponOver(foes), foes, GS_FOE_OWNER, s, performance.now());
  assert.equal(session.sendHit({ i: 0, dmg: 0, kind: 'melee' }), true);
  assert.deepEqual(sent, [{ t: 'hit', i: 0, kind: 'melee', w: W, q: 1 }]);
  assert.equal(host.blow({ t: 'blow', i: 0, d: -1, q: 1 }), false, 'a malformed frame');
  modes.mode = 'exterior';
  assert.equal(host.blow({ t: 'blow', i: 0, d: 2, q: 1 }), false, 'out of the dungeon');
  modes.mode = 'dungeon';
  assert.equal(host.blow({ t: 'blow', i: 0, d: 2, q: 1 }), true);
  assert.equal(s.blood.length, 1);
  host.stop();
  assert.equal(host.blow({ t: 'blow', i: 0, d: 2, q: 1 }), false, 'stopped');
});

test('gs blow: this player\'s own shaft lands nothing on a foe the server rolls, and the server\'s shaft plays its hit on the foe it names, with the bow that loosed it', (t) => {
  const s = stage(t);
  const foes = [foeAt(1), foeAt(2), Object.assign(foeAt(3), { _surI: 40 }), Object.assign(foeAt(4), { _encId: 2 })];
  const bow = { name: 'Long Bow', templateIndex: 130, material: 0, group: 'Weapons' };
  const sent = [];
  const send = (frame) => sent.push(frame) > 0;
  assert.equal(sendServedShot({ weapon: bow }, { t: 'shot', n: 5 }, send, 0), true);
  assert.deepEqual(sent, [{ t: 'shot', n: 5 }], 'the frame goes as it is');
  // the page's arrow meets the foe: no roll, no number, no blood - the foe is told it was struck at
  const told = [];
  const never = () => {
    throw new Error('rolled');
  };
  assert.equal(servedShaftHit({ weapon: bow }, foes[1], { playerEntity: null, hitEffects: s.hitEffects, dealDamage: never, onInflictPoison: never, onAttackFromPlayer: (f, landed) => told.push([foes.indexOf(f), landed]) }), 0);
  assert.deepEqual([told, s.played, s.blood, s.numbers], [[[1, 0]], [], [], []]);
  assert.equal(servedShaftHit({ weapon: bow }, { ...foes[0], dead: true }, { onAttackFromPlayer: never }), 0, 'a body takes no shaft');
  // what the page's own roll would count: Backstabbing from behind, and the foe noted for the uses past 100
  const player = playerEntity();
  const archer = Object.assign(foeAt(0), { entity: { health: 20, maxHealth: 20, level: 30 } });
  archer.ai.yaw = 0;
  servedShaftHit({ weapon: bow }, archer, { playerEntity: player, playerFeet: [0, 0, 5], hitEffects: s.hitEffects });
  assert.deepEqual([player.skillUses[SKILLS.Backstabbing], player._skillChallenge?.tier], [0, challengeTier(archer.entity)], 'from the front');
  servedShaftHit({ weapon: bow }, archer, { playerEntity: player, playerFeet: [0, 0, -5], hitEffects: s.hitEffects });
  assert.equal(player.skillUses[SKILLS.Backstabbing], 1, 'from behind');
  // the verdict: on the layout foe, a surplus puppet by the server's number, and a rest encounter's by the room's
  assert.equal(landServedBlow({ i: 1, d: 7, no: false, pz: false, q: null, sh: 5 }, foes, 30), true);
  assert.deepEqual(s.played.map((p) => [p[0], isHitSound(p[1]), p[2]]), [['3d', true, foes[1].ai.feet]]);
  assert.deepEqual([s.blood.length, s.numbers], [1, [[true, 7]]], 'its blood through the dungeon\'s own, and the server\'s number');
  assert.equal(landServedBlow({ i: 40, d: 2, no: false, pz: false, q: null, sh: 5 }, foes, 40), true, 'a volley\'s second shaft, on a surplus puppet');
  assert.deepEqual(s.played.at(-1)[2], foes[2].ai.feet);
  assert.equal(landServedBlow({ i: 2, xs: true, d: 2, no: false, pz: false, q: null, sh: 5 }, foes, 50), true);
  assert.deepEqual(s.played.at(-1)[2], foes[3].ai.feet);
  // a miss says so and plays nothing
  const played = s.played.length;
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: null, sh: 5 }, foes, 60), true);
  assert.deepEqual([s.played.length, s.numbers.at(-1)], [played, [false, 0]]);
  // a shot this page never loosed, or a foe it does not hold, plays nothing
  assert.equal(landServedBlow({ i: 0, d: 3, no: false, pz: false, q: null, sh: 6 }, foes, 70), false);
  assert.equal(landServedBlow({ i: 99, d: 3, no: false, pz: false, q: null, sh: 5 }, foes, 70), false);
  // past the page's own layout run the slot is a quest's foe or a summon the page runs: the server names none of them
  assert.equal(landServedBlow({ i: 1, d: 3, no: false, pz: false, q: null, sh: 5 }, foes, 70, 1), false, 'slot 1 is past a run of one');
  assert.equal(landServedBlow({ i: 0, d: 0, no: false, pz: false, q: null, sh: 5 }, foes, 70, 1), true, 'slot 0 is the layout\'s');
  // a frame the socket refused keeps no shot, and only the newest shots are kept
  assert.equal(sendServedShot({ weapon: bow }, { t: 'shot', n: 9 }, () => false, 80), false);
  assert.equal(landServedBlow({ i: 0, d: 3, no: false, pz: false, q: null, sh: 9 }, foes, 90), false);
  for (let n = 100; n < 100 + SERVED_SHOTS_KEPT; n++) sendServedShot({ weapon: bow }, { t: 'shot', n }, send, 100);
  assert.equal(landServedBlow({ i: 0, d: 3, no: false, pz: false, q: null, sh: 5 }, foes, 110), false, 'the oldest is let go');
});

test('gs foes host: a layout foe the server\'s stream names wears no mark of this page\'s draw and is in no fate this page gave it; a foe this page runs keeps both', () => {
  const fated = () => Object.assign(foeAt(1), { yielded: { at: 1 }, roaring: { at: 2 }, leaving: { at: 3, done() {} }, entity: { unquiet: true, health: 9 } });
  const foes = [fated(), fated(), Object.assign(fated(), { _ownFrom: 'peer0001' }), Object.assign(fated(), { companion: 1 }), fated()];
  const modes = { mode: 'dungeon', dungeonCtx: { foes }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const host = createGsFoesHost(() => null, modes, { send: () => true, log: () => {} });
  host.welcome(true);
  const state = (f) => [f.entity.unquiet, !!f.yielded, !!f.roaring, !!f.leaving];
  // before the layout's count is said, a record names nobody here
  host.apply({ n: 1, k: 'dungeon:1', f: [{ i: 0 }], tm: 0 });
  assert.deepEqual(state(foes[0]), [true, true, true, true]);
  host.apply({ n: 2, k: 'dungeon:1', f: [{ i: 0 }, { i: 2 }, { i: 3 }, { i: 4 }], lc: 4, tm: 0 });
  assert.deepEqual(state(foes[0]), [false, false, false, false], 'the server\'s');
  assert.deepEqual(state(foes[1]), [true, true, true, true], 'one the frame did not name is as it was');
  assert.deepEqual(state(foes[2]), [true, true, true, true], 'a party member\'s own foe');
  assert.deepEqual(state(foes[3]), [true, true, true, true], 'a companion');
  assert.deepEqual(state(foes[4]), [true, true, true, true], 'a foe past the layout\'s count: this page\'s own');
  serverOwnsFoe(null);
  host.stop();
});

test('gs blow: a melee hit names the piece its swing struck with, its id where it has one, and the bare hand where it struck with none', (t) => {
  const s = stage(t);
  const foes = [foeAt(1)];
  const sent = [];
  const send = (frame) => sent.push(frame) > 0;
  const blade = { ...SABER, material: 2, uid: '0123456789abcdef' };
  swing({ ...weaponOver(foes), strikingWeapon: blade }, foes, GS_FOE_OWNER, s, 0);
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 0, kind: 'melee', w: [120, 2], u: '0123456789abcdef', q: 1 }, 'the blade drawn now, by its id');
  swing({ ...weaponOver(foes), strikingWeapon: null }, foes, GS_FOE_OWNER, s, 100);
  sendServedSwing({ t: 'hit', i: 0, kind: 'melee' }, send);
  assert.deepEqual(sent.at(-1), { t: 'hit', i: 0, kind: 'melee', bh: 1, q: 2 }, 'a fist');
});

test('gs blow: a technique that acts by itself shows a number for each hit the server landed, and sounds with the first on a foe alone', (t) => {
  const s = stage(t);
  const foes = [foeAt(1), foeAt(3)];
  const told = (verdict) => landServedBlow({ no: false, pz: false, q: null, sh: null, sp: null, ...verdict }, foes, 0);
  assert.equal(told({ i: 0, d: 6, zh: 1 }), true);
  const sounds = s.played.filter(([, clip]) => isHitSound(clip));
  assert.deepEqual(sounds.map(([, , at]) => at), [foes[0].ai.feet]);
  const { length } = s.played;
  assert.equal(told({ i: 0, d: 5, zh: 2 }), true);
  assert.equal(s.played.length, length, 'a later one is silent');
  assert.equal(told({ i: 1, d: 0, zh: 1 }), true, 'a miss');
  assert.equal(s.played.length, length);
  assert.deepEqual(s.numbers, [[true, 6], [true, 5], [false, 0]]);
  assert.equal(told({ i: 9, d: 5, zh: 1 }), false, 'an enemy that is not here');
});
