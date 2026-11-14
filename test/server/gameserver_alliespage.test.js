// An ally and a foe of one page, and the game server, together over a cell of the open world: the page's real shadow
// host (scenes/gsShadowHost.js) with its led host and its own pool (scenes/exteriorFoes.js) on one side, a real seat
// in a real room with no walls on the other, each one's frames handed straight to the other. The page stands both
// and steps both; the server holds both, rolls the ally's blow on the foe and the foe's on the ally, and calls the
// death. Nothing here is a stand-in but the socket, the ground under the player and the picture.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomTable, roomAccepted } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame, seatLeave } from '../../game-server/src/seats.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { heldAlly } from '../../game-server/src/heldBlows.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createGsShadowHost, CLOSE_ROOM_SHUT } from '../../src/scenes/gsShadowHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { audio } from '../../src/systems/audio.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const ME = 'mac-0001';
const STATS = { speed: 50, running: 30, swimming: 30 };
const IDLE = { forward: 0, strafe: 0 };
/** Where the scene's origin stands in the map's units, and how far the scene's heights sit above the world's. */
const BASE = [401_000, 0, 873_500];
const LIFT = 3;
const toWorld = (p) => [BASE[0] + p[0] * 40, p[1] - LIFT, BASE[2] + p[2] * 40];

const floor = () => colliderOfPlace({ v: 1, room: 'dungeon:m123', buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });

function craftCfg() {
  const b = new Uint8Array(74);
  const v = new DataView(b.buffer);
  b[10] = 0x08;
  v.setUint16(52, 4, true);
  const attrs = [40, 50, 50, 85, 50, 50, 90, 55];
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, attrs[i], true);
  return b;
}
function craftMonsterBsa(records) {
  const dataLen = records.reduce((a, [, b]) => a + b.length, 0);
  const out = new Uint8Array(4 + dataLen + 18 * records.length);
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
    v.setInt32(pos + 14, bytes.length, true);
    pos += 18;
  }
  return out;
}
const bsa = craftMonsterBsa([['ENEMY000.CFG', craftCfg()], ['ENEMY007.CFG', craftCfg()]]);
const stubTex = { getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 };
const playerEntity = () => ({
  level: 1, reflexes: 2, health: 500, maxHealth: 500, magicka: 50, maxMagicka: 50, fatigue: 100, maxFatigue: 100, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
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
  audio: null,
  rolls: () => 0.01,
  rand: () => 0.01,
  ...extra,
});
const settle = (ms = 30) => new Promise((r) => setTimeout(r, ms));
/** The page's frames until the server holds `foe`, or a few seconds of them: the pool steps, the page reports its
 *  body, and a few ticks later asks for its foes; the server builds one and answers. */
async function held(J, pool, foe, me, senses, ms = 100) {
  // a loaded machine builds a foe slowly: up to ten seconds of real time, a frame of the page each 25 ms
  for (let k = 0; k < 400 && foe._gs == null; k++) {
    pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
    J.frame(ms);
    await settle(25);
  }
}

/**
 * A page and a server joined by one socket. `reach` is the server's (src/net/gsReach.js): a room it does not hold is
 * closed as the real server closes it. Answers the two ends and the clock they share.
 */
function joined(t, { reach = 'all', room = CELL, placeOf = (key) => fieldLevel(files, key), modes = { mode: 'exterior' }, collider = floor(), start = [0, 0, 0], world = toWorld } = {}) {
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  t.after(() => Object.assign(audio, was));
  _resetServedSwings();
  const lines = [];
  const rooms = new RoomTable({ placeOf, log: (l) => lines.push(l) });
  const clock = { now: 1000 };
  const server = { seat: null, heard: [], sockets: 0 };
  class Bridge {
    constructor(url) {
      this.url = url;
      this.sent = [];
      this.seat = null;
      server.sockets += 1;
      server.sock = this;
    }
    send(s) {
      const f = JSON.parse(s);
      this.sent.push(f);
      if (f.t !== 'hello') return void (this.seat && seatFrame(rooms, this.seat, s));
      // the hello, as gameServer.js takes it: a room past the server's reach is closed, any other is seated
      if (!roomAccepted(f.room, reach)) return void queueMicrotask(() => this.onclose?.({ code: CLOSE_ROOM_SHUT, reason: 'room not served here' }));
      const conn = { send: (out) => (server.heard.push(out), this.onmessage?.({ data: JSON.stringify(out) })), close: (code, why) => this.onclose?.({ code, reason: why }), open: () => true };
      server.seat = this.seat = seatPlayer({ rooms, conn, roomKey: f.room, who: { s: 'acct', n: 'Tester' }, hello: f, log: (l) => lines.push(l), clock: () => clock.now, foes: true, vitals: 'enforce' });
    }
    /** The page lets the socket go: its seat leaves the room, as a closed socket's does. */
    close() {
      if (this.seat) seatLeave(rooms, this.seat, clock.now, (l) => lines.push(l));
      if (server.seat === this.seat) server.seat = null;
      this.seat = null;
    }
  }
  const motor = new PlayerMotor(collider, STATS);
  motor.spawn(...start);
  const pe = playerEntity();
  const session = { room, id: ME, mintToken: async () => 'tok' };
  const said = [];
  const host = createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: Bridge, now: () => clock.now, log: (l) => said.push(l), entity: pe }, world);
  // The page leaves its room when the test ends, pass or fail: a report its health owes would else wait on a
  // clock that has stopped, and its timer would hold the process open.
  t.after(() => {
    session.room = null;
    clock.now += 60_000;
    motor.update(1 / 60, IDLE, 0);
  });
  /** One frame of the page, `ms` later. The room steps after it when its own tick is due: twenty a second, so a
   *  page running short frames sends several before the server reads any. */
  let steppedAt = -Infinity;
  const frame = (ms = 100) => {
    clock.now += ms;
    motor.update(1 / 60, IDLE, 0);
    if (!server.seat || clock.now - steppedAt < 50) return;
    steppedAt = clock.now;
    rooms.get(session.room)?.step(clock.now);
  };
  /** The page knocks: its first frame mints, the socket opens, and the hello goes. */
  const knock = async () => {
    const before = server.sockets;
    frame();
    await settle(5);
    if (server.sockets > before) server.sock.onopen();
    await settle(5);
    if (server.seat) await server.seat.welcomed;
  };
  return { rooms, server, motor, pe, session, modes, host, said, lines, clock, frame, knock };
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

test('allies, both ends: an ally and a foe the page stands are both held; the server rolls each one’s blow at the other, the page plays its verdict, and the foe’s death is the asker’s kill', { skip }, async (t) => {
  const J = joined(t);
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe }));
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  J.frame();
  const ally = await pool.spawnFoe(0, [me[0] + 6, me[1], me[2]], { feetGiven: true, allied: true });
  const rat = await pool.spawnFoe(0, [me[0] + 7, me[1], me[2]], { feetGiven: true });
  await held(J, pool, ally, me, senses);
  await held(J, pool, rat, me, senses);
  assert.ok(ally._gs != null && rat._gs != null, `the server holds both: ${J.lines.join(' | ')} ${J.said.join(' | ')}`);
  const asked = J.server.sock.sent.filter((f) => f.t === 'stand');
  assert.deepEqual(asked.map((f) => [f.al, f.lv]), [[1, 1], [undefined, undefined]], 'the ally is asked for as one, at its level');
  const hers = room.foes.rest.get(ally._gs);
  const his = room.foes.rest.get(rat._gs);
  assert.deepEqual([heldAlly(hers), heldAlly(his), hers.entity.team, hers.rec.street], [true, false, 'PlayerAlly', undefined]);
  J.frame(50);
  J.frame(100);
  assert.deepEqual([ally.entity.health, rat.entity.health], [hers.entity.health, his.entity.health], 'each at the health the server holds');
  // every blow the page would roll itself is counted: none is, and each of the server's rolls answers 3
  let rolledHere = 0;
  let serverRolls = 0;
  const roomsRoll = room.foes.blowRoll;
  room.foes.blowRoll = () => (serverRolls++, 3);
  registerFormulaOverride('calculateAttackDamage', () => (rolledHere++, 999));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  // the ally's blow at the foe comes due: asked of the server, rolled there, and its number is what lands here
  const full = his.entity.health;
  assert.ok(full > 6, String(full));
  armBlow(ally, rat);
  pool.update(0.016, me, [me[0], me[1] + 1.6, me[2]], senses);
  assert.deepEqual(J.server.sock.sent.filter((f) => f.t === 'swing').at(-1), { t: 'swing', i: ally._gs, at: rat._gs });
  assert.deepEqual(J.server.heard.filter((f) => f.t === 'maul').at(-1), { t: 'maul', i: ally._gs, at: rat._gs, d: 3 });
  assert.deepEqual([serverRolls, rolledHere, his.entity.health], [1, 0, full - 3]);
  assert.equal(rat.entity.health, full - 3, 'landed here by the verdict, before any record says so');
  J.frame(100);
  J.frame(100);
  assert.equal(rat.entity.health, full - 3, 'one health, the server’s');
  assert.equal(J.server.sock.sent.filter((f) => f.t === 'hit').length, 0, 'and the page told no number');
  // the foe's blow back at the ally is nobody's
  const before = hers.entity.health;
  armBlow(rat, ally);
  pool.update(0.016, me, [me[0], me[1] + 1.6, me[2]], senses);
  assert.deepEqual(J.server.heard.filter((f) => f.t === 'maul').at(-1), { t: 'maul', i: rat._gs, at: ally._gs, d: 3 });
  assert.deepEqual([hers.entity.health, hers.by, rolledHere], [before - 3, null, 0]);
  // the ally fells it: the server calls the death, the kill is the asker's, and the page's foe dies by the server's word
  his.entity.health = 2;
  J.frame(600);
  armBlow(ally, rat);
  pool.update(0.016, me, [me[0], me[1] + 1.6, me[2]], senses);
  assert.deepEqual([his.dead, his.killedBy === J.server.seat], [true, true]);
  J.frame(100);
  J.frame(100);
  assert.equal(rat.dead, true, 'dead on the page by the server’s word');
  assert.ok(room.foes.loot.boxes.get(`enc:${his.i}`), 'and its body carries the server’s list');
  room.foes.blowRoll = roomsRoll;
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});
