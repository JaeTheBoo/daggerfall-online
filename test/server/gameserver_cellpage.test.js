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
import { createCityGuards } from '../../src/scenes/cityGuards.js';
import { ledNumberOf, setCellsServed, setStoodRoom } from '../../src/systems/ledDoor.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { bossTraitMask } from '../../src/systems/bossTraits.js';
import { rollContainerBase } from '../../src/scenes/roomBaseRoll.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { onLocationGround } from '../../game-server/src/wilds.js';
import { LED_CARRY_MS } from '../../game-server/src/ledCarry.js';
import { carryIn, carryOut } from '../../game-server/src/seatEvents.js';
import { longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { locationWorldRect } from '../../src/world/streamingWorld.js';
import { skyClassicMinutes, wallMsForSkyMinutes } from '../../src/net/skyLaw.js';
import { heroThreat } from '../../src/systems/heroThreat.js';
import { FOES_STALE_MS, mintSharedStamp } from '../../src/net/wire.js';
import { createGsShadowHost, worldMetres, CLOSE_ROOM_SHUT } from '../../src/scenes/gsShadowHost.js';
import { _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { setStaffPowers, staffHealed, setStaffListener } from '../../src/characters/playerEntity.js';
import { readGsStaff } from '../../src/net/gsWire.js';
import { audio } from '../../src/systems/audio.js';
import { goldStack } from '../../src/systems/inventory.js';
import { roomContainerName, baseSignature, roomClaimId } from '../../src/systems/roomLoot.js';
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
function joined(t, { reach = 'all', room = CELL, placeOf = (key) => fieldLevel(files, key), modes = { mode: 'exterior' }, collider = floor(), start = [0, 0, 0], world = toWorld, glyphs = undefined, realm = false } = {}) {
  const was = { play3d: audio.play3d, playOneShot: audio.playOneShot };
  audio.play3d = () => {};
  audio.playOneShot = () => {};
  t.after(() => Object.assign(audio, was));
  _resetServedSwings();
  const lines = [];
  // `realm`: the seat plays a realm character, whose carries the table keeps from room to room (seatEvents.js)
  const rooms = new RoomTable({ placeOf, log: (l) => lines.push(l), ...(realm ? { onEvent: () => {} } : {}) });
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
      server.seat = this.seat = seatPlayer({ rooms, conn, roomKey: f.room, who: { s: 'acct', n: 'Tester', ...(realm ? { rc: 1, ci: 'r0123456789abcdef0123' } : {}), ...(glyphs ? { g: glyphs } : {}) }, hello: f, log: (l) => lines.push(l), clock: () => clock.now, foes: true, vitals: 'enforce' });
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

// The page once kept its own lower health here. Its copy then fell first, while the server's foe stood, so the
// server had no body for it and the body was empty. A character with carries has one health on both sides.
test('cell, both ends: a wounded foe followed across a cell’s edge is asked for again in the next cell, takes the health the server holds whole, falls with the server’s foe and leaves the server’s body', { skip }, async (t) => {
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
  assert.ok(wounded < again.entity.maxHealth);
  assert.equal(rat.entity.health, again.entity.health, 'and the page’s copy takes the health the server holds, whole');
  // my swing: the server rolls it, and it comes off the one health both hold
  J.frame(1500);
  swing();
  const verdict = J.server.heard.filter((f) => f.t === 'blow').at(-1);
  assert.ok(verdict && verdict.xs === 1 && verdict.i === rat._gs && verdict.d < 9999, JSON.stringify(verdict));
  assert.equal(rat.entity.health, Math.max(0, again.entity.health));
  // it falls on the page with the server's foe
  for (let k = 0; k < 60 && !rat.dead; k++) {
    J.frame(1500);
    swing();
  }
  assert.equal(rat.dead, true);
  assert.equal(again.dead, true, 'the server’s foe fell by the same blow');
  // so the body is the server's: its list is laid on the page's body, and the server keeps it while it lies
  for (let k = 0; k < 8; k++) J.frame(250);
  assert.equal(J.rooms.get(NEXT).foes.rest.get(again.i), again, 'the server holds the body');
  assert.equal(rat._gsBody, `enc:${again.i}`, 'and the page’s body waits on, or shows, the server’s list');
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
async function fallen(t, net = relayNet) {
  const J = joined(t);
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: () => {} }));
  pool.setNet(net(J));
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
  assert.deepEqual([rat.dead, rat.entity.items.length, rat.corpseDisabled], [true, 0, true], 'the page’s roll is off the body the moment it falls, and the body is shut until the server’s list comes');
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

test('cell, both ends: a held foe’s body lies where the page laid its corpse, so a take beside the corpse is granted though the server felled the foe out of reach', { skip }, async (t) => {
  const { J, room, rat, canon, me, take, claims, loot } = await fallen(t);
  for (let k = 0; k < 20 && !rat.corpseMarker; k++) await settle(5);
  assert.ok(rat.corpseMarker, 'the page laid the corpse');
  const box = room.foes.loot.boxes.get(canon);
  const felled = [...box.holder.pos];
  // the foe ran on before its page heard of its death: its corpse lies 4 m past where the server felled it
  const RAN_ON_M = 4;
  rat.corpseMarker.pos = [rat.corpseMarker.pos[0] + RAN_ON_M, rat.corpseMarker.pos[1], rat.corpseMarker.pos[2]];
  J.frame(250);
  J.frame(250);
  const across = Math.hypot(box.holder.pos[0] - felled[0], box.holder.pos[2] - felled[2]);
  assert.ok(Math.abs(across - RAN_ON_M) < 0.05, `the server lays the body where the page did: ${across} m from where it fell\n${J.lines.join('\n')}`);
  // the player stands 2 m past the corpse: in its reach, and out of reach of where the server felled the foe
  J.motor.spawn(me[0] + 0.8 + RAN_ON_M + 2, me[1], me[2]);
  for (let i = 0; i < 4; i++) J.frame(300);
  assert.ok(take((it) => it.name === 'Dagger'));
  const claim = claims().at(-1).w.q[0].id;
  J.frame(100);
  J.frame(100);
  assert.equal(loot().flatMap((f) => f.n ?? []).find(([id]) => id === claim), undefined, J.lines.join('\n'));
  assert.ok(J.pe.items.find((it) => it.name === 'Dagger')?.uid, 'granted into the pack');
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

const OTHER = 'mac-0002';
const copy = (v) => JSON.parse(JSON.stringify(v));
/** The relay as one player's pool sees it, with the other player beside it: each hit the pool says is kept in `hits`. */
const relayOf = (J, id, hits) => ({
  room: () => CELL, inRoom: () => false, selfId: () => id, peers: () => [{ id: id === ME ? OTHER : ME, feet: [...J.motor.pos], height: 1.8 }], now: () => J.clock.now, staleMs: FOES_STALE_MS,
  onPeerHit: (h, fate) => (hits.push({ from: id, data: copy(h) }), fate?.sent?.(), true), toWire: (f) => [f[0], f[1], f[2]], toScene: (p) => [p[0], p[1], p[2]],
});
/** Whether a hit is one of the relay's words about a body: a peek, a claim, a verdict, a take or a grant. */
const bodyWord = (h) => ['bp', 'bq', 'bv', 'br', 'take', 'grant'].some((key) => h.data[key] !== undefined);

/**
 * A second player in the room with no page of its own: a seat that says what the test hands it, stands where the
 * first player's page says its own body is, and keeps what it hears.
 */
async function otherSeat(J) {
  const heard = [];
  const hello = { ...J.server.sock.sent.find((f) => f.t === 'hello'), id: OTHER };
  const conn = { send: (out) => heard.push(out), close: () => {}, open: () => true };
  const seat = seatPlayer({ rooms: J.rooms, conn, roomKey: J.session.room, who: { s: 'acct2', n: 'Other' }, hello, log: (l) => J.lines.push(l), clock: () => J.clock.now, foes: true, vitals: 'enforce' });
  await seat.welcomed;
  let at = 0;
  const say = (frame) => seatFrame(J.rooms, seat, JSON.stringify(frame));
  /** The body reports the page sent since the last call, said by this seat too. */
  const follow = () => {
    for (const f of J.server.sock.sent.slice(at)) if (f.t === 'in') say(f);
    at = J.server.sock.sent.length;
  };
  return { seat, heard, say, follow };
}
/** The server's roll for a body, given: a dagger and 25 gold. */
function rollOf(room, canon) {
  const box = room.foes.loot.boxes.get(canon);
  const items = [{ ...DAGGER }, goldStack(25)];
  box.base = { name: roomContainerName(room.foes.key, canon, box.terms.g), terms: { ...box.terms }, items, full: [null, 25], rejects: [], lootCap: null, champion: null, h: baseSignature(items) };
  return box;
}

test('cell, both ends: the owner’s page says nothing to the relay of a body whose list is the server’s, and answers no take, peek or claim a peer sends it', { skip }, async (t) => {
  const hits = [];
  const { J, pool, rat } = await fallen(t, (j) => relayOf(j, ME, hits));
  assert.deepEqual(rat.entity.items.map((it) => it.name), ['Dagger', 'Gold Pieces']);
  const said = pool.foesFrame(true);
  const mine = said.f.find((r) => r.i === rat.seq);
  assert.deepEqual([mine.d, mine.o, said.bw], [1, 0, undefined], 'its stream offers no pile and no list');
  const claim = { id: roomClaimId(OTHER, mintSharedStamp(), 1), p: 0, n: 1 };
  for (const word of [{ take: 1 }, { bp: [0, 1] }, { g: 1, bq: [claim] }]) pool.applyHit(OTHER, { to: ME, k: CELL, i: rat.seq, ...word });
  J.frame(100);
  assert.deepEqual(hits.filter(bodyWord), [], 'no grant, no list and no verdict left this page');
  assert.deepEqual(rat.entity.items.map((it) => it.name), ['Dagger', 'Gold Pieces'], 'and the body holds what it held');
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a party member’s page shows the server’s list on its puppet of another player’s foe, and each take off it is the server’s grant: the owner’s page is asked nothing', { skip }, async (t) => {
  const J = joined(t);
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const O = await otherSeat(J);
  const hits = [];
  // the other player's page, as far as the relay carries it: a pool that stands the rat and says its stream
  const theirs = createExteriorFoes(poolRig({ playerEntity: playerEntity(), onPlayerHurt: () => {} }));
  theirs.setNet(relayOf(J, OTHER, hits));
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: () => {} }));
  pool.setNet(relayOf(J, ME, hits));
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  const at = [me[0] + 0.8, me[1], me[2]];
  const rat = await theirs.spawnFoe(0, at, { feetGiven: true });
  /** One frame: my pool steps, my page reports, the other seat stands where I do, and its stream reaches my pool. */
  const frame = (ms = 100) => {
    pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
    J.frame(ms);
    O.follow();
    const said = theirs.foesFrame(true);
    if (said) pool.applyFoes(OTHER, copy(said));
  };
  for (let k = 0; k < 4; k++) frame();
  // the other player's page asks the server to hold its rat, as a page does
  O.say({ t: 'stand', n: ledNumberOf(rat), m: rat.mobileType, p: worldMetres(toWorld(at)), y: 0, g: 0, ld: 1 });
  let stood = null;
  for (let k = 0; k < 400 && !stood; k++) {
    frame();
    await settle(25);
    stood = O.heard.find((f) => f.t === 'stood') ?? null;
  }
  assert.ok(stood?.i > 0, `the server holds the other player’s rat\n${J.lines.join('\n')}`);
  const canon = `enc:${stood.i}`;
  // my page holds its puppet of it once the server's stream names its asker
  let pup = null;
  for (let k = 0; k < 200 && pup?._gs !== stood.i; k++) {
    frame();
    await settle(10);
    pup = pool.foes.find((f) => f.puppet === OTHER) ?? null;
  }
  assert.deepEqual([pup?._gs, pup?._gsOwn], [stood.i, false], `my puppet of it is held, and is not mine\n${J.lines.join('\n')}`);
  // the other player fells it: the server calls the death, and that page's stream says so, with no pile to offer
  room.foes.rest.get(stood.i).entity.health = 1;
  O.say({ t: 'hit', i: stood.i, xs: 1, kind: 'spell', dmg: 5 });
  assert.equal(room.foes.rest.get(stood.i).dead, true, J.lines.join('\n'));
  const box = rollOf(room, canon);
  theirs.damageFoe(rat, 9999, me, null, { fromPlayer: false });
  rat.corpseDisabled = true;
  for (let k = 0; k < 60 && !(pup.dead && pup.entity.items.length); k++) {
    frame(150);
    await settle(5);
  }
  assert.deepEqual([pup.dead, pup.entity.items.map((it) => it.name), pup.corpseDisabled === true], [true, ['Dagger', 'Gold Pieces'], false], `the server’s list lies on my puppet’s body\n${J.lines.join('\n')}`);
  const key = pool.corpseKeyOf(pup);
  assert.deepEqual([pool.hoverContents(key).map((it) => it.name), pool.pileBody(key)?.count], [['Dagger', 'Gold Pieces'], 2], 'and its plaque and its tab read that list');
  // my take: claimed of the server, granted under the server's id, and never asked of the owner's page
  const w = lootWindow({ entity: J.pe });
  pool.takeLoot(key, () => {}, (hooks) => w.open(hooks));
  assert.ok(w.take((it) => it.name === 'Dagger'));
  w.close();
  const claim = J.server.sock.sent.filter((f) => f.t === 'claim').at(-1);
  assert.deepEqual([claim?.w.k, claim?.w.q?.[0]?.p, claim?.w.q?.[0]?.n], [canon, 0, 1], JSON.stringify(claim));
  assert.equal(J.pe.items.some((it) => it.name === 'Dagger'), false, 'lifted until the server answers');
  frame(100);
  frame(100);
  const mine = J.pe.items.find((it) => it.name === 'Dagger');
  const told = J.server.heard.filter((f) => f.t === 'loot').flatMap((f) => f.u ?? []).find(([id]) => id === claim.w.q[0].id);
  assert.ok(mine && told && mine.uid === told[1], `${JSON.stringify(mine)} ${JSON.stringify(told)}\n${J.lines.join('\n')}`);
  assert.deepEqual(pup.entity.items.map((it) => it.name), ['Gold Pieces']);
  assert.deepEqual(hits.filter(bodyWord), [], 'no word about the body went through the relay, either way');
  // the other player takes the gold first: my body follows the room's word, and is no target with nothing on it
  const theirClaim = { ...claim.w.q[0], id: roomClaimId(OTHER, mintSharedStamp(), 1), p: 1, n: 25 };
  O.say({ t: 'claim', w: { ...claim.w, q: [theirClaim] } });
  frame(100);
  frame(100);
  assert.deepEqual(O.heard.filter((f) => f.t === 'loot').flatMap((f) => f.l ?? []).flatMap((l) => l.y ?? []).find(([id]) => id === theirClaim.id), [theirClaim.id, 25], J.lines.join('\n'));
  assert.deepEqual([pup.entity.items.length, pool.pileBody(key), [...box.state.taken].sort()], [0, null, [0, 1]]);
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
  seatLeave(J.rooms, O.seat, J.clock.now, () => {});
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

function stubClassCfg() {
  const b = new Uint8Array(80);
  const v = new DataView(b.buffer);
  v.setUint16(52, 10, true);
  for (let i = 0; i < 8; i++) v.setUint16(58 + i * 2, 50, true);
  return b;
}
const watchRig = (pe) => ({
  ...poolRig({ playerEntity: pe, onPlayerHurt: () => {} }),
  fetchBytes: async (n) => {
    if (n === 'CLASS18.CFG') return stubClassCfg();
    if (n === 'MONSTER.BSA') return bsa;
    throw new Error(`no ${n} in this pin`);
  },
  currentMinute: () => 523530,
  rolls: () => 0.5,
  rand: () => 0.9,
  say: () => {},
});

test('cell, both ends: a watchman the player fells carries the server’s list for that player alone, and one another player felled carries nothing', { skip }, async (t) => {
  const J = joined(t);
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const O = await otherSeat(J);
  J.pe.crimeCommitted = 4;
  const guards = createCityGuards(watchRig(J.pe));
  const me = [...J.motor.pos];
  const eye = [me[0], me[1] + 1.6, me[2]];
  const frame = (ms = 100) => {
    guards.update(0.016, me, eye);
    J.frame(ms);
    O.follow();
  };
  /** A watchman converted from a guard who stood at `at`, held by the server. */
  const posted = async (at) => {
    const before = guards.guards.length;
    await guards.spawnCityGuards(true, { playerFeet: me, playerFwd: [0, 0, 1], pool: [{ pos: at, fwdYaw: 0, guard: true, disable: () => {} }] });
    const g = guards.guards[before];
    for (let k = 0; k < 400 && g._gs == null; k++) {
      frame();
      await settle(25);
    }
    assert.ok(g._gs != null, `the server holds the watchman\n${J.lines.join('\n')}\n${J.said.join('\n')}`);
    frame(50);
    frame(100);
    return g;
  };
  frame();
  const first = await posted([me[0], me[1], me[2] + 0.8]);
  const canon = `enc:${first._gs}`;
  // my blow fells him: the server's roll is his body's list, and the kit this page rolled is nowhere
  const kit = first.entity.items.map((it) => it.name);
  room.foes.rest.get(first._gs).entity.health = 0.001;
  for (let k = 0; k < 40 && !room.foes.rest.get(first._gs).dead; k++) {
    frame(1500);
    guards.resolvePlayerHit(weaponOver([first]), eye, [0, 0, 1], me, () => true, () => {});
  }
  assert.equal(room.foes.rest.get(first._gs).dead, true, J.lines.join('\n'));
  assert.deepEqual([first.dead, first.entity.items.length, first.corpseDisabled], [true, 0, true], 'his kit is off the body the moment he falls, and the body is shut until the server’s list comes');
  const box = rollOf(room, canon);
  assert.deepEqual([box.only, box.bare], ['acct', false], 'his body is his asker’s, who felled him');
  frame(150);
  frame(150);
  assert.deepEqual([first.dead, first.entity.items.map((it) => it.name)], [true, ['Dagger', 'Gold Pieces']], `kit was ${kit}\n${J.lines.join('\n')}`);
  // another player never hears of the body, and a claim it sends is answered nothing
  assert.equal(JSON.stringify(O.heard.filter((f) => f.t === 'loot')).includes(canon), false, 'no word and no list of it reached the other seat');
  const w = lootWindow({ entity: J.pe });
  const take = (g, choose) => {
    guards.takeLoot(`guardCorpse:${g.id}`, () => {}, (hooks) => w.open(hooks));
    const got = w.take(choose);
    w.close();
    return got;
  };
  assert.ok(take(first, (it) => it.name === 'Dagger'));
  const claim = J.server.sock.sent.filter((f) => f.t === 'claim').at(-1);
  assert.deepEqual([claim?.w.k, claim?.w.q?.[0]?.p], [canon, 0], JSON.stringify(claim));
  const unborn = room.foes.loot.refused.unborn;
  O.say({ t: 'claim', w: { ...claim.w, q: [{ ...claim.w.q[0], id: roomClaimId(OTHER, mintSharedStamp(), 1), p: 1, n: 25 }] } });
  frame(100);
  frame(100);
  assert.deepEqual([room.foes.loot.refused.unborn - unborn, [...box.state.taken]], [1, [0]], 'the other seat’s claim found no body');
  assert.ok(J.pe.items.find((it) => it.name === 'Dagger')?.uid, `my take is the server’s grant\n${J.lines.join('\n')}`);
  assert.deepEqual(first.entity.items.map((it) => it.name), ['Gold Pieces']);
  // a second watchman, felled by the other player's blow: his body carries nothing, here or on the server
  const second = await posted([me[0] + 0.8, me[1], me[2]]);
  const canon2 = `enc:${second._gs}`;
  room.foes.rest.get(second._gs).entity.health = 1;
  O.say({ t: 'hit', i: second._gs, xs: 1, kind: 'spell', dmg: 5 });
  assert.equal(room.foes.rest.get(second._gs).dead, true, J.lines.join('\n'));
  const box2 = room.foes.loot.boxes.get(canon2);
  assert.deepEqual([box2.only, box2.bare], ['acct', true]);
  for (let k = 0; k < 20 && !second.dead; k++) frame(150);
  frame(150);
  frame(150);
  assert.deepEqual([second.dead, second.killedBy, second.entity.items.length], [true, 'peer', 0], J.lines.join('\n'));
  // and a claim this page sends for a place of it anyway is granted nothing
  J.server.sock.send(JSON.stringify({ t: 'claim', w: { k: canon2, g: box2.terms.g, lv: box2.terms.lv, tm: box2.terms.tm, h: box2.base?.h, q: [{ id: roomClaimId(ME, mintSharedStamp(), 9), p: 0, n: 1, tm: box2.terms.tm }] } }));
  frame(100);
  frame(100);
  assert.equal(J.pe.items.length, 1, 'only the dagger the server granted');
  assert.equal(room.foes.loot._bonus(box2, { ci: 'someone', level: 1 }), null, 'and a body that carries nothing rolls no one a bonus');
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
  seatLeave(J.rooms, O.seat, J.clock.now, () => {});
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

/** A monster whose level lets it stand as an elite or a champion (a rat's does not). */
const BEAST = 7;
/** A page in a cell with its pool of foes stepping, ready to stand one. `world` lays the page's scene on the
 *  world somewhere else, and `rig` is the pool's own terms (the hour, whether the player is on a location's ground). */
async function cellPool(t, { world = undefined, rig = {}, realm = false } = {}) {
  const J = joined(t, { ...(world ? { world } : {}), realm });
  await J.knock();
  J.frame();
  const room = J.rooms.get(CELL);
  await room.foes.ready;
  const pool = createExteriorFoes(poolRig({ playerEntity: J.pe, onPlayerHurt: () => {}, ...rig }));
  pool.setNet(relayNet());
  const senses = { candidates: () => [], playerEntity: J.pe, playerHeight: 1.8, playerCrouching: false, playerInvisible: false, movingLessThanHalfSpeed: true };
  const me = [...J.motor.pos];
  pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
  J.frame();
  /** The foe stood at `at` with `how`, held by the server; answers it, the server's copy and its ask. `roll` is
   *  the page's own dice while it stands: an elite draws its trait off them, and a ward or thorns would stand
   *  between the test's blows and its fall. */
  const stand = async (type, at, { roll = null, ...how } = {}) => {
    const dice = Math.random;
    if (roll != null) Math.random = () => roll;
    let f = null;
    try {
      // plain unless `how` says otherwise: in the wilds the page rolls an elite or a champion of its own now and then
      f = await pool.spawnFoe(type, at, { feetGiven: true, eliteFoe: false, champion: null, ...how });
    } finally {
      Math.random = dice;
    }
    // it stands calm: a blow of its own would move the player's health under the test, and a hard one would put
    // the player out of the fight
    f.ai.isHostile = false;
    await held(J, pool, f, me, senses);
    assert.ok(f._gs != null, `the server holds it\n${J.lines.join('\n')}\n${J.said.join('\n')}`);
    J.frame(50);
    J.frame(100);
    const ask = J.server.sock.sent.filter((s) => s.t === 'stand').find((s) => s.n === ledNumberOf(f));
    return { f, theirs: room.foes.rest.get(f._gs), ask };
  };
  /** My blows until the server calls `f`'s death in the room the page stands in, then the frames that bring its
   *  body's list. `roll`: the server's roll for it is given, a dagger and 25 gold. */
  const fell = (f, { roll = false } = {}) => {
    const here = J.rooms.get(J.session.room);
    const theirs = here.foes.rest.get(f._gs);
    theirs.entity.health = 0.001;
    for (let k = 0; k < 60 && !theirs.dead; k++) {
      J.frame(1500);
      pool.resolvePlayerHit(weaponOver([f]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
    }
    assert.equal(theirs.dead, true, J.lines.join('\n'));
    const box = roll ? rollOf(here, `enc:${f._gs}`) : here.foes.loot.boxes.get(`enc:${f._gs}`);
    J.frame(150);
    J.frame(150);
    return box;
  };
  /** The page's frames until the server holds `f`, as after a room change. */
  const hold = (f) => held(J, pool, f, me, senses);
  /** One frame of the page with its pool stepping. */
  const step = (ms = 100) => {
    pool.update(0.001, me, [me[0], me[1] + 1.6, me[2]], senses);
    J.frame(ms);
  };
  return { J, room, pool, me, stand, fell, hold, step };
}

test('cell, both ends: an elite and a champion the page stands are held as what they are: the server wears the page’s marks, and rolls each body’s list by them', { skip }, async (t) => {
  const { J, room, me, stand, fell } = await cellPool(t);
  const plain = await stand(BEAST, [me[0] + 0.8, me[1], me[2]]);
  const elite = await stand(BEAST, [me[0], me[1], me[2] + 0.8], { eliteFoe: true, roll: 0.2 });
  const champ = await stand(BEAST, [me[0] - 0.8, me[1], me[2]], { champion: 1 });
  // the asks: a plain foe names no mark, an elite its traits, a champion its trait
  assert.deepEqual([plain.ask.z, plain.ask.cp, plain.ask.bt], [undefined, undefined, undefined]);
  assert.deepEqual([elite.f.entity.eliteFoe, elite.f.entity.bossTraits], [true, ['frostproof']]);
  assert.deepEqual([elite.ask.z, elite.ask.bt, elite.ask.cp], [1, bossTraitMask(elite.f.entity.bossTraits), undefined]);
  assert.equal(champ.f.entity.champion, 'stalwart', 'the page stood a Stalwart');
  assert.deepEqual([champ.ask.cp, champ.ask.z], [1, undefined]);
  // the server's copies wear them: an elite's five times and its traits, a Stalwart's three times
  assert.deepEqual([plain.theirs.entity.eliteFoe ?? false, plain.theirs.entity.champion ?? null, plain.theirs.marks ?? null], [false, null, null]);
  assert.deepEqual([elite.theirs.entity.eliteFoe, elite.theirs.entity.healthMult, elite.theirs.entity.bossTraits, elite.theirs.marks], [true, 5, elite.f.entity.bossTraits, { elite: true, champion: null }]);
  assert.deepEqual([champ.theirs.entity.champion, champ.theirs.entity.healthMult, champ.theirs.marks], ['stalwart', 3, { elite: false, champion: 1 }]);
  // one health, the server's
  assert.deepEqual([elite.f.entity.maxHealth, champ.f.entity.maxHealth], [elite.theirs.entity.maxHealth, champ.theirs.entity.maxHealth]);
  // the elite's body: the server's roll for an elite, never a plain foe's and never the page's
  elite.f.entity.items.push({ ...PAGE_ROLL });
  const box = fell(elite.f);
  const asPlain = asOnlinePage(() => rollContainerBase(room.foes.loot.place, { foe: { entity: elite.theirs.entity, mobileType: BEAST, src: undefined, eliteFoe: false } }, box.base.name, box.terms));
  assert.ok(box.base.items.length > asPlain.items.length && box.base.h !== asPlain.h, `an elite’s list holds more than a plain foe’s: ${box.base.items.length} and ${asPlain.items.length}`);
  assert.deepEqual(elite.f.entity.items.map((it) => it.name), box.base.items.map((it) => it.name), `the server’s list lies on it\n${J.lines.join('\n')}`);
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a quest’s foe is held, its body is its asker’s alone, and its quest’s own pieces lie on it beside the server’s list and are taken with no claim', { skip }, async (t) => {
  const { J, room, pool, me, stand, fell } = await cellPool(t);
  const O = await otherSeat(J);
  const { f: rat, theirs, ask } = await stand(0, [me[0] + 0.8, me[1], me[2]], { questMarker: true });
  assert.deepEqual([rat._questMarker, ask.q, theirs.quest], [true, 1, true]);
  // the quest gives its foe a letter to carry, as its machine does while the foe stands
  // (marked by the quest's key alone: the window's own rule for a quest's item asks the quest machine, which no test has)
  const letter = { ...DAGGER, name: 'Letter', questKey: 'q|1|_letter_' };
  rat.entity.items.push({ ...PAGE_ROLL }, letter);
  const canon = `enc:${rat._gs}`;
  theirs.entity.health = 0.001;
  for (let k = 0; k < 60 && !theirs.dead; k++) {
    J.frame(1500);
    pool.resolvePlayerHit(weaponOver([rat]), [me[0], me[1] + 1.6, me[2]], [1, 0, 0], me, () => true, () => {});
  }
  assert.equal(theirs.dead, true, J.lines.join('\n'));
  // the page's own death chain may name a piece anew, so the quest's piece is told by its key
  const label = (it) => (it.questKey ? 'the letter' : it.name);
  assert.deepEqual([rat.entity.items.map(label), rat.corpseDisabled === true], [['the letter'], false], 'the quest’s piece stays as the foe falls, and the body is open for it');
  const box = rollOf(room, canon);
  assert.equal(box.only, 'acct');
  J.frame(150);
  J.frame(150);
  assert.deepEqual(rat.entity.items.map(label), ['Dagger', 'Gold Pieces', 'the letter']);
  assert.equal(JSON.stringify(O.heard.filter((s) => s.t === 'loot')).includes(canon), false, 'no other seat hears of its body');
  // the letter is the quest's to give: taken with no claim, and the dagger by one
  const w = lootWindow({ entity: J.pe });
  const take = (choose) => {
    pool.takeLoot(pool.corpseKeyOf(rat), () => {}, (hooks) => w.open(hooks));
    const got = w.take(choose);
    w.close();
    return got;
  };
  const claims = () => J.server.sock.sent.filter((s) => s.t === 'claim').length;
  assert.ok(take((it) => !!it.questKey));
  assert.deepEqual([claims(), J.pe.items.map(label)], [0, ['the letter']]);
  assert.ok(take((it) => it.name === 'Dagger'));
  assert.equal(claims(), 1);
  J.frame(100);
  J.frame(100);
  assert.deepEqual([J.pe.items.map(label).sort(), rat.entity.items.map(label)], [['Dagger', 'the letter'], ['Gold Pieces']]);
  seatLeave(J.rooms, O.seat, J.clock.now, () => {});
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a foe that falls before the server holds it leaves no roll of the page’s while a realm character plays, and its quest’s piece stays', { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setCellsServed(true);
    setStoodRoom(null);
  });
  const { J, pool, me } = await cellPool(t);
  const letter = { ...DAGGER, name: 'Letter', questItem: true, questKey: 'q|1|_letter_' };
  /** A rat stood and felled by the page at once: its ask is on its way, and the server holds nothing of it yet.
   *  Answers what its body holds: the quest's letter, and how many pieces of the page's own roll. */
  const felled = async () => {
    const rat = await pool.spawnFoe(0, [me[0] + 0.8, me[1], me[2]], { feetGiven: true });
    assert.equal(rat._gs ?? null, null);
    rat.entity.items = [{ ...PAGE_ROLL }, { ...letter }];
    pool.damageFoe(rat, 9999, me, null, {});
    assert.equal(rat.dead, true);
    return [rat.entity.items.some((it) => !!it.questKey), rat.entity.items.some((it) => !it.questKey)];
  };
  // a character the page keeps itself has no server to wait on: its body is the page's, as ever
  assert.deepEqual(await felled(), [true, true]);
  // a realm character: the roll is gone, the quest's piece stays
  setActHome({ act: async () => ({}) }, J.pe);
  assert.deepEqual(await felled(), [true, false]);
  // where the server says it runs no fights, the open world's bodies are the page's
  setCellsServed(false);
  assert.deepEqual(await felled(), [true, true]);
  setCellsServed(true);
  // and a raid's leader, a kind the server does not hold yet, keeps its page's list
  const rat = await pool.spawnFoe(0, [me[0] + 0.8, me[1], me[2]], { feetGiven: true });
  rat.entity.raidLeader = { name: 'a leader' };
  rat.entity.items = [{ ...PAGE_ROLL }];
  pool.damageFoe(rat, 9999, me, null, {});
  assert.ok(rat.entity.items.length > 0, 'its page’s list stands');
  // the kills moved the player's vitals: the clock runs on so the report they owe goes, and no timer waits on it
  for (let i = 0; i < 4; i++) J.frame(1000);
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

/** A small town of the Bay from the game's own maps: its pixel, its footprint in world units, and the middle of it. */
function smallTown() {
  const { maps } = files;
  // BAY-OWN: MAPS.BSA's own regions and rows, read for a town of the Bay to stand a test on
  for (let region = 0; region < maps.regionCount; region++) {
    const table = maps.getRegion(region)?.mapTable ?? [];
    for (let i = 0; i < table.length; i++) {
      const location = maps.getLocation(region, i);
      const ext = location?.exterior?.exteriorData;
      if (ext?.width !== 1 || ext.height !== 1 || String(ext.blockNames?.[0] ?? '').startsWith('CUST')) continue;
      const at = longitudeLatitudeToMapPixel(table[i].longitude, table[i].latitude);
      const rect = locationWorldRect(location, at.x, at.y);
      return { at, rect, mid: [(rect.minX + rect.maxX) / 2, 0, (rect.minZ + rect.maxZ) / 2] };
    }
  }
  return null;
}
/** A page's scene laid on the world at `origin` (world units): a point of the scene in the world's units. */
const laidAt = (origin) => (p) => [origin[0] + p[0] * 40, p[1], origin[2] + p[2] * 40];
/** The wall clock at which the sky reads minute `m` of today. */
const skyAt = (m) => wallMsForSkyMinutes(Math.floor(skyClassicMinutes(Date.now()) / 1440) * 1440 + m);
const MIDNIGHT = 30;
const NOON = 12 * 60;

test('wilds: the server reads the ground from its own maps: a town’s footprint is no wilderness, the land past it is, and past the Bay it has no word', { skip }, () => {
  const { maps } = files;
  const town = smallTown();
  assert.ok(town, 'the maps hold a town of one block');
  const metres = (w) => [w[0] / 40, 0, w[2] / 40];
  assert.equal(onLocationGround(maps, metres(town.mid)), true);
  // a city block past its edge is still its ground, and the far corner of its own map pixel is not
  assert.equal(onLocationGround(maps, metres([town.rect.maxX + 4000, 0, town.mid[2]])), true);
  assert.equal(onLocationGround(maps, metres([town.rect.maxX + 4200, 0, town.mid[2]])), false);
  assert.equal(onLocationGround(maps, metres([town.at.x * 32768 + 200, 0, (499 - town.at.y) * 32768 + 200])), false);
  // past the Bay the server holds no map of the ground, and says so
  assert.equal(onLocationGround(maps, metres([1200.5 * 32768, 0, town.mid[2]])), null);
  assert.equal(onLocationGround(maps, metres([-3.5 * 32768, 0, town.mid[2]])), null);
  assert.equal(onLocationGround(null, metres(town.mid)), null);
});

test('cell, both ends: a foe of the wilds is as tough on the server as its page builds it, by the hour and by the hero’s threat', { skip }, async (t) => {
  const hour = { m: MIDNIGHT };
  const { J, room, me, stand } = await cellPool(t, { rig: { inLocation: () => false, currentMinute: () => hour.m } });
  room.foes.loot.clock = () => skyAt(hour.m);
  assert.equal(onLocationGround(files.maps, [...J.server.seat.shadow.motor.pos]), false, 'this cell’s ground is the wilds’');
  // by night: the page built it scaled, and the server's copy is scaled by the same terms
  const night = await stand(BEAST, [me[0] + 0.8, me[1], me[2]]);
  assert.ok(night.f.entity.progression?.place > 0, 'the page scaled it');
  assert.deepEqual(night.theirs.entity.progression, night.f.entity.progression);
  assert.equal(night.theirs.entity.damageScale, night.f.entity.damageScale);
  assert.equal(night.theirs.entity.challengeLevel, night.f.entity.challengeLevel);
  assert.equal(night.f.entity.maxHealth, night.theirs.entity.maxHealth, 'one health, the server’s');
  // by day the wilds are a gentler place, on both
  hour.m = NOON;
  const day = await stand(BEAST, [me[0], me[1], me[2] + 0.8]);
  assert.deepEqual(day.theirs.entity.progression, day.f.entity.progression);
  assert.ok(day.theirs.entity.progression.place < night.theirs.entity.progression.place && day.theirs.entity.damageScale < night.theirs.entity.damageScale);
  // a rat is a rat: nothing scales it, so its page names no wilderness and the server builds it plain
  const rat = await stand(0, [me[0] - 0.8, me[1], me[2]]);
  assert.deepEqual([rat.f.entity.progression ?? null, rat.theirs.entity.progression ?? null, rat.ask.wl], [null, null, undefined]);
  // the hero's threat is the seat's own level and Renown, as the server holds them
  Object.assign(J.server.seat, { level: 25, renown: 40 });
  const hero = await stand(BEAST, [me[0], me[1], me[2] - 0.8]);
  const threat = heroThreat(25, 40);
  assert.ok(threat.health > 1 && threat.damage > 1);
  assert.deepEqual(hero.theirs.entity.progression.hero, { damage: threat.damage, health: threat.health, accuracy: threat.accuracy });
  assert.equal(hero.theirs.entity.answersHero, true, 'a foe of the wilds is rolled at each struck seat\'s own accuracy');
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: on a town’s ground no foe is scaled, whatever an ask says, and past the Bay the server takes its page’s word for the ground', { skip }, async (t) => {
  const town = smallTown();
  // a town of the Bay: the page stands on its ground, and so does the server's reading of the body
  {
    const { J, room, me, stand } = await cellPool(t, { world: laidAt(town.mid), rig: { currentMinute: () => MIDNIGHT } });
    room.foes.loot.clock = () => skyAt(MIDNIGHT);
    assert.equal(onLocationGround(files.maps, [...J.server.seat.shadow.motor.pos]), true);
    const beast = await stand(BEAST, [me[0] + 0.8, me[1], me[2]]);
    assert.deepEqual([beast.f.entity.progression ?? null, beast.theirs.entity.progression ?? null, beast.ask.wl], [null, null, undefined]);
    // an ask that calls the town the wilds is not believed: the ground is the server's own to read
    const O = await otherSeat(J);
    O.follow();
    J.frame();
    O.say({ t: 'stand', n: 77, m: BEAST, p: worldMetres(laidAt(town.mid)([me[0], me[1], me[2] + 0.8])), y: 0, g: 0, ld: 1, wl: 1 });
    let stood = null;
    for (let k = 0; k < 400 && !stood; k++) {
      J.frame();
      O.follow();
      await settle(25);
      stood = O.heard.find((f) => f.t === 'stood') ?? null;
    }
    assert.ok(stood?.i > 0, J.lines.join('\n'));
    assert.equal(room.foes.rest.get(stood.i).entity.progression ?? null, null);
    seatLeave(J.rooms, O.seat, J.clock.now, () => {});
    seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
  }
  // past the Bay the server holds no map: a foe its page built for the wilds is scaled, and one it built on a
  // location's ground is not
  for (const wilds of [true, false]) {
    const { J, room, me, stand } = await cellPool(t, { world: laidAt([1200.5 * 32768, 0, town.mid[2]]), rig: { inLocation: () => !wilds, currentMinute: () => MIDNIGHT } });
    room.foes.loot.clock = () => skyAt(MIDNIGHT);
    assert.equal(onLocationGround(files.maps, [...J.server.seat.shadow.motor.pos]), null);
    const beast = await stand(BEAST, [me[0] + 0.8, me[1], me[2]]);
    assert.equal(beast.ask.wl, wilds ? 1 : undefined);
    assert.deepEqual(beast.theirs.entity.progression ?? null, beast.f.entity.progression ?? null);
    assert.equal((beast.theirs.entity.progression?.place ?? 0) > 0, wilds);
    seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
  }
});

// ---- over a cell's edge (game-server/src/ledCarry.js): a realm character's foes and bodies go with it ----
const namesOf = (list) => list.map((it) => it.name);
/** The page's window on a body of `pool`: the piece `choose` names taken out of it, and the window shut. */
const takerOf = (J, pool, f) => {
  const w = lootWindow({ entity: J.pe });
  return (choose) => {
    pool.takeLoot(pool.corpseKeyOf(f), () => {}, (hooks) => w.open(hooks));
    const got = w.take(choose);
    w.close();
    return got;
  };
};

test('cell, both ends: a realm character’s wounded foe goes with it over a cell’s edge: the next room stands it at the health it had, and its fall there leaves the server’s list', { skip }, async (t) => {
  const { J, me, stand, fell, hold } = await cellPool(t, { realm: true });
  const { f: beast, theirs } = await stand(BEAST, [me[0] + 0.8, me[1], me[2]]);
  theirs.entity.health = Math.max(2, Math.floor(theirs.entity.maxHealth / 3));
  J.frame(150);
  J.frame(150);
  const wounded = beast.entity.health;
  const whole = theirs.entity.maxHealth;
  assert.ok(wounded < whole && wounded === theirs.entity.health);
  // over the edge: a new room on the server, a new seat, and the foe at its heels
  J.session.room = NEXT;
  await J.knock();
  await J.rooms.get(NEXT).foes.ready;
  assert.deepEqual([beast._gs ?? null, J.rooms.get(CELL)?.foes.rest.size ?? 0], [null, 0], 'the old room let it go');
  // it rides the character's carries as plain data, the wilds' terms it was built by with it, for any thread to take
  const carry = [...J.rooms.carries.values()][0];
  assert.deepEqual([carry.foes.length, carry.foes[0].dead, carry.foes[0].health, typeof carry.foes[0].rec.street?.wilds], [1, false, wounded, 'object']);
  assert.deepEqual(carryIn(structuredClone(carryOut(carry))).foes, carry.foes, 'through another thread and back');
  await hold(beast);
  const again = J.rooms.get(NEXT).foes.rest.get(beast._gs);
  assert.ok(again, `asked for again in the next cell\n${J.lines.join('\n')}`);
  assert.deepEqual([again.entity.health, again.entity.maxHealth], [wounded, whole], 'the next room stands it as it was, not whole');
  J.frame(50);
  J.frame(150);
  assert.equal(beast.entity.health, wounded);
  // it falls there by the server's word, and its body is the server's list
  fell(beast, { roll: true });
  assert.deepEqual([beast.dead, namesOf(beast.entity.items).slice(0, 2)], [true, ['Dagger', 'Gold Pieces']], J.lines.join('\n'));
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a body a realm character leaves behind goes with it over the edge: the next room lays its list on it again, what was taken stays taken, and a take there is the server’s grant', { skip }, async (t) => {
  const { J, pool, me, stand, fell, step } = await cellPool(t, { realm: true });
  const { f: rat } = await stand(0, [me[0] + 0.8, me[1], me[2]]);
  fell(rat, { roll: true });
  assert.deepEqual(namesOf(rat.entity.items).slice(0, 2), ['Dagger', 'Gold Pieces']);
  const take = takerOf(J, pool, rat);
  const purse = J.pe.goldPieces ?? 0;
  assert.ok(take((it) => it.name === 'Gold Pieces'));
  J.frame(100);
  J.frame(100);
  assert.equal(J.pe.goldPieces ?? 0, purse + 25);
  // over the edge: the body is set aside, and the character carries it as plain data any thread can take
  J.session.room = NEXT;
  await J.knock();
  await J.rooms.get(NEXT).foes.ready;
  assert.deepEqual([rat._gs ?? null, rat._gsCarry, rat.corpseDisabled, rat.entity.items.length], [null, true, true, 0], 'shut and empty until the next room has it');
  const carry = [...J.rooms.carries.values()][0];
  assert.deepEqual([carry.foes.length, carry.foes[0].dead], [1, true]);
  assert.deepEqual(carryIn(structuredClone(carryOut(carry))).foes, carry.foes, 'through another thread and back');
  // the next room lays the list on it again, less what was taken
  for (let k = 0; k < 200 && !(rat._gs != null && rat.entity.items.length); k++) {
    step();
    await settle(10);
  }
  const next = J.rooms.get(NEXT);
  const box = next.foes.loot.boxes.get(`enc:${rat._gs}`);
  assert.ok(box && next.foes.rest.get(rat._gs)?.dead, `the body lies in the next room\n${J.lines.join('\n')}`);
  assert.deepEqual([namesOf(rat.entity.items)[0], namesOf(rat.entity.items).includes('Gold Pieces'), rat.corpseDisabled, [...box.state.taken]], ['Dagger', false, false, [1]]);
  assert.equal(carry.foes.length, 0, 'and the character carries it no more');
  assert.ok(take((it) => it.name === 'Dagger'));
  J.frame(100);
  J.frame(100);
  assert.ok(J.pe.items.find((it) => it.name === 'Dagger')?.uid, `the take there is the server’s grant\n${J.lines.join('\n')}`);
  assert.equal(J.lines.some((l) => /closed:|threw/.test(l)), false, J.lines.join('\n'));
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a body its player alone fought goes with the player over the cell’s edge, though another player stands in the cell', { skip }, async (t) => {
  const { J, room, me, stand, fell, step } = await cellPool(t, { realm: true });
  const O = await otherSeat(J);
  const { f: rat } = await stand(0, [me[0] + 0.8, me[1], me[2]]);
  O.follow();
  fell(rat, { roll: true });
  O.follow();
  // I step over the edge, and the other player, who struck no blow, stays
  J.session.room = NEXT;
  await J.knock();
  await J.rooms.get(NEXT).foes.ready;
  assert.equal(room.foes.rest.size, 0, 'the cell behind keeps no body of mine');
  for (let k = 0; k < 200 && !(rat._gs != null && rat.entity.items.length); k++) {
    step();
    await settle(10);
  }
  assert.deepEqual([namesOf(rat.entity.items), rat.corpseDisabled, rat.entity._gsAway === true], [['Dagger', 'Gold Pieces'], false, false], `the body is mine to search where I stand now\n${J.lines.join('\n')}`);
  seatLeave(J.rooms, O.seat, J.clock.now, () => {});
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a body another player fought for stays where it lies for that player, says where it is searched from over the edge, and its asker finds it again on coming back', { skip }, async (t) => {
  const { J, room, me, stand, fell, step } = await cellPool(t, { realm: true });
  const O = await otherSeat(J);
  const { f: rat } = await stand(0, [me[0] + 0.8, me[1], me[2]]);
  O.follow();
  // the other player's blade lands on it too, by the server's own roll: the fight is two players'
  const theirs = room.foes.rest.get(rat._gs);
  theirs.entity.health = theirs.entity.maxHealth = 5000;
  for (let k = 0; k < 60 && theirs.entity.health >= 5000; k++) {
    J.frame(700);
    O.say({ t: 'hit', i: rat._gs, xs: 1, kind: 'melee', dmg: 0 });
  }
  assert.ok(theirs.entity.health < 5000, 'the other player’s blow landed');
  fell(rat, { roll: true });
  O.follow();
  const canon = `enc:${rat._gs}`;
  assert.equal(room.foes.loot.boxes.get(canon).terms.n, 2);
  // I step over the edge, and the other player stays
  J.session.room = NEXT;
  await J.knock();
  await J.rooms.get(NEXT).foes.ready;
  assert.deepEqual([room.foes.rest.size, room.foes.loot.boxes.has(canon)], [1, true], 'the body lies on in the room I left');
  for (let k = 0; k < 14; k++) {
    step();
    await settle(10);
  }
  assert.deepEqual([rat._gs ?? null, rat._gsCarry, rat.entity.items.length, rat.corpseDisabled, rat.entity._gsAway], [null, true, 0, false, true], 'the next room has no body for it: it holds nothing here and says where it is searched from');
  assert.equal(J.server.sock.sent.filter((f) => f.t === 'stand' && f.cy === 1).length, 1, 'and is asked for it once');
  // the other player takes the gold where the body lies
  const box = room.foes.loot.boxes.get(canon);
  O.say({ t: 'claim', w: { k: canon, g: box.terms.g, lv: box.terms.lv, n: box.terms.n, tm: box.terms.tm, h: box.base.h, q: [{ id: roomClaimId(OTHER, mintSharedStamp(), 1), p: 1, n: 25, tm: box.terms.tm }] } });
  assert.deepEqual([...box.state.taken], [1], J.lines.join('\n'));
  // I come back: the body is mine to search again, and holds what is left
  J.session.room = CELL;
  await J.knock();
  for (let k = 0; k < 200 && !(rat._gs != null && rat.entity.items.length); k++) {
    step();
    await settle(10);
  }
  assert.deepEqual([namesOf(rat.entity.items)[0], namesOf(rat.entity.items).includes('Gold Pieces'), rat.corpseDisabled, rat.entity._gsAway], ['Dagger', false, false, false], J.lines.join('\n'));
  seatLeave(J.rooms, O.seat, J.clock.now, () => {});
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});

test('cell, both ends: a body carried too long ago is no body of the server’s: it holds nothing, says it cannot be searched from here, and no roll of the page’s takes its place', { skip }, async (t) => {
  const { J, me, stand, fell, step } = await cellPool(t, { realm: true });
  const { f: rat } = await stand(0, [me[0] + 0.8, me[1], me[2]]);
  rat.entity.items.push({ ...PAGE_ROLL });
  fell(rat, { roll: true });
  J.session.room = NEXT;
  await J.knock();
  const next = J.rooms.get(NEXT);
  await next.foes.ready;
  next.foes.loot.clock = () => Date.now() + LED_CARRY_MS;
  for (let k = 0; k < 14; k++) {
    step();
    await settle(10);
  }
  assert.deepEqual([rat._gs ?? null, rat.entity.items.length, rat.corpseDisabled, rat.entity._gsAway, next.foes.rest.size], [null, 0, false, true, 0]);
  seatLeave(J.rooms, J.server.seat, J.clock.now, () => {});
});
