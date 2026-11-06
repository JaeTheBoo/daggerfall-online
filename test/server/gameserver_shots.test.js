// Shots both ways while the server runs a dungeon's foes: a seat's shot is judged, flown and rolled here, and a foe
// with a bow looses at the seat it hunts, its shaft flown and rolled here too. The flight core's caps and cost.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { readGsShot, readGsHarm, encodeFrame, GS_SHOT_ID_MAX, GS_SHOT_DRAW_MS_MAX } from '../../src/net/gsWire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { ammoCountFor } from '../../src/systems/inventory.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, TRAIL_TICKS } from '../../game-server/src/foes.js';
import { SHOT_FLOOR_S, SHOT_BANK, SHOT_CLOCK_SLACK_MS, shotBow } from '../../game-server/src/shots.js';
import { Flights, VS_FOES, FLIGHTS_PER_OWNER_MAX, FLIGHTS_PER_ROOM_MAX } from '../../game-server/src/missiles.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { createGameServer, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const CLASS_ROOM = 'dungeon:m187853213';
const SHORT_BOW = 129;
const LONG_BOW = 130;
const ARROWS = 131;
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const TICK_S = 0.05;

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** A floor 40 m square at y 0 and a wall across x = 3. */
function walled(room = CEMETERY) {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}

/** A body the server believes stands at `pos`, its eye 1.6 m up. */
function seatAt(pos, rid = 'seat0001') {
  const motor = { pos: [...pos], height: 1.8, crouching: false, get eye() { return [this.pos[0], this.pos[1] + 1.6, this.pos[2]]; } };
  return { rid, name: rid, sheet: null, shadow: { anchored: true, motor } };
}
/** A seat on its record, whose pack holds `items`. */
function recordSeat(pos, items, rid) {
  const seat = seatAt(pos, rid);
  seat.sheet = stockSheet();
  seat.sheet.items = items;
  seat.sheetFrom = 'record';
  return seat;
}
const bodiesOf = (seats) => seats.map((seat) => ({ seat, feet: seat.shadow.motor.pos, height: seat.shadow.motor.height }));

/** A shot from the seat's eye at `at`, as the client frames it. */
function shotAt(n, seat, at, weapon = [LONG_BOW, 0], { from = null, dr = 1000 } = {}) {
  const o = from ?? seat.shadow.motor.eye;
  const d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
  const l = Math.hypot(d[0], d[1], d[2]);
  return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr, w: weapon });
}

/** Every shot in the air flown out, the room's foes holding still. */
function fly(foes, seats, ticks = 60) {
  for (let k = 0; k < ticks && foes.shots.flights.size; k++) foes.shots.step(TICK_S, bodiesOf(seats));
}

async function roomFoes(room = CEMETERY, rolls = seeded()) {
  const foes = new RoomFoes({ level: dungeonLevel(files, room), rolls });
  await foes.stand(5);
  foes.level = { ...foes.level, collider: walled(room) };
  return foes;
}
/** The room's foe at `index`, alone and moved to `at`, its trail cleared. */
function alone(foes, index, at) {
  const f = foes.foes[index];
  for (const other of foes.foes) other.dead = other !== f;
  f.ai.feet[0] = at[0];
  f.ai.feet[1] = at[1];
  f.ai.feet[2] = at[2];
  f.trailN = 0;
  return f;
}

function pinnedRoll(t, dmg) {
  const rolled = [];
  registerFormulaOverride('calculateAttackDamage', (attacker, target, opts) => {
    rolled.push({ attacker, target, opts });
    return dmg;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  return rolled;
}

test('gs wire: a shot names its number, a point, a unit aim, a draw and a bow, and anything else is refused', () => {
  const good = { t: 'shot', n: 3, o: [1, 2, 3], d: [0, 0, 2], dr: 640, w: [LONG_BOW, 2] };
  assert.equal(readGsShot(good), null, 'an aim far from a unit is no aim');
  assert.deepEqual(readGsShot({ ...good, d: [0, 0, 1.1] }), { n: 3, from: [1, 2, 3], dir: [0, 0, 1], drawMs: 640, weapon: [LONG_BOW, 2], summoned: false }, 'one near it is read as one');
  assert.equal(readGsShot({ ...good, d: [0, 0, 1], s: 1 }).summoned, true, 'a conjured arrow says so');
  assert.equal(readGsShot({ ...good, d: [0, 0, 1], dr: 1e9 }).drawMs, GS_SHOT_DRAW_MS_MAX, 'the draw is held to the wire');
  for (const bad of [{ n: 0 }, { n: GS_SHOT_ID_MAX + 1 }, { o: [1, 2] }, { o: [1, 2, 1e8] }, { d: [0, 0, NaN] }, { dr: -1 }, { w: [LONG_BOW] }, { w: [LONG_BOW, -1] }, { w: ['bow', 0] }]) {
    assert.equal(readGsShot({ ...good, d: [0, 0, 1], ...bad }), null, JSON.stringify(bad));
  }
  assert.deepEqual(readGsHarm({ t: 'harm', i: 2, dmg: 6, k: 'arrow', ra: 1 }), { i: 2, dmg: 6, far: false, mh: [], pt: null, bp: -1, arrow: true, ra: true }, 'a shaft\'s harm says so');
  assert.equal(readGsHarm({ t: 'harm', i: 2, dmg: 6, k: 'spell' }), null, 'a harm of a kind the client knows no landing for');
});

test('shots: BOW-HELD - a record seat shoots a bow its pack holds, a seat without one only where its token signs a bow, at Iron at most', () => {
  const steel = createWeapon(LONG_BOW, 3, () => 0.5);
  const iron = createWeapon(LONG_BOW, 0, () => 0.5);
  const rec = recordSeat([0, 0, 0], [iron, steel]);
  assert.equal(shotBow(rec, [LONG_BOW, 3]), steel, 'the named one');
  assert.equal(shotBow(rec, [LONG_BOW, 6]), iron, 'a material the pack does not hold: the least it does');
  assert.equal(shotBow(rec, [SHORT_BOW, 0]), null, 'a bow the record never had');
  assert.equal(shotBow(rec, [3, 0]), null, 'a blade is no bow');
  const signed = { ...seatAt([0, 0, 0]), sheetFrom: 'claim', arms: [12, 1] };
  const held = shotBow(signed, [LONG_BOW, 6]);
  assert.equal(held.templateIndex, LONG_BOW);
  assert.equal(held.material, 0, 'held to Iron, as a claimed blade is');
  assert.equal(shotBow({ ...signed, arms: [12, 0] }, [LONG_BOW, 0]), null, 'a token that signs no bow');
  assert.equal(shotBow({ ...signed, arms: null }, [LONG_BOW, 0]), null, 'a token from before arms');
});

test('shots: a true shot is flown here and rolled on the seat\'s sheet by the client\'s shaft formula, landed as a blow and lodged', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const foes = await roomFoes();
  const f = alone(foes, 0, [0, 0, -6]);
  foes.rolls = () => 0.1;
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 20;
  const seat = recordSeat([0, 0, 0], [bow, quiver]);
  const health = f.entity.health;
  const arrows = ammoCountFor(f.entity.items, bow);
  assert.ok(foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6]), 1000), 'judged and flown');
  assert.equal(rolled.length, 0, 'nothing is rolled at the loose');
  fly(foes, [seat]);
  assert.equal(rolled.length, 1, 'one roll, when it struck');
  assert.equal(rolled[0].attacker, seat.sheet, 'on the seat\'s own sheet');
  assert.equal(rolled[0].target, f.entity);
  assert.equal(rolled[0].opts.weapon, bow, 'with the bow from the record\'s pack');
  assert.equal(rolled[0].opts.weaponAnimTime, 1000, 'the first shot\'s draw stands as claimed');
  assert.equal(rolled[0].opts.rolls, foes.rolls, 'on the room\'s rolls');
  assert.equal(f.entity.health, health - 11, 'a long bow\'s pull: 7 at x1.5, rounded');
  assert.equal(f.by, seat, 'it turns on the shooter');
  assert.equal(ammoCountFor(f.entity.items, bow), arrows + 1, 'the arrow lodged in its pack');
  assert.match(foes.summary(seat), /, 1 shots flown, 1 landed, 0 refused$/);
});

test('shots: a shot that meets a wall, or misses, lands nothing; one at where the client saw the foe lands', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 5);
  const foes = await roomFoes();
  const f = alone(foes, 0, [6, 0, 0]);
  const seat = recordSeat([0, 0, 0], [createWeapon(SHORT_BOW, 0, () => 0.5)]);
  const health = f.entity.health;
  foes.shots.loose(seat, shotAt(1, seat, [6, 0.9, 0], [SHORT_BOW, 0]), 1000);
  fly(foes, [seat]);
  assert.equal(rolled.length, 0, 'the wall at x 3 stops it');
  f.ai.feet[0] = -6;
  foes.shots.loose(seat, shotAt(2, seat, [-6, 0.9, 4], [SHORT_BOW, 0]), 2000);
  fly(foes, [seat]);
  assert.equal(rolled.length, 0, 'a shot past the foe');
  for (let k = 0; k < TRAIL_TICKS; k++) f.trail.set([-6, 0, -6], (f.trailN++ % TRAIL_TICKS) * 3);
  f.ai.feet[2] = 2;
  foes.shots.loose(seat, shotAt(3, seat, [-6, 0.9, -6], [SHORT_BOW, 0]), 3000);
  fly(foes, [seat]);
  assert.equal(rolled.length, 1, 'the puppet trails the foe, and the shot at the puppet lands');
  assert.equal(f.entity.health, health - 5, 'a short bow lands the formula\'s number');
});

test('shots: a shot is refused from away from the eye, past a wall, too fast or with no bow; the draw is held to the server\'s clock', { skip }, async () => {
  const foes = await roomFoes();
  alone(foes, 0, [-6, 0, -6]);
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const seat = recordSeat([0, 0, 0], [bow]);
  const at = [-6, 0.9, -6];
  assert.equal(foes.shots.loose(seat, shotAt(1, seat, at, [LONG_BOW, 0], { from: [0, 1.6, 3] }), 1000), null, 'three metres from its eye');
  const byWall = recordSeat([2.5, 0, 0], [bow], 'seat0002');
  assert.equal(foes.shots.loose(byWall, shotAt(1, byWall, [8, 0.9, 0], [LONG_BOW, 0], { from: [3.6, 1.6, 0] }), 1000), null, 'a loose point past the wall');
  const flown = [];
  for (let k = 0; k < SHOT_BANK + 1; k++) flown.push(!!foes.shots.loose(seat, shotAt(2 + k, seat, at), 2000));
  assert.deepEqual(flown, [...Array(SHOT_BANK).fill(true), false], 'a third shot at once is quicker than any bow');
  const later = foes.shots.loose(seat, shotAt(9, seat, at, [LONG_BOW, 0], { dr: 5000 }), 2000 + SHOT_FLOOR_S * 1000 + 1);
  assert.ok(later, 'one release later it flies');
  assert.equal(later.data.drawMs, SHOT_FLOOR_S * 1000 + 1 + SHOT_CLOCK_SLACK_MS, 'a draw no longer than the server saw since the last shot');
  assert.equal(later.data.fast, 2, 'and the server counts BOW-FAST\'s stacks on its own clock');
  const bare = recordSeat([0, 0, 0], [], 'seat0003');
  assert.equal(foes.shots.loose(bare, shotAt(1, bare, at), 1000), null, 'no bow in the record\'s pack');
  const unsigned = { ...seatAt([0, 0, 0], 'seat0004'), sheetFrom: 'claim', arms: [12, 0] };
  assert.equal(foes.shots.loose(unsigned, shotAt(1, unsigned, at), 1000), null, 'no bow signed');
  const signed = { ...seatAt([0, 0, 0], 'seat0005'), sheetFrom: 'claim', arms: [12, 1] };
  assert.ok(foes.shots.loose(signed, shotAt(1, signed, at), 1000), 'a signed bow flies');
  assert.equal(foes.shots.loose({ ...seat, shadow: null }, shotAt(1, seat, at), 1000), null, 'no body');
  assert.match(foes.summary(seat), /3 shots flown, 0 landed, 2 refused \(1 for a loose point away from its eye, 1 for shooting too fast\)/);
});

test('shots: a seat on its record that shoots past the rounds the record holds is told once and still flown', { skip }, async () => {
  const lines = [];
  const foes = await roomFoes();
  foes.log = (line) => lines.push(line);
  alone(foes, 0, [-6, 0, -6]);
  const bow = createWeapon(SHORT_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 2;
  const seat = recordSeat([0, 0, 0], [bow, quiver]);
  for (let k = 0; k < 4; k++) assert.ok(foes.shots.loose(seat, shotAt(k + 1, seat, [-6, 0.9, -6], [SHORT_BOW, 0]), 1000 + k * 1000), `shot ${k + 1} flies`);
  assert.deepEqual(lines.filter((l) => /past the 2 rounds/.test(l)).length, 1, 'told once');
  assert.match(foes.summary(seat), /, 2 past its record's rounds$/);
});

test('shots: a foe looses at the body it hunts; its shaft is rolled as the client\'s enemy arrow, a hit one harm frame, a miss none', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 6);
  const foes = await roomFoes();
  const f = alone(foes, 0, [0, 0, -8]);
  f.ai.yaw = 0;
  const seat = seatAt([0, 0, 0]);
  seat.sheet = stockSheet();
  const sent = [];
  seat.send = (frame) => sent.push(frame);
  assert.ok(foes.shots.foeLoose(f, { seat }, 1000));
  fly(foes, [seat]);
  assert.deepEqual(sent, [{ t: 'harm', i: 0, dmg: 6, k: 'arrow', ra: 1 }], 'one frame: the server\'s roll, and the arrow is the seat\'s');
  assert.equal(rolled[0].attacker, f.entity);
  assert.equal(rolled[0].target, seat.sheet, 'the seat\'s own sheet takes it');
  assert.equal(rolled[0].opts.weapon, f.entity.weapon ?? null, 'the foe\'s weapon, as the client\'s shaft carries it');
  assert.equal(readGsHarm(sent[0]).arrow, true, 'and the client reads it as a shaft');
  sent.length = 0;
  foes.shots.foeLoose(f, { seat }, 2000);
  seat.shadow.motor.pos[0] = -3;
  fly(foes, [seat]);
  assert.deepEqual(sent, [], 'a shaft that misses sends nothing');
  seat.shadow.motor.pos[0] = 0;
  const between = seatAt([0, 0, -4], 'seat0002');
  between.send = (frame) => sent.push(frame);
  foes.shots.foeLoose(f, { seat }, 3000);
  fly(foes, [seat, between]);
  assert.deepEqual(sent, [], 'a shaft that meets another body first stops there and pays nobody');
  assert.equal(rolled.length, 1, 'and rolls nothing');
});

test('shots: stepped, a foe with a bow looses at its sprite\'s shaft frame and its shafts reach the seat it hunts as harm frames', { skip }, async (t) => {
  pinnedRoll(t, 4);
  // The level's own walls and floor: the foe stands where it was placed, the seat 6 m off down its clearest lane.
  const foes = new RoomFoes({ level: dungeonLevel(files, CLASS_ROOM), rolls: seeded() });
  await foes.stand(5);
  const index = foes.foes.findIndex((x) => x.attack?.rangedAttack);
  const f = foes.foes[index];
  for (const other of foes.foes) other.dead = other !== f;
  const eye = [f.ai.feet[0], f.ai.feet[1] + 1.2, f.ai.feet[2]];
  let lane = null;
  for (let deg = 0; deg < 360; deg += 30) {
    const dir = [Math.cos((deg * Math.PI) / 180), 0, Math.sin((deg * Math.PI) / 180)];
    const clear = Math.min(30, foes.level.collider.raycast(eye, dir, 30));
    if (!lane || clear > lane.clear) lane = { dir, clear };
  }
  assert.ok(lane.clear > 8, `a lane clear for ${lane.clear.toFixed(1)} m`);
  const seat = seatAt([f.ai.feet[0] + lane.dir[0] * 6, f.ai.feet[1], f.ai.feet[2] + lane.dir[2] * 6]);
  seat.sheet = stockSheet();
  const sent = [];
  seat.send = (frame) => sent.push(frame);
  let looses = 0;
  const loose = foes.shots.foeLoose.bind(foes.shots);
  foes.shots.foeLoose = (...args) => (looses++, loose(...args));
  const players = new Map([['acct', seat]]);
  for (let k = 1; k <= 600 && sent.length < 3; k++) foes.step(k * 50, players);
  assert.ok(sent.length >= 3, `shafts reached the seat (${looses} loosed)`);
  assert.ok(sent.every((h) => h.t === 'harm' && h.i === index && h.dmg === 4 && h.k === 'arrow' && h.ra === 1 && readGsHarm(h)?.arrow), JSON.stringify(sent));
  assert.ok(sent.length <= looses, 'no more frames than shafts loosed');
  assert.equal(f.mobile.shootArrow, false, 'the shaft latch is spent');
  assert.ok(f.a > 0, 'its loose streamed, so every client draws the shaft');
});

test('flights: the core keeps an owner and a room to their caps, dropping the oldest, and a full room steps cheaply', (t) => {
  const collider = walled();
  const ended = [];
  const flights = new Flights({ collider });
  const spec = (owner, z) => ({ owner, from: [-18, 1, z], dir: [1, 0, 0], speed: 33.75, vs: VS_FOES, onHit: () => true, onEnd: (fl, why) => ended.push([fl.owner, why]) });
  const first = flights.launch(spec('a', 0));
  for (let k = 1; k < FLIGHTS_PER_OWNER_MAX; k++) flights.launch(spec('a', k));
  flights.launch(spec('a', 9));
  assert.deepEqual(ended, [['a', 'cap']], 'past its cap, an owner\'s oldest drops');
  assert.equal(first.dead, true);
  for (let o = 0; flights.size < FLIGHTS_PER_ROOM_MAX; o++) flights.launch(spec(`o${o}`, -o));
  flights.launch(spec('late', 3));
  assert.equal(flights.size, FLIGHTS_PER_ROOM_MAX, 'the room holds its cap');
  assert.deepEqual(ended.at(-1), ['a', 'cap'], 'and drops its oldest for a new one');
  // The cost: a room of 100 foes, each with its trail, and the room's cap of shots kept in the air.
  const foes = [];
  for (let k = 0; k < 100; k++) {
    const feet = [-18 + (k % 10) * 2, 0, -18 + Math.floor(k / 10) * 4];
    const trail = new Float64Array(TRAIL_TICKS * 3);
    for (let j = 0; j < TRAIL_TICKS; j++) trail.set([feet[0], 0, feet[2] - j * 0.1], j * 3);
    foes.push({ dead: false, ai: { feet, height: 1.8, radius: 0.45 }, trail, trailN: TRAIL_TICKS });
  }
  const room = new Flights({ collider });
  const rolls = seeded(3);
  let hits = 0;
  const launch = (n) => {
    const a = rolls() * Math.PI * 2;
    room.launch({ owner: n % 8, from: [-19 + rolls() * 20, 0.5 + rolls(), -19 + rolls() * 38], dir: [Math.cos(a), 0, Math.sin(a)], speed: 33.75, vs: VS_FOES, onHit: () => ++hits > 0 });
  };
  let n = 0;
  const times = [];
  for (let tick = 0; tick < 400; tick++) {
    while (room.size < FLIGHTS_PER_ROOM_MAX) launch(n++);
    const t0 = performance.now();
    room.step(TICK_S, foes, []);
    times.push(performance.now() - t0);
  }
  times.sort((x, y) => x - y);
  const p50 = times[times.length >> 1];
  const p99 = times[Math.floor(times.length * 0.99)];
  t.diagnostic(`64 shots, 100 foes: p50 ${p50.toFixed(3)} ms, p99 ${p99.toFixed(3)} ms a tick; ${n} launched, ${hits} struck, ${room.tested} capsule tests past the bound`);
  assert.ok(hits > 0, 'shots struck foes');
  const every = 400 * FLIGHTS_PER_ROOM_MAX * foes.length * (TRAIL_TICKS + 1);
  assert.ok(room.tested < every / 50, 'the cheap bound turns most bodies away');
  assert.ok(p50 < 2, `a tick of a full room takes ${p50.toFixed(3)} ms`);
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
};

test('game server: a shot frame is judged and flown for the seat whose token signs a bow, and a malformed one closes the socket', { skip }, async (t) => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes: true });
  t.after(() => gs.close());
  // Arms the judge signed (`wa` beside `rc` and `ci`): a reach of 12 and a bow.
  const signed = { rc: 1, ci: 'r0123456789abcdef0123', cl: 3, wa: [12, 1] };
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ...signed }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  // Every listener goes on before the next await, so a quick open or close is never missed.
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve, reject) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    closed.then((code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id: 'relay0001' })));
  assert.equal((await welcomed).foes, true);
  const room = gs.rooms.get(CEMETERY);
  const seat = room.players.get('acct-one');
  await room.foes.ready;
  const f = room.foes.foes[0];
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [f.ai.feet[0] + 4, f.ai.feet[1], f.ai.feet[2]], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  assert.deepEqual(seat.arms, [12, 1], 'the token\'s arms ride the seat');
  ws.send(JSON.stringify({ t: 'shot', n: 1, o: seat.shadow.motor.eye, d: [-1, 0, 0], dr: 700, w: [SHORT_BOW, 0] }));
  assert.ok(await until(() => /1 shots flown/.test(room.foes.summary(seat))), room.foes.summary(seat));
  ws.send(JSON.stringify({ t: 'shot', n: 0 }));
  assert.equal(await closed, CLOSE_BAD_FRAME);
});
