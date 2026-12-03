// A foe that fights for its player, and one held foe's blow at another, on the page (scenes/gsAllies.js,
// scenes/gsMaulHost.js, scenes/gsLedHost.js). The page rolled every blow between two foes itself and told the server
// the damage, so a changed page said how hard its ally hit. Now an ally is asked of the server as one, and a blow
// between two held foes is asked of the server and played by its verdict. These pins run the real pools on a crafted
// MONSTER.BSA, in a building's frame, with the socket's frames kept.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createCityGuards } from '../../src/scenes/cityGuards.js';
import { createGsLedHost, ledEligible, ledKind, ledMarks, ledNumberOf, ledWatchNumberOf, LED_REPORT_MS } from '../../src/scenes/gsLedHost.js';
import { isAlly, allyKind, allyMarks } from '../../src/scenes/gsAllies.js';
import { createGsMauls, MAUL_KEPT_MS, MAULS_KEPT } from '../../src/scenes/gsMaulHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { audio } from '../../src/systems/audio.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { readGsStand, readGsSwing, GS_TOLD_WHY } from '../../src/net/gsWire.js';
import { FOE_LEVEL_MAX } from '../../src/net/wire.js';

function craftCfg({ hpPerLevel = 4, speed = 90, str = 40, agi = 85, luck = 55, atkFlags = 0x08 } = {}) {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = atkFlags;
  v.setUint16(52, hpPerLevel, true);
  const attrs = [str, 50, 50, agi, 50, 50, speed, luck];
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, attrs[i], true);
  return b;
}
function stubClassCfg() {
  const b = new Uint8Array(80);
  const v = new DataView(b.buffer);
  v.setUint16(52, 10, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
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
const playerEntity = (more = {}) => ({
  level: 1, reflexes: 2, health: 50, maxHealth: 50, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
  stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true, ...more,
});
const poolRig = (extra = {}) => ({
  renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
  collider: {
    raycast: () => Infinity, heightAt: () => 0, raycastHit: () => ({ dist: Infinity, normal: null }), sphereOverlaps: () => false,
    capsuleCast: () => ({ dist: Infinity, key: null }), sphereCast: () => ({ dist: Infinity, key: null }), move: (feet) => feet, groundNormal: () => [0, 1, 0],
  },
  fetchBytes: async (n) => {
    if (n === 'CLASS18.CFG') return stubClassCfg();
    if (n === 'MONSTER.BSA') return bsa;
    throw new Error(`no ${n} in this pin`);
  },
  getTexture: async () => stubTex,
  uploadRecordFrame: () => {},
  currentMinute: () => 523530,
  currentPixelKey: () => '3,12',
  playerEntity: playerEntity(),
  audio: null,
  onPlayerHurt: () => {},
  rolls: () => 0.5,
  rand: () => 0.9,
  say: () => {},
  ...extra,
});
const senses = (pe) => ({ candidates: () => [], playerEntity: pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true });
const AT = [100, 0, 200];
const ME = 'mac-0001';
const ROOM = 'interior:m1.2';
const FAR_OFF = [150, 0, 250];
/** A building whose pools are `pools`, a socket that keeps its frames, the led host over them, and every sound
 *  the page plays kept by its clip. Every roll the page makes of a blow is counted, and answers `rolled`. */
function served(pools, t, pe, rolled = 6) {
  const sent = [];
  const clock = { now: 0 };
  const modes = { mode: 'interior' };
  const host = createGsLedHost(modes, { send: (f) => sent.push(f) > 0, selfId: () => ME, frameOf: () => ({ at: AT, turn: null }), now: () => clock.now, log: () => {} });
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  const played = [];
  audio.play3d = (clip, at) => played.push([clip, at]);
  audio.playOneShot = () => {};
  const rolls = [];
  registerFormulaOverride('calculateAttackDamage', (attacker, target) => (rolls.push([attacker, target]), rolled));
  t.after(() => {
    Object.assign(audio, was);
    registerFormulaOverride('calculateAttackDamage', null);
    host.stop();
  });
  _resetServedSwings();
  /** Every pool steps a frame, so the host knows the pools standing foes here, and the host's frame follows. */
  const step = (nowMs = clock.now, me = FAR_OFF) => {
    for (const pool of pools) pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses(pe));
    return host.pump(nowMs);
  };
  /** The server answers the ask for `f` and names it in its stream at `health`. */
  const hold = (f, i, numberOf = ledNumberOf, health = 60) => {
    host.stood({ t: 'stood', n: numberOf(f), i });
    host.foes({ x: [{ i, ld: 1, an: numberOf(f), ao: ME, h: health, k: health, d: 0 }] });
    return f;
  };
  return { sent, host, modes, step, hold, clock, played, rolls, last: (kind) => sent.filter((f) => f.t === kind).at(-1), count: (kind) => sent.filter((f) => f.t === kind).length };
}
/** `f` holds still this frame, and its swing reaches its damage frame at `target`, in sight and in reach. */
function armBlow(f, target) {
  f.ai.update = () => {};
  f.attack.update = () => {};
  f.ai.justEncountered = false;
  f.ai.target = target;
  f.ai._armedTargeting = true;
  f.ai.inSight = true;
  f.ai.detected = true;
  f.ai._dist = 0.2;
  f.mobile.doMeleeDamage = true;
}

test('gs allies: a foe on its player’s side is the server’s to hold where it is a plain foe turned: named `al`, with the level its pool built it at', () => {
  const ally = (more = {}, foe = {}) => ({ seq: 4, ai: {}, puppet: null, dead: false, companion: null, ...foe, entity: { team: 'PlayerAlly', mobileTeam: 'PlayerAlly', ...more } });
  assert.deepEqual([isAlly(ally()), isAlly({ entity: { team: 'Vermin' } }), isAlly({ entity: {} }), isAlly(null)], [true, false, false, false]);
  assert.deepEqual([allyKind(ally()), ledKind(ally()), ledEligible(ally())], [true, true, true]);
  assert.equal(ledKind(ally({ mobileTeam: undefined })), true, 'a sheet that names no team of its own');
  // an ally that is a revenant, a bout's fighter, a giant or a hunter as well, or a companion stays the page's
  const others = [{ revenant: { id: 1 } }, { bout: {} }, { zoneGiant: 0 }, { wildGiant: true }, { villainHunter: true }];
  for (const more of others) assert.deepEqual([allyKind(ally(more)), ledKind(ally(more)), ledEligible(ally(more))], [false, false, false], JSON.stringify(more));
  assert.deepEqual([allyKind(ally({}, { companion: 'crew:1' })), ledKind(ally({}, { companion: 'crew:1' }))], [false, false]);
  // a dungeon's own ally, a summon's loose stand or a quest's, is held as any ally
  for (const foe of [{ _loose: true }, { _loose: false }]) assert.deepEqual([allyKind(ally({}, foe)), ledKind(ally({}, foe)), ledMarks(ally({}, foe))], [true, true, { al: 1 }], JSON.stringify(foe));
  assert.equal(ledKind(ally({ bossTraits: [] })), true);
  // one that stood as anything else before it turned - a quest's bodyguard keeps its kind's own copy of its team - is
  // held as a plain ally, its old marks named nowhere
  for (const more of [{ mobileTeam: 'Vermin' }, { eliteFoe: true }, { staffBoss: {} }, { raidLeader: {} }, { champion: 'stalwart' }, { progression: {} }, { bossTraits: ['warded'] }])
    assert.deepEqual([allyKind(ally(more)), ledEligible(ally(more)), ledMarks(ally(more))], [true, true, { al: 1 }], JSON.stringify(more));
  // a foe on no player's side is judged as any foe: a spawner's side is named, a team no ask names stays the page's
  assert.deepEqual([ledKind({ ...ally(), entity: { team: 'Undead' } }), ledKind({ ...ally(), entity: {} }), ledKind({ ...ally(), entity: { team: 'Nobody' } })], [true, true, false]);
  // its marks: `al` alone, the level its pool built it at, and a quest's
  assert.deepEqual([allyMarks(ally()), ledMarks(ally())], [{ al: 1 }, { al: 1 }]);
  assert.deepEqual(ledMarks(ally({}, { builtLevel: 9 })), { al: 1, lv: 9 });
  assert.deepEqual([allyMarks(ally({}, { builtLevel: 0 })).lv, allyMarks(ally({}, { builtLevel: 999 })).lv, allyMarks(ally({}, { builtLevel: 2.5 })).lv], [1, FOE_LEVEL_MAX, undefined]);
  for (const quest of [{ isQuestFoe: true }, { _questMarker: true }, { questBehaviour: {} }]) assert.deepEqual(ledMarks(ally({}, quest)), { al: 1, q: 1 }, JSON.stringify(quest));
  // every mark an ally's ask carries is one the wire reads
  for (const f of [ally(), ally({}, { builtLevel: 9, isQuestFoe: true }), ally({}, { builtLevel: 999 })]) assert.equal(readGsStand({ t: 'stand', n: 1, m: 0, p: [0, 0, 0], ld: 1, ...ledMarks(f) }).ally, true);
});

test('gs allies: an ally that stands in a served building is asked of the server as one, at the level its maker named', async (t) => {
  const pe = playerEntity({ level: 4 });
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served([pool], t, pe);
  S.host.welcome(true, ROOM);
  S.step();
  const summon = await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, allied: true });
  const first = S.last('stand');
  assert.deepEqual([first.n, first.m, first.p, first.ld, first.al, first.lv], [ledNumberOf(summon), 0, [10, 0, 10], 1, 1, 4]);
  assert.deepEqual([first.z, first.cp, first.wl, first.bt], [undefined, undefined, undefined, undefined], 'and no mark of any other foe');
  assert.ok(readGsStand(first)?.ally, 'an ask the server reads');
  const sworn = await pool.spawnFoe(0, [112, 0, 210], { feetGiven: true, allied: true, level: 9 });
  assert.deepEqual([S.last('stand').al, S.last('stand').lv], [1, 9], 'a road fight’s ally at its maker’s level');
  S.hold(summon, 3);
  assert.deepEqual([S.host.door.held(summon), summon.entity.health, summon.entity.team], [true, 60, 'PlayerAlly']);
  // struck by its player, it turns: no ally any more, so the server's copy is let go and it is asked for as a foe
  summon.entity.team = summon.entity.mobileTeam = 'Vermin';
  S.clock.now = LED_REPORT_MS;
  S.step();
  assert.deepEqual([S.last('gone'), S.host.door.held(summon)], [{ t: 'gone', i: 3 }, false]);
  S.clock.now = LED_REPORT_MS * 2;
  S.step();
  assert.deepEqual([S.last('stand').n, S.last('stand').al], [ledNumberOf(summon), undefined]);
  assert.ok(sworn);
});

test('gs allies: a held ally’s blow at a held foe is asked of the server and played by its verdict; the page rolls nothing and tells no number', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served([pool], t, pe);
  S.host.welcome(true, ROOM);
  S.step();
  const ally = S.hold(await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, allied: true, yaw: Math.PI / 2 }), 1);
  const rat = S.hold(await pool.spawnFoe(0, [111, 0, 210], { feetGiven: true }), 2);
  // its damage frame: nothing is rolled, nothing lands and nothing sounds; the server is asked
  armBlow(ally, rat);
  S.step();
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 1, at: 2 });
  assert.deepEqual(readGsSwing(S.last('swing')), { i: 1, at: 2 });
  assert.deepEqual([S.rolls.length, rat.entity.health, S.played.length, S.count('hit'), ally.mobile.doMeleeDamage], [0, 60, 0, 0, false]);
  // the verdict: the server's number comes off the struck foe through its own door, told to nobody, and the hit plays
  assert.equal(S.host.maul({ t: 'maul', i: 1, at: 2, d: 7 }), true);
  assert.deepEqual([rat.entity.health, S.rolls.length, S.count('hit')], [53, 0, 0]);
  assert.ok(S.played.length > 0, 'the blow sounds on the struck foe');
  assert.deepEqual(S.played[0][1], rat.ai.feet);
  assert.equal(rat.ai.target, ally, 'and the struck foe turns on the foe that hit it');
  // one the server found out of reach lands nothing: a miss, sounded at the swinger
  const sounds = S.played.length;
  assert.equal(S.host.maul({ t: 'maul', i: 1, at: 2, d: 0, far: 1 }), true);
  assert.deepEqual([rat.entity.health, S.played.length], [53, sounds + 1]);
  assert.deepEqual(S.played.at(-1)[1], [ally.ai.feet[0], ally.ai.feet[1] + 0.9, ally.ai.feet[2]]);
  // the foe's blow back at the ally is asked the same way
  armBlow(rat, ally);
  S.step();
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 2, at: 1 });
  assert.equal(S.host.maul({ t: 'maul', i: 2, at: 1, d: 4 }), true);
  assert.deepEqual([ally.entity.health, S.rolls.length], [56, 0]);
  // a verdict heard while the player stands where this room's pools do not step plays nothing
  S.modes.mode = 'exterior';
  assert.equal(S.host.maul({ t: 'maul', i: 1, at: 2, d: 9 }), false);
  S.modes.mode = 'interior';
  // a verdict that names a foe this page does not hold, or no verdict at all, plays nothing
  assert.deepEqual([S.host.maul({ t: 'maul', i: 1, at: 44, d: 9 }), S.host.maul({ t: 'maul', i: 44, at: 2, d: 9 }), S.host.maul({ t: 'maul', i: 1, at: 2 }), S.host.maul(null)], [false, false, false, false]);
  assert.deepEqual([rat.entity.health, ally.entity.health], [53, 56]);
  // a blow that fells it here falls by the foe's hand, never the player's: no kill of this page's
  assert.equal(S.host.maul({ t: 'maul', i: 1, at: 2, d: 99 }), true);
  assert.deepEqual([rat.dead, rat.killedBy, S.count('hit')], [true, 'other', 0]);
  assert.equal(S.host.maul({ t: 'maul', i: 1, at: 2, d: 5 }), false, 'a body takes no blow');
});

test('gs allies: a blow with a side the server does not hold is the page’s own, as it was; a held foe’s own blow is never told', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served([pool], t, pe);
  S.host.welcome(true, ROOM);
  S.step();
  const ally = S.hold(await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, allied: true }), 1);
  const rat = S.hold(await pool.spawnFoe(0, [111, 0, 210], { feetGiven: true }), 2);
  const loose = await pool.spawnFoe(0, [112, 0, 210], { feetGiven: true, allied: true, eliteFoe: false });
  S.host.stood({ t: 'stood', n: ledNumberOf(loose), no: 1 });
  assert.equal(S.host.door.held(loose), false);
  // an ally the server does not hold strikes a held foe: the page rolls it and tells the damage, and its copy takes
  // none of it: the health is the server's records'
  armBlow(loose, rat);
  S.step();
  assert.deepEqual([S.count('swing'), S.rolls.length, rat.entity.health], [0, 1, 60]);
  assert.deepEqual(S.last('hit'), { t: 'hit', i: 2, xs: 1, kind: 'spell', dmg: 6, wy: GS_TOLD_WHY.indexOf('foe') }, 'another foe’s blow, named so');
  // a held foe strikes one the server does not hold: the page's own roll, told to nobody
  const before = loose.entity.health;
  armBlow(rat, loose);
  S.step();
  assert.deepEqual([S.count('swing'), S.rolls.length, loose.entity.health, S.count('hit')], [0, 2, before - 6, 1]);
  // damage a pool resolved on a held foe by a held foe's hand is never told: that blow is the server's
  pool.damageFoe(rat, 2, null, null, { fromPlayer: false, striker: ally });
  assert.deepEqual([S.count('hit'), rat.entity.health], [1, 60]);
  assert.equal(S.host.door.told(rat, 'melee', 5, ally), true, 'the pool lands none of it either');
  assert.equal(S.count('hit'), 1);
  assert.ok(S.host.door.told(rat, 'melee', 5, loose), 'another foe’s is, while the server does not hold it');
  assert.ok(S.host.door.told(rat, 'melee', 5), 'and a fall’s');
  assert.equal(S.count('hit'), 3);
  // a held foe swings at no copy of itself, and nothing dead swings or is swung at
  assert.deepEqual([S.host.door.maul(ally, ally), S.host.door.maul(ally, null), S.host.door.maul(null, rat)], [false, false, false]);
  rat.dead = true;
  assert.deepEqual([S.host.door.maul(ally, rat), S.host.door.maul(rat, ally)], [false, false]);
  rat.dead = false;
  // with no server every blow is the page's own again
  S.host.stop();
  assert.equal(S.host.door.maul(ally, rat), false);
});

test('gs allies: a held foe’s shaft that meets a held foe is the server’s to roll, and plays as a shaft by its verdict', async (t) => {
  const pe = playerEntity();
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served([pool], t, pe);
  S.host.welcome(true, ROOM);
  S.step();
  const archer = S.hold(await pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, allied: true }), 1);
  const rat = S.hold(await pool.spawnFoe(0, [118, 0, 210], { feetGiven: true }), 2);
  const bow = { name: 'Long Bow', templateIndex: 130, material: 0, group: 'Weapons' };
  pool.arrowHitFoe({ shooterFoe: archer, dir: [1, 0, 0], weapon: bow }, rat);
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 1, at: 2, sh: 1 });
  assert.deepEqual(readGsSwing(S.last('swing')), { i: 1, at: 2, shaft: true });
  assert.deepEqual([S.rolls.length, rat.entity.health, S.count('hit'), rat.entity.items.some((item) => item?.templateIndex === 131)], [0, 60, 0, false]);
  assert.equal(S.host.maul({ t: 'maul', i: 1, at: 2, d: 9 }), true);
  assert.deepEqual([rat.entity.health, S.rolls.length, S.count('hit')], [51, 0, 0]);
  // a shaft into a foe the server does not hold is the page's own
  const loose = await pool.spawnFoe(0, [119, 0, 210], { feetGiven: true, eliteFoe: false });
  S.host.stood({ t: 'stood', n: ledNumberOf(loose), no: 1 });
  const health = loose.entity.health;
  pool.arrowHitFoe({ shooterFoe: archer, dir: [1, 0, 0], weapon: bow }, loose);
  assert.deepEqual([S.count('swing'), S.rolls.length, loose.entity.health], [1, 1, health - 6]);
});

test('gs allies: a held watchman’s blow at a held foe of the other pool is asked of the server, and lands through that pool’s door', async (t) => {
  const pe = playerEntity({ crimeCommitted: 4 });
  const guards = createCityGuards(poolRig({ playerEntity: pe }));
  const pool = createExteriorFoes(poolRig({ playerEntity: pe }));
  const S = served([guards, pool], t, pe);
  const me = [110, 0, 210];
  S.host.welcome(true, ROOM);
  S.step(0, me);
  await guards.spawnCityGuards(true, { playerFeet: me, playerFwd: [0, 0, 1], pool: [{ pos: [110, 0, 211], fwdYaw: 0, guard: true, disable: () => {} }] });
  const g = S.hold(guards.guards[0], 4, ledWatchNumberOf);
  const rat = S.hold(await pool.spawnFoe(0, [110, 0, 211.5], { feetGiven: true }), 5);
  armBlow(g, rat);
  guards.update(0.016, me, [110, 1.7, 210]);
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 4, at: 5 });
  assert.deepEqual([S.rolls.length, rat.entity.health, S.count('hit')], [0, 60, 0]);
  assert.equal(S.host.maul({ t: 'maul', i: 4, at: 5, d: 8 }), true);
  assert.deepEqual([rat.entity.health, S.count('hit')], [52, 0]);
  // and a foe's at the watchman: his own door takes the server's number
  armBlow(rat, g);
  pool.update(0.016, me, [110, 1.7, 210], senses(pe));
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 5, at: 4 });
  assert.equal(S.host.maul({ t: 'maul', i: 5, at: 4, d: 3 }), true);
  assert.deepEqual([g.entity.health, S.rolls.length, S.count('hit')], [57, 0, 0]);
  // damage the watch's pool resolved on him by a held foe's hand is never told
  guards.hurtGuard(g, 2, null, null, { fromPlayer: false, striker: rat });
  assert.deepEqual([S.count('hit'), g.entity.health], [0, 57]);
  guards.hurtGuard(g, 2, null, null, { fromPlayer: false });
  assert.equal(S.count('hit'), 1, 'a fall is');
  // his blow at me is still asked as a blow at its seat
  armBlow(g, null);
  g.ai._armedTargeting = false;
  guards.update(0.016, me, [110, 1.7, 210]);
  assert.deepEqual(S.last('swing'), { t: 'swing', i: 4 });
});

test('gs mauls: a blow is asked only of my own held foe at another held foe, its own terms are kept for its verdict a while, and another page’s foe takes no number here', () => {
  const sent = [];
  const clock = { now: 0 };
  const held = new Map();
  const landed = [];
  const poolOf = { land: (f, d, how) => landed.push([f, d, how]) };
  const foe = (i, own = true, more = {}) => {
    const f = { _gs: i, _gsOwn: own, _gsPool: poolOf, dead: false, mobileType: 0, entity: { weapon: null }, ai: { feet: [i, 0, 0], yaw: 0, height: 1.8 }, ...more };
    held.set(i, f);
    return f;
  };
  const mauls = createGsMauls({ send: (f) => sent.push(f) > 0, held: (f) => held.get(f?._gs) === f, heldBy: (i) => held.get(i) ?? null, now: () => clock.now });
  const mine = foe(1);
  const other = foe(2);
  const theirs = foe(3, false);
  const stray = { _gs: 9, _gsOwn: true, dead: false, ai: { feet: [0, 0, 0] }, entity: {} };
  assert.deepEqual([mauls.ask(mine, other), mauls.ask(mine, theirs), mauls.ask(theirs, mine), mauls.ask(mine, stray), mauls.ask(stray, mine), mauls.ask(mine, mine)], [true, true, false, false, false, false]);
  assert.deepEqual(sent, [{ t: 'swing', i: 1, at: 2 }, { t: 'swing', i: 1, at: 3 }]);
  // a frame that never left is still the server's blow: the page rolls nothing in its place
  const quiet = createGsMauls({ send: () => false, held: (f) => held.get(f?._gs) === f, heldBy: (i) => held.get(i) ?? null });
  assert.equal(quiet.ask(mine, other), true);
  // whose damage is the server's roll
  assert.deepEqual([mauls.rolled(other, mine), mauls.rolled(mine, theirs), mauls.rolled(other, stray), mauls.rolled(stray, mine), mauls.rolled(other, null)], [true, false, false, false, false]);
  const was = audio.play3d;
  audio.play3d = () => {};
  try {
    // my own foe takes the number through its pool's door, with the striker; another page's takes none
    assert.equal(mauls.verdict({ t: 'maul', i: 1, at: 2, d: 5 }), true);
    assert.deepEqual(landed, [[other, 5, { fromPlayer: false, striker: mine }]]);
    assert.equal(mauls.verdict({ t: 'maul', i: 1, at: 3, d: 5 }), true);
    assert.equal(landed.length, 1);
    // a shaft's terms are kept for its verdict, and forgotten after it, after a while, and with the room
    const stage = { showBloodSplash: (...a) => stage.splashes.push(a), splashes: [] };
    mauls.ask(mine, other, stage, { dir: [0, 0, 1], weapon: { templateIndex: 130 } });
    assert.deepEqual(sent.at(-1), { t: 'swing', i: 1, at: 2, sh: 1 });
    mauls.verdict({ t: 'maul', i: 1, at: 2, d: 5 });
    assert.equal(stage.splashes.length, 1, 'the blood on the pool’s own stage');
    mauls.verdict({ t: 'maul', i: 1, at: 2, d: 5 });
    assert.equal(stage.splashes.length, 1, 'kept for one verdict');
    mauls.ask(mine, other, stage);
    clock.now = MAUL_KEPT_MS + 1;
    mauls.ask(mine, theirs);
    mauls.verdict({ t: 'maul', i: 1, at: 2, d: 5 });
    assert.equal(stage.splashes.length, 1, 'a verdict that came too late plays as a plain blow');
    mauls.ask(mine, other, stage);
    mauls.forget();
    mauls.verdict({ t: 'maul', i: 1, at: 2, d: 5 });
    assert.equal(stage.splashes.length, 1);
    // no more are kept than the most
    for (let k = 0; k < MAULS_KEPT + 5; k++) mauls.ask(mine, foe(100 + k), stage);
    mauls.verdict({ t: 'maul', i: 1, at: 100, d: 5 });
    assert.equal(stage.splashes.length, 1, 'the oldest was let go');
    mauls.verdict({ t: 'maul', i: 1, at: 100 + MAULS_KEPT + 4, d: 5 });
    assert.equal(stage.splashes.length, 2, 'the newest is kept');
  } finally {
    audio.play3d = was;
  }
});

test('gs allies: a town’s defender is asked of the server as an ally of the watch’s kind, and a crime turns him back: let go, and asked for again as a watchman', async (t) => {
  const pe = playerEntity();
  const guards = createCityGuards(poolRig({ playerEntity: pe }));
  const S = served([guards], t, pe);
  const me = [110, 0, 210];
  S.host.welcome(true, ROOM);
  S.step(0, me);
  const g = await guards.standBearer([110, 0, 212], 0);
  const d = await guards.standDefender({ playerFeet: me, threats: [], minDistance: 2, maxDistance: 6 });
  assert.ok(g?.defender && d?.defender, 'two defenders stand');
  assert.deepEqual([ledKind(d), ledMarks(d), d.entity.team], [true, { al: 1 }, 'PlayerAlly']);
  const asks = S.sent.filter((f) => f.t === 'stand');
  assert.deepEqual(asks.map((f) => [f.n, f.m, f.al, f.lv]), [[ledWatchNumberOf(g), g.mobileType, 1, undefined], [ledWatchNumberOf(d), d.mobileType, 1, undefined]]);
  S.hold(g, 6, ledWatchNumberOf);
  S.hold(d, 7, ledWatchNumberOf);
  assert.deepEqual([S.host.door.held(g), S.host.door.held(d)], [true, true]);
  // a crime: the defender is the watch again, on its own side, so the ally the server built is not him any more
  pe.crimeCommitted = 4;
  S.clock.now = LED_REPORT_MS;
  S.step(S.clock.now, me);
  assert.deepEqual([d.defender, d.entity.team, ledMarks(d)], [false, 'CityWatch', {}]);
  assert.deepEqual([S.last('gone'), S.host.door.held(d)], [{ t: 'gone', i: 7 }, false]);
  S.clock.now = LED_REPORT_MS * 2;
  S.step(S.clock.now, me);
  const again = S.last('stand');
  assert.deepEqual([again.n, again.m, again.al], [ledWatchNumberOf(d), d.mobileType, undefined], 'asked for again as a watchman');
  // the raid's Standard-Bearer keeps the square, and stays the ally the server holds
  assert.deepEqual([g.defender, S.host.door.held(g), ledMarks(g)], [true, true, { al: 1 }]);
});
