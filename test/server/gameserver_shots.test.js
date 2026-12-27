// Shots both ways while the server runs a dungeon's foes: a seat's shot is judged, flown and rolled here, and a foe
// with a bow looses at the seat it hunts, its shaft flown and rolled here too. The flight core's caps and cost.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { performance } from 'node:perf_hooks';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { readGsShot, readGsHarm, encodeFrame, GS_SHOT_ID_MAX, GS_SHOT_DRAW_MS_MAX, GS_SHOT_SHAFTS_MAX } from '../../src/net/gsWire.js';
import { registerFormulaOverride, calculateAttackDamage } from '../../src/combat/formulas.js';
import { TECHNIQUES, techniqueMult } from '../../src/combat/technique/techniqueRoster.js';
import { scaleBlowDamage } from '../../src/combat/technique/techniqueBlow.js';
import { bowFastDamage, bowKindOf, bowShotStamp } from '../../src/combat/bowBloom.js';
import { volleyShafts } from '../../src/combat/technique/volleyFall.js';
import { techniqueLineOf } from '../../src/systems/loot/lootRarity.js';
import { MARTIAL_BY_ID, SIGNATURE_TECHNIQUES } from '../../src/systems/martialPaths.js';
import { ARROW_FLIGHT_SPEED, MISSILE_SPEED } from '../../src/systems/spellcast.js';
import { rrAdjustWeaponHitChanceMod, rrAdjustWeaponAttackDamage } from '../../src/systems/roleplayRealism/rrRealism.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { createPistolet } from '../../src/systems/pistolet.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { OFF_HAND_BLOW } from '../../src/combat/twoHands/handsLaw.js';
import { playerArrowDamage } from '../../src/combat/arrowFlight.js';
import { foeUnaware, playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { backstabSkillOf } from '../../src/scenes/hostCombat.js';
import { isBackFacing } from '../../src/characters/enemy/enemyMotor.js';
import { foeGroup } from '../../src/systems/loot/lootPowers.js';
import { ammoCountFor } from '../../src/systems/inventory.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, TRAIL_TICKS, weaponOf } from '../../game-server/src/foes.js';
import { SHOT_FLOOR_S, SHOT_BANK, SHOT_CLOCK_SLACK_MS, SHOT_MEMORY_MS, SHOT_MEMORY_MOST, shotBow, shotTechnique } from '../../game-server/src/shots.js';
import { Flights, VS_FOES, VS_SEATS, FLIGHTS_PER_OWNER_MAX, FLIGHTS_PER_ROOM_MAX } from '../../game-server/src/missiles.js';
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
const PISTOLET = 562;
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
/** A seat on its record, whose pack holds `items`: its sheet marked as recordStats marks one, its own and online. */
function recordSeat(pos, items, rid) {
  const seat = seatAt(pos, rid);
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true });
  seat.sheet.items = items;
  seat.sheetFrom = 'record';
  return seat;
}
const bodiesOf = (seats) => seats.map((seat) => ({ seat, feet: seat.shadow.motor.pos, height: seat.shadow.motor.height }));

/** A shot from the seat's eye at `at`, as the client frames it; `oh` says the client loosed it from the off hand. */
function shotAt(n, seat, at, weapon = [LONG_BOW, 0], { from = null, dr = 1000, oh = 0 } = {}) {
  const o = from ?? seat.shadow.motor.eye;
  const d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
  const l = Math.hypot(d[0], d[1], d[2]);
  return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr, w: weapon, ...(oh ? { oh } : {}) });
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
  assert.deepEqual(sent, [{ t: 'harm', i: 0, dmg: 6, k: 'arrow', ra: 1, w: 1, ev: sent[0]?.ev }], 'one frame: the server\'s roll, the arrow is the seat\'s, and the word of its count the shaft took');
  assert.ok(Number.isInteger(sent[0].ev), 'with the seed its door rolls on');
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
  // one that stands for a group of four strikes three tenths harder, the part of a point kept for the next
  f.entity.groupSize = 4;
  foes.shots.foeLoose(f, { seat }, 4000);
  fly(foes, [seat]);
  assert.equal(sent.at(-1).dmg, 7);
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

test('flights: the core keeps an owner and a room to their caps, dropping the owner\'s own oldest, and a full room steps cheaply', (t) => {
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
  assert.equal(flights.launch(spec('late', 3)), null, 'a full room refuses an owner with none of its flights');
  assert.equal(flights.refused, 1);
  assert.equal(flights.size, FLIGHTS_PER_ROOM_MAX, 'the room holds its cap');
  assert.deepEqual(ended.at(-1), ['a', 'cap'], 'and no other owner\'s flight ends for it');
  const own = flights.live.find((fl) => fl.owner === 'o5');
  assert.ok(flights.launch(spec('o5', 4)), 'an owner with a flight in the full room launches');
  assert.deepEqual([ended.at(-1), own.dead, flights.size], [['o5', 'cap'], true, FLIGHTS_PER_ROOM_MAX], 'and drops its own oldest');
  flights.forget('a');
  assert.equal(ended.filter(([owner, why]) => owner === 'a' && why === 'gone').length, FLIGHTS_PER_OWNER_MAX, 'a seat that left has its flights taken');
  assert.equal(flights.size, FLIGHTS_PER_ROOM_MAX - FLIGHTS_PER_OWNER_MAX);
  assert.equal(flights.owned.has('a'), false);
  // The cost: a room of 100 foes, each with its trail, and the room's cap of shots kept in the air.
  const foes = [];
  for (let k = 0; k < 100; k++) {
    const feet = [-18 + (k % 10) * 2, 0, -18 + Math.floor(k / 10) * 4];
    const trail = new Float64Array(TRAIL_TICKS * 3);
    for (let j = 0; j < TRAIL_TICKS; j++) trail.set([feet[0], 0, feet[2] - j * 0.1], j * 3);
    foes.push({ dead: false, ai: { feet, height: 1.8, radius: 0.45 }, trail, trailN: TRAIL_TICKS });
  }
  const room = new Flights({ collider });
  let bounds = 0;
  const contact = room._contact;
  room._contact = function (...args) {
    bounds++;
    return contact.apply(this, args);
  };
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
  t.diagnostic(`64 shots, 100 foes: p50 ${p50.toFixed(3)} ms, p99 ${p99.toFixed(3)} ms a tick; ${n} launched, ${hits} struck, ${(bounds / 400).toFixed(0)} bound tests and ${(room.tested / 400).toFixed(0)} capsule tests a tick`);
  assert.ok(hits > 0, 'shots struck foes');
  const every = 400 * FLIGHTS_PER_ROOM_MAX * foes.length * (TRAIL_TICKS + 1);
  assert.ok(room.tested < every / 50, 'the cheap bound turns most bodies away');
  assert.ok(bounds < every / 5, `the grid hands each step only the foes near it: ${bounds} bound tests in 400 ticks`);
  assert.ok(p50 < 2, `a tick of a full room takes ${p50.toFixed(3)} ms`);
});

test('flights: the grid hands a step the foes the full scan would strike, nearest first along it, across a cell\'s edge and with no foes laid', () => {
  const collider = walled();
  const foeAt = (i, x) => ({ i, dead: false, ai: { feet: [x, 0, -10], height: 1.8, radius: 0.45 }, trail: null, trailN: 0 });
  // The room lists the far foe first, and the near one stands in the cell before: the step strikes the near one first.
  const foes = [foeAt(0, -3.8), foeAt(1, -4.2)];
  const struck = [];
  const flights = new Flights({ collider });
  flights.launch({ owner: 'a', from: [-6, 0.9, -10], dir: [1, 0, 0], speed: 80, vs: VS_FOES, onHit: (_flight, _kind, foe) => (struck.push(foe.i), false) });
  flights.step(TICK_S, foes, []);
  assert.deepEqual(struck, [1, 0], 'both met in one step, the nearer struck first');
  const empty = new Flights({ collider });
  empty.step(TICK_S, foes, []);
  assert.equal(empty._cells.count, 0, 'a tick with no flight in the air lays nothing');
});

test('flights: one step that meets a foe and a seat strikes the nearer, never one through the other', () => {
  const collider = walled();
  const bodyAt = (x) => ({ dead: false, ai: { feet: [x, 0, -10], height: 1.8, radius: 0.45 }, trail: null, trailN: 0 });
  const seatOn = (x) => ({ seat: { x }, feet: [x, 0, -10], height: 1.8 });
  for (const [foeX, seatX, first] of [[-4.6, -3.4, 'foe'], [-3.4, -4.6, 'seat']]) {
    const struck = [];
    const flights = new Flights({ collider });
    const onHit = (_flight, kind) => (struck.push(kind), true);
    flights.launch({ owner: 'f', from: [-6, 1, -10], dir: [1, 0, 0], speed: 80, vs: VS_FOES | VS_SEATS, onHit });
    flights.step(TICK_S, [bodyAt(foeX)], [seatOn(seatX)]);
    assert.deepEqual(struck, [first], `the ${first} in front is struck, and the shaft stops there`);
  }
});

test('flights: a player\'s flight meets a foe along its trail, where its client saw it; a foe\'s meets a foe only where it stands now', () => {
  const collider = walled();
  // The foe stands 10 m off the line now, and half a second ago stood on it.
  const trail = new Float64Array(TRAIL_TICKS * 3);
  for (let k = 0; k < TRAIL_TICKS; k++) trail.set([-4, 0, -10], k * 3);
  const foe = { dead: false, ai: { feet: [-4, 0, 0], height: 1.8, radius: 0.45 }, trail, trailN: TRAIL_TICKS };
  const met = (rewind) => {
    const struck = [];
    const flights = new Flights({ collider });
    flights.launch({ owner: 'a', from: [-6, 1, -10], dir: [1, 0, 0], speed: 80, vs: VS_FOES, rewind, onHit: () => struck.push(1) > 0 });
    flights.step(TICK_S, [foe], []);
    return struck.length;
  };
  assert.equal(met(true), 1, 'a player\'s shot meets the puppet its client drew');
  assert.equal(met(false), 0, 'a foe\'s shaft passes where the foe no longer stands');
});

/** A bow whose line is the technique `id`, at `value` per cent. */
function techniqueBow(id, value = 20, template = LONG_BOW) {
  const bow = createWeapon(template, 0, () => 0.5);
  bow.affixes = [{ id: 'technique', param: id, value }];
  assert.equal(techniqueLineOf(bow)?.param, id, 'the line stands');
  return bow;
}
/** A quiver of `n` arrows. */
/** A stack of `n` arrows; a conjured one wears its time to vanish, as Conjure Arrows makes it (inventory.js isSummoned). */
function quiverOf(n, conjured = false) {
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = n;
  if (conjured) quiver.timeForItemToDisappear = 123;
  return quiver;
}
/** A Volley's loose as the client frames it: the first shaft's point and aim, and the fall of them all. */
const volleyAt = (n, centre, { shafts = 6, turn = 0.4, conjured = 0, id = 'volley' } = {}) =>
  readGsShot({ t: 'shot', n, o: [centre[0], centre[1] + 16, centre[2]], d: [0, -1, 0], dr: 0, w: [LONG_BOW, 0], tc: { i: id, c: centre, n: shafts, r: turn, m: conjured } });
/** The room's first foes live and standing at `places`, sturdy, the rest dead, their trails cleared. */
function standing(foes, places) {
  for (const f of foes.foes) f.dead = true;
  return places.map((at, k) => {
    const f = foes.foes[k];
    f.dead = false;
    f.ai.feet[0] = at[0];
    f.ai.feet[1] = at[1];
    f.ai.feet[2] = at[2];
    f.trailN = 0;
    f.entity.health = 500;
    return f;
  });
}
/** A technique's shaft from `bow` that rolled `rolled`, weighed by a technique of `mult`: the client stamps no stacks or pull on it. */
const weighedShaft = (bow, rolled, mult) => bowFastDamage({ weapon: bow }, scaleBlowDamage(rolled, mult));
/** Every flight the room's shots launch from here on. */
function launches(foes) {
  const out = [];
  const launch = foes.shots.flights.launch.bind(foes.shots.flights);
  foes.shots.flights.launch = (spec) => {
    const flight = launch(spec);
    out.push({ flight, at: foes.nowMs });
    return flight;
  };
  return out;
}

test('gs wire: a shot carries its technique - a Piercing Shot its id, a Volley the fall of its shafts - and a malformed one is refused', () => {
  const good = { t: 'shot', n: 3, o: [1, 2, 3], d: [0, 0, 1], dr: 0, w: [LONG_BOW, 2] };
  assert.deepEqual(readGsShot({ ...good, tc: { i: 'pierce' } }).technique, { id: 'pierce' });
  assert.deepEqual(readGsShot({ ...good, tc: { i: 'volley', c: [4, 0, 5], n: 6, r: 0.25, m: 3 } }).technique, { id: 'volley', centre: [4, 0, 5], shafts: 6, turn: 0.25, conjured: 3 });
  assert.equal('technique' in readGsShot(good), false, 'a plain shot carries none');
  const fall = { i: 'volley', c: [4, 0, 5], n: 6, r: 0, m: 0 };
  for (const bad of ['pierce', { i: '' }, { i: 7 }, { i: 'x'.repeat(33) }, { i: 'pierce', n: 2 }, { ...fall, c: [4, 0] }, { ...fall, c: [4, 0, 1e8] }, { ...fall, n: 0 }, { ...fall, n: GS_SHOT_SHAFTS_MAX + 1 }, { ...fall, r: 1.5 }, { ...fall, r: NaN }, { ...fall, n: 2, m: 4 }, { ...fall, m: -1 }]) {
    assert.equal(readGsShot({ ...good, tc: bad }), null, JSON.stringify(bad));
  }
});

test('shots: a seat\'s technique is the client\'s key - the line on its bow, else its martial path\'s signature - and only one that looses shafts', () => {
  const volleyBow = techniqueBow('volley', 20);
  const seat = recordSeat([0, 0, 0], [volleyBow]);
  const volley = shotTechnique(seat, volleyBow, { id: 'volley', centre: [0, 0, -9], shafts: 6, turn: 0, conjured: 0 });
  assert.equal(volley.rule, TECHNIQUES.volley, 'the roster\'s own rule');
  assert.equal(volley.mult, techniqueMult(TECHNIQUES.volley.base, 20), 'at the line\'s power');
  assert.equal(volley.slot, 'volley');
  assert.equal(shotTechnique(seat, volleyBow, { id: 'volley' }), null, 'a Volley with no fall');
  assert.equal(shotTechnique(seat, volleyBow, { id: 'pierce' }), null, 'a technique the bow does not carry');
  const pierceBow = techniqueBow('pierce', 10);
  assert.equal(shotTechnique(seat, pierceBow, { id: 'pierce', centre: [0, 0, -9], shafts: 1, turn: 0, conjured: 0 }), null, 'a Piercing Shot with a fall');
  assert.equal(shotTechnique(seat, pierceBow, { id: 'pierce' }).rule.through, TECHNIQUES.pierce.through);
  const plain = createWeapon(LONG_BOW, 0, () => 0.5);
  assert.equal(shotTechnique(seat, plain, { id: 'pierce' }), null, 'a plain bow carries none');
  const ranger = recordSeat([0, 0, 0], [plain], 'seat0002');
  ranger.sheet.martialPath = 'ranger';
  ranger.sheet.masteredSkills = [...MARTIAL_BY_ID.ranger.skills];
  const mark = shotTechnique(ranger, plain, { id: 'huntersMark' });
  assert.equal(mark?.rule, SIGNATURE_TECHNIQUES.huntersMark, 'a held path\'s signature, read as the online client reads it');
  assert.equal(mark.mult, SIGNATURE_TECHNIQUES.huntersMark.base);
  assert.equal(mark.slot, 'sig:ranger', 'its cooldown its path\'s');
  ranger.sheet.masteredSkills = [MARTIAL_BY_ID.ranger.skills[0]];
  assert.equal(shotTechnique(ranger, plain, { id: 'huntersMark' }), null, 'a path no longer held');
});

test('shots: one Volley loose carries its shafts - each falls on the client\'s own fall at its time, spends a round and is weighed by the technique', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const foes = await roomFoes();
  const bow = techniqueBow('volley', 20);
  const seat = recordSeat([0, 0, 0], [bow, quiverOf(20), quiverOf(1, true)], 'seat0001');
  const centre = [-8, 0, -8];
  const { shafts } = volleyShafts(TECHNIQUES.volley, centre, seat.shadow.motor.pos, 6, 0.4, foes.level.collider);
  const [f] = standing(foes, [shafts[2].to]);
  const health = f.entity.health;
  const seen = launches(foes);
  foes.nowMs = 1000;
  const first = foes.shots.loose(seat, volleyAt(1, centre, { conjured: 0b10 }), foes.nowMs);
  assert.ok(first, 'judged, and the first shaft flies at once');
  assert.equal(foes.shots.falling.length, 5, 'the rest wait for their time');
  for (let k = 0; k < 60; k++) {
    foes.nowMs += TICK_S * 1000;
    foes.shots.step(TICK_S, bodiesOf([seat]));
  }
  assert.equal(seen.length, 6, 'the whole volley flew, past the bank of two');
  seen.forEach(({ flight, at }, i) => {
    assert.deepEqual([flight.from, flight.dir], [shafts[i].from, shafts[i].dir], `shaft ${i} on the shared fall`);
    const due = 1000 + (shafts[i].at - shafts[0].at) * 1000;
    assert.ok(at >= due && at < due + TICK_S * 1000 + 1e-6, `shaft ${i} at its time`);
    assert.equal(flight.data.summoned, i === 1, 'the conjured round is the one the client named');
    assert.equal(flight.speed, ARROW_FLIGHT_SPEED);
  });
  assert.ok(rolled.length >= 1, 'a shaft falls on the foe under it');
  assert.equal(f.entity.health, health - rolled.length * weighedShaft(bow, 7, techniqueMult(TECHNIQUES.volley.base, 20)), 'each weighed by the Volley, with no long bow\'s pull');
  assert.ok(seen.every(({ flight }) => flight.data.fast === 0 && flight.data.pull === 1), 'no shaft of it carries stacks or a pull');
  assert.match(foes.summary(seat), /, 6 shots flown, \d landed, 0 refused$/, 'five real rounds and the conjured one the record holds, none past it');
});

test('shots: a Volley is refused past its count, out of its reach, behind a wall, before its cooldown and from a bow without it', { skip }, async () => {
  const foes = await roomFoes();
  standing(foes, [[-8, 0, -8]]);
  const seat = recordSeat([0, 0, 0], [techniqueBow('volley', 20), quiverOf(40)]);
  assert.equal(foes.shots.loose(seat, volleyAt(1, [-8, 0, -8], { shafts: TECHNIQUES.volley.arrows + 1 }), 1000), null, 'one shaft more than the technique looses');
  assert.equal(foes.shots.loose(seat, volleyAt(2, [-3, 0, 0]), 1000), null, 'nearer than its range');
  assert.equal(foes.shots.loose(seat, volleyAt(3, [-19, 0, -30]), 1000), null, 'past its range');
  assert.equal(foes.shots.loose(seat, volleyAt(4, [9, 0, 0]), 1000), null, 'behind the wall at x 3');
  assert.ok(foes.shots.loose(seat, volleyAt(5, [-8, 0, -8]), 1000), 'one in reach');
  assert.ok(foes.shots.loose(seat, shotAt(20, seat, [-8, 0.9, -8]), 1000), 'the whole volley took one shot of the bank of two');
  assert.equal(foes.shots.loose(seat, shotAt(21, seat, [-8, 0.9, -8]), 1000), null, 'so a third at once is refused');
  const ready = 1000 + TECHNIQUES.volley.cooldown * 1000 - SHOT_CLOCK_SLACK_MS;
  assert.equal(foes.shots.loose(seat, volleyAt(6, [-8, 0, -8]), ready - 1), null, 'again before its cooldown');
  assert.ok(foes.shots.loose(seat, volleyAt(7, [-8, 0, -8]), ready), 'and once it has run');
  const plain = recordSeat([0, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5)], 'seat0002');
  assert.equal(foes.shots.loose(plain, volleyAt(1, [-8, 0, -8]), 1000), null, 'a bow without the line');
  const signed = { ...seatAt([0, 0, 0], 'seat0003'), sheetFrom: 'claim', arms: [12, 1] };
  assert.equal(foes.shots.loose(signed, volleyAt(1, [-8, 0, -8]), 1000), null, 'a signed bow with no record carries none');
  const why = foes.summary(seat);
  for (const reason of ['more shafts than its technique looses', 'a volley out of its reach', 'a technique before its cooldown']) assert.ok(why.includes(reason), `${reason}: ${why}`);
  assert.ok(foes.summary(plain).includes('a technique its bow does not carry'));
});

/** Walls for a Volley over a storey: the ground at y 0, and a solid floor at y 4 out to x 2, open air past it. */
function storeyed(room = CEMETERY) {
  const ground = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const up = [-20, 4, -20, 2, 4, -20, 2, 4, 20, -20, 4, -20, 2, 4, 20, -20, 4, 20];
  const down = [-20, 4, -20, 2, 4, 20, 2, 4, -20, -20, 4, -20, -20, 4, 20, 2, 4, 20];
  return colliderOfPlace({ v: 1, room, buckets: [{ key: 'floor', tris: [...ground, ...up, ...down] }] });
}

test('shots: a Volley\'s disc must be in the eye\'s sight at its own height, so none falls on a storey below through the floor', { skip }, async () => {
  const foes = await roomFoes();
  foes.level = { ...foes.level, collider: storeyed() };
  standing(foes, [[-8, 0, -8]]);
  const seat = recordSeat([0, 4, 0], [techniqueBow('volley', 20), quiverOf(40)]);
  assert.equal(foes.shots.loose(seat, volleyAt(1, [-8, 0, -8]), 1000), null, 'a disc a storey below, under the floor the seat stands on');
  assert.ok(foes.summary(seat).includes('a volley out of its reach'));
  assert.ok(foes.shots.loose(seat, volleyAt(2, [-8, 4, -8]), 1000), 'one on the seat\'s own floor');
  const edge = recordSeat([0, 4, 0], [techniqueBow('volley', 20), quiverOf(40)], 'seat0002');
  assert.ok(foes.shots.loose(edge, volleyAt(1, [10, 0, 0]), 1000), 'one below, seen past the floor\'s edge');
});

test('shots: BOW-FAST stacks on the server\'s own gap between a bow\'s shots, and lands as the client\'s stamp does, at a steady rhythm of each bow quicker than its window less the slack', { skip }, async (t) => {
  pinnedRoll(t, 7);
  const foes = await roomFoes();
  let base = 1000;
  for (const [template, gapMs] of [[SHORT_BOW, 450], [SHORT_BOW, 480], [LONG_BOW, 550], [LONG_BOW, 600]]) {
    base += 100_000;
    const [f] = standing(foes, [[0, 0, -6]]);
    const bow = createWeapon(template, 0, () => 0.5);
    const seat = recordSeat([0, 0, 0], [bow], `seat${template}-${gapMs}`);
    const served = [];
    const client = [];
    for (let k = 0; k < 6; k++) {
      const nowMs = base + k * gapMs;
      const stamp = bowShotStamp(bow, nowMs / 1000);
      const health = f.entity.health;
      const flight = foes.shots.loose(seat, shotAt(k + 1, seat, [0, 0.9, -6], [template, 0]), nowMs);
      fly(foes, [seat]);
      served.push([flight.data.fast, health - f.entity.health]);
      client.push([stamp.fast, bowFastDamage({ weapon: bow, ...stamp }, 7)]);
    }
    assert.deepEqual(served, client, `bow ${template} every ${gapMs} ms: the client's stacks and damage`);
    assert.deepEqual(client.map(([fast]) => fast), [0, 1, 2, 3, 4, 4], 'the chain stacks to its most');
  }
});

test('shots: BOW-FAST allows the seat\'s slack - a paced shot the network brings early or late stays whole, a quick rhythm is forgiven one shot, and how early a whole shot came is owed', { skip }, async (t) => {
  pinnedRoll(t, 7);
  const foes = await roomFoes();
  let base = 1000;
  /** The stacks the server gives a seat's Short Bow shots heard after each of `gaps` ms. */
  const stacksAfter = (gaps, name) => {
    base += 100_000;
    standing(foes, [[0, 0, -6]]);
    const seat = recordSeat([0, 0, 0], [createWeapon(SHORT_BOW, 0, () => 0.5)], name);
    let nowMs = base;
    return gaps.map((gapMs, k) => {
      nowMs += gapMs;
      const flight = foes.shots.loose(seat, shotAt(k + 1, seat, [0, 0.9, -6], [SHORT_BOW, 0]), nowMs);
      fly(foes, [seat]);
      return flight.data.fast;
    });
  };
  const windowMs = bowKindOf(createWeapon(SHORT_BOW, 0, () => 0.5)).within * 1000;
  assert.ok(SHOT_CLOCK_SLACK_MS >= 200, 'the slack covers the network\'s and the tick\'s');
  assert.deepEqual(stacksAfter([0, windowMs - 200, windowMs + 150, windowMs - 100, windowMs], 'seatPaced'), [0, 0, 0, 0, 0], 'paced, each shot up to the slack early or late');
  assert.deepEqual(stacksAfter([0, 500, 500, 500, 500, 500], 'seatQuick'), [0, 0, 1, 2, 3, 4], 'every half second: the first quick shot forgiven, then the chain');
  assert.deepEqual(stacksAfter([0, windowMs - 250, 450, windowMs - 100], 'seatOwed'), [0, 0, 1, 2], 'a quarter second owed through a quick shot');
});

test('shots: a technique\'s and a gun\'s shot carry no stacks or pull and leave the bow\'s chain and its clock as they stood', { skip }, async (t) => {
  pinnedRoll(t, 7);
  const foes = await roomFoes();
  standing(foes, [[0, 0, -6]]);
  const seat = recordSeat([0, 0, 0], [techniqueBow('pierce', 10), createPistolet(), quiverOf(20)]);
  const bow = (n, nowMs) => foes.shots.loose(seat, shotAt(n, seat, [0, 0.9, -6]), nowMs).data;
  const pierce = (n, nowMs) => foes.shots.loose(seat, { ...shotAt(n, seat, [0, 0.9, -6]), technique: { id: 'pierce' } }, nowMs).data;
  const gun = (n, nowMs) => foes.shots.loose(seat, shotAt(n, seat, [0, 0.9, -6], [PISTOLET, 4]), nowMs);
  assert.deepEqual([bow(1, 1000).fast, bow(2, 1500).fast], [0, 1]);
  const technique = pierce(3, 2400);
  assert.deepEqual([technique.fast, technique.pull], [0, 1], 'a Piercing Shot carries none');
  assert.equal(bow(4, 2900).fast, 0, 'and the next bow shot reads its gap from the last bow shot, 1.4 s back');
  assert.equal(bow(5, 3400).fast, 1);
  const shot = gun(6, 3700);
  assert.deepEqual([shot.data.fast, shot.data.pull, shot.speed], [0, 1, MISSILE_SPEED], 'a gun\'s ball carries none');
  assert.equal(bow(7, 4100).fast, 2, 'and leaves the chain to stack on');
  gun(8, 4500);
  assert.equal(bow(9, 5400).fast, 0, 'nor sets its clock: 1.3 s since the last bow shot');
});

test('shots: a character\'s shot clocks outlive its socket - joined again it keeps its cooldowns, another character has its own, and a room forgets them once spent', { skip }, async () => {
  const foes = await roomFoes();
  standing(foes, [[-8, 0, -8]]);
  const seatOf = (rid, ci) => Object.assign(recordSeat([0, 0, 0], [techniqueBow('volley', 20), quiverOf(40)], rid), { account: 'acct-1', ci });
  assert.ok(foes.shots.loose(seatOf('seat0001', 'c1'), volleyAt(1, [-8, 0, -8]), 1000), 'a Volley');
  const again = seatOf('seat0002', 'c1');
  assert.equal(foes.shots.loose(again, volleyAt(1, [-8, 0, -8]), 2000), null, 'the same character on a new socket waits out its cooldown');
  assert.ok(foes.summary(again).includes('a technique before its cooldown'));
  assert.ok(foes.shots.loose(seatOf('seat0003', 'c2'), volleyAt(1, [-8, 0, -8]), 2000), 'another character of the account has its own');
  const stranger = { ...seatAt([0, 0, 0], 'seat0004'), account: 'acct-2', shadow: null };
  foes.shots.loose(stranger, volleyAt(1, [-8, 0, -8]), 2000 + SHOT_MEMORY_MS + 1);
  assert.equal(foes.shots.seats.size, 1, 'past the longest cooldown, the room lets the two characters go');
  for (let k = 0; k < SHOT_MEMORY_MOST + 40; k++) foes.shots.loose({ ...stranger, account: `many-${k}` }, volleyAt(1, [-8, 0, -8]), 30_000);
  assert.equal(foes.shots.seats.size, SHOT_MEMORY_MOST, 'and holds no more than its most');
});

test('shots: a seat that left has its shafts taken out of the air, lands nothing, and its Volley\'s shafts still to fall never loose', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const foes = await roomFoes();
  const f = alone(foes, 0, [0, 0, -6]);
  const health = f.entity.health;
  const seat = recordSeat([0, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5)]);
  const ended = [];
  const flight = foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6]), 1000);
  flight.onEnd = (_flight, why) => ended.push(why);
  seat.left = true;
  assert.equal(foes.shots._shotHit(flight, 'foe', f), true, 'a contact for a seat that left lands nothing');
  foes.shots.step(TICK_S, []);
  assert.deepEqual([ended, foes.shots.flights.size, rolled.length, f.entity.health], [['gone'], 0, 0, health]);
  const archer = recordSeat([0, 0, 0], [techniqueBow('volley', 20), quiverOf(20)], 'seat0002');
  const seen = launches(foes);
  foes.nowMs = 2000;
  assert.ok(foes.shots.loose(archer, volleyAt(1, [-8, 0, -8]), foes.nowMs));
  archer.left = true;
  for (let k = 0; k < 60; k++) {
    foes.nowMs += TICK_S * 1000;
    foes.shots.step(TICK_S, []);
  }
  assert.equal(seen.length, 1, 'the first shaft alone flew');
  assert.deepEqual([foes.shots.falling.length, foes.shots.flights.size], [0, 0]);
});

test('shots: a record bow the shared rolls cannot read is passed over and told once, and the seat shoots a sound one or none', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const lines = [];
  const foes = await roomFoes();
  foes.log = (line) => lines.push(line);
  alone(foes, 0, [0, 0, -6]);
  const broken = createWeapon(LONG_BOW, 0, () => 0.5);
  broken.affixes = [null];
  const sound = createWeapon(LONG_BOW, 0, () => 0.5);
  const seat = recordSeat([0, 0, 0], [broken, sound]);
  assert.ok(foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6]), 1000));
  fly(foes, [seat]);
  assert.equal(rolled[0].opts.weapon, sound, 'the sound bow is rolled');
  const lone = recordSeat([0, 0, 0], [broken], 'seat0002');
  assert.equal(foes.shots.loose(lone, shotAt(1, lone, [0, 0.9, -6]), 1000), null, 'a seat with none other shoots none');
  assert.equal(lines.filter((line) => /a bow its record cannot roll/.test(line)).length, 2, 'each told once');
  assert.match(foes.summary(lone), /\(1 for no bow\), a bow its record cannot roll passed over$/);
});

test('shots: a pair\'s off-hand shot, as the client says, lands at the off hand\'s terms where the record holds the pair', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const foes = await roomFoes();
  alone(foes, 0, [0, 0, -6]);
  const pair = [createPistolet(), createPistolet()];
  const seat = recordSeat([0, 0, 0], [...pair]);
  equipItem(seat.sheet, pair[0], EQUIP_SLOTS.RightHand);
  equipItem(seat.sheet, pair[1], EQUIP_SLOTS.LeftHand);
  assert.equal(foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6], [PISTOLET, 4], { oh: 1 }), 1000).data.off, true, 'the off hand\'s shot');
  fly(foes, [seat]);
  assert.equal(foes.shots.loose(seat, shotAt(2, seat, [0, 0.9, -6], [PISTOLET, 4]), 3000).data.off, false, 'the lead hand\'s shot');
  fly(foes, [seat]);
  assert.equal(rolled[0].opts.blowShare, OFF_HAND_BLOW.blowShare, 'the off hand\'s share of the blow');
  assert.ok(!rolled[1].opts.blowShare, 'and the lead hand\'s whole blow');
  assert.ok(rolled[0].opts.toHitMod < rolled[1].opts.toHitMod, 'the off hand strikes less surely');
  const one = recordSeat([0, 0, 0], [createPistolet()], 'seat0002');
  equipItem(one.sheet, one.sheet.items[0], EQUIP_SLOTS.RightHand);
  assert.equal(foes.shots.loose(one, shotAt(1, one, [0, 0.9, -6], [PISTOLET, 4], { oh: 1 }), 1000).data.off, false, 'one gun has no off hand');
  const claim = { ...seatAt([0, 0, 0], 'seat0003'), sheetFrom: 'claim', arms: [12, 1] };
  assert.equal(foes.shots.loose(claim, shotAt(1, claim, [0, 0.9, -6], [PISTOLET, 4], { oh: 1 }), 1000).data.off, false, 'nor a seat with no record');
});

test('shots: a seat\'s martial path weighs its blows on the server as on its own client - a ranger\'s shaft and swing at a beast', { skip }, async () => {
  const foes = await roomFoes();
  const f = alone(foes, 0, [0, 0, -6]);
  if (foeGroup(f.entity) !== 'animal') f.entity.careerIndex = 0;
  assert.equal(foeGroup(f.entity), 'animal', 'a beast, which a ranger hunts');
  const ranger = (seat) => {
    seat.sheet.martialPath = 'ranger';
    seat.sheet.masteredSkills = [...MARTIAL_BY_ID.ranger.skills];
    return seat;
  };
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const archers = [ranger(recordSeat([0, 0, 0], [bow], 'seat0001')), recordSeat([0, 0, 0], [bow], 'seat0002')];
  const fighters = [ranger(recordSeat([0, 0, -5], [], 'seat0003')), recordSeat([0, 0, -5], [], 'seat0004')];
  // The client reads its own entity, the local player's, one object, so a path's carried fraction rides it from blow
  // to blow.
  const views = new Map();
  const clientOf = (sheet) => Object.create(sheet, { peer: { value: false }, servedPlayer: { value: false } });
  const viewOf = (seat) => views.get(seat) ?? views.set(seat, clientOf(seat.sheet)).get(seat);
  const shafts = [];
  const swings = [];
  for (let seed = 1; seed <= 12; seed++) {
    const nowMs = seed * 10_000;
    const shaft = archers.map((seat) => {
      f.entity.health = 500;
      foes.rolls = seeded(seed);
      const flight = foes.shots.loose(seat, shotAt(seed, seat, [0, 0.9, -6]), nowMs);
      fly(foes, [seat]);
      const { fast, pull, drawMs } = flight.data;
      const m = { weapon: bow, fast, pull, summoned: false };
      const back = isBackFacing(f.ai.yaw, f.ai.feet, seat.shadow.motor.pos);
      const own = playerArrowDamage(m, f, { playerEntity: viewOf(seat), swing: { damage: 0, toHit: 0 }, back, weaponAnimTime: drawMs, rolls: seeded(seed) });
      return [500 - f.entity.health, Math.max(0, bowFastDamage(m, own))];
    });
    const swing = fighters.map((seat) => {
      f.entity.health = 500;
      foes.rolls = seeded(seed);
      const served = foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0 }, nowMs);
      // the page's resolveHit: a backstab where the foe's back is to the seat, and a foe that has not noticed it
      const back = backstabSkillOf(viewOf(seat), isBackFacing(f.ai.yaw, f.ai.feet, seat.shadow.motor.pos), f);
      const opts = playerAttackOptions(weaponOf(seat.sheet), undefined, back, seeded(seed));
      return [served, calculateAttackDamage(viewOf(seat), f.entity, { ...opts, unaware: foeUnaware(f) })];
    });
    shafts.push(shaft);
    swings.push(swing);
  }
  for (const [what, rolls] of [['shaft', shafts], ['swing', swings]]) {
    assert.ok(rolls.every((pair) => pair.every(([served, own]) => served === own)), `${what}: the server rolls what the seat's client rolls ${JSON.stringify(rolls)}`);
    assert.ok(rolls.some(([[path], [none]]) => path > none), `${what}: and the ranger's passive is in the roll`);
  }
});

test('shots: a Piercing Shot flies on through the foes on its lane, each struck once and weighed, until it has struck its number', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const foes = await roomFoes();
  const lane = standing(foes, [[0, 0, -4], [0, 0, -6], [0, 0, -8], [0, 0, -10]]);
  const health = lane.map((f) => f.entity.health);
  const bow = techniqueBow('pierce', 10);
  const seat = recordSeat([0, 0, 0], [bow, quiverOf(5)]);
  const shot = shotAt(1, seat, [0, 0.9, -10]);
  const flight = foes.shots.loose(seat, { ...shot, technique: { id: 'pierce' } }, 1000);
  assert.equal(flight.speed, ARROW_FLIGHT_SPEED * TECHNIQUES.pierce.speed, 'at the technique\'s speed');
  fly(foes, [seat]);
  assert.deepEqual(rolled.map((r) => r.target), lane.map((f) => f.entity), 'each foe on the lane, once, in its order');
  const weighed = weighedShaft(bow, 7, techniqueMult(TECHNIQUES.pierce.base, 10));
  assert.deepEqual(lane.map((f, k) => health[k] - f.entity.health), lane.map(() => weighed), 'each weighed by the technique');
  // Hunter's Mark, a ranger's signature, flies through three.
  const ranger = recordSeat([0, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5), quiverOf(5)], 'seat0002');
  ranger.sheet.martialPath = 'ranger';
  ranger.sheet.masteredSkills = [...MARTIAL_BY_ID.ranger.skills];
  rolled.length = 0;
  foes.shots.loose(ranger, { ...shotAt(1, ranger, [0, 0.9, -10]), technique: { id: 'huntersMark' } }, 1000);
  fly(foes, [ranger]);
  assert.deepEqual(rolled.map((r) => r.target), lane.slice(0, SIGNATURE_TECHNIQUES.huntersMark.through).map((f) => f.entity), 'its number, and no further');
  rolled.length = 0;
  foes.shots.loose(seat, shotAt(2, seat, [0, 0.9, -10]), 3000);
  fly(foes, [seat]);
  assert.deepEqual(rolled.map((r) => r.target), [lane[0].entity], 'a plain shot stops on the first');
});

test('shots: a draw of 0 is the instant shot, which Roleplay & Realism\'s draw rule leaves whole as the client does, and no long draw\'s bonus', { skip }, async (t) => {
  const rolled = pinnedRoll(t, 7);
  const foes = await roomFoes();
  alone(foes, 0, [0, 0, -6]);
  const seat = recordSeat([0, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5)]);
  foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6], [LONG_BOW, 0], { dr: 0 }), 1000);
  fly(foes, [seat]);
  assert.equal(rolled[0].opts.weaponAnimTime, 0, 'the claim stands as the instant shot the client sends');
  const bow = rolled[0].opts.weapon;
  assert.equal(rrAdjustWeaponHitChanceMod(0, 0, bow), rrAdjustWeaponHitChanceMod(0, 900, bow), 'to hit, the instant shot is a plain draw');
  assert.ok(rrAdjustWeaponHitChanceMod(0, 0, bow) < rrAdjustWeaponHitChanceMod(0, 1500, bow), 'short of a long draw\'s bonus');
  assert.equal(rrAdjustWeaponAttackDamage(20, 0, bow), rrAdjustWeaponAttackDamage(20, 900, bow), 'and its damage a plain draw\'s');
  const later = foes.shots.loose(seat, shotAt(2, seat, [0, 0.9, -6], [LONG_BOW, 0], { dr: 1500 }), 1000 + SHOT_FLOOR_S * 1000);
  assert.ok(later.data.drawMs < 1000, 'a claimed long draw is held to the server\'s clock, so an instant shot\'s pace never earns its bonus');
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
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...signed }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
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
