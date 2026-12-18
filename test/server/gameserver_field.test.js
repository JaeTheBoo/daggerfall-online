// A cell of open country or a town's streets on the game server, where its reach holds all: a room with no walls
// (game-server/src/levels.js fieldLevel), bodies taken as told at the open world's pace (fieldBody.js), and led foes
// (ledFoes.js): the server holds each one's sheet, health, blows and loot, and its page moves it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsLed, readGsSwing, readGsShot, readGsCast, spellKey, GS_LED_MAX, GS_CAST_ON_MAX, GS_LOOT_NUMBER_MAX, GS_SHOT_ID_MAX, GS_SHOT_SHAFTS_MAX } from '../../src/net/gsWire.js';
import { volleyAgeMs, shotTechnique, SHOT_CLOCK_SLACK_MS } from '../../game-server/src/shots.js';
import { TECHNIQUES, techniqueMult } from '../../src/combat/technique/techniqueRoster.js';
import { scaleBlowDamage } from '../../src/combat/technique/techniqueBlow.js';
import { bowFastDamage } from '../../src/combat/bowBloom.js';
import { ARROW_FLIGHT_SPEED } from '../../src/systems/spellcast.js';
import { REACHED_WIDTH_M, THROW_WINDOW_MS } from '../../game-server/src/spells.js';
import { STONE_COUNT_FIELD } from '../../src/systems/spell/stoneEffect.js';
import { fx } from './spellRoom.mjs';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { stockSheet } from '../../game-server/src/character.js';
import { caster, castOf } from './spellRoom.mjs';
import { loadGameFiles, createLevelSource, fieldLevel } from '../../game-server/src/levels.js';
import { roomAccepted, RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame, seatLeave } from '../../game-server/src/seats.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody, FIELD_SLACK_M, fieldMps } from '../../game-server/src/fieldBody.js';
import { LED_STAND_M, LED_PACE_MPS, LED_SLACK_M, LED_REACH_M, LED_SWING_S, LED_FIGHT_MS, LED_CLOCK_REACH_M, LED_MELEE_MS, LED_CLOCK_GRACE_MS, LED_DEATH_HEARD_MS, HELD_SWING_MODES, ledSlowestMs, ledFights } from '../../game-server/src/ledFoes.js';
import { heldSwingsFromEnv } from '../../game-server/src/gameServer.js';
import { resetMeleeTimer } from '../../src/characters/enemy/enemyAttack.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { EYE_HEIGHT } from '../../src/player/motor.js';
import { GS_LINGER } from '../../src/net/gsWire.js';
import { HOLD } from './spellRoom.mjs';
import { lingerList } from '../../game-server/src/seatMagic.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const ROOT = new URL('../../', import.meta.url);
const CELL = 'world:12,27';
const RAT = 0;
const LONG_BOW = 130;
const ARROWS = 131;
const HERE = [40000, 12, 90000];

const batch = (pos, more = {}) => ({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false, ...more });
const seatAt = (pos, account = 'acct-1', level = 7) => {
  const sent = [];
  const shadow = new FieldBody({});
  shadow.push(batch(pos));
  shadow.step(0);
  return { rid: `rid-${account}`, account, name: account, level, sheet: null, shadow, send: (f) => sent.push(f), sent };
};
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, ...more });
async function room() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}

test('field: a cell is a room the server takes only where its reach holds all', { skip }, async () => {
  assert.deepEqual(['bay', 'dungeons', 'indoors', 'all'].map((reach) => roomAccepted(CELL, reach)), [false, false, false, true]);
  assert.equal(roomAccepted(CELL), false);
  assert.equal(roomAccepted('dungeon:m131233'), true);
  assert.equal(roomAccepted('town:5', 'all'), false);
  const at = (reach) => createLevelSource(ARENA2, ROOT, { reach, loaded: files })(CELL);
  assert.equal(at('indoors'), null);
  const level = at('all');
  assert.deepEqual([level.field, level.foesKey, level.dungeon.blocks.length, typeof level.bytes], [true, CELL, 0, 'function']);
});

test('gs wire: a led report lists its foes\' numbers, feet and facing, and a swing names one foe', () => {
  assert.deepEqual(readGsLed({ t: 'led', f: [[1, 10, 2, 30, 0.5]] }), [{ i: 1, p: [10, 2, 30], y: 0.5 }]);
  const row = [1, 0, 0, 0, 0];
  for (const bad of [{ f: [] }, { f: [[0, 1, 2, 3, 0]] }, { f: [[1, 1, 2, 3]] }, { f: [[1, 1, 2, Infinity, 0]] }, { f: [[1.5, 1, 2, 3, 0]] }, { f: Array(GS_LED_MAX + 1).fill(row) }, { f: 'x' }, null])
    assert.equal(readGsLed(bad), null, JSON.stringify(bad));
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3 }), { i: 3 });
  for (const bad of [{ i: 0 }, { i: -1 }, { i: 1.5 }, {}, null]) assert.equal(readGsSwing(bad), null, JSON.stringify(bad));
});

test('field: a body is where its page says, no faster than the open world\'s pace', () => {
  const body = new FieldBody({});
  assert.equal(body.anchored, false);
  assert.equal(body.unsettled, true);
  body.push({ ...batch(HERE), at: 1000 });
  body.step(1000);
  assert.deepEqual([body.anchored, body.unsettled, ...body.motor.pos, body.yaw], [true, false, ...HERE, 1.5]);
  // an honest second: a horse at a gallop
  body.push({ ...batch([HERE[0] + 30, HERE[1], HERE[2]]), at: 2000 });
  body.step(2000);
  assert.equal(body.motor.pos[0], HERE[0] + 30);
  assert.equal(body.far, 0);
  // outside a cell no journey runs: a kilometre in a second is believed only as far as the pace goes
  body.push({ ...batch([HERE[0] + 1030, HERE[1], HERE[2]]), at: 3000 });
  body.step(3000);
  assert.ok(Math.abs(body.motor.pos[0] - (HERE[0] + 30 + fieldMps(null, null) + FIELD_SLACK_M)) < 1e-6, String(body.motor.pos[0]));
  assert.equal(body.far, 1);
  // a body its page placed (a journey's end, a portal) stands where it says: its home judges landings
  body.push({ ...batch([5, 5, 5], { anchor: true, sheathed: true }), at: 3100 });
  body.step(3100);
  assert.deepEqual([...body.motor.pos, body.sheathed], [5, 5, 5, true]);
  assert.match(body.summary(), /4 batches taken as told, 1 past the pace/);
});

test('led foes: the server builds the foe a page asks for in a cell, holds its health and judges every blow on it', { skip }, async () => {
  const foes = await room();
  assert.deepEqual([foes.led, foes.key, foes.foes.length, foes.laidOut], [true, CELL, 0, true]);
  const seat = seatAt(HERE);
  const spot = [HERE[0] + 1.5, HERE[1], HERE[2]];
  const foe = await foes.askStand(seat, ask(1, spot), 1000).stood;
  assert.ok(foe && foe.led && foe.enc && foe.asked && foe.i === 1);
  assert.deepEqual([...foe.ai.feet], spot, 'on the feet its page named');
  assert.equal(foe.entity.level >= 1 && foe.entity.health === foe.entity.maxHealth, true);
  assert.deepEqual(seat.sent, [{ t: 'stood', n: 1, i: 1 }]);
  // too far from the asker's body stands nothing
  assert.equal(foes.askStand(seat, ask(2, [HERE[0] + LED_STAND_M + 1, HERE[1], HERE[2]]), 1000).refused, 'too far from the asker');
  // the room steps: a led foe has no brain here, so it stays where its page put it and swings at nobody
  const players = new Map([[seat.rid, seat]]);
  for (let t = 1050; t <= 3000; t += 50) foes.step(t, players);
  assert.deepEqual([...foe.ai.feet], spot);
  assert.equal(seat.sent.filter((f) => f.t === 'harm').length, 0);
  // it rides the frame its asker hears as an encounter, with the health the server holds
  const frame = foes.seatFrame(foes.frame(3000, true), seat);
  assert.deepEqual(frame.x.map((r) => [r.i, r.t, r.d, r.h]), [[1, RAT, 0, foe.entity.health]]);
  // a blow on it is the server's roll, whatever number the page sends
  const before = foe.entity.health;
  const landed = foes.hit(seat, { i: 1, kind: 'melee', dmg: 9999, xs: true }, 4000);
  assert.ok(landed != null && landed < 9999);
  assert.equal(foe.entity.health, Math.max(0, before - landed));
  // from out of reach the blow is refused
  const away = seatAt([HERE[0] + 60, HERE[1], HERE[2]], 'acct-2');
  assert.equal(foes.hit(away, { i: 1, kind: 'melee', dmg: 50, xs: true }, 5000), null);
  assert.equal(away.sent.at(-1).no, 1);
  // its death and its body's loot are the server's
  foe.entity.health = 0.001;
  for (let t = 6000; !foe.dead && t < 60_000; t += 1000) foes.hit(seat, { i: 1, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(foe.dead, true);
  assert.ok(foes.loot.boxes.has('enc:1'));
});

test('led foes: only its asker moves a led foe, at a foe\'s pace, and its blow is the server\'s roll on the bodies it believes', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE);
  const other = seatAt([HERE[0] + 2, HERE[1], HERE[2]], 'acct-2');
  const spot = [HERE[0] + 30, HERE[1], HERE[2]];
  const foe = await foes.askStand(seat, ask(1, spot), 1000).stood;
  // another account's report moves nothing
  assert.equal(foes.ledMoved(other, [{ i: 1, p: [...HERE], y: 0 }], 1100), 0);
  assert.deepEqual([...foe.ai.feet], spot);
  // its asker's does, and a report past a foe's pace moves it only as far as the pace goes
  assert.equal(foes.ledMoved(seat, [{ i: 1, p: [HERE[0] + 28, HERE[1], HERE[2]], y: 2 }], 1100), 1);
  assert.deepEqual([foe.ai.feet[0], foe.ai.yaw], [HERE[0] + 28, 2]);
  foes.ledMoved(seat, [{ i: 1, p: [HERE[0] + 28 - 500, HERE[1], HERE[2]], y: 2 }], 2100);
  assert.ok(Math.abs(foe.ai.feet[0] - (HERE[0] + 28 - LED_PACE_MPS - LED_SLACK_M)) < 1e-6, String(foe.ai.feet[0]));
  assert.equal(foe.ledFar, 1);
  // a swing from out of reach lands nothing: the frame says it was far
  const far = foes.swing(seat, { i: 1 }, 3000);
  assert.deepEqual([far.t, far.i, far.dmg, far.far, far.xs], ['harm', 1, 0, 1, 1]);
  // beside the seat, the blow is rolled by the server on its own sheets and the seat is told
  foe.ledAt = -Infinity;
  foes.ledMoved(seat, [{ i: 1, p: [HERE[0] + LED_REACH_M - 0.5, HERE[1], HERE[2]], y: 0 }], 4000);
  const harm = foes.swing(seat, { i: 1 }, 4000);
  assert.ok(harm && harm.t === 'harm' && harm.far === undefined && harm.dmg >= 0, JSON.stringify(harm));
  assert.equal(seat.sent.at(-1), harm);
  // no quicker than a foe swings
  assert.equal(foes.swing(seat, { i: 1 }, 4000 + (LED_SWING_S * 1000) / 2), null);
  assert.ok(foes.swing(seat, { i: 1 }, 4000 + LED_SWING_S * 1000 + 1));
  // one that stood calm and swings has turned, as its page leads it
  const calm = await foes.askStand(seat, ask(2, [HERE[0] + 1, HERE[1], HERE[2]], { passive: true }), 9000).stood;
  assert.equal(calm.ai.isHostile, false);
  assert.equal(foes.swing(seat, { i: calm.i }, 9500)?.t, 'harm');
  assert.equal(calm.ai.isHostile, true);
  assert.equal(foes.swing(seat, { i: 77 }, 9500), null);
});

test("led foes: a dead foe's row lays its body where its page laid the corpse, its asker's alone, and no farther from where it fell than its pace allows", { skip }, async () => {
  const lines = [];
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: (line) => lines.push(line) });
  await foes.stand(5);
  const seat = seatAt(HERE);
  const other = seatAt([HERE[0] + 2, HERE[1], HERE[2]], 'acct-2');
  const spot = [HERE[0] + 1, HERE[1], HERE[2]];
  const foe = await foes.askStand(seat, ask(1, spot), 1000).stood;
  foes.ledMoved(seat, [{ i: 1, p: [...spot], y: 0 }], 1000);
  foe.entity.health = 0.001;
  for (let t = 1100; !foe.dead && t < 60_000; t += 100) foes.hit(seat, { i: 1, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(foe.dead, true);
  const box = foes.loot.boxes.get('enc:1');
  /** Whether the body lies at `feet`: the same ground across, and on the floor probe a cell lifts it to. */
  const liesAt = (feet) => Math.hypot(box.holder.pos[0] - feet[0], box.holder.pos[2] - feet[2]) < 1e-6 && Math.abs(box.holder.pos[1] - feet[1]) <= 0.1 + 1e-6;
  assert.ok(liesAt(spot), `the body lies where the server last heard the foe stood: ${box.holder.pos}`);
  // another account's row lays nothing
  const ranOn = [HERE[0] + 5, HERE[1], HERE[2]];
  assert.equal(foes.ledMoved(other, [{ i: 1, p: [...ranOn], y: 0 }], foe.killedMs + 300), 0);
  assert.ok(liesAt(spot), String(box.holder.pos));
  // its asker's lays it where the page laid the corpse: the foe ran on before its page heard of the death
  assert.equal(foes.ledMoved(seat, [{ i: 1, p: [...ranOn], y: 0 }], foe.killedMs + 300), 1);
  assert.ok(liesAt(ranOn), String(box.holder.pos));
  assert.deepEqual([...foe.ai.feet], ranOn, 'and the foe lies there too');
  // a place past the foe's pace is cut to it, measured from where the foe fell and not from the last place told
  const most = (LED_PACE_MPS * (foe.killedMs - foe.ledAt + LED_DEATH_HEARD_MS)) / 1000 + LED_SLACK_M;
  foes.ledMoved(seat, [{ i: 1, p: [HERE[0] + 500, HERE[1], HERE[2]], y: 0 }], foe.killedMs + 400);
  assert.ok(Math.abs(box.holder.pos[0] - (spot[0] + most)) < 1e-6, `${box.holder.pos[0] - spot[0]} m, not ${most}`);
  assert.ok(lines.some((line) => /^led: acct-1 in world:12,27 laid the body of 1 499\.0 m from where it fell, past/.test(line)), lines.join('\n'));
  // a later word inside the pace lays it again, as a corpse that settles on the page
  assert.equal(foes.ledMoved(seat, [{ i: 1, p: [...ranOn], y: 0 }], foe.killedMs + 900), 1);
  assert.ok(liesAt(ranOn), String(box.holder.pos));
});

test('field: a seat in a cell is welcomed as led, stands where its page says, and its frames reach the room\'s led foes', { skip }, async () => {
  const lines = [];
  const rooms = new RoomTable({ placeOf: (key) => fieldLevel(files, key), log: (l) => lines.push(l) });
  const sent = [];
  const closed = [];
  let now = 1000;
  const conn = { send: (f) => sent.push(f), close: (_code, why) => closed.push(why), open: () => true };
  const seat = seatPlayer({ rooms, conn, roomKey: CELL, who: { s: 'acct', n: 'Tester' }, hello: { tok: 't' }, log: (l) => lines.push(l), clock: () => now, foes: true });
  await seat.welcomed;
  const welcome = sent.find((f) => f.t === 'welcome');
  assert.deepEqual([welcome.room, welcome.led, welcome.foes, welcome.built], [CELL, 1, true, true]);
  assert.ok(seat.shadow instanceof FieldBody);
  const room = rooms.get(CELL);
  await room.foes.ready;
  const say = (frame) => seatFrame(rooms, seat, JSON.stringify(frame));
  // its body is where its page says
  say({ t: 'in', f: [[0.05, 0.5, 0, 1, 0, 0]], p: HERE });
  room.step((now += 50));
  assert.deepEqual([...seat.shadow.motor.pos], HERE);
  // it asks for a foe two metres off, and is told its number
  say({ t: 'stand', n: 9, m: RAT, p: [HERE[0] + 2, HERE[1], HERE[2]] });
  await new Promise((r) => setTimeout(r, 300));
  assert.deepEqual(sent.find((f) => f.t === 'stood'), { t: 'stood', n: 9, i: 1 });
  const foe = room.foes.rest.get(1);
  assert.equal(foe.led, true);
  // the room's stream carries it to the seat, and a step leaves it where its page put it
  room.step((now += 50));
  room.step((now += 100));
  const stream = sent.filter((f) => f.t === 'foes').at(-1);
  assert.equal(stream.data.k, CELL);
  assert.deepEqual(stream.data.x.map((r) => r.i), [1]);
  // its page leads it a step nearer, strikes it, and says its blow came due
  say({ t: 'led', f: [[1, HERE[0] + 1.5, HERE[1], HERE[2], 3.1]] });
  assert.deepEqual([foe.ai.feet[0], foe.ai.yaw], [HERE[0] + 1.5, 3.1]);
  const before = foe.entity.health;
  say({ t: 'hit', i: 1, xs: 1, kind: 'melee', dmg: 5000 });
  const blow = sent.filter((f) => f.t === 'blow').at(-1);
  assert.ok(blow && blow.xs === 1 && blow.i === 1 && blow.d < 5000 && foe.entity.health === Math.max(0, before - blow.d), JSON.stringify(blow));
  say({ t: 'swing', i: 1 });
  const harm = sent.filter((f) => f.t === 'harm').at(-1);
  assert.ok(harm && harm.i === 1 && harm.xs === 1 && harm.far === undefined && harm.dmg >= 0, JSON.stringify(harm));
  // a malformed report closes the socket, as any malformed frame does
  say({ t: 'led', f: [[1, 2]] });
  assert.deepEqual(closed, ['bad led']);
  // a second led foe, which its page takes down by a `gone`; the first goes when the seat leaves
  await room.foes.askStand(seat, ask(10, [HERE[0] + 3, HERE[1], HERE[2]]), now).stood;
  assert.equal(room.foes.rest.size, 2);
  room.foes.ledGone(seat, { i: 2 });
  assert.deepEqual([...room.foes.rest.values()].map((f) => f.i), [1]);
  seatLeave(rooms, seat, now, (l) => lines.push(l));
  assert.ok(lines.some((l) => /batches taken as told/.test(l)), lines.join('\n'));
  assert.equal(room.foes.rest.size, 0, 'a led foe is its page to move: with its seat gone it is nobody to move');
});

test('led foes: a shaft the server flies meets a led foe where its page put it, and is rolled on the seat\'s own bow', { skip }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 7);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const foes = await room();
  const seat = seatAt(HERE);
  Object.defineProperty(seat.shadow.motor, 'eye', { get() { return [this.pos[0], this.pos[1] + 1.6, this.pos[2]]; } });
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 20;
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [bow, quiver] });
  seat.sheetFrom = 'record';
  const spot = [HERE[0], HERE[1], HERE[2] - 8];
  const foe = await foes.askStand(seat, ask(1, spot), 1000).stood;
  foes.step(1050, new Map([[seat.rid, seat]]));
  const before = foe.entity.health;
  const eye = seat.shadow.motor.eye;
  const aim = [spot[0] - eye[0], spot[1] + 0.9 - eye[1], spot[2] - eye[2]];
  const len = Math.hypot(...aim);
  const shot = readGsShot({ t: 'shot', n: 1, o: eye, d: aim.map((v) => v / len), dr: 1000, w: [LONG_BOW, 0] });
  assert.ok(foes.shots.loose(seat, shot, 2000), 'judged and flown');
  const bodies = [{ seat, feet: seat.shadow.motor.pos, height: seat.shadow.motor.height }];
  for (let k = 0; k < 200 && foes.shots.flights.size; k++) foes.shots.step(0.05, bodies);
  assert.equal(foes.shots.flights.size, 0, 'the flight ended');
  assert.match(foes.summary(seat), /1 shots flown, 1 landed, 0 refused/);
  assert.ok(foe.entity.health < before, 'the roll of the server came off the health it holds');
  assert.equal(foe.by, seat, 'it turns on the shooter');
});

test('led foes: a seat\'s touch spell on a led foe is the server\'s own roll through the save chain', { skip }, async () => {
  const foes = await room();
  const shock = foes.spells.book.get(8);
  const seat = caster(HERE, [shock]);
  seat.level = 7;
  seat.account = 'acct-mage';
  const foe = await foes.askStand(seat, ask(1, [HERE[0] + 1.5, HERE[1], HERE[2]]), 1000).stood;
  foe.entity.health = foe.entity.maxHealth = 500;
  foes.rolls = () => 0.99;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, shock, foe), 2000), { landed: 1 });
  assert.ok(foe.entity.health < 500, 'the save failed and the shock landed');
  assert.equal(foe.by, seat, 'and the foe turns on its caster');
  // out of a touch's reach nothing lands
  foes.ledMoved(seat, [{ i: 1, p: [HERE[0] + 30, HERE[1], HERE[2]], y: 0 }], 9000);
  const far = foes.spells.cast(seat, castOf(seat, shock, foe, 2), 9000);
  assert.ok(!far?.landed, JSON.stringify(far));
});

test('led foes: a cell\'s own body has an eye, so a shot from it is judged and flown, and one loosed far from it is refused', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE);
  assert.deepEqual(seat.shadow.motor.eye, [HERE[0], HERE[1] + EYE_HEIGHT, HERE[2]]);
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 20;
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [bow, quiver] });
  seat.sheetFrom = 'record';
  await foes.askStand(seat, ask(1, [HERE[0], HERE[1], HERE[2] - 8]), 1000).stood;
  foes.step(1050, new Map([[seat.rid, seat]]));
  const eye = seat.shadow.motor.eye;
  const shot = (n, o) => readGsShot({ t: 'shot', n, o, d: [0, 0, -1], dr: 1000, w: [LONG_BOW, 0] });
  assert.ok(foes.shots.loose(seat, shot(1, eye), 2000), 'judged and flown');
  assert.equal(foes.shots.loose(seat, shot(2, [eye[0] + 9, eye[1], eye[2]]), 9000), null);
  assert.match(foes.summary(seat), /1 for a loose point away from its eye/);
});

test('led foes: a held foe the server paralysed says so in its record for its rounds, and swings at nobody while it is held', { skip }, async () => {
  const foes = await room();
  const seat = caster(HERE, [HOLD]);
  seat.level = 7;
  seat.account = 'acct-mage';
  const foe = await foes.askStand(seat, ask(1, [HERE[0] + 1.5, HERE[1], HERE[2]]), 1000).stood;
  foe.entity.health = foe.entity.maxHealth = 500;
  const record = (at) => foes._record(foe, at, true);
  assert.equal(record(1500).fx, undefined, 'nothing lingers: no field');
  assert.equal(foes.swing(seat, { i: foe.i }, 1500)?.t, 'harm', 'free, it swings when its page says');
  // the seat's touch spell lands by the server's roll, and its paralysis is the server's to hold
  foes.rolls = () => 0.99;
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, HOLD, foe), 3000), { landed: 1 });
  const [code, rounds] = record(3000).fx[0];
  assert.deepEqual([code, rounds > 0, record(3000).fx.length], [GS_LINGER.paralyze, true, 1]);
  assert.equal(foes.swing(seat, { i: foe.i }, 4000), null, 'held: its page\'s swing is refused');
  assert.equal(foes._record(foe, 4000, false), null, 'the same state is not told twice');
  // the rounds run on the room's clock; the end of the hold is told, though nothing else of the foe moved
  let at = 4000;
  for (let k = 0; k < 20 && lingerList(foe.entity).length; k++) foes.spells.step((at += ROUND_MS), 0.05);
  const freed = foes._record(foe, at, false);
  assert.ok(freed && freed.fx === undefined, JSON.stringify(freed));
  assert.equal(foes.swing(seat, { i: foe.i }, at + 1000)?.t, 'harm');
  // a dead foe says nothing lingers
  foe.entity.activeEffects = [{ kind: 'paralyze', roundsRemaining: 5 }];
  foe.dead = true;
  assert.equal(record(at).fx, undefined);
});

test('led foes: a missile its page flew strikes the held foes it says it reached, by the server\'s roll: in a missile\'s flight, a blast\'s width, and one for a single target', { skip }, async () => {
  const foes = await room();
  const bolt = { name: 'Bolt', element: 4, rangeType: 2, custom: true, effects: [fx(4, 0, { durationBase: 0 })] };
  const blast = { ...bolt, name: 'Blast', rangeType: 4 };
  const touch = { ...bolt, name: 'Touch', rangeType: 1 };
  const seat = caster(HERE, [bolt, blast, touch]);
  seat.level = 7;
  seat.account = 'acct-mage';
  const at = (dx) => [HERE[0] + dx, HERE[1], HERE[2]];
  const near = await foes.askStand(seat, ask(1, at(20)), 1000).stood;
  const beside = await foes.askStand(seat, ask(2, at(23)), 1000).stood;
  const apart = await foes.askStand(seat, ask(3, at(20 + REACHED_WIDTH_M + 2)), 1000).stood;
  const away = await foes.askStand(seat, ask(4, at(240)), 1000).stood;
  for (const f of [near, beside, apart, away]) f.entity.health = f.entity.maxHealth = 500;
  foes.rolls = () => 0.99;
  const cast = (n, spell, on) => foes.spells.cast(seat, readGsCast({ t: 'cast', n, k: seat.sheet.spells.indexOf(spell), h: spellKey(spell), d: [0, 0, 1], on }), 1000 + n * 2000);
  const hurt = () => [near, beside, apart, away].map((f) => f.entity.health < 500);
  // a blast: the first and the one beside it; not the one a blast's width away, nor one past a missile's flight
  assert.deepEqual(cast(1, blast, [near.i, beside.i, apart.i, away.i]), { landed: 2 });
  assert.deepEqual(hurt(), [true, true, false, false]);
  assert.equal(seat.sent.filter((f) => f.t === 'blow' && f.sp != null).length, 2, 'each strike is told to its caster');
  // a single target strikes the first named and no more
  for (const f of [near, beside]) f.entity.health = 500;
  assert.deepEqual(cast(2, bolt, [beside.i, near.i]), { landed: 1 });
  assert.deepEqual(hurt(), [false, true, false, false]);
  // a number that is no held foe, a dead one, and a spell that is no missile strike nothing
  beside.entity.health = 500;
  near.dead = true;
  assert.deepEqual(cast(3, blast, [near.i, 999]), { landed: 0 });
  assert.deepEqual(cast(4, touch, [beside.i]), { landed: 0 });
  assert.deepEqual(cast(5, blast, [away.i]), { landed: 0 }, 'a foe past a missile\'s whole flight, though it is the only one named');
  assert.deepEqual(hurt(), [false, false, false, false]);
  // the wire: a list of 1 to GS_CAST_ON_MAX held foes, each once, and never with a mate, an item or a touch elsewhere
  const frame = { t: 'cast', n: 1, k: 0, h: 7, d: [0, 0, 1] };
  assert.deepEqual([readGsCast(frame).on, readGsCast({ ...frame, on: [3, 1] }).on], [undefined, [3, 1]]);
  for (const bad of [[], [1, 1], [-1], [1.5], Array.from({ length: GS_CAST_ON_MAX + 1 }, (_, k) => k), 'x', [GS_LOOT_NUMBER_MAX + 1]]) assert.equal(readGsCast({ ...frame, on: bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsCast({ ...frame, on: [GS_LOOT_NUMBER_MAX] }).on, [GS_LOOT_NUMBER_MAX], 'the last number a room gives a foe');
  assert.deepEqual([readGsCast({ ...frame, on: [1], o: 1 }), readGsCast({ ...frame, on: [1], a: 'relay0001' })], [null, null]);
});

test("led foes: a Stone's Throw its page flew is paid as it leaves, and each stone strikes the held foe it names, by the server's roll, no more often than it threw", { skip }, async () => {
  const foes = await room();
  const stones = { name: 'Stones', element: 4, rangeType: 2, custom: true, effects: [fx(47, 255, { durationBase: 0, [STONE_COUNT_FIELD]: 3 })] };
  const seat = caster(HERE, [stones]);
  seat.level = 7;
  seat.account = 'acct-mage';
  const near = await foes.askStand(seat, ask(1, [HERE[0] + 20, HERE[1], HERE[2]]), 1000).stood;
  const away = await foes.askStand(seat, ask(2, [HERE[0] + 240, HERE[1], HERE[2]]), 1000).stood;
  for (const f of [near, away]) f.entity.health = f.entity.maxHealth = 5000;
  foes.rolls = () => 0.99;
  const cast = (n, at) => foes.spells.cast(seat, readGsCast({ t: 'cast', n, k: 0, h: spellKey(stones), d: [0, 0, 1] }), at);
  const stone = (n, f, at) => foes.spells.stone(seat, { n, i: f.i }, at);
  assert.deepEqual(cast(1, 3000), { flew: false }, 'its page flies it');
  assert.equal(near.entity.health, 5000, 'nothing is struck as it leaves');
  assert.deepEqual(stone(1, away, 3500), { landed: 0 }, "a foe past a missile's whole flight");
  for (let k = 0; k < 3; k++) assert.deepEqual(stone(1, near, 3600 + k * 150), { landed: 1 }, `stone ${k + 1}`);
  assert.ok(near.entity.health < 5000);
  assert.deepEqual(stone(1, near, 4200), { landed: 0 }, 'three stones, three strikes');
  assert.deepEqual(stone(9, near, 4200), { landed: 0 }, 'a throw it never made');
  assert.deepEqual(cast(2, 6000), { flew: false });
  assert.deepEqual(stone(2, near, 6000 + THROW_WINDOW_MS + 1), { landed: 0 }, 'a stone told too late');
});

/** A cell whose held foes' swings are under the clock, a seat in it, and one held foe at `dx` metres from the seat. */
async function clocked(mode = 'server', dx = 1.5) {
  const lines = [];
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: (line) => lines.push(line), heldSwings: mode });
  await foes.stand(5);
  const seat = seatAt(HERE);
  const players = new Map([[seat.rid, seat]]);
  const foe = await foes.askStand(seat, ask(1, [HERE[0] + dx, HERE[1], HERE[2]]), 1000).stood;
  foe.entity.health = foe.entity.maxHealth = 5000;
  // whole milliseconds, so a tick a millisecond short of the wait is short of it and the next is not
  const wait = Math.ceil(ledSlowestMs(seat) + LED_CLOCK_GRACE_MS);
  return { foes, lines, seat, players, foe, wait, tick: (at) => foes.step(at, players), harms: (s = seat) => s.sent.filter((f) => f.t === 'harm'), strike: (at, f = foe, s = seat) => foes._land(f, s, 1, at, { kind: 'spell' }) };
}

/** The clock's lines, each cut before its finding: what it did, at whom, and how many so far. @param {string[]} lines */
const clockSaid = (lines) => lines.filter((l) => /did not ask/.test(l)).map((l) => l.slice(0, l.indexOf('): ') + 1));

test('held swings: the setting is page unless it says log or server; the slowest timer is the client\'s own for the seat', { skip }, async () => {
  assert.deepEqual([...HELD_SWING_MODES], ['page', 'log', 'server']);
  assert.deepEqual([heldSwingsFromEnv(undefined), heldSwingsFromEnv(''), heldSwingsFromEnv('log'), heldSwingsFromEnv('server')], ['page', 'page', 'log', 'server']);
  assert.throws(() => heldSwingsFromEnv('on'), /GS_HELD_SWINGS must be one of page, log, server/);
  assert.equal(Math.round(ledSlowestMs({ level: 7, sheet: { reflexes: 3 } })), Math.round(resetMeleeTimer(7, 3, 1 - 1e-9) * 1000));
  assert.equal(Math.round(ledSlowestMs({})), Math.round(resetMeleeTimer(10, 2, 1 - 1e-9) * 1000));
  // a room as it was: a foe in a fight and in reach, whose page asks nothing, is never swung
  const C = await clocked('page');
  C.strike(10_000);
  C.tick(10_000);
  C.tick(10_000 + C.wait);
  assert.deepEqual([C.harms().length, C.lines.filter((l) => /did not ask/.test(l))], [0, []]);
});

test('held swings: a foe in a fight with a seat and in reach, whose page asks for no swing, swings by the server\'s word after its slowest timer and the grace', { skip }, async () => {
  const C = await clocked();
  // beside the seat and in no fight: it has not noticed the seat, and is never swung
  C.tick(2000);
  C.tick(2000 + 3 * C.wait);
  assert.equal(C.harms().length, 0);
  // struck: in a fight. Not a tick before the wait, then one blow, told to the seat and logged once
  C.strike(10_000);
  assert.equal(ledFights(C.foe, 10_000), C.seat);
  C.tick(10_000);
  C.tick(10_000 + C.wait - 1);
  assert.equal(C.harms().length, 0);
  C.tick(10_000 + C.wait);
  assert.deepEqual([C.harms().length, C.harms()[0].i, C.harms()[0].far], [1, C.foe.i, undefined]);
  assert.deepEqual(clockSaid(C.lines), [`foes: acct-1 in ${C.foes.key} took a held foe's blow its page did not ask for (1 so far)`]);
  // the next, a whole wait on; and the fight ends LED_FIGHT_MS after the seat's last blow, whatever the server swung
  C.tick(10_000 + 2 * C.wait - 1);
  assert.equal(C.harms().length, 1);
  C.tick(10_000 + 2 * C.wait);
  assert.equal(C.harms().length, 2);
  assert.ok(10_000 + 3 * C.wait > 10_000 + LED_FIGHT_MS, 'the third would come after the fight is over');
  C.tick(10_000 + 3 * C.wait);
  assert.deepEqual([C.harms().length, ledFights(C.foe, 10_000 + 3 * C.wait)], [2, null]);
  // a new fight waits a whole wait from its own start, not from the last one's
  C.strike(30_000);
  C.tick(30_000);
  C.tick(30_001);
  assert.equal(C.harms().length, 2);
  C.tick(45_000);
  // a page that asks in time: the asked blow lands, and the clock waits a whole wait from it
  C.strike(50_000);
  C.tick(50_000);
  assert.equal(C.foes.swing(C.seat, { i: C.foe.i }, 52_000)?.t, 'harm');
  C.tick(50_000 + C.wait);
  C.tick(52_000 + C.wait - 1);
  assert.equal(C.harms().length, 3, 'only the asked one');
  C.tick(52_000 + C.wait);
  assert.equal(C.harms().length, 4);
});

test('held swings: the clock leaves a foe alone that waits its turn, is busy with another seat, casts, is calm, is held, stands off, or whose seat is out', { skip }, async () => {
  // a second foe beside the seat, in the same fight: while the first swings at the seat, the second waits its turn
  const C = await clocked();
  const second = await C.foes.askStand(C.seat, ask(2, [HERE[0] - 1.5, HERE[1], HERE[2]]), 1000).stood;
  second.entity.health = second.entity.maxHealth = 5000;
  C.strike(10_000);
  C.strike(10_000, second);
  let at = 10_000;
  for (; at < 10_000 + 3 * C.wait; at += 2000) {
    C.strike(at);
    C.strike(at, second);
    C.foes.swing(C.seat, { i: C.foe.i }, at);
    C.tick(at);
  }
  assert.equal(C.lines.filter((l) => /did not ask/.test(l)).length, 0, 'one foe swinging at the seat is a fight fought');
  // a foe its page swings at another seat is busy: the seat that struck it is not swung at
  const B = await clocked();
  const other = seatAt([HERE[0] + 3, HERE[1], HERE[2]], 'acct-2');
  B.players.set(other.rid, other);
  B.strike(10_000);
  for (at = 10_000; at < 10_000 + 3 * B.wait; at += 2000) {
    B.strike(at);
    B.foes.swing(other, { i: B.foe.i }, at);
    B.tick(at);
  }
  assert.equal(B.harms().length, 0);
  // each of these, alone, keeps the clock off a foe in a fight and in reach
  const quiet = async (set, dx = 1.5) => {
    const Q = await clocked('server', dx);
    Q.strike(10_000);
    set(Q);
    Q.tick(10_000);
    Q.tick(10_000 + Q.wait);
    Q.tick(10_000 + 2 * Q.wait);
    return Q.harms().length;
  };
  assert.equal(await quiet(() => {}), 2, 'the plain case swings');
  assert.equal(await quiet((Q) => (Q.foe.caster = true)), 0, 'a foe that casts');
  assert.equal(await quiet((Q) => (Q.foe.ai.isHostile = false)), 0, 'a calm foe');
  assert.equal(await quiet((Q) => (Q.foe.entity.activeEffects = [{ kind: 'paralyze', roundsRemaining: 99 }])), 0, 'a foe the server holds paralysed');
  assert.equal(await quiet((Q) => (Q.seat.left = true)), 0, 'a seat that left');
  assert.equal(await quiet((Q) => (Q.foes.vitals.out = () => true)), 0, 'a seat out of the fight');
  assert.equal(await quiet(() => {}, LED_CLOCK_REACH_M + 0.5), 0, 'a foe its page reports standing off, struck from afar');
  assert.equal(await quiet(() => {}, LED_CLOCK_REACH_M - 0.1), 2, 'and one just inside the clock\'s reach');
});

test('held swings: a seat whose own blade keeps reaching a foe is in reach of it wherever its page reports the foe; and log mode swings nothing', { skip }, async () => {
  // reported 3.5 m off, inside the server's reach for the seat's blade but outside the clock's: the blade is the proof
  const C = await clocked('server', 3.5);
  const blade = (at) => {
    C.foe.by = C.seat;
    C.foe.byMs = at;
    C.foe.ledMeleeMs = at;
  };
  for (let at = 10_000; at <= 10_000 + C.wait; at += LED_MELEE_MS - 500) {
    blade(at);
    C.tick(at);
  }
  C.tick(10_000 + C.wait);
  assert.deepEqual([C.harms().length, C.harms()[0].far], [1, undefined], 'the blow reaches, as the blade did');
  // the blade's word lasts LED_MELEE_MS: one blow long ago proves nothing now
  const D = await clocked('server', 3.5);
  D.foe.by = D.seat;
  D.foe.byMs = 10_000;
  D.foe.ledMeleeMs = 10_000;
  D.tick(10_000);
  D.tick(10_000 + LED_MELEE_MS + 1);
  D.foe.byMs = 10_000 + D.wait;
  D.tick(10_000 + D.wait);
  D.tick(10_000 + 2 * D.wait);
  assert.equal(D.harms().length, 0);
  // a foe its page swung at the seat once is in a fight with it, though the seat never struck it
  const A = await clocked();
  assert.equal(A.foes.swing(A.seat, { i: A.foe.i }, 10_000)?.t, 'harm');
  A.tick(10_000);
  A.tick(10_000 + A.wait);
  assert.equal(A.harms().length, 2, 'the asked one, then the clock\'s');
  // the seat's own melee on a led foe is what sets the mark: the server's check of its reach
  const E = await clocked('server', 1.5);
  E.seat.sheet = stockSheet();
  E.foes.hit(E.seat, { i: E.foe.i, xs: true, kind: 'melee', dmg: 0, q: 1 }, 20_000);
  assert.equal(E.foe.ledMeleeMs, 20_000);
  // log mode: the same wait, counted and logged, and nothing swung
  const L = await clocked('log');
  L.strike(10_000);
  L.tick(10_000);
  L.tick(10_000 + L.wait);
  L.tick(10_000 + 2 * L.wait);
  assert.equal(L.harms().length, 0);
  assert.deepEqual(clockSaid(L.lines), [`foes: acct-1 in ${L.foes.key} would have taken a held foe's blow its page did not ask for (1 so far)`]);
  assert.equal(L.foes.ledUnasked.get(L.seat).count, 2);
});

test('held swings: the clock names what last held the fight, logs what the server knew of the foe, and counts each cause on the leave line', { skip }, async () => {
  const waitSaid = (Q) => `${((ledSlowestMs(Q.seat) + LED_CLOCK_GRACE_MS) / 1000).toFixed(1)} s`;
  const report = (Q, at) => Q.foes.ledMoved(Q.seat, [{ i: Q.foe.i, p: [...Q.foe.ai.feet], y: 0 }], at);
  // a page that never reported its foe is a silent page, whatever struck the foe: the whole line
  const S = await clocked('log');
  S.strike(10_000);
  S.tick(10_000);
  S.tick(10_000 + S.wait);
  assert.deepEqual(S.lines.filter((l) => /did not ask/.test(l)), [
    `foes: acct-1 in ${S.foes.key} would have taken a held foe's blow its page did not ask for (1 so far): with its page never reporting it; led foe ${S.foe.i}, Rat (held), 1.5 m off; never reported; no swing since it stood against a wait of ${waitSaid(S)}; nothing on it`,
  ]);
  // a page that reports its foe to the last: the cause is the later of the seat's last blow and the page's last swing,
  // a blow named as the balance log names it
  const finding = async (begin) => {
    const Q = await clocked('log');
    report(Q, 10_000);
    begin(Q, 10_000);
    Q.tick(10_000);
    report(Q, 10_000 + Q.wait);
    Q.tick(10_000 + Q.wait);
    const line = Q.lines.find((l) => /did not ask/.test(l)) ?? '';
    return { Q, finding: line.slice(line.indexOf('): ') + 3) };
  };
  const spell = await finding((Q, at) => Q.strike(at));
  assert.match(spell.finding, /^after its spell \d+\.\d s ago; led foe \d+, Rat \(held\), 1\.5 m off; reported 0\.0 s ago, still; no swing since it stood/);
  const waited = `${(spell.Q.wait / 1000).toFixed(1)} s`;
  const ago = `${waited} ago`;
  const said = async (begin) => (await finding(begin)).finding.split(';')[0];
  assert.equal(await said((Q, at) => Q.foes._land(Q.foe, Q.seat, 1, at, { kind: 'melee', weapon: null }, { companion: RAT })), `after a companion's blow (Rat) ${ago}`);
  assert.equal(await said((Q, at) => Q.foes._land(Q.foe, Q.seat, 1, at, { kind: 'spell' }, { power: 'Open Hand' })), `after a power (Open Hand) ${ago}`);
  assert.equal(await said((Q, at) => Q.foes._land(Q.foe, Q.seat, 1, at, { kind: 'melee', weapon: null })), `after its melee (Hand-to-Hand) ${ago}`);
  assert.equal(await said((Q, at) => Q.foes._land(Q.foe, Q.seat, 1, at, { kind: 'spell' }, { told: 'own' })), `after a number its page told (spell) ${ago}`);
  assert.equal(await said((Q, at) => Q.foes.swing(Q.seat, { i: Q.foe.i }, at)), `after its page's swing ${ago}`);
  // a page that reported and then went quiet, and what the server holds on the foe
  const quiet = await clocked('log');
  report(quiet, 10_000);
  quiet.strike(10_000);
  quiet.foe.entity.activeEffects = [{ kind: 'continuousDamage', roundsRemaining: 99 }];
  quiet.tick(10_000);
  quiet.tick(10_000 + quiet.wait);
  assert.match(quiet.lines.find((l) => /did not ask/.test(l)), new RegExp(`with its page silent for ${waited}; .*; reported ${ago}, still; .*; on it: continuousDamage$`));
  // the leave line counts every blow the clock found by its cause, the most first, though it logs only the first.
  // A companion's blow after each keeps the fight on, and is what held it for the next
  const T = await clocked('log');
  report(T, 10_000);
  T.strike(10_000);
  T.tick(10_000);
  const first = 10_000 + T.wait;
  for (const at of [first, first + T.wait, first + 2 * T.wait]) {
    report(T, at);
    T.tick(at);
    T.foes._land(T.foe, T.seat, 1, at + 1, { kind: 'melee', weapon: null }, { companion: RAT });
  }
  assert.equal(T.lines.filter((l) => /did not ask/.test(l)).length, 1);
  assert.match(T.foes.summary(T.seat), /, 3 held-foe blows the clock would have swung \(2 after a companion's blow, 1 after its spell\)/);
  // a seat the clock found nothing for says nothing of it; under server the clock swung them
  const none = await clocked('log');
  assert.doesNotMatch(none.foes.summary(none.seat), /held-foe blows/);
  const swung = await clocked('server');
  swung.strike(10_000);
  swung.tick(10_000);
  swung.tick(10_000 + swung.wait);
  assert.match(swung.foes.summary(swung.seat), /, 1 held-foe blows the clock swung \(1 with its page silent\)/);
});

test('led foes: a shaft its page flew is rolled by the server on the held foe the page says it met: no flight, no eye, one blow on the seat\'s own bow', { skip }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 7);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const foes = await room();
  const seat = seatAt(HERE);
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 20;
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [bow, quiver] });
  seat.sheetFrom = 'record';
  const near = await foes.askStand(seat, ask(1, [HERE[0], HERE[1], HERE[2] - 30]), 1000).stood;
  const away = await foes.askStand(seat, ask(2, [HERE[0], HERE[1], HERE[2] - 240]), 1000).stood;
  for (const f of [near, away]) f.entity.health = f.entity.maxHealth = 500;
  foes.step(1050, new Map([[seat.rid, seat]]));
  // the frame's point is where the shaft ended, far from the seat's eye: it is not judged for a shaft that met a foe
  const met = (n, on, more = {}) => readGsShot({ t: 'shot', n, o: [HERE[0], HERE[1] + 1, HERE[2] - 30], d: [0, 0, -1], dr: 1000, w: [LONG_BOW, 0], on, ...more });
  assert.equal(foes.shots.loose(seat, met(1, near.i), 2000), true);
  assert.deepEqual([foes.shots.flights.size, near.entity.health < 500, near.by], [0, true, seat], 'struck at once, with no flight of the server\'s');
  const blow = seat.sent.filter((f) => f.t === 'blow').at(-1);
  assert.deepEqual([blow.i, blow.xs, blow.sh, blow.d > 0], [near.i, 1, 1, true], 'the verdict names the shot');
  assert.match(foes.summary(seat), /1 shots flown, 1 landed, 0 refused/);
  // a foe past a shaft's whole flight and a number no held foe has: refused, and nothing spent
  near.entity.health = 500;
  assert.equal(foes.shots.loose(seat, met(2, away.i), 4000), true, 'within 270 m');
  away.ai.feet[2] = HERE[2] - 280;
  assert.equal(foes.shots.loose(seat, met(3, away.i), 6000), null, 'past it');
  assert.equal(foes.shots.loose(seat, met(4, 999), 8000), null);
  const spent = () => foes.shots.seats.values().next().value.spent;
  assert.deepEqual([spent(), seat.sent.filter((f) => f.t === 'blow').length], [2, 2], 'a refused shot spends no round and has no verdict');
  // a foe that died while the shaft flew is a body the room still holds: an answered miss, its round spent, no refusal
  near.dead = true;
  near.entity.health = 0;
  const logged = foes.log;
  assert.equal(foes.shots.loose(seat, met(5, near.i), 10_000), true);
  assert.deepEqual(seat.sent.at(-1), { t: 'blow', i: near.i, xs: 1, d: 0, sh: 5 }, 'the verdict of a miss, naming the shot');
  assert.deepEqual([spent(), near.entity.health, foes.log], [3, 0, logged], 'the round is spent, and nothing is rolled on the body');
  assert.match(foes.summary(seat), /3 shots flown, 2 landed, 2 refused \(2 for a shaft that met no held foe\)/);
  // a body past a shaft's flight met no shaft, and a body the room has let go is no held foe
  near.ai.feet[2] = HERE[2] - 280;
  assert.equal(foes.shots.loose(seat, met(6, near.i), 12_000), null);
  foes.ledGone(seat, { i: near.i });
  assert.equal(foes.shots.loose(seat, met(7, near.i), 14_000), null);
  assert.match(foes.summary(seat), /3 shots flown, 2 landed, 4 refused \(4 for a shaft that met no held foe\)/);
  // the wire: a held foe's number, never with a Volley's fall
  assert.deepEqual([met(1, 7).on, met(1, undefined).on], [7, undefined]);
  for (const bad of [-1, 1.5, GS_LOOT_NUMBER_MAX + 1, 'x']) assert.equal(met(1, bad), null, String(bad));
  assert.equal(met(1, GS_LOOT_NUMBER_MAX).on, GS_LOOT_NUMBER_MAX, 'the last number a room gives a foe');
  assert.equal(met(1, 7, { tc: { i: 'volley', c: [0, 0, 0], n: 3, r: 0, m: 0 } }), null);
  assert.equal(met(1, 7, { tc: { i: 'piercing' } }).on, 7, 'a technique of one shaft may name the foe it met');
});

test('led foes: each shaft of a Volley its page flew is the server’s roll on the held foe it met: the Volley judged and paid for once, each place once, its cooldown from the loose', { skip }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 7);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const foes = await room();
  const seat = seatAt(HERE);
  const lined = (id) => Object.assign(createWeapon(LONG_BOW, 0, () => 0.5), { affixes: [{ id: 'technique', param: id, value: 20 }] });
  const bow = lined('volley');
  const quiver = createWeapon(ARROWS, 0, () => 0.5);
  quiver.stackCount = 40;
  seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [bow, quiver] });
  seat.sheetFrom = 'record';
  const one = await foes.askStand(seat, ask(1, [HERE[0], HERE[1], HERE[2] - 20]), 1000).stood;
  const two = await foes.askStand(seat, ask(2, [HERE[0] + 2, HERE[1], HERE[2] - 20]), 1000).stood;
  for (const f of [one, two]) f.entity.health = f.entity.maxHealth = 5000;
  foes.step(1050, new Map([[seat.rid, seat]]));
  const rule = TECHNIQUES.volley;
  const plain = { t: 'shot', n: 1, o: [HERE[0], HERE[1] + 1, HERE[2] - 20], d: [0, -1, 0], dr: 0, w: [LONG_BOW, 0] };
  const shaft = (n, on, part = {}) => readGsShot({ ...plain, n, on, tc: { i: 'volley', v: 1, k: 0, n: 6, m: 0, ...part } });
  const state = () => foes.shots.seats.values().next().value;
  const blows = () => seat.sent.filter((f) => f.t === 'blow');
  const weighed = bowFastDamage({ weapon: bow }, scaleBlowDamage(7, techniqueMult(rule.base, 20)));
  // the first shaft told opens the Volley: all six rounds are spent, and the shaft is rolled, weighed by the Volley
  assert.equal(foes.shots.loose(seat, shaft(1, one.i, { k: 2 }), 10_000), true);
  assert.deepEqual([state().spent, foes.shots.flights.size, blows().length], [6, 0, 1], 'no flight of the server’s');
  assert.deepEqual(blows()[0], { t: 'blow', i: one.i, xs: 1, d: weighed, sh: 1 });
  // the others are only rolled: inside the cooldown, past the bank of two, and nothing more is spent
  assert.equal(foes.shots.loose(seat, shaft(2, two.i, { k: 3 }), 10_100), true);
  assert.equal(foes.shots.loose(seat, shaft(3, one.i, { k: 0 }), 10_150), true);
  assert.equal(foes.shots.loose(seat, shaft(4, one.i, { k: 5 }), 10_200), true);
  assert.deepEqual([state().spent, blows().map((b) => [b.i, b.sh, b.d])], [6, [[one.i, 1, weighed], [two.i, 2, weighed], [one.i, 3, weighed], [one.i, 4, weighed]]]);
  // a place told before, and a place past the count the Volley opened with: refused, nothing rolled
  assert.equal(foes.shots.loose(seat, shaft(5, one.i, { k: 3 }), 10_250), null);
  assert.equal(foes.shots.loose(seat, shaft(6, one.i, { k: 7, n: 12 }), 10_300), null);
  assert.equal(blows().length, 4);
  // a foe that died while the shaft fell is a body: an answered miss, and its place is told
  two.dead = true;
  assert.equal(foes.shots.loose(seat, shaft(7, two.i, { k: 1 }), 10_350), true);
  assert.deepEqual(seat.sent.at(-1), { t: 'blow', i: two.i, xs: 1, d: 0, sh: 7 });
  two.dead = false;
  assert.equal(foes.shots.loose(seat, shaft(8, two.i, { k: 1 }), 10_400), null, 'once');
  assert.match(foes.summary(seat), /5 shots flown, 4 landed, 3 refused \(3 for a shaft its volley does not hold\)/);
  // the cooldown runs from the loose, which was the first told shaft's turn and fall before it met its foe
  const age = (place) => (rule.delay + (rule.spread * place) / 5 + rule.height / ARROW_FLIGHT_SPEED) * 1000;
  assert.deepEqual([volleyAgeMs(rule, { place: 2, shafts: 6 }), volleyAgeMs(rule, { place: 0, shafts: 1 })], [age(2), age(0)]);
  const ready = 10_000 - age(2) + rule.cooldown * 1000 - SHOT_CLOCK_SLACK_MS;
  assert.equal(foes.shots.loose(seat, shaft(9, one.i, { v: 2, k: 4 }), ready - 1), null, 'another Volley inside it');
  assert.match(foes.summary(seat), /1 for a technique before its cooldown/);
  assert.deepEqual([state().spent, blows().length], [6, 5]);
  assert.equal(foes.shots.loose(seat, shaft(10, one.i, { v: 2, k: 4 }), ready), true, 'and at its end');
  assert.deepEqual([state().spent, blows().at(-1).sh], [12, 10]);
  assert.equal(foes.shots.loose(seat, shaft(11, one.i, { v: 2, k: 2 }), ready + 50), true, 'place 2 of the new Volley is not the old one’s');
  // a page that starts again numbers its Volleys from one: the same number past the cooldown is a new Volley
  const next = ready - age(4) + rule.cooldown * 1000 - SHOT_CLOCK_SLACK_MS;
  assert.equal(foes.shots.loose(seat, shaft(12, one.i, { v: 2, k: 4 }), next), true);
  assert.equal(state().spent, 18);
  // more shafts than the technique looses, and a bow that carries no such technique: no Volley opens
  const later = next + rule.cooldown * 1000;
  assert.equal(foes.shots.loose(seat, shaft(13, one.i, { v: 3, n: 7 }), later), null);
  assert.match(foes.summary(seat), /1 for more shafts than its technique looses/);
  assert.equal(shotTechnique(seat, bow, { id: 'volley', shafts: 6, conjured: 0, volley: 3, place: 0 }).rule, rule);
  assert.equal(shotTechnique(seat, lined('pierce'), { id: 'pierce', shafts: 1, conjured: 0, volley: 3, place: 0 }), null, 'a Piercing Shot is no Volley');
  assert.equal(state().spent, 18);
  // the wire: the Volley's number, its count and conjured bits, the shaft's place, and always the foe it met
  assert.deepEqual(shaft(1, 7, { m: 5 }).technique, { id: 'volley', shafts: 6, conjured: 5, volley: 1, place: 0 });
  assert.deepEqual([shaft(1, 7, { v: GS_SHOT_ID_MAX, k: 5 }).technique.volley, shaft(1, 7, { n: GS_SHOT_SHAFTS_MAX, k: GS_SHOT_SHAFTS_MAX - 1 }).technique.place], [GS_SHOT_ID_MAX, GS_SHOT_SHAFTS_MAX - 1]);
  for (const bad of [{ k: 6 }, { k: -1 }, { k: 1.5 }, { k: undefined }, { v: 0 }, { v: 1.5 }, { v: GS_SHOT_ID_MAX + 1 }, { n: 0 }, { n: GS_SHOT_SHAFTS_MAX + 1 }, { n: undefined }, { m: 64 }, { m: -1 }, { r: 0.5 }])
    assert.equal(shaft(1, 7, bad), null, JSON.stringify(bad));
  assert.equal(shaft(1, undefined), null, 'never without the foe it met');
  // the two older forms carry neither a Volley's number nor a place
  const disc = { i: 'volley', c: [0, 0, 0], n: 3, r: 0, m: 0 };
  assert.deepEqual([readGsShot({ ...plain, tc: disc }).technique.shafts, readGsShot({ ...plain, tc: { i: 'pierce' } }).technique], [3, { id: 'pierce' }]);
  for (const bad of [{ ...disc, k: 0 }, { ...disc, v: 1 }, { i: 'pierce', k: 0 }]) assert.equal(readGsShot({ ...plain, tc: bad }), null, JSON.stringify(bad));
});
