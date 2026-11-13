// The page and the game server together, over a cell of the open world: the page's real shadow host
// (scenes/gsShadowHost.js) with its led host, its vitals host and its own pool of foes (scenes/exteriorFoes.js) on one
// side; a real seat in a real room with no walls (game-server/src/seats.js, levels.js fieldLevel, fieldBody.js,
// ledFoes.js) on the other. Each one's frames are handed straight to the other. Nothing here is a stand-in but the
// socket, the ground under the player and the picture.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { RoomTable, roomAccepted } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame, seatLeave } from '../../game-server/src/seats.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { createExteriorFoes } from '../../src/scenes/exteriorFoes.js';
import { createGsShadowHost, worldMetres, CLOSE_ROOM_SHUT } from '../../src/scenes/gsShadowHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { setStaffPowers, staffHealed, setStaffListener } from '../../src/characters/playerEntity.js';
import { readGsStaff } from '../../src/net/gsWire.js';
import { audio } from '../../src/systems/audio.js';
import { goldStack } from '../../src/systems/inventory.js';
import { roomContainerName, baseSignature } from '../../src/systems/roomLoot.js';
import { lootWindow } from '../net/bodyLootHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const NEXT = 'world:12,28';
const ME = 'mac-0001';
const STATS = { speed: 50, running: 30, swimming: 30 };
const IDLE = { forward: 0, strafe: 0 };
/** Where the scene's origin stands in the map's units, and how far the scene's heights sit above the world's. */
const BASE = [401_000, 0, 873_500];
const LIFT = 3;
const toWorld = (p) => [BASE[0] + p[0] * 40, p[1] - LIFT, BASE[2] + p[2] * 40];
const near = (a, b, eps = 1e-6) => a.every((v, i) => Math.abs(v - b[i]) <= eps);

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
const bsa = craftMonsterBsa([['ENEMY000.CFG', craftCfg()]]);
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
function weaponOver(reach) {
  return {
    strikingWeapon: { name: 'Saber', templateIndex: 120, material: 0, group: 'Weapons' },
    machine: { state: 2 },
    onAttackResult: () => {},
    resolveHit(live, _player, _canSee, _rolls, _back, _say, _poison, { served } = {}) {
      return reach.filter((f) => live.includes(f)).map((foe) => (served?.(foe) ? { foe, damage: 0, served: true } : { foe, damage: 9999 }));
    },
  };
}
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
function joined(t, { reach = 'all', room = CELL, placeOf = (key) => fieldLevel(files, key), modes = { mode: 'exterior' }, collider = floor(), start = [0, 0, 0], world = toWorld, glyphs = undefined } = {}) {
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
      server.seat = this.seat = seatPlayer({ rooms, conn, roomKey: f.room, who: { s: 'acct', n: 'Tester', ...(glyphs ? { g: glyphs } : {}) }, hello: f, log: (l) => lines.push(l), clock: () => clock.now, foes: true, vitals: 'enforce' });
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

test('cell, both ends: the page joins a cell, the server believes the body where the page says in the world\'s own metres, and counts its health there', { skip }, async (t) => {
  const J = joined(t);
  await J.knock();
  const welcome = J.server.heard.find((f) => f.t === 'welcome');
  assert.deepEqual([welcome.room, welcome.led, welcome.foes, welcome.vt, welcome.id], [CELL, 1, true, 1, ME], J.lines.join('\n'));
  assert.ok(J.server.seat.shadow instanceof FieldBody);
  assert.deepEqual([J.host.open, J.host.room, J.host.foes], [true, CELL, true]);
  // the body: the scene's point told in the world's metres
  J.frame();
  assert.ok(near([...J.server.seat.shadow.motor.pos], worldMetres(toWorld(J.motor.pos))), `${J.server.seat.shadow.motor.pos}`);
  assert.ok(near([...J.server.seat.shadow.motor.pos], [BASE[0] / 40, -LIFT, BASE[2] / 40], 0.05));
  // the player walks: the server's body follows the page's reports
  J.motor.spawn(4, 0, -2);
  J.frame();
  J.frame();
  assert.ok(near([...J.server.seat.shadow.motor.pos], worldMetres(toWorld(J.motor.pos))));
  // its health is counted: a fall the page reports is taken, and the report went up from the open world
  for (let i = 0; i < 4; i++) J.frame(300);
  const settled = J.pe.health;
  J.pe.health = settled - 20;
  for (let i = 0; i < 4; i++) J.frame(300);
  const reports = J.server.sock.sent.filter((f) => f.t === 'vit');
  assert.ok(reports.length >= 1 && reports.at(-1).h === settled - 20, JSON.stringify(reports.at(-1)));
  assert.equal(J.pe.health, settled - 20, 'and the fall stands: nothing is given back');
  assert.equal(J.server.heard.some((f) => f.t === 'fix'), false, 'a room with no walls puts no body back');
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a foe the page stands in the open world is held by the server, which rolls the blow on it and the blow it lands, and calls its death', { skip }, async (t) => {
  const J = joined(t);
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const hurt = [];
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: (d) => hurt.push(d) }));
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  // the pool steps a frame in the open world, so the led host knows it stands foes here
  pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  J.frame();
  const rat = await pool.spawnFoe(0, [me[0] + 1, me[1], me[2]], { feetGiven: true });
  rat.ai.isHostile = true;
  await held(J, pool, rat, me, senses);
  assert.ok(rat._gs != null, `the server holds it\n${J.lines.join('\n')}\n${J.said.join('\n')}`);
  const theirs = room.foes.rest.get(rat._gs);
  assert.ok(theirs?.led && theirs.asked);
  assert.ok(near([...theirs.ai.feet], worldMetres(toWorld(rat.ai.feet))), 'in the world\'s metres, where the page stood it');
  // the room's stream reaches the page: the foe takes the health the server holds
  J.frame(50);
  J.frame(100);
  assert.deepEqual([rat.entity.health, rat.entity.maxHealth], [theirs.entity.health, theirs.entity.maxHealth]);
  // the page walks it nearer and says so with its next report
  rat.ai.feet[0] = me[0] + 0.6;
  J.frame(250);
  assert.ok(near([...theirs.ai.feet], worldMetres(toWorld(rat.ai.feet))), 'the server believes where its page leads it');
  // its blow at me comes due: the server's roll is what lands
  J.frame(600);
  pool.ledBlow(rat, null);
  const harm = J.server.heard.filter((f) => f.t === 'harm').at(-1);
  assert.ok(harm && harm.xs === 1 && harm.i === rat._gs && harm.far === undefined, JSON.stringify(harm));
  assert.deepEqual(hurt, harm.dmg > 0 ? [harm.dmg] : [], 'what reached me is the server\'s number');
  // my swing reaches it: the page's own 9,999 counts for nothing
  const before = rat.entity.health;
  J.frame(1500);
  pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  const verdict = J.server.heard.filter((f) => f.t === 'blow').at(-1);
  assert.ok(verdict && verdict.xs === 1 && verdict.d < 9999 && !verdict.no, JSON.stringify(verdict));
  assert.equal(rat.entity.health, Math.max(0, before - verdict.d));
  assert.equal(rat.entity.health, theirs.entity.health, 'one health, the server\'s');
  // the server calls its death, and the page's word takes its record down
  theirs.entity.health = 0.001;
  for (let k = 0; k < 40 && !theirs.dead; k++) {
    J.frame(1500);
    pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  }
  assert.equal(theirs.dead, true);
  J.frame(150);
  assert.equal(rat.dead, true, 'the page\'s foe died by the server\'s word');
  J.frame(250);
  assert.equal(room.foes.rest.size, 1, 'the server keeps it while its body lies: the list on it is the server’s');
  pool.foes.splice(pool.foes.indexOf(rat), 1);
  J.frame(250);
  assert.equal(room.foes.rest.size, 0, 'and forgets it once the body is gone from its pool');
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
});

test('cell, both ends: a wounded foe followed across a cell’s edge is asked for again in the next cell, keeps the health the page holds, and still takes the server’s blows', { skip }, async (t) => {
  const J = joined(t);
  await J.knock();
  J.frame();
  await J.rooms.get(CELL).foes.ready;
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: () => {} }));
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  const step = () => pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  const swing = () => pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  step();
  J.frame();
  const rat = await pool.spawnFoe(0, [me[0] + 1, me[1], me[2]], { feetGiven: true });
  rat.ai.isHostile = true;
  await held(J, pool, rat, me, senses);
  J.frame(50);
  J.frame(100);
  const first = rat._gs;
  assert.ok(first != null);
  // wounded in the first cell: the server's copy is brought low, and the page's follows it
  const theirs = J.rooms.get(CELL).foes.rest.get(first);
  theirs.entity.health = Math.max(2, Math.floor(theirs.entity.maxHealth / 3));
  J.frame(150);
  J.frame(150);
  const wounded = rat.entity.health;
  assert.ok(wounded < rat.entity.maxHealth && wounded === theirs.entity.health);
  // the player crosses into the next cell, the foe at its heels: a new room on the server, a new seat
  J.session.room = NEXT;
  await J.knock();
  assert.deepEqual([J.host.room, J.host.open, J.rooms.get(CELL)?.foes.rest.size ?? 0], [NEXT, true, 0], 'the old room let its held foes go');
  await J.rooms.get(NEXT).foes.ready;
  assert.equal(rat._gs, null, 'the page’s foe is its own again until it is asked for');
  await held(J, pool, rat, me, senses);
  assert.ok(rat._gs != null, `asked for again in the next cell\n${J.lines.join('\n')}`);
  const again = J.rooms.get(NEXT).foes.rest.get(rat._gs);
  J.frame(50);
  J.frame(150);
  assert.equal(again.entity.health, again.entity.maxHealth, 'the server built it whole');
  assert.equal(rat.entity.health, wounded, 'and the page’s foe is not healed by it');
  // my swing: the server rolls it, and it comes off the health the page holds
  J.frame(1500);
  swing();
  const verdict = J.server.heard.filter((f) => f.t === 'blow').at(-1);
  assert.ok(verdict && verdict.xs === 1 && verdict.i === rat._gs && verdict.d < 9999, JSON.stringify(verdict));
  assert.equal(rat.entity.health, Math.max(0, wounded - verdict.d));
  // it falls on the page when the health the page holds is gone, and the server is told
  for (let k = 0; k < 60 && !rat.dead; k++) {
    J.frame(1500);
    swing();
  }
  assert.equal(rat.dead, true);
  // the server's copy stands, so the body is no roll of the server's: its next record says so, and the page lets it go
  for (let k = 0; k < 40 && J.rooms.get(NEXT).foes.rest.size; k++) J.frame(250);
  assert.equal(J.rooms.get(NEXT).foes.rest.size, 0, 'the page’s word took the server’s copy down');
  assert.deepEqual([rat._gsBody ?? null, rat.corpseDisabled === true], [null, false], 'and the body keeps the page’s own roll, open');
  assert.equal(J.lines.some((l) => /threw/.test(l)), false, J.lines.join('\n'));
});

test('cell: a server whose reach stops at the doors closes the knock, and the page keeps the open world\'s fights and knocks no more', { skip }, async (t) => {
  const J = joined(t, { reach: 'indoors' });
  await J.knock();
  assert.deepEqual([J.server.sockets, J.server.seat, J.host.open], [1, null, false]);
  assert.ok(J.said.some((l) => /does not run the open world/.test(l)), J.said.join('\n'));
  // minutes later, and in the next cell: no second knock
  for (let i = 0; i < 20; i++) J.frame(30_000);
  J.session.room = NEXT;
  for (let i = 0; i < 5; i++) J.frame(30_000);
  await settle(5);
  assert.equal(J.server.sockets, 1);
  assert.equal(J.said.filter((l) => /does not run the open world/.test(l)).length, 1, 'said once');
});

test('cell: a page with no word of the world\'s frame joins no cell', { skip }, async () => {
  const motor = new PlayerMotor(floor(), STATS);
  motor.spawn(0, 0, 0);
  let sockets = 0;
  class Never {
    constructor() {
      sockets += 1;
    }
    send() {}
    close() {}
  }
  createGsShadowHost(motor, () => ({ room: CELL, id: ME, mintToken: async () => 'tok' }), { mode: 'exterior' }, { url: 'ws://gs:8790', WebSocketImpl: Never, now: () => 0, log: () => {}, entity: playerEntity() });
  motor.update(1 / 60, IDLE, 0);
  await settle(5);
  assert.equal(sockets, 0);
});

/** Tigonus: a jeweller's in Daggerfall's own layout. */
const SHOP = 'interior:m56939654.65792';
const ROOT = new URL('../../', import.meta.url);
/** A spot on the building's floor: the middle of its walls, landed. */
function floorOf(level) {
  const box = level.collider.bounds();
  for (let dx = 0; dx <= 4; dx += 0.5) {
    for (const s of [1, -1]) {
      const at = floorLanding(level.collider, [(box.min[0] + box.max[0]) / 2 + s * dx, box.max[1], (box.min[2] + box.max[2]) / 2]);
      if (at) return at;
    }
  }
  return null;
}

test('building, both ends: the foes standing in a building as the player walks in are held once the server has heard where the body stands, with no ask refused', { skip }, async (t) => {
  const level = await interiorLevel(files, SHOP, ROOT, undefined, { foes: true });
  const spot = floorOf(level);
  // the building's frame on the page: turned as the server's own, at no place
  const [m0, m2, m8, m10] = level.interior.turn;
  const origin = [m0, 0, m2, 0, 0, 1, 0, 0, m8, 0, m10, 0, 0, 0, 0, 1];
  const modes = { mode: 'interior', interiorCtx: { origin, actions: null } };
  const J = joined(t, { reach: 'indoors', room: SHOP, placeOf: () => level, modes, collider: level.collider, start: spot, world: null });
  // a rat stands in the shop before the page has joined its room on the server
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: () => {} }));
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  const rat = await pool.spawnFoe(0, [me[0] + 1, me[1], me[2]], { feetGiven: true });
  rat.ai.isHostile = true;
  assert.equal(rat._gs ?? null, null, 'the page’s own until the server answers');
  await J.knock();
  const welcome = J.server.heard.find((f) => f.t === 'welcome');
  assert.deepEqual([welcome.room, welcome.foes, welcome.vt], [SHOP, true, 1], J.lines.join(' | '));
  await J.rooms.get(SHOP).foes.ready;
  // the page runs at sixty frames a second, the room at twenty ticks: an ask sent the frame after the body's first
  // report would reach a room that has not stepped it
  await held(J, pool, rat, me, senses, 16);
  assert.ok(rat._gs != null, `held${String.fromCharCode(10)}${J.lines.join(String.fromCharCode(10))}`);
  assert.equal(J.lines.some((l) => /refused/.test(l)), false, `no ask was refused: ${J.lines.join(' | ')}`);
  const theirs = J.rooms.get(SHOP).foes.rest.get(rat._gs);
  assert.ok(theirs?.led && near([...theirs.ai.feet], rat.ai.feet, 0.01), 'where the page stands it, in the room’s frame');
  // and the fight is the server’s: my swing rolls nothing here
  J.frame(1500);
  pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  const verdict = J.server.heard.filter((f) => f.t === 'blow').at(-1);
  assert.ok(verdict && verdict.xs === 1 && verdict.i === rat._gs && verdict.d < 9999, JSON.stringify(verdict));
});

test('staff, both ends: a staff member’s /heal is not taken back and /god holds the count, where any other page’s same words are ignored and its heal is cut', { skip }, async (t) => {
  t.after(() => {
    setStaffPowers({ god: false });
    setStaffListener(null);
  });
  assert.deepEqual([readGsStaff({ t: 'staff', k: 'heal' }), readGsStaff({ t: 'staff', k: 'god', on: 1 }), readGsStaff({ t: 'staff', k: 'god', on: 0 })], [{ k: 'heal' }, { k: 'god', on: true }, { k: 'god', on: false }]);
  for (const bad of [null, {}, { k: 'god' }, { k: 'god', on: true }, { k: 'fly', on: 1 }, { k: 'tp' }]) assert.equal(readGsStaff(bad), null, JSON.stringify(bad));
  for (const staff of [true, false]) {
    const J = joined(t, staff ? { glyphs: ['dev'] } : {});
    await J.knock();
    for (let i = 0; i < 4; i++) J.frame(300);
    const full = J.pe.health;
    const cuts = () => J.server.heard.filter((f) => f.t === 'vit' && f.c > 0).length;
    // hurt by something the server does not roll, then /heal as the world host runs it: the health set, then the word
    // more than the count's own bank of unseen regen could pay for
    J.pe.health = Math.max(1, full - 70);
    for (let i = 0; i < 3; i++) J.frame(300);
    const before = cuts();
    J.pe.health = full;
    staffHealed();
    for (let i = 0; i < 4; i++) J.frame(300);
    assert.equal(J.server.sock.sent.some((f) => f.t === 'staff' && f.k === 'heal'), true, 'the word went up');
    if (staff) assert.deepEqual([J.pe.health, cuts() - before], [full, 0], 'the heal stands');
    else {
      assert.ok(J.pe.health < full && cuts() > before, `a page with no staff glyph has its heal cut (${J.pe.health} of ${full})`);
      assert.ok(J.lines.some((l) => /said a staff word \(heal\) with no staff glyph/.test(l)), J.lines.join(' | '));
    }
    // /god: the count keeps every blow off, as the page withholds it
    setStaffPowers({ god: true });
    J.frame(300);
    assert.deepEqual(J.server.sock.sent.filter((f) => f.t === 'staff' && f.k === 'god').map((f) => f.on), [1]);
    const room = J.rooms.get(CELL);
    await room.foes.ready;
    const L = J.server.seat.vitals;
    const hp = L.hp;
    const w = room.foes.vitals.harm(J.server.seat, { i: 1, enc: true, entity: { level: 1 } }, 9, J.clock.now);
    assert.deepEqual([w, L.hp === hp, !!L.god], staff ? [0, true, true] : [w, false, false], staff ? 'nothing comes off a staff count under /god' : 'any other count takes the blow');
    setStaffPowers({ god: false });
    J.frame(300);
    if (staff) assert.equal(L.god, false, 'said off, it is off');
    seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
  }
});

/** The pool as a page in a relay room has it: a body's own state reads its takes only there (scenes/bodyLootHost.js). */
const relayNet = () => ({ selfId: () => ME, room: () => CELL, onPeerHit: () => true, toWire: (feet) => [feet[0], feet[1], feet[2]], toScene: (p) => [p[0], p[1], p[2]] });
const DAGGER = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
const PAGE_ROLL = { group: 'Weapons', templateIndex: 116, name: 'Shortsword', material: 0, value: 30 };

/**
 * A held rat brought down by the server's word in a cell. The page rolled a shortsword for its body; the server's
 * roll for it is given, a dagger and 25 gold, and every frame that carries that roll is the real one.
 */
async function fallen(t) {
  const J = joined(t);
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: () => {} }));
  pool.setNet(relayNet());
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  J.frame();
  const rat = await pool.spawnFoe(0, [me[0] + 0.8, me[1], me[2]], { feetGiven: true });
  rat.ai.isHostile = true;
  await held(J, pool, rat, me, senses);
  assert.ok(rat._gs != null, `the server holds it\n${J.lines.join('\n')}\n${J.said.join('\n')}`);
  J.frame(50);
  J.frame(100);
  rat.entity.items = [{ ...PAGE_ROLL }];
  const theirs = room.foes.rest.get(rat._gs);
  const canon = `enc:${rat._gs}`;
  theirs.entity.health = 0.001;
  for (let k = 0; k < 40 && !theirs.dead; k++) {
    J.frame(1500);
    pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  }
  assert.equal(theirs.dead, true);
  const box = room.foes.loot.boxes.get(canon);
  assert.ok(box, `the room minted the body\n${J.lines.join('\n')}`);
  const items = [{ ...DAGGER }, goldStack(25)];
  box.base = { name: roomContainerName(room.foes.key, canon, box.terms.g), terms: { ...box.terms }, items, full: [null, 25], rejects: [], lootCap: null, champion: null, h: baseSignature(items) };
  J.frame(150);
  J.frame(150);
  assert.equal(rat.dead, true, 'the page’s foe died by the server’s word');
  const w = lootWindow({ entity: J.pe });
  /** The player presses the body, takes the piece `choose` names through the window, and shuts it. */
  const take = (choose) => {
    pool.takeLoot(pool.corpseKeyOf(rat), () => {}, (hooks) => w.open(hooks));
    const got = w.take(choose);
    w.close();
    return got;
  };
  const claims = () => J.server.sock.sent.filter((f) => f.t === 'claim');
  const loot = () => J.server.heard.filter((f) => f.t === 'loot');
  return { J, room, pool, rat, canon, me, take, claims, loot };
}

test('cell, both ends: a held foe’s body carries the server’s list and none of the page’s roll, and each take off it is the server’s grant under the server’s id', { skip }, async (t) => {
  const { J, room, pool, rat, canon, take, claims, loot } = await fallen(t);
  assert.deepEqual(rat.entity.items.map((it) => it.name), ['Dagger', 'Gold Pieces'], `the server’s list lies on it\n${J.lines.join('\n')}`);
  assert.equal(rat.corpseDisabled, false, 'and it may be searched');
  assert.equal(room.foes.rest.size, 1, 'the server keeps the foe while its body lies');
  // the dagger: out of the pack until the verdict, then in it under the id the server granted it by
  assert.ok(take((it) => it.name === 'Dagger'), 'the window gave it up');
  const claim = claims().at(-1);
  assert.deepEqual([claim?.w.k, claim?.w.q?.[0]?.p, claim?.w.q?.[0]?.n], [canon, 0, 1], JSON.stringify(claim));
  assert.equal(J.pe.items.some((it) => it.name === 'Dagger'), false, 'lifted until the server answers');
  J.frame(100);
  J.frame(100);
  const mine = J.pe.items.find((it) => it.name === 'Dagger');
  const told = loot().flatMap((f) => f.u ?? []).find(([id]) => id === claim.w.q[0].id);
  assert.ok(mine && told && mine.uid === told[1] && /^[0-9a-f]{16}$/.test(mine.uid), `${JSON.stringify(mine)} ${JSON.stringify(told)}\n${J.lines.join('\n')}`);
  assert.equal(rat.entity.items.some((it) => it.name === 'Dagger'), false, 'and no longer on the body');
  // the gold: the purse holds what the server granted
  const purse = J.pe.goldPieces ?? 0;
  assert.ok(take((it) => it.name === 'Gold Pieces'));
  assert.equal(J.pe.goldPieces ?? 0, purse, 'the coin is lifted until the verdict too');
  J.frame(100);
  J.frame(100);
  assert.equal(J.pe.goldPieces ?? 0, purse + 25);
  assert.equal([...J.pe.items, ...rat.entity.items].some((it) => it.name === 'Shortsword'), false, 'the page’s own roll went nowhere');
  // the server's box says the same
  const box = room.foes.loot.boxes.get(canon);
  assert.deepEqual([...box.state.taken].sort(), [0, 1]);
  // the body leaves its pool: the page says so, and the server forgets the foe and its box
  pool.foes.splice(pool.foes.indexOf(rat), 1);
  J.frame(250);
  J.frame(250);
  assert.equal(room.foes.rest.size, 0, 'and the server forgot it');
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
});

test('cell, both ends: a take from where the server holds the player too far is refused, lies on the body again, and is granted once the player stands at it', { skip }, async (t) => {
  const { J, rat, me, take, claims, loot } = await fallen(t);
  // the player steps well away: the page's own reach is its window's to check, the server's is the server's
  J.motor.spawn(me[0] + 30, me[1], me[2]);
  J.frame();
  J.frame();
  assert.ok(take((it) => it.name === 'Dagger'));
  const far = claims().at(-1).w.q[0].id;
  J.frame(100);
  J.frame(100);
  assert.deepEqual(loot().flatMap((f) => f.n ?? []).find(([id]) => id === far), [far, 'far'], J.lines.join('\n'));
  assert.equal(J.pe.items.some((it) => it.name === 'Dagger'), false, 'nothing reached the pack');
  assert.deepEqual(rat.entity.items.map((it) => it.name).sort(), ['Dagger', 'Gold Pieces'], 'and it lies on the body again');
  // back at the body, the same piece is claimed at the same place and granted
  J.motor.spawn(me[0], me[1], me[2]);
  J.frame();
  J.frame();
  for (let i = 0; i < 4; i++) J.frame(300);
  assert.ok(take((it) => it.name === 'Dagger'));
  const again = claims().at(-1).w.q[0];
  assert.deepEqual([again.p, again.id !== far], [0, true]);
  J.frame(100);
  J.frame(100);
  assert.ok(J.pe.items.find((it) => it.name === 'Dagger')?.uid, J.lines.join('\n'));
  assert.equal(rat.entity.items.some((it) => it.name === 'Dagger'), false);
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});
