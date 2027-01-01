// A foe of the page's own pool that the game server holds (scenes/gsLedHost.js, game-server/src/ledFoes.js). The page
// still stands it and steps it; the server holds its health, rolls every melee blow on it and every blow it lands. The
// page had rolled all of these itself, so a changed page said what its sword did and what a foe's blow did to it.
// These pins run the real pool on a crafted MONSTER.BSA, in a building's frame, with the socket's frames kept.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createCityGuards } from '../../src/scenes/cityGuards.js';
import { PLAYER_TARGET } from '../../src/characters/enemy/enemyTargets.js';
import { createGsLedHost, ledEligible, ledKind, ledMarks, ledNumberOf, ledWatchNumberOf, LED_NUMBERS, LED_REPORT_MS, LED_ASK_AGAIN_MS } from '../../src/scenes/gsLedHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { toldFall, toldPower } from '../../src/scenes/gsToldHost.js';
import { ledDoorOf, setLedHost } from '../../src/systems/ledDoor.js';
import { audio } from '../../src/systems/audio.js';
import { setPlayerAttackHook } from '../../src/combat/formulas.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { GS_LED_MAX, GS_STAND_NUMBER_MAX, GS_LINGER, spellKey, readGsCast } from '../../src/net/gsWire.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { servedCasts, servedFoeCasts } from '../../src/systems/servedCasts.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { isServedEffect } from '../../src/systems/servedSpell.js';
import { promoteRaidLeader, promoteStaffBoss } from '../../src/systems/eliteFoes.js';
import { giveBossTraits, bossTraitMask } from '../../src/systems/bossTraits.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { setTacticsClock } from '../../src/ai/tactics.js';
import { hearEnemyAttacks } from '../enemyAttacks.mjs';

function craftCfg({ hpPerLevel = 4, speed = 90, str = 40, agi = 85, luck = 55, atkFlags = 0x08 } = {}) {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = atkFlags;
  v.setUint16(52, hpPerLevel, true);
  const attrs = [str, 50, 50, agi, 50, 50, speed, luck];
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, attrs[i], true);
  return b;
}
function craftMonsterBsa(records) {
  const NAME_FIELD = 14;
  const ENTRY = 18;
  const dataLen = records.reduce((a, [, b]) => a + b.length, 0);
  const out = new Uint8Array(4 + dataLen + ENTRY * records.length);
  const v = new DataView(out.buffer);
  v.setInt16(0, records.length, true);
  v.setUint16(2, 0x0100, true);
  let pos = 4;
  for (const [, bytes] of records) {
    out.set(bytes, pos);
    pos += bytes.length;
  }
  for (const [name, bytes] of records) {
    for (let i = 0; i < name.length; i++) out[pos + i] = name.charCodeAt(i);
    v.setInt32(pos + NAME_FIELD, bytes.length, true);
    pos += ENTRY;
  }
  return out;
}
const bsa = craftMonsterBsa([['ENEMY000.CFG', craftCfg()]]);
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };
const playerEntity = () => ({
  level: 1, reflexes: 2, health: 50, maxHealth: 50, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
  stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true,
});
const poolRig = (extra = {}) => ({
  renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
  collider: {
    raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false,
    capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet) => feet, groundNormal: () => [0, 1, 0],
  },
  fetchBytes: async (n) => {
    if (n === 'MONSTER.BSA') return bsa;
    throw new Error(`no ${n} in this pin`);
  },
  getTexture: async () => stubTex,
  uploadRecordFrame: () => {},
  currentMinute: () => 0,
  currentPixelKey: () => '3,12',
  playerEntity: playerEntity(),
  audio: null,
  onPlayerHurt: () => {},
  rolls: () => 0.01,
  rand: () => 0.01,
  ...extra,
});
const senses = (pe) => ({ candidates: () => [], playerEntity: pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true });
/** A weapon whose swing reaches `reach`, rolling `rolled` on each foe it is left to roll. */
function weaponOver(reach, rolled = 5) {
  return {
    strikingWeapon: { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' },
    machine: { state: 2 },
    onAttackResult: () => {},
    resolveHit(live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) {
      return reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: rolled }));
    },
  };
}
/** The building's origin on the page: the room's frame is the page's less this. */
const AT = [100, 0, 200];
const ME = 'mac-0001';
const ROOM = 'interior:m1.2';
/** A building whose pool is `pool`, a socket that keeps its frames, and the led host over them. */
function served(pool, t, pe = playerEntity(), opts = {}) {
  const sent = [];
  const modes = { mode: 'interior' };
  const clock = { now: 0 };
  const host = createGsLedHost(modes, { send: (f) => sent.push(f) > 0, selfId: () => ME, frameOf: () => ({ at: AT, turn: null }), now: () => clock.now, log: () => {}, ...opts });
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  const numbers = [];
  setPlayerAttackHook((r) => numbers.push([r.hit, r.damage]));
  t.after(() => {
    Object.assign(audio, was);
    setPlayerAttackHook(null);
    host.stop();
  });
  _resetServedSwings();
  /** The pool steps a frame, so the host knows it is the one standing foes here, and the host's frame follows. */
  const step = (nowMs = 0, me = [0, 0, 0]) => {
    pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses(pe));
    return host.pump(nowMs);
  };
  return { sent, modes, host, numbers, step, clock, last: (kind) => sent.filter((f) => f.t === kind).at(-1) };
}

test('gs led: a foe of the page’s own is the server’s to hold where its kind is one the ask can name: plain, a quest’s, an elite or a champion, a raid’s leader and a mini boss', () => {
  const plain = () => ({ seq: 4, entity: {}, ai: {}, puppet: null, dead: false, companion: null });
  assert.equal(ledEligible(plain()), true);
  // not this page's to ask for, or not standing: its kind may still be one the server holds
  for (const mark of [{ puppet: 'bob-0002' }, { dead: true }]) assert.deepEqual([ledEligible({ ...plain(), ...mark }), ledKind({ ...plain(), ...mark })], [false, true], JSON.stringify(mark));
  assert.deepEqual([ledEligible({ ...plain(), companion: 2 }), ledKind({ ...plain(), companion: 2 })], [false, false]);
  // a defender off the player's side is the watch again, held as one; on it, an ally
  assert.deepEqual([ledEligible({ ...plain(), defender: true }), ledMarks({ ...plain(), defender: true }), ledMarks({ ...plain(), defender: true, entity: { team: 'PlayerAlly' } })], [true, {}, { al: 1 }]);
  // a quest's foe, an elite with the trait it drew, a champion: held, and named in the ask
  assert.deepEqual([ledEligible({ ...plain(), isQuestFoe: true }), ledMarks({ ...plain(), isQuestFoe: true })], [true, { q: 1 }]);
  assert.deepEqual([ledEligible({ ...plain(), _questMarker: true }), ledMarks({ ...plain(), _questMarker: true })], [true, { q: 1 }]);
  assert.deepEqual([ledEligible({ ...plain(), entity: { eliteFoe: true, bossTraits: ['warded', 'frostproof'] } }), ledMarks({ ...plain(), entity: { eliteFoe: true, bossTraits: ['warded', 'frostproof'] } })], [true, { z: 1, bt: 5 }]);
  assert.deepEqual([ledEligible({ ...plain(), entity: { champion: 'stalwart' } }), ledMarks({ ...plain(), entity: { champion: 'stalwart' } })], [true, { cp: 1 }]);
  assert.deepEqual(ledMarks(plain()), {});
  // a kind whose terms no ask names yet stays the page's own
  for (const mark of [{ team: 'Nobody' }, { revenant: { id: 1 } }, { raidLeader: true }, { eliteFoe: true, revenant: {}, raidLeader: {} }, { bout: {} }, { eliteFoe: true, bout: {}, staffBoss: {} }, { staffBoss: true }, { villainHunter: true }, { champion: 'stalwart', bossTraits: ['warded'] }])
    assert.equal(ledEligible({ ...plain(), entity: mark }), false, JSON.stringify(mark));
  // a raid's leader, the season's Colossus and a hunter's mark are elites the ask names as leaders
  const crowned = (more = {}, foe = {}) => ({ ...plain(), ...foe, entity: { eliteFoe: true, bossTraits: ['warded', 'frostproof'], raidLeader: { name: 'the leader' }, ...more } });
  assert.deepEqual([ledEligible(crowned()), ledMarks(crowned())], [true, { z: 1, bt: 5, rl: 1 }]);
  assert.deepEqual([ledEligible(crowned({ colossus: true })), ledMarks(crowned({ colossus: true }))], [true, { z: 1, bt: 5, rl: 2 }]);
  assert.deepEqual([ledMarks(crowned({}, { huntMark: 'w41' })), ledMarks(crowned({}, { huntMark: 'w41', isQuestFoe: true }))], [{ z: 1, bt: 5, rl: 1, hm: 1 }, { z: 1, bt: 5, rl: 1, hm: 1, q: 1 }]);
  // a staff event's mini boss is named as one, whatever its health: its health is no mark
  const boss = (maxHealth) => ({ ...plain(), entity: { eliteFoe: true, staffBoss: { size: 2 }, maxHealth } });
  assert.deepEqual([ledEligible(boss(900)), ledMarks(boss(900)), ledMarks(boss(40_000))], [true, { sb: 1 }, { sb: 1 }]);
  assert.equal(ledEligible({ ...plain(), entity: { bossTraits: [] } }), true);
  // an elite is held whatever else it wears: a champion's crown with its traits as well
  assert.deepEqual([ledEligible({ ...plain(), entity: { eliteFoe: true, champion: 'stalwart', bossTraits: ['warded'] } }), ledMarks({ ...plain(), entity: { eliteFoe: true, champion: 'stalwart', bossTraits: ['warded'] } })], [true, { z: 1, bt: 1 }]);
  // a side a spawner or a quest set is named by its index among the teams
  assert.deepEqual([ledEligible({ ...plain(), mobileType: 7, entity: { team: 'Undead' } }), ledMarks({ ...plain(), mobileType: 7, entity: { team: 'Undead' } }), ledMarks({ ...plain(), mobileType: 7, entity: { team: 'Orcs' } })], [true, { sd: 13 }, {}]);
  // a dungeon's plain stand at a level its page named is held at it; an elite or a champion at one stays the page's
  assert.deepEqual([ledEligible({ ...plain(), src: { level: 7 } }), ledMarks({ ...plain(), src: { level: 7 } }), ledMarks({ ...plain(), src: { level: 7.6 } })], [true, { lv: 7 }, { lv: 8 }]);
  assert.deepEqual([ledEligible({ ...plain(), src: { level: 7 }, entity: { eliteFoe: true } }), ledEligible({ ...plain(), src: { level: 7 }, entity: { champion: 'stalwart' } })], [false, false]);
  // a foe that is no elite but carries boss traits - a hold's captain where no elite stands - is held with them,
  // and a mini boss names the traits its elite stand drew
  assert.deepEqual([ledEligible({ ...plain(), entity: { bossTraits: ['warded', 'frostproof'] } }), ledMarks({ ...plain(), entity: { bossTraits: ['warded', 'frostproof'] } })], [true, { bt: 5 }]);
  assert.deepEqual(ledMarks({ ...plain(), entity: { eliteFoe: true, staffBoss: { size: 2 }, bossTraits: ['warded'] } }), { sb: 1, bt: 1 });
  assert.equal(ledEligible(null), false);
  // an encounter's ask and a watchman's never share a number, and both fit the wire
  assert.equal(LED_NUMBERS, (GS_STAND_NUMBER_MAX - 1) / 2);
  assert.deepEqual([ledNumberOf({ seq: 0 }), ledNumberOf({ seq: 7 }), ledNumberOf({ seq: LED_NUMBERS })], [1, 8, 1]);
  assert.deepEqual([ledWatchNumberOf({ id: 0 }), ledWatchNumberOf({ id: LED_NUMBERS - 1 })], [LED_NUMBERS + 1, GS_STAND_NUMBER_MAX - 1]);
});

test('gs led: a plain foe that stands in a served building is asked of the server in the room\'s frame, and held by the number it answers', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  // before the welcome nothing is asked: the foe is the page's own, as it always was
  const early = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true });
  assert.equal(S.sent.length, 0);
  S.host.welcome(true, ROOM);
  S.step(0, [111, 0, 210]);
  const stand = S.last('stand');
  assert.deepEqual([stand.n, stand.m, stand.p, stand.ld, stand.g], [ledNumberOf(early), 0, [10, 0, 10], 1, 0], 'the foe that stood before the welcome is asked at it');
  assert.equal(S.host.door.held(early), false, 'not held until the server answers');
  assert.equal(S.host.stood({ t: 'stood', n: stand.n, i: 3 }), true);
  assert.equal(S.host.door.held(early), true);
  assert.equal(early._gs, 3);
  // one that stands after the welcome is asked as it stands, and an ally as an ally (gsallies.test.js)
  const rat = await pool.spawnFoe(0, [112, 0, 210], { feetGiven: true, yaw: 1.5 });
  const ask = S.last('stand');
  assert.deepEqual([ask.n, ask.p, ask.y], [ledNumberOf(rat), [12, 0, 10], 1.5]);
  const friend = await pool.spawnFoe(0, [114, 0, 210], { feetGiven: true, allied: true });
  assert.deepEqual([S.last('stand').n, S.last('stand').al], [ledNumberOf(friend), 1]);
  S.host.stood({ t: 'stood', n: ledNumberOf(friend), no: 1 });
  // a refusal leaves the foe the page's own; it is asked for again after its wait, and not before
  assert.equal(S.host.stood({ t: 'stood', n: ask.n, no: 1 }), true);
  assert.equal(S.host.door.held(rat), false);
  const asksOf = () => S.sent.filter((f) => f.t === 'stand' && f.n === ask.n).length;
  S.clock.now = LED_ASK_AGAIN_MS - 1;
  S.step(S.clock.now, [111, 0, 210]);
  assert.equal(asksOf(), 1, 'not before its wait');
  S.clock.now = LED_ASK_AGAIN_MS + LED_REPORT_MS;
  S.step(S.clock.now, [111, 0, 210]);
  assert.equal(asksOf(), 2, 'asked again after it, with the next report');
  // the server's stream names my foe by my id and the ask's number, and the page holds it by that too
  S.host.foes({ k: 'interior:m1.2', x: [{ i: 9, ld: 1, an: ask.n, ao: ME, h: 5, k: 9, d: 0 }] });
  assert.deepEqual([S.host.door.held(rat), rat._gs, rat.entity.health, rat.entity.maxHealth], [true, 9, 5, 9], 'held, at the health the server holds');
  // each report says where my held foes stand, in the room's frame
  rat.ai.feet[0] = 113;
  assert.equal(S.host.pump(S.clock.now + LED_REPORT_MS), 2);
  const rows = S.last('led').f;
  assert.deepEqual(rows.find((r) => r[0] === 9).slice(0, 4), [9, 13, 0, 10]);
  assert.ok(rows.length <= GS_LED_MAX);
  // the socket closes: every foe is the page's own again
  S.host.stop();
  assert.deepEqual([S.host.door.held(rat), rat._gs, early._gs], [false, null, null]);
});

test('gs led: a foe past the server\'s reach of my body across the ground is not asked for, and is asked as I near it, with no refusal\'s wait (mutants: asked however far)', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const me = [110, 0, 210];
  const S = served(pool, t, pe, { body: () => me });
  S.host.welcome(true, ROOM);
  // a camp a map square off: 800 m across the ground
  const far = await pool.spawnFoe(0, [910, 0, 210], { feetGiven: true, placed: true });
  const near = await pool.spawnFoe(0, [112, 0, 210], { feetGiven: true });
  S.step(0, me);
  assert.deepEqual(S.sent.filter((f) => f.t === 'stand').map((f) => f.n), [ledNumberOf(near)], 'the one beside me is asked for, the far one is not');
  S.step(LED_ASK_AGAIN_MS * 20, me);
  assert.equal(S.sent.filter((f) => f.t === 'stand').length, 1, 'however long I stand off');
  // within the reach, and below me: the height is the server's to weigh, as it was
  me[0] = 910 - 249;
  me[1] = 300;
  S.step(LED_ASK_AGAIN_MS * 40, me);
  assert.deepEqual(S.sent.filter((f) => f.t === 'stand').map((f) => f.n), [ledNumberOf(near), ledNumberOf(far)], 'asked at once as I come within the reach');
});

test('gs led: a held foe\'s blow at me is asked of the server and lands as the server rolled it; mine on it goes up unrolled and lands by the verdict', async (t) => {
  const hurt = [];
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe, onPlayerHurt: (d) => hurt.push(d) }));
  const S = served(pool, t, pe);
  S.host.welcome(true, ROOM);
  S.step(0);
  const attacks = hearEnemyAttacks(t);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 1 });
  S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0 }] });
  assert.equal(rat.entity.health, 30);
  const me = [111, 0, 210];
  const eye = [111, 1.6, 210];
  rat.ai.isHostile = true;
  // its damage frame: the page rolls nothing, tallies nothing and asks the server
  rat.ai._dist = 1;
  rat.ai.inSight = true;
  rat.mobile.doMeleeDamage = true;
  pool.update(0.05, me, eye, senses(pe));
  rat.mobile.doMeleeDamage = false;
  pool.ledBlow(rat, null);
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 1 });
  assert.deepEqual([hurt, pe.skillUses[SKILLS.Dodging], pe.health], [[], 0, 50], 'nothing landed, nothing tallied');
  // the server's roll comes back and lands once, whatever the page's own reach says
  rat.ai._dist = 999;
  assert.equal(S.host.harm({ t: 'harm', i: 1, xs: 1, dmg: 7 }), true);
  assert.deepEqual(hurt, [7]);
  assert.equal(pe.skillUses[SKILLS.Dodging], 1, 'a blow in reach tallies Dodging, as a dungeon\'s served blow does');
  assert.equal(S.host.harm({ t: 'harm', i: 1, xs: 1, dmg: 0, far: 1 }), true);
  assert.deepEqual([hurt, pe.skillUses[SKILLS.Dodging]], [[7], 1], 'a blow the server found out of reach lands nothing and tallies nothing');
  assert.equal(attacks.count, 2, 'the hit and the miss are each told as an attack on me, and the ask is not');
  assert.equal(S.host.harm({ t: 'harm', i: 44, xs: 1, dmg: 9 }), false, 'a foe this page does not hold');
  // my swing reaches it: nothing is rolled here, and the blow goes up with a number
  const weapon = weaponOver([rat], 5);
  assert.equal(pool.resolvePlayerHit(weapon, eye, [1, 0, 0], me, () => true, () => {}), true);
  const hit = S.last('hit');
  assert.deepEqual([hit.i, hit.xs, hit.kind, hit.q >= 1], [1, 1, 'melee', true]);
  assert.equal(rat.entity.health, 30, 'its health is the server\'s to move');
  // the verdict: the server's number comes off the foe, through the pool's one damage door, and tells nobody
  const told = S.sent.length;
  assert.equal(S.host.blow({ t: 'blow', i: 1, xs: 1, d: 6, q: hit.q }), true);
  assert.equal(rat.entity.health, 24);
  assert.deepEqual(S.numbers.at(-1), [true, 6], 'the hit the HUD shows is the server\'s');
  assert.equal(S.sent.length, told, 'a blow the server rolled is told to nobody');
  // a miss lands nothing
  pool.resolvePlayerHit(weapon, eye, [1, 0, 0], me, () => true, () => {});
  S.host.blow({ t: 'blow', i: 1, xs: 1, d: 0, q: S.last('hit').q });
  assert.equal(rat.entity.health, 24);
  // a shaft or a spell of mine this page resolved lands nothing here and tells nothing: the server rolls it from its `shot` and its `cast`
  const before = S.sent.length;
  pool.damageFoe(rat, 4, me, null, { kind: 'arrow' });
  pool.damageFoe(rat, 4, me, null, { kind: 'spell' });
  assert.deepEqual([rat.entity.health, S.sent.length], [24, before]);
  // its fall is told with its proof, where it came down first, and lands nothing here either
  rat.ai.feet = [110, -3, 210];
  toldFall(rat);
  pool.damageFoe(rat, 4, null, null, { fromPlayer: false });
  assert.deepEqual(S.sent.slice(before), [{ t: 'led', f: [[1, 10, -3, 10, rat.ai.yaw ?? 0]] }, { t: 'hit', i: 1, xs: 1, kind: 'spell', dmg: 4, wy: 3, fl: 1 }]);
  assert.equal(rat.entity.health, 24, 'its health is the server\'s to move');
  // a power's own blow of mine (a follow-up, an arc, thorns) is no shaft or cast the server rolls: it is told as mine
  const powered = S.sent.length;
  toldPower(rat);
  pool.damageFoe(rat, 3, null, null, { fromPlayer: true, kind: 'spell' });
  assert.deepEqual(S.sent.slice(powered), [{ t: 'hit', i: 1, xs: 1, kind: 'spell', dmg: 3, wy: 4 }]);
  assert.equal(S.host.blow({ t: 'blow', i: 1, xs: 1, d: 3 }), true, 'the server\'s answer to a told number is taken');
  assert.equal(rat.entity.health, 24, 'and lands nothing: the record brings that health');
  // the server's health is never raised by the stream, and a death it calls is a death here
  S.host.foes({ x: [{ i: 1, h: 26, d: 0 }] });
  assert.equal(rat.entity.health, 24, 'a record from before raises nothing');
  S.host.foes({ x: [{ i: 1, h: 11, d: 0 }] });
  assert.equal(rat.entity.health, 11, 'another player\'s blow, by the server\'s word');
  S.host.foes({ x: [{ i: 1, h: 0, d: 1 }] });
  assert.equal(rat.dead, true);
  // its body is this page's to take down: the server forgets the foe
  S.host.pump(LED_REPORT_MS * 2);
  assert.deepEqual(S.last('gone'), { t: 'gone', i: 1 });
  assert.equal(S.host.door.held(rat), false);
});

test('gs led: another player\'s held foe is my puppet of it: my swing goes to the server, not to its owner\'s page', async (t) => {
  const hits = [];
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  pool.setNet({
    room: () => 'interior:m1.2', selfId: () => ME, peers: () => [{ id: 'bob-0002', feet: [112, 0, 210], height: 1.8 }], now: () => 0, staleMs: 0,
    onPeerHit: (h, fate) => {
      hits.push(h);
      fate?.sent?.();
      return true;
    },
    toWire: (feet) => [feet[0], feet[1], feet[2]], toScene: (p) => [p[0], p[1], p[2]],
  });
  const S = served(pool, t, pe);
  S.host.welcome(true, ROOM);
  S.step(0);
  pool.applyFoes('bob-0002', { n: 1, k: 'interior:m1.2', full: 1, f: [{ i: 6, t: 0, x: 0, f: [111, 0, 210], y: 0, h: 9, d: 0, a: 0, m: 0, g: '' }] });
  await new Promise((r) => setTimeout(r, 0));
  const puppet = pool.foes.find((f) => f.puppet === 'bob-0002');
  assert.ok(puppet, 'the owner\'s stream stood its puppet');
  // the server's stream names the owner and the ask: my puppet of it is held by the server's number
  S.host.foes({ x: [{ i: 2, ld: 1, an: ledNumberOf(puppet), ao: 'bob-0002', h: 9, k: 9, d: 0 }] });
  assert.equal(S.host.door.held(puppet), true);
  const me = [110, 0, 210];
  pool.resolvePlayerHit(weaponOver([puppet], 5), [110, 1.6, 210], [1, 0, 0], me, () => true, () => {});
  assert.deepEqual([S.last('hit').i, S.last('hit').kind], [2, 'melee']);
  assert.deepEqual(hits, [], 'no blow went to the owner\'s page');
  // a spell of mine on it is the server's to land from my `cast`: nothing goes up here, to the server or its owner
  const sent = S.sent.length;
  pool.damageFoe(puppet, 3, me, null, { kind: 'spell' });
  assert.deepEqual([S.sent.length, hits], [sent, []]);
  // its health is its owner's stream's, never the server's frame's
  S.host.foes({ x: [{ i: 2, h: 1, d: 1 }] });
  assert.equal(puppet.dead, false);
  // with no server, the blow goes to its owner as it always did
  S.host.stop();
  pool.damageFoe(puppet, 3, me, null, { kind: 'spell' });
  assert.equal(hits.length, 1);
});

test('gs led: while the home holds every skill slot, a held foe\'s blow leaves its dodge to the server\'s count', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 1 });
  S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0 }] });
  setPracticeHome(true);
  holdAllSkills(true);
  try {
    assert.equal(S.host.harm({ t: 'harm', i: 1, xs: 1, dmg: 7 }), true);
    assert.equal(pe.skillUses[SKILLS.Dodging], 0, 'the home saves the server\'s count, so the page counts none');
  } finally {
    holdAllSkills(false);
    setPracticeHome(false);
  }
});

// ---- the watch's pool (scenes/cityGuards.js): the same door, in the upper half of the ask numbers ----
function stubClassCfg() {
  const b = new Uint8Array(80);
  const v = new DataView(b.buffer);
  v.setUint16(52, 10, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
  return b;
}
const watchRig = (pe, extra = {}) => ({
  ...poolRig({ playerEntity: pe }),
  fetchBytes: async (n) => {
    if (n === 'CLASS18.CFG') return stubClassCfg();
    if (n === 'MONSTER.BSA') return bsa;
    throw new Error(`no ${n} in this pin`);
  },
  currentMinute: () => 523530,
  rolls: () => 0.5,
  rand: () => 0.9,
  say: () => {},
  ...extra,
});
/** A watchman, converted from a guard who stood at `at`, the player at `feet`. */
const summon = (guards, at, feet) => guards.spawnCityGuards(true, { playerFeet: feet, playerFwd: [0, 0, 1], pool: [{ pos: at, fwdYaw: 0, guard: true, disable: () => {} }] });
/** The watchman holds still this frame, and his swing reaches its damage frame at the player. */
function armBlow(g) {
  g.ai.update = () => {};
  g.attack.update = () => {};
  g.ai.justEncountered = false;
  g.ai.target = PLAYER_TARGET;
  g.ai.inSight = true;
  g.ai.detected = true;
  g.ai._dist = 0.2;
  g.mobile.doMeleeDamage = true;
}

test('gs led: a watchman is held as an encounter\'s foe is: asked in the watch\'s own numbers, his blow rolled by the server, my swing sent up unrolled', async (t) => {
  const hurt = [];
  const pe = { ...playerEntity(), crimeCommitted: 4 };
  const attacks = hearEnemyAttacks(t);
  const guards = createCityGuards(watchRig(pe, { onPlayerHurt: (d) => hurt.push(d) }));
  const S = served(guards, t, pe);
  const me = [110, 0, 210];
  const eye = [110, 1.7, 210];
  S.host.welcome(true, ROOM);
  S.step(0, me);
  await summon(guards, [110, 0, 211], me);
  assert.equal(guards.guards.length, 1);
  const g = guards.guards[0];
  const stand = S.last('stand');
  assert.deepEqual([stand.n, stand.m, stand.ld, stand.p[0], stand.p[2]], [ledWatchNumberOf(g), g.mobileType, 1, 10, 11], 'in the frame of the room');
  assert.ok(stand.n > LED_NUMBERS, 'no encounter\'s ask shares a watchman\'s number');
  S.host.stood({ t: 'stood', n: stand.n, i: 4 });
  S.host.foes({ x: [{ i: 4, ld: 1, an: stand.n, ao: ME, h: 40, k: 40, d: 0 }] });
  assert.deepEqual([S.host.door.held(g), g.entity.health], [true, 40]);
  // his blow at me: the page rolls nothing and asks; the server's number is what lands
  armBlow(g);
  guards.update(0.016, me, eye);
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 4 });
  assert.deepEqual([hurt, pe.skillUses[SKILLS.Dodging]], [[], 0]);
  assert.equal(S.host.harm({ t: 'harm', i: 4, xs: 1, dmg: 8 }), true);
  assert.deepEqual([hurt, pe.skillUses[SKILLS.Dodging]], [[8], 1], 'his blow in reach tallies Dodging, as his own blow does');
  assert.equal(S.host.harm({ t: 'harm', i: 4, xs: 1, dmg: 0, far: 1 }), true);
  assert.deepEqual([hurt, pe.skillUses[SKILLS.Dodging]], [[8], 1], 'out of the server\'s reach: nothing lands, nothing is tallied');
  assert.equal(attacks.count, 2, 'his hit and his miss are each told as an attack on me');
  // my swing: unrolled, sent with a number, landed by the verdict through his one damage door
  guards.resolvePlayerHit(weaponOver([g], 5), eye, [0, 0, 1], me, () => true, () => {});
  const hit = S.last('hit');
  assert.deepEqual([hit.i, hit.kind, hit.q >= 1], [4, 'melee', true]);
  assert.equal(g.entity.health, 40);
  S.host.blow({ t: 'blow', i: 4, xs: 1, d: 5, q: hit.q });
  assert.equal(g.entity.health, 35);
  // a spell of mine on him is the server's to land from my `cast`; another foe's blow goes up told, as the world's
  const sent = S.sent.length;
  guards.hurtGuard(g, 4, me, null, { kind: 'spell' });
  assert.deepEqual([g.entity.health, S.sent.length], [35, sent]);
  guards.hurtGuard(g, 4, null, null, { kind: 'melee', fromPlayer: false });
  assert.deepEqual([g.entity.health, S.last('hit')], [35, { t: 'hit', i: 4, xs: 1, kind: 'spell', dmg: 4, wy: 3 }]);
  // a death the server calls is his death here
  S.host.foes({ x: [{ i: 4, h: 0, d: 1 }] });
  assert.equal(g.dead, true);
});

// ---- a puppet's body (scenes/gsBodyHost.js): another player's foe, dead here, takes the server's list as mine does ----
test('gs led: a puppet that lies dead here waits for the server’s word of its death, one first heard of as a body is held as one, and each takes the server’s list', (t) => {
  const sent = [];
  const lane = { key: ROOM, bases: new Map(), bonus: new Map(), uids: new Map(), whys: new Map(), refusedText: () => null };
  const clock = { now: 0 };
  const host = createGsLedHost({ mode: 'interior' }, { send: (f) => sent.push(f) > 0, selfId: () => ME, frameOf: () => ({ at: AT }), now: () => clock.now, log: () => {}, lootLane: () => lane, entity: playerEntity() });
  t.after(() => host.stop());
  const OWNER = 'bob-0002';
  const puppet = (seq, dead) => ({ seq, puppet: OWNER, dead, corpse: dead, entity: { items: [] }, ai: { feet: [0, 0, 0] } });
  const live = puppet(4, false);
  const body = puppet(5, true);
  const unlisted = puppet(6, true);
  const all = [live, body, unlisted];
  const pool = { list: () => all, numberOf: ledNumberOf, land() {}, blow() {}, sync() {}, puppetOf: (owner, n, dead) => all.find((f) => f.puppet === owner && f.dead === dead && ledNumberOf(f) === n) ?? null };
  const step = () => {
    ledDoorOf(pool);
    clock.now += LED_REPORT_MS;
    return host.pump(clock.now);
  };
  const serve = (i) => {
    lane.bases.set(`enc:${i}`, { g: 1, h: '0a0a0a0a', items: [{ group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 }], full: [null] });
    host.loot({ l: [{ k: `enc:${i}`, g: 1, lv: 1, tm: 5, s: [], si: [] }] });
  };
  host.welcome(true, ROOM);
  step();
  // a full frame names all three by their asker and number: the standing one, and the two bodies as bodies
  const named = (f, i, d) => ({ i, ld: 1, an: ledNumberOf(f), ao: OWNER, d });
  host.foes({ x: [named(live, 7, 0), named(body, 8, 1), named(unlisted, 9, 1)] });
  assert.deepEqual(all.map((f) => [f._gs, f._gsOwn]), [[7, false], [8, false], [9, false]]);
  serve(8);
  step();
  assert.deepEqual([body.entity.items.map((it) => it.name), host.door.body(body)?.count(), body.corpseDisabled], [['Dagger'], 1, false], 'the body first heard of as a body carries the server’s list');
  // the owner's stream says the standing one fell before the server's does: it stays held, and waits
  live.dead = live.corpse = true;
  step();
  assert.deepEqual([host.door.held(live), host.door.body(live), live._gs], [true, null, 7]);
  host.foes({ x: [{ i: 7, d: 1 }] });
  serve(7);
  step();
  assert.deepEqual([live.entity.items.map((it) => it.name), host.door.body(live)?.count()], [['Dagger'], 1]);
  // a body the server has not listed waits shut and held, however long: it is never the page's to fill
  clock.now += 3_600_000;
  step();
  assert.deepEqual([unlisted._gs, unlisted._gsBody, unlisted.corpseDisabled, unlisted.entity.items.length, host.door.held(body)], [9, 'enc:9', true, 0, true]);
  assert.equal(sent.some((f) => f.t === 'gone'), false, 'a puppet’s foe is its owner’s to take down');
});

test('gs led: a held foe promoted after its ask is let go, and asked for again where its new kind is one the server holds', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  const me = [110, 0, 210];
  S.host.welcome(true, ROOM);
  S.step(0, me);
  const stands = () => S.sent.filter((f) => f.t === 'stand');
  const step = () => S.step((S.clock.now += LED_REPORT_MS), me);
  /** A rat the server holds under number `i`. */
  const heldRat = async (at, i) => {
    const rat = await pool.spawnFoe(0, at, { feetGiven: true });
    S.host.stood({ t: 'stood', n: stands().at(-1).n, i });
    assert.equal(S.host.door.held(rat), true);
    return rat;
  };
  // a feud takes one once it stands: no ask names its terms, so the server's plain copy goes and the foe is the page's
  const feuding = await heldRat([111, 0, 210], 4);
  feuding.entity.revenant = { id: 9 };
  // the plain copy's record comes before the page lets it go: it is not this foe's, and its health is not taken
  const was = [feuding.entity.health, feuding.entity.maxHealth];
  S.host.foes({ x: [{ i: 4, ld: 1, an: ledNumberOf(feuding), ao: ME, h: 2, k: 2, d: 1 }] });
  assert.deepEqual([feuding.entity.health, feuding.entity.maxHealth, feuding.dead], [...was, false]);
  step();
  assert.deepEqual([S.last('gone'), S.host.door.held(feuding), feuding._gs ?? null], [{ t: 'gone', i: 4 }, false, null]);
  step();
  assert.equal(stands().length, 1, 'and it is not asked for again');
  // a raid crowns one once it stands: the plain copy goes, and the leader is asked for as an elite with its two
  const leader = await heldRat([111.5, 0, 210], 6);
  S.host.foes({ x: [{ i: 6, ld: 1, an: ledNumberOf(leader), ao: ME, h: leader.entity.maxHealth, k: leader.entity.maxHealth, d: 0 }] });
  promoteRaidLeader(leader.entity, { name: 'the leader' });
  giveBossTraits(leader.entity, ['warded', 'stoneskin']);
  const crowned = leader.entity.maxHealth;
  S.host.foes({ x: [{ i: 6, h: 3, k: 3, d: 0 }] });
  assert.deepEqual([leader.entity.health, leader.entity.maxHealth], [crowned, crowned], 'the plain copy’s health is not the leader’s');
  step();
  assert.deepEqual([S.last('gone'), S.host.door.held(leader)], [{ t: 'gone', i: 6 }, false]);
  step();
  const crown = stands().at(-1);
  assert.deepEqual([stands().length, crown.n, crown.z, crown.bt, crown.rl, 'hp' in crown], [3, ledNumberOf(leader), 1, bossTraitMask(['warded', 'stoneskin']), 1, false]);
  S.host.stood({ t: 'stood', n: crown.n, i: 7 });
  // the leader's own copy is taken whole, though it holds more health than the page gave it
  S.host.foes({ x: [{ i: 7, ld: 1, an: crown.n, ao: ME, h: crowned + 50, k: crowned + 50, d: 0 }] });
  assert.deepEqual([leader.entity.health, leader.entity.maxHealth], [crowned + 50, crowned + 50]);
  // a staff event makes one its mini boss: asked for as one, on the health it stands on here
  const boss = await heldRat([111.8, 0, 210], 8);
  promoteStaffBoss(boss.entity, { healthX: 10 });
  step();
  step();
  const asked = stands().at(-1);
  assert.deepEqual([asked.n, asked.sb, asked.hp, asked.z ?? null, asked.bt ?? null], [ledNumberOf(boss), 1, boss.entity.maxHealth, null, null]);
  S.host.stood({ t: 'stood', n: asked.n, i: 9 });
  // the server's word of its health is no new mark: it stays held, and is not asked for again
  const before = stands().length;
  S.host.foes({ x: [{ i: 9, ld: 1, h: boss.entity.maxHealth + 400, k: boss.entity.maxHealth + 400, d: 0 }] });
  step();
  step();
  assert.deepEqual([S.host.door.held(boss), stands().length, boss.entity.maxHealth], [true, before, asked.hp + 400]);
  // a quest takes another as its own after it stood: let go, then asked for again by its mark
  const quests = await heldRat([112, 0, 210], 5);
  quests._questMarker = true;
  step();
  assert.deepEqual([S.last('gone'), S.host.door.held(quests)], [{ t: 'gone', i: 5 }, false]);
  step();
  assert.deepEqual([stands().at(-1).q, stands().at(-1).n], [1, ledNumberOf(quests)]);
});

test('gs led: a body of mine set aside as its room was left is asked for once in each room, by its foe’s number: an ask that never left is made again, a room with no body for it leaves it shut, and the room that has it lays its list', (t) => {
  const sent = [];
  const lane = { key: ROOM, bases: new Map(), bonus: new Map(), uids: new Map(), whys: new Map(), refusedText: () => null };
  const clock = { now: 0 };
  // the socket, which may be down, and the server's answer to an ask, which may come before the send returns
  let up = true;
  let answer = null;
  const send = (f) => {
    if (!up) return false;
    sent.push(f);
    if (f.t === 'stand' && answer) host.stood({ t: 'stood', n: f.n, ...answer });
    return true;
  };
  const host = createGsLedHost({ mode: 'interior' }, { send, selfId: () => ME, frameOf: () => ({ at: AT }), now: () => clock.now, log: () => {}, lootLane: () => lane, entity: playerEntity() });
  t.after(() => host.stop());
  // as the body keeper leaves a body whose room was left (scenes/gsBodyHost.js park)
  const mine = { seq: 4, mobileType: 0, dead: true, corpse: true, entity: { items: [] }, ai: { feet: [0, 0, 0] }, _gsCarry: true, _gsShut: true, corpseDisabled: true };
  const pool = { list: () => [mine], numberOf: ledNumberOf, land() {}, blow() {}, sync() {} };
  const step = () => {
    ledDoorOf(pool);
    clock.now += LED_REPORT_MS;
    return host.pump(clock.now);
  };
  const asks = () => sent.filter((f) => f.t === 'stand');
  host.welcome(true, ROOM);
  // the frame does not leave: nothing is held as asked, and the next report asks again
  up = false;
  step();
  assert.deepEqual([asks().length, mine._gsAsk ?? null], [0, null]);
  up = true;
  // this room has no body for it, and says so at once: it stays shut, and is asked for no more here
  answer = { no: 1 };
  step();
  step();
  step();
  const { p, ...ask } = asks()[0];
  assert.deepEqual([asks().length, ask, p.length], [1, { t: 'stand', n: ledNumberOf(mine), m: 0, ld: 1, cy: 1 }, 3]);
  assert.deepEqual([mine._gs ?? null, mine._gsAsk ?? null, mine._gsCarry, mine.corpseDisabled, mine.entity.items.length], [null, null, true, true, 0]);
  // the next room is where the server laid it: it is held as a body, and takes the server's list
  host.welcome(true, ROOM);
  answer = { i: 3 };
  step();
  assert.deepEqual([asks().length, mine._gs, host.door.held(mine)], [2, 3, true]);
  lane.bases.set('enc:3', { g: 1, h: '0a0a0a0a', items: [{ group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 }], full: [null] });
  host.loot({ l: [{ k: 'enc:3', g: 1, lv: 1, tm: 5, s: [], si: [] }] });
  step();
  assert.deepEqual([mine.entity.items.map((it) => it.name), mine.corpseDisabled, mine._gsCarry, asks().length], [['Dagger'], false, false, 2]);
});

/** A made spell of one Damage Health effect, at the range given: 1 a touch, 2 a missile, 3 an area about its caster. */
const madeSpell = (name, rangeType) => ({
  name, index: -7000 - rangeType, element: 4, rangeType, custom: true,
  effects: [{ type: 4, subType: 0, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 4, magnitudeBaseHigh: 4, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }],
});

test('gs led: a touch or an area about its caster at a held foe is the server\'s to land, told in the room\'s frame; a missile there is still the page\'s', async (t) => {
  const pe = playerEntity();
  const [touch, bolt, ring, self] = [madeSpell('Touch', 1), madeSpell('Bolt', 2), madeSpell('Ring', 3), madeSpell('Self', 0)];
  pe.spells = [touch, bolt, ring, self];
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  let frame = { at: AT, turn: null };
  const magic = createGsMagicHost(S.modes, { live: () => true, send: (f) => S.sent.push(f) > 0, entity: pe, frameOf: () => frame });
  t.after(() => magic.stop());
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  const loose = await pool.spawnFoe(0, [112, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  S.host.stood({ t: 'stood', n: S.sent.filter((f) => f.t === 'stand')[0].n, i: 1 });
  S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0 }] });
  const door = servedCasts();
  // which landings are the server's: a touch and an area about the caster on the held foe; never a missile, never a
  // foe the server does not hold, never a companion
  assert.deepEqual([door.holds(rat, null, touch), door.holds(rat, null, ring), door.holds(rat, null, bolt), door.holds(rat, null, null)], [true, true, false, false]);
  assert.deepEqual([door.holds(loose, null, touch), door.holds({ ...rat, companion: {} }, null, touch), door.holds(null, null, touch)], [false, false, false]);
  // the release goes up with its eye in the building's frame; a missile's does not go up at all
  const eye = [111, 1.6, 211];
  const casts = () => S.sent.filter((f) => f.t === 'cast');
  assert.equal(door.cast(touch, eye, [0, 0, 1], false, false, { cost: 5 }), true);
  assert.deepEqual([casts().at(-1).e, casts().at(-1).k, casts().at(-1).h, casts().at(-1).o], [[11, 1.6, 11], 0, spellKey(touch), undefined]);
  assert.equal(door.cast(ring, eye, [0, 0, 1], false, false, { cost: 5 }), true);
  assert.equal(door.cast(touch, eye, [0, 0, 1], false, true, { cost: 5 }), true);
  assert.equal(casts().at(-1).o, 1, 'a touch on a body the server does not hold says so');
  assert.equal(door.cast(bolt, eye, [0, 0, 1], false, false, { cost: 5 }), false);
  assert.equal(door.cast(self, eye, [0, 0, 1], false, false, { cost: 5 }), true, 'a cast on its caster goes up as it did');
  assert.equal(casts().length, 4);
  // a cell's frame turns the point by its own rule, and a room with no frame yet sends nothing
  S.modes.mode = 'exterior';
  frame = { to: (q) => [q[0] / 40, q[1] / 40, q[2] / 40] };
  assert.equal(door.cast(self, [400, 80, 800], [0, 0, 1], false, false, { cost: 5 }), true);
  assert.deepEqual(casts().at(-1).e, [10, 2, 20]);
  frame = null;
  assert.equal(door.cast(self, eye, [0, 0, 1], false, false, { cost: 5 }), false);
  assert.equal(casts().length, 5);
});

test('gs led: what the server holds on my held foe is laid on it: paralysed by the record, it neither walks nor swings, and the record frees it', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 1 });
  const record = (more = {}) => S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0, ...more }] });
  record();
  assert.deepEqual([entityIsParalyzed(rat.entity), (rat.entity.activeEffects ?? []).filter(isServedEffect).length], [false, 0]);
  record({ fx: [[GS_LINGER.paralyze, 4]] });
  assert.deepEqual((rat.entity.activeEffects ?? []).filter(isServedEffect).map((a) => [a.kind, a.roundsRemaining]), [['paralyze', 4]]);
  assert.equal(entityIsParalyzed(rat.entity), true);
  // its damage frame comes and goes: a held foe asks for no swing
  const me = [111, 0, 210];
  rat.ai.isHostile = true;
  rat.ai._dist = 1;
  rat.ai.inSight = true;
  rat.mobile.doMeleeDamage = true;
  pool.update(0.05, me, [111, 1.6, 210], senses(pe));
  rat.mobile.doMeleeDamage = false;
  assert.equal(S.last('swing'), undefined);
  // the next record names nothing: the hold is off
  record();
  assert.deepEqual([entityIsParalyzed(rat.entity), (rat.entity.activeEffects ?? []).filter(isServedEffect).length], [false, 0]);
  // a malformed list holds nothing, and a puppet of another's foe is its owner's to hold
  record({ fx: 'x' });
  assert.equal(entityIsParalyzed(rat.entity), false);
});

test('gs led: each drain the server counts as leaving my held foe with no fatigue (`xd`) staggers the brain it steps here, once a count', async (t) => {
  setPref('enhancedAI', true);
  let clockSeconds = 0;
  setTacticsClock(() => clockSeconds);
  t.after(() => setTacticsClock(null));
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 1 });
  const record = (more = {}) => S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0, ...more }] });
  record();
  rat.ai.isHostile = true;
  for (let frame = 0; frame < 30 && !rat.ai._tac; frame++) pool.update(0.05, [111, 0, 210], [111, 1.6, 210], senses(pe));
  assert.ok(rat.ai._tac, 'its brain thinks on this page');
  assert.notEqual(rat.ai._tac.state, 'staggered');
  const fatigue = rat.entity.fatigue;
  record({ xd: 1 });
  assert.equal(rat.ai._tac.state, 'staggered');
  const until = rat.ai.staggerUntil;
  assert.ok(until > clockSeconds, 'the motor holds it for its weight\'s length');
  assert.equal(rat.entity.fatigue, fatigue, 'its fatigue is the server\'s: the page drains nothing');
  clockSeconds += 10;
  record({ xd: 1 });
  assert.equal(rat.ai.staggerUntil, until, 'the stream repeats a count: no stagger');
  record({ xd: 2 });
  assert.equal(rat.ai.staggerUntil > clockSeconds, true, 'a new count past the guard staggers it again');
});

test('gs led: a missile of mine that reaches held foes in a building is told to the server, one frame a release naming each foe once', async (t) => {
  const pe = playerEntity();
  const [bolt, blast, touch] = [madeSpell('Bolt', 2), madeSpell('Blast', 4), madeSpell('Touch', 1)];
  pe.spells = [bolt, blast, touch];
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  const magic = createGsMagicHost(S.modes, { live: () => true, send: (f) => S.sent.push(f) > 0, entity: pe, frameOf: () => ({ at: AT, turn: null }) });
  t.after(() => magic.stop());
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  const second = await pool.spawnFoe(0, [111, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  const loose = await pool.spawnFoe(0, [112, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  const stands = S.sent.filter((f) => f.t === 'stand');
  S.host.stood({ t: 'stood', n: stands[0].n, i: 1 });
  S.host.stood({ t: 'stood', n: stands[1].n, i: 2 });
  S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0 }, { i: 2, ld: 1, an: ledNumberOf(second), ao: ME, h: 30, k: 30, d: 0 }] });
  const door = servedCasts();
  const casts = () => S.sent.filter((f) => f.t === 'cast');
  // a blast that reached both held foes, one of them twice, and a foe the server does not hold
  const token = { cost: 9 };
  assert.deepEqual([door.land(blast, rat, token), door.land(blast, second, token), door.land(blast, rat, token), door.land(blast, loose, token)], [true, true, true, false]);
  assert.equal(casts().length, 0, 'nothing goes before the release\'s landings are all in');
  await Promise.resolve();
  assert.deepEqual([casts().length, casts()[0].on, casts()[0].k, casts()[0].h, casts()[0].o], [1, [1, 2], 1, spellKey(blast), undefined]);
  // the next release is a frame of its own, and a landing with no token goes at once
  assert.equal(door.land(bolt, rat, { cost: 4 }), true);
  await Promise.resolve();
  assert.deepEqual([casts().length, casts()[1].on, casts()[1].k], [2, [1], 0]);
  assert.equal(door.land(bolt, second, null), true);
  assert.deepEqual([casts().length, casts()[2].on], [3, [2]]);
  // never a touch, a spell the book does not hold, or a room that is no cell or building
  const other = madeSpell('Other', 2);
  other.effects = [{ ...other.effects[0], magnitudeBaseLow: 9, magnitudeBaseHigh: 9 }];
  assert.deepEqual([door.land(touch, rat, { cost: 1 }), door.land(other, rat, { cost: 1 })], [false, false]);
  assert.equal(door.land(bolt, { ...loose, _gs: 5 }, null), false, 'nor a foe that carries a number the server no longer holds it by');
  S.modes.mode = 'dungeon';
  setLedHost({ doorOf: () => ({ held: () => true }) });
  assert.equal(door.land(bolt, rat, { cost: 1 }), false, 'in a dungeon the server flies the missile itself, at a held loose stand too');
  setLedHost(null);
  await Promise.resolve();
  assert.equal(casts().length, 3);
});

test('gs led: an item’s missile that reaches a held foe names its piece and no book place, and the server casts the piece’s spell; a free missile with no piece lands nothing there', async (t) => {
  const pe = playerEntity();
  const shock = { ...madeSpell('Shock', 2), index: 21, custom: false };
  const wand = { group: 'Jewellery', name: 'Wand', uid: '00ff00ff00ff00ff' };
  const stick = { group: 'Jewellery', name: 'Stick' };
  pe.spells = [];
  pe.items = [stick, wand];
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  const magic = createGsMagicHost(S.modes, { live: () => true, send: (f) => S.sent.push(f) > 0, entity: pe, frameOf: () => ({ at: AT, turn: null }) });
  t.after(() => magic.stop());
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: Math.PI / 2 });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 1 });
  S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h: 30, k: 30, d: 0 }] });
  const door = servedCasts();
  const casts = () => S.sent.filter((f) => f.t === 'cast');
  const eye = [111, 1.6, 211];
  // the release flies on the page: it sends nothing yet, and keeps its piece for the landing
  const used = {};
  assert.equal(door.cast(shock, eye, [0, 0, 1], true, false, used, wand), false);
  assert.equal(door.land(shock, rat, used), true);
  await Promise.resolve();
  const sent = casts().at(-1);
  assert.deepEqual([sent.on, sent.it, sent.k, sent.s, sent.m], [[1], { u: wand.uid, s: 21 }, undefined, undefined, undefined]);
  const read = readGsCast(sent);
  assert.deepEqual([read.on, read.it, read.k], [[1], { u: wand.uid, s: 21 }, undefined], 'the server reads it as an item’s cast that reached its foes');
  // a piece with no id is named by its place in the pack
  const plain = {};
  door.cast(shock, eye, [0, 0, 1], true, false, plain, stick);
  door.land(shock, rat, plain);
  await Promise.resolve();
  assert.deepEqual(casts().at(-1).it, { p: 0, s: 21 });
  // a free missile with no piece, and a spell the book does not hold, land nothing on a held foe
  assert.equal(door.land(shock, rat, { cost: 0 }), false);
  assert.equal(casts().length, 2);
  // a frame that names a piece and a book place, or a made spell, is malformed
  for (const bad of [{ k: 0 }, { s: 21 }, { m: { r: 2, e: 4, f: [] } }]) assert.equal(readGsCast({ ...sent, ...bad }), null, JSON.stringify(bad));
  assert.equal(readGsCast({ ...sent, it: { u: 'nope', s: 21 } }), null, 'nor a piece the wire cannot read');
});

test('gs led: my held foe’s heal on itself is the server’s: its page takes the health the server holds a while after, a rise too, and before and after only a fall', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served(pool, t, pe);
  S.host.welcome(true, ROOM);
  S.step(0);
  const rat = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true });
  S.host.stood({ t: 'stood', n: S.last('stand').n, i: 1 });
  const record = (h) => S.host.foes({ x: [{ i: 1, ld: 1, an: ledNumberOf(rat), ao: ME, h, k: 30, d: 0 }] });
  record(10);
  record(25);
  assert.equal(rat.entity.health, 10, 'no record raises a held foe’s health');
  const heal = { index: 64, rangeType: 0, effects: [{ type: 10, subType: 8 }] };
  assert.equal(servedFoeCasts()?.self?.(rat, heal), true, 'the heal goes up');
  assert.deepEqual(S.sent.at(-1), { t: 'fcast', i: 1, sp: 64, on: [], me: 1 });
  record(10);
  record(25);
  assert.equal(rat.entity.health, 25, 'the server healed its copy, and its page shows it');
  S.clock.now = 5000;
  record(29);
  assert.equal(rat.entity.health, 25, 'and once its while is past, only a fall again');
});
