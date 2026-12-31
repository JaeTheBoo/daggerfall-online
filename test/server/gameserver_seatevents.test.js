// What the game server sees a seat's character do (game-server/src/seatEvents.js), counted as the page counts it: a
// blow or a loose trains the weapon's skill and Critical Strike, a foe's attack in reach Dodging, a cast each effect's
// school, and the replayed body its jumps, runs and swims. Uses go at most once a second and all at once on a leave; a
// kill and a death go at once; a seat with no realm character counts nothing. Then the wiring: the room's step sends
// them, the shadow's replay counts them, and the rooms hand them to onEvent on this thread or from a room worker.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { openSeatEvents, tallyUse, tallySwing, tallyDodge, tallyCast, tallyMotion, sendUses, tellKill, tellDeath, seatJoined, seatLeft, USES_SEND_MS, CARRIES_MAX } from '../../game-server/src/seatEvents.js';
import { RoomShots } from '../../game-server/src/shots.js';
import { SWING_BANK } from '../../game-server/src/foes.js';
import { SWING_FLOOR_S, SWING_CREDIT_BANK, SWING_PAIR_FLOOR_S } from '../../src/net/refereeUses.js';
import { holdsPair, swingFloorOf } from '../../game-server/src/seatHands.js';
import { wearAct, wearWelcomed } from '../../game-server/src/seatWear.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { MELEE_NUM_FRAMES, SWING_FRAME_MIN } from '../../src/characters/weaponStates.js';
import { Room, RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer } from '../../game-server/src/seats.js';
import { Collider } from '../../src/player/collider.js';
import { MovementShadow } from '../../game-server/src/shadow.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { stockSheet } from '../../game-server/src/character.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { SKILLS } from '../../src/systems/skills.js';
import { EFFECT_COST_TABLE, castSchool } from '../../src/systems/spellcost.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { ownEventValid } from '../../src/net/realm/ownedFields.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { encodeFrame, readInputBatch } from '../../src/net/gsWire.js';
import { importPublicKeyB64 } from '../../src/net/identityToken.js';

const CI = `r${'c'.repeat(20)}`;
const NONCE = '0123456789abcdef';

/** A seat of a realm character on its record, whose events land in `got`. */
function seated(got = []) {
  const seat = { account: 'acct-ann', name: 'Ann', ci: CI, sheet: stockSheet(), sheetFrom: 'record', nonce: NONCE };
  openSeatEvents(seat, (ev) => got.push(ev));
  return { seat, got };
}
const usesOf = (seat) => Object.fromEntries(seat.events.uses);
const templateFor = (skill) => {
  for (let i = 0; i < 1024; i++) if (weaponSkillUsed(i) === skill) return i;
  return -1;
};

test('seat events: a seat with no realm character, or a table with no feed, counts nothing', () => {
  const none = { ci: null };
  openSeatEvents(none, () => assert.fail('nothing goes'));
  assert.equal(none.events, null);
  const unfed = { ci: CI };
  openSeatEvents(unfed, null);
  assert.equal(unfed.events, null);
  for (const s of [none, unfed, null]) {
    tallyUse(s, SKILLS.Running);
    tallySwing(s, null);
    tallyDodge(s);
    tallyCast(s, { effects: [] });
    tallyMotion(s, { isRunning: true }, 1);
    sendUses(s, 0, true);
    tellKill(s, { t: 1, entity: { level: 1 } });
    tellDeath(s);
  }
});

test('seat events: a blow or a loose trains its weapon\'s skill and Critical Strike, bare hands Hand-to-Hand, and a foe\'s attack Dodging', () => {
  const { seat } = seated();
  const bow = { templateIndex: templateFor(SKILLS.Archery) };
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  assert.ok(bow.templateIndex >= 0 && sword.templateIndex >= 0);
  // a swing each second, under the swing floor's credit
  tallySwing(seat, null, 1000);
  tallySwing(seat, sword, 2000);
  tallySwing(seat, sword, 3000);
  tallySwing(seat, bow, 4000);
  tallyDodge(seat);
  assert.deepEqual(usesOf(seat), { [SKILLS.HandToHand]: 1, [SKILLS.CriticalStrike]: 4, [SKILLS.LongBlade]: 2, [SKILLS.Archery]: 1, [SKILLS.Dodging]: 1 });
});

test('seat events: a cast trains the school of each effect the cost table knows, and nothing for one it does not', () => {
  const { seat } = seated();
  const [type, subType] = Object.keys(EFFECT_COST_TABLE)[0].split(',').map(Number);
  const known = { type, subType };
  const spell = { name: 'Test', effects: [known, known, { type: -1, subType: 0 }, { type: 999, subType: 0 }] };
  tallyCast(seat, spell);
  assert.deepEqual(usesOf(seat), { [castSchool(seat.sheet, spell, known)]: 2 });
});

test('seat events: the replayed body trains Jumping each jump, Running each quarter second and Swimming each game minute', () => {
  const { seat } = seated();
  for (let i = 0; i < 10; i++) tallyMotion(seat, { isRunning: true }, 0.1);
  tallyMotion(seat, { jumped: true }, 1 / 60);
  tallyMotion(seat, { jumped: true, isRunning: true }, 0.05);
  const swimS = 1 / CLASSIC_MINUTES_PER_SECOND;
  tallyMotion(seat, { swimming: true }, swimS * 0.6);
  tallyMotion(seat, { swimming: true }, swimS * 0.6);
  tallyMotion(seat, { isRunning: true }, 0);
  assert.deepEqual(usesOf(seat), { [SKILLS.Running]: 4, [SKILLS.Jumping]: 2, [SKILLS.Swimming]: 1 }, '1.05 s of running is four quarters');
});

test('seat events: uses go at most once a second, gathered, and at once when the seat leaves; a kill and a death go at once', () => {
  const { seat, got } = seated();
  tallyUse(seat, SKILLS.Running, 3);
  sendUses(seat, 1000);
  tallyUse(seat, SKILLS.Running, 2);
  tallyUse(seat, SKILLS.Dodging);
  sendUses(seat, 1000 + USES_SEND_MS - 1);
  assert.equal(got.length, 1, 'not again within the second');
  sendUses(seat, 1000 + USES_SEND_MS);
  sendUses(seat, 5000);
  tallyUse(seat, SKILLS.Jumping);
  sendUses(seat, 5001, true);
  tellKill(seat, { t: 7, entity: { level: 4.6 } });
  tellKill(seat, { t: -2, entity: {} });
  tellDeath(seat);
  // the stock sheet names no skill, so each is weighed at 0
  const at = (skill) => [seat.sheet.skills?.[skill] ?? 0, 0];
  assert.ok(got.filter((ev) => ev.k === 'use').every((ev) => Number.isSafeInteger(ev.m)), 'each use says when it was sent');
  assert.deepEqual(got.map(({ m: _m, ...ev }) => ev), [
    { ci: CI, k: 'use', u: { [SKILLS.Running]: 3 }, w: { [SKILLS.Running]: at(SKILLS.Running) }, n: NONCE },
    { ci: CI, k: 'use', u: { [SKILLS.Running]: 2, [SKILLS.Dodging]: 1 }, w: { [SKILLS.Running]: at(SKILLS.Running), [SKILLS.Dodging]: at(SKILLS.Dodging) }, n: NONCE },
    { ci: CI, k: 'use', u: { [SKILLS.Jumping]: 1 }, w: { [SKILLS.Jumping]: at(SKILLS.Jumping) }, n: NONCE },
    { ci: CI, k: 'kill', t: 7, l: 4 },
    { ci: CI, k: 'kill', t: 0, l: 0 },
    { ci: CI, k: 'death' },
  ]);
  assert.ok(got.every(ownEventValid), 'each one the home applies');
});

test('seat events: the room\'s step sends each seat\'s uses, and the shadow\'s replay counts a run and a jump', () => {
  const quad = (x0, z0, x1, z1, y) => [x0, y, z0, x1, y, z0, x1, y, z1, x0, y, z0, x1, y, z1, x0, y, z1];
  const collider = colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: quad(-60, -60, 60, 60, 0) }] });
  const { seat, got } = seated();
  const stats = { speed: 50, running: 30, swimming: 30 };
  seat.shadow = new MovementShadow({ level: { collider }, stats, report: () => {}, moved: (m, dt) => tallyMotion(seat, m, dt) });
  const room = new Room('dungeon:m1');
  room.players.set(seat.account, seat);
  const client = new PlayerMotor(collider, stats);
  client.spawn(0, 0, 0);
  for (let i = 0; i < 30; i++) client.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  seat.shadow.push(readInputBatch({ f: [], p: [...client.pos], anchor: true, a: client._acc }));
  let now = 0;
  room.step((now += 50));
  let jumps = 0;
  for (let b = 0; b < 40; b++) {
    const f = [];
    const j = [];
    for (let i = 0; i < 3; i++) {
      const input = { forward: 1, strafe: 0, run: true, jump: b === 20 && i === 0 };
      client.update(1 / 60, input, 0, 0);
      if (client.jumped) {
        j.push(f.length);
        jumps++;
      }
      f.push(encodeFrame(1 / 60, input, 0, 0));
    }
    seat.shadow.push(readInputBatch({ f, p: [...client.pos], j }));
    room.step((now += 50));
  }
  sendUses(seat, now, true);
  const total = (skill) => got.reduce((n, ev) => n + (ev.u?.[skill] ?? 0), 0);
  assert.ok(got.length >= 2, 'sent along the way, not only at the end');
  assert.ok(total(SKILLS.Running) >= 6 && total(SKILLS.Running) <= 8, `two seconds of running: ${total(SKILLS.Running)}`);
  assert.equal(jumps, 1);
  assert.equal(total(SKILLS.Jumping), 1);
});

test('seat events: the rooms hand each event to onEvent - on this thread, and from a room worker with its frames', async (t) => {
  assert.equal(new RoomTable().onEvent, null, 'with none, no seat counts');
  const got = [];
  const onEvent = (ev) => got.push(ev);
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle: globalThis.crypto.subtle });
  const local = await createGameServer({ port: 0, publicKey, log: () => {}, onEvent });
  t.after(() => local.close());
  assert.equal(local.rooms.onEvent, onEvent);
  const dir = mkdtempSync(join(tmpdir(), 'gs-events-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const pooled = await createGameServer({ port: 0, publicKey, workers: 1, setup: { places: dir }, log: () => {}, onEvent });
  t.after(() => pooled.close());
  const two = [{ ci: CI, k: 'death' }, { ci: CI, k: 'kill', t: 1, l: 2 }];
  pooled.pool.workers[0].emit('message', { q: [], logs: [], evs: two });
  pooled.pool.workers[0].emit('message', { q: [], logs: [] });
  assert.deepEqual(got, two, 'from a worker, in its order');
});

/** A seat of `seated()` whose log lines land in `logs`. */
function logged() {
  const s = seated();
  s.logs = [];
  Object.assign(s.seat, { roomKey: 'dungeon:m1', log: (l) => s.logs.push(l) });
  return s;
}

test('seat events: a seat earns one swing credit a SWING_FLOOR_S across all its foes, melee and bow alike, two banked; past it the blow earns none, said once', () => {
  const { seat, logs } = logged();
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  const bow = { templateIndex: templateFor(SKILLS.Archery) };
  const t0 = 60_000;
  tallySwing(seat, sword, t0);
  tallySwing(seat, bow, t0 + 1);
  tallySwing(seat, sword, t0 + 2);
  tallySwing(seat, bow, t0 + 3);
  assert.deepEqual(usesOf(seat), { [SKILLS.LongBlade]: 1, [SKILLS.Archery]: 1, [SKILLS.CriticalStrike]: 2 }, 'the bank of two, then none');
  tallySwing(seat, sword, t0 + SWING_FLOOR_S * 1000 + 4);
  assert.equal(usesOf(seat)[SKILLS.LongBlade], 2, 'a credit back each SWING_FLOOR_S');
  assert.deepEqual(logs, ['uses: Ann in dungeon:m1 earned no credit for swings past the swing floor']);
});

test("seat events: a batch names its swings that counted a use, the credits its home draws, and the next batch starts again", () => {
  const got = [];
  const { seat } = seated(got);
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  const t0 = 60_000;
  tallySwing(seat, sword, t0);
  tallySwing(seat, sword, t0 + 1);
  tallySwing(seat, sword, t0 + 2);
  tallyDodge(seat, t0 + 3);
  sendUses(seat, t0 + 4, true);
  assert.equal(got.length, 1);
  assert.equal(got[0].sw, SWING_CREDIT_BANK, 'the two the bank gave, not the third');
  assert.ok(ownEventValid(got[0]));
  tallyDodge(seat, t0 + 5);
  sendUses(seat, t0 + 6, true);
  assert.equal(got[1].sw, undefined, 'a batch with no swing names none');
});

test("seat events: a swing whose hits reach three foes in one step counts once, as the page counts it; the next step's swing counts again", () => {
  const { seat } = seated();
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  for (let foe = 0; foe < 3; foe++) tallySwing(seat, sword, 60_000);
  assert.deepEqual(usesOf(seat), { [SKILLS.LongBlade]: 1, [SKILLS.CriticalStrike]: 1 }, 'one swing, three hits');
  for (let foe = 0; foe < 3; foe++) tallySwing(seat, sword, 60_000 + SWING_FLOOR_S * 1000);
  assert.deepEqual(usesOf(seat), { [SKILLS.LongBlade]: 2, [SKILLS.CriticalStrike]: 2 });
});

test("seat events: a character's carries go on across its seats on one table - the swing bucket, the run's remainder, the spam counter and the Stealth minute - and start afresh on another table or for another character", () => {
  const table = new RoomTable({ onEvent: () => {} });
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  const seatOf = (ci = CI) => {
    const seat = { account: 'acct-ann', name: 'Ann', ci, sheet: stockSheet(), sheetFrom: 'record', nonce: NONCE };
    openSeatEvents(seat, table.onEvent, table.carries);
    return seat;
  };
  const first = seatOf();
  tallySwing(first, sword, 60_000);
  tallySwing(first, sword, 60_001);
  tallyMotion(first, { isRunning: true }, 0.2);
  first.events.tally._skillSpam = { skill: SKILLS.LongBlade, n: 7 };
  first.events.carry.stealthMin = 42;
  const again = seatOf();
  assert.equal(again.events.carry, first.events.carry, 'the same carries');
  assert.equal(again.events.tally.seat, again, 'the tally reads the new seat');
  tallySwing(again, sword, 60_002);
  assert.deepEqual(usesOf(again), {}, 'the bucket the last seat spent');
  tallyMotion(again, { isRunning: true }, 0.05);
  assert.equal(usesOf(again)[SKILLS.Running], 1, "the run's quarter second goes on");
  assert.deepEqual(again.events.tally._skillSpam, { skill: SKILLS.LongBlade, n: 7 });
  assert.equal(again.events.carry.stealthMin, 42);
  const other = seatOf(`r${'f'.repeat(20)}`);
  assert.notEqual(other.events.carry, first.events.carry, 'another character has its own');
  const elsewhere = { account: 'acct-ann', name: 'Ann', ci: CI, sheet: stockSheet(), sheetFrom: 'record', nonce: NONCE };
  openSeatEvents(elsewhere, () => {}, new RoomTable({ onEvent: () => {} }).carries);
  assert.equal(elsewhere.events.carry.stealthMin, null, 'another table starts afresh');
  tallySwing(elsewhere, sword, 60_002);
  assert.equal(usesOf(elsewhere)[SKILLS.LongBlade], 1);
});

test('seat events: a room table keeps CARRIES_MAX characters, letting go the one seated least lately', () => {
  const store = new Map();
  const seatOf = (n) => {
    const seat = { account: `acct-${n}`, name: 'Ann', ci: CI, sheet: stockSheet(), sheetFrom: 'record', nonce: NONCE };
    openSeatEvents(seat, () => {}, store);
    return seat;
  };
  const first = seatOf(0);
  for (let n = 1; n < CARRIES_MAX; n++) seatOf(n);
  assert.equal(seatOf(0).events.carry, first.events.carry, 'seated again, it is the newest');
  seatOf(CARRIES_MAX);
  assert.equal(store.size, CARRIES_MAX);
  assert.equal(store.has('acct-1\n' + CI), false, 'the least lately seated went');
  assert.equal(store.has('acct-0\n' + CI), true);
});

test("seat events: at the page's quickest swing every blow earns, as the page counts each; the floor and the bank are the page's and the foes'", () => {
  const { seat } = seated();
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  for (let i = 0; i < 40; i++) tallySwing(seat, sword, 60_000 + i * SWING_FLOOR_S * 1000);
  assert.equal(usesOf(seat)[SKILLS.LongBlade], 40);
  assert.equal(SWING_FLOOR_S, MELEE_NUM_FRAMES.StrikeDown * SWING_FRAME_MIN, 'no page swing is quicker');
  assert.equal(SWING_CREDIT_BANK, SWING_BANK, 'the bank a foe takes blows at');
});

/** A stock sheet whose hands hold `left` beside a dagger: a pair when `left` is a weapon a hand may pair. */
function handsSheet(left = createWeapon(WEAPONS.Dagger, 0, () => 0.5)) {
  const sheet = stockSheet();
  const right = createWeapon(WEAPONS.Dagger, 0, () => 0.5);
  equipItem(sheet, right, EQUIP_SLOTS.RightHand);
  if (left) equipItem(sheet, left, EQUIP_SLOTS.LeftHand);
  return { sheet, right };
}

test("seat events: a record holding a pair earns at the page's flurry, one a SWING_PAIR_FLOOR_S; one weapon at that pace earns less, and says so", () => {
  const pair = handsSheet();
  assert.equal(holdsPair(pair.sheet), true);
  assert.equal(swingFloorOf(pair.sheet), SWING_PAIR_FLOOR_S);
  assert.ok(Math.abs(swingFloorOf(pair.sheet, true) - 0.36) < 1e-9, 'at another player');
  assert.equal(swingFloorOf(handsSheet(null).sheet), SWING_FLOOR_S, 'one hand');
  assert.equal(swingFloorOf(stockSheet()), SWING_FLOOR_S);
  assert.equal(swingFloorOf(null), SWING_FLOOR_S);
  const swing = (sheet) => {
    const { seat } = logged();
    seat.sheet = sheet;
    for (let i = 0; i < 40; i++) tallySwing(seat, pair.right, 60_000 + i * SWING_PAIR_FLOOR_S * 1000);
    return seat;
  };
  const two = swing(pair.sheet);
  assert.equal(usesOf(two)[SKILLS.ShortBlade], 40, 'every blow of the flurry, as the page counts each');
  assert.equal(two.events.declined.size, 0, 'no cheat line for an honest pair');
  const one = swing(handsSheet(null).sheet);
  assert.ok(usesOf(one)[SKILLS.ShortBlade] < 40);
  assert.ok(one.events.declined.has('swings past the swing floor'));
});

test("seat events: a second weapon taken up during a visit brings the pair's pace at the next swing, and put away takes it back", () => {
  const { seat } = logged();
  const [right, left] = ['a', 'b'].map((digit) => Object.assign(createWeapon(WEAPONS.Dagger, 0, () => 0.5), { uid: digit.repeat(16) }));
  seat.sheet = Object.assign(stockSheet(), { items: [right, left], equip: undefined });
  const sheet = seat.sheet;
  wearWelcomed(seat, { clock: () => 0 });
  /** The page tells the server its hands, then swings 40 times at a pair's pace. Answers the blows that earned. */
  const swingWith = (hands, fromMs) => {
    wearAct(seat, { q: fromMs, worn: hands.map((piece) => [piece.uid, piece === right ? EQUIP_SLOTS.RightHand : EQUIP_SLOTS.LeftHand]), keep: [] });
    const before = usesOf(seat)[SKILLS.ShortBlade] ?? 0;
    for (let i = 0; i < 40; i++) tallySwing(seat, right, fromMs + i * SWING_PAIR_FLOOR_S * 1000);
    return usesOf(seat)[SKILLS.ShortBlade] - before;
  };
  assert.ok(swingWith([right], 60_000) < 40, 'one weapon is held to its own pace');
  assert.equal(swingWith([right, left], 120_000), 40, "every blow of the pair's flurry");
  assert.ok(swingWith([right], 180_000) < 40, 'one weapon again');
  assert.equal(seat.sheet, sheet, 'the one sheet all along');
});

test("seat events: a seat whose record has not stood holds its uses and sends none; once the record stands they are weighed on it, and a seat that leaves first sends none", () => {
  const { seat, got } = seated();
  seat.sheetFrom = 'claim';
  seat.sheet = stockSheet();
  const sword = { templateIndex: templateFor(SKILLS.LongBlade) };
  tallyUse(seat, SKILLS.Running, 3, true);
  tallyUse(seat, SKILLS.Running, 2, true);
  tallySwing(seat, sword, 1000);
  sendUses(seat, 10_000, true);
  assert.deepEqual(got, [], 'nothing on the stock sheet');
  seat.sheet = Object.assign(stockSheet(), { skills: new Array(35).fill(40) });
  seat.sheetFrom = 'record';
  seatJoined(seat, 20_000);
  assert.deepEqual(usesOf(seat), { [SKILLS.Running]: 5, [SKILLS.LongBlade]: 1, [SKILLS.CriticalStrike]: 1 }, 'weighed on the record, each skill summed');
  assert.deepEqual(seat.events.at.get(SKILLS.LongBlade), [40, 0], "at the record's value");
  const gone = seated().seat;
  const logs = [];
  gone.log = (l) => logs.push(l);
  gone.sheetFrom = 'claim';
  tallyUse(gone, SKILLS.Running, 3, true);
  gone.left = true;
  seatLeft(gone);
  gone.sheetFrom = 'record';
  seatJoined(gone);
  assert.deepEqual(usesOf(gone), {}, 'a seat that left weighs none');
  assert.match(logs[0], /earned no credit for uses held for a record that never stood/);
});

test('seat events: a seat out of the fight counts none and says so once', () => {
  const { seat, logs } = logged();
  let out = true;
  seat.events.out = () => out;
  tallyUse(seat, SKILLS.Running, 3);
  tallyUse(seat, SKILLS.Running, 3);
  assert.deepEqual(usesOf(seat), {});
  out = false;
  tallyUse(seat, SKILLS.Running, 3);
  assert.deepEqual(usesOf(seat), { [SKILLS.Running]: 3 });
  assert.deepEqual(logs, ['uses: Ann in dungeon:m1 earned no credit for uses out of the fight']);
});

test("seat events: a loose earns only from the bow its record holds and on a round it paid, a use a round, and an item's cast only within its condition", () => {
  const { seat, logs } = logged();
  const bow = { templateIndex: templateFor(SKILLS.Archery) };
  const credit = (strikes, paid, nowMs) => RoomShots.prototype._credit.call(null, seat, { strikes }, bow, paid, nowMs);
  credit(false, 1, 1000);
  credit(true, 0, 2000);
  credit(true, 0, 3000);
  assert.deepEqual(usesOf(seat), {});
  credit(true, 1, 4000);
  assert.deepEqual(usesOf(seat), { [SKILLS.Archery]: 1, [SKILLS.CriticalStrike]: 1 });
  credit(true, 6, 8000);
  assert.deepEqual(usesOf(seat), { [SKILLS.Archery]: 7, [SKILLS.CriticalStrike]: 7 }, "a Volley's six rounds paid count six, on its one credit");
  assert.equal(seat.events.sw, 2);
  const [type, subType] = Object.keys(EFFECT_COST_TABLE)[0].split(',').map(Number);
  const spell = { name: 'Test', effects: [{ type, subType }] };
  tallyCast(seat, spell, 5000, false);
  assert.equal(usesOf(seat)[castSchool(seat.sheet, spell, spell.effects[0])], undefined);
  tallyCast(seat, spell, 5000, true);
  assert.equal(usesOf(seat)[castSchool(seat.sheet, spell, spell.effects[0])], 1);
  assert.deepEqual(logs, [
    'uses: Ann in dungeon:m1 earned no credit for a bow its record does not hold',
    'uses: Ann in dungeon:m1 earned no credit for shots past its rounds',
    "uses: Ann in dungeon:m1 earned no credit for item casts past the piece's condition",
  ]);
});

test('seat events: each use goes with the value and mastery it was weighed at, and a change sends what was gathered first', () => {
  const { seat, got } = seated();
  seat.sheet = { ...seat.sheet, skills: new Array(35).fill(40), masteredSkills: [] };
  tallyUse(seat, SKILLS.Running, 2, false, 0);
  seat.sheet.skills[SKILLS.Running] = 41;
  tallyUse(seat, SKILLS.Running, 1, false, 10);
  seat.sheet.masteredSkills = [SKILLS.Running];
  tallyUse(seat, SKILLS.Running, 1, false, 20);
  sendUses(seat, 30, true);
  assert.deepEqual(got.map((ev) => [ev.u[SKILLS.Running], ev.w[SKILLS.Running]]), [[2, [40, 0]], [1, [41, 0]], [1, [41, 1]]]);
  assert.ok(got.every(ownEventValid));
});

test('seat events: a seat on its record tells its home it joined, once, and that it left, after its last uses', () => {
  const { seat, got } = seated();
  seat.sheetFrom = 'claim';
  seatJoined(seat);
  assert.deepEqual(got, [], 'a seat off its record plays no character');
  seat.sheetFrom = 'record';
  seatJoined(seat);
  seatJoined(seat);
  tallyUse(seat, SKILLS.Running, 2);
  sendUses(seat, 0, true);
  seatLeft(seat);
  seatLeft(seat);
  assert.deepEqual(got.map((ev) => [ev.k, ev.n]), [['join', NONCE], ['use', NONCE], ['leave', NONCE]]);
  assert.ok(got.every(ownEventValid));
});

test("seat events: a seated character's pick counts Lockpicking only where the server runs the room's foes, and seated again on the table it goes on with its carries", async () => {
  const rooms = new RoomTable({ placeOf: () => ({ collider: new Collider(() => -Infinity) }), onEvent: () => {}, log: () => {} });
  const conn = { send() {}, close() {}, open: () => true };
  const seatIn = () => seatPlayer({ rooms, conn, roomKey: 'dungeon:m123', who: { s: 'acct', n: 'Tester', rc: 1, ci: CI }, hello: { tok: 't' }, log: () => {}, clock: () => 0 });
  const seat = seatIn();
  await seat.welcomed;
  const picks = () => seat.events.held.get(SKILLS.Lockpicking)?.n ?? 0;
  seat.shadow.picked(1);
  assert.equal(picks(), 0, "a room whose foes are the pages' counts no pick");
  const room = rooms.get('dungeon:m123');
  room.foes = {};
  seat.shadow.picked(1);
  assert.equal(picks(), 1, 'a served room counts it');
  seat.unserved = true;
  seat.shadow.picked(1);
  assert.equal(picks(), 1, 'a seat seated out of the foes counts none');
  room.foes = null;
  const carry = seat.events.carry;
  rooms.leave('dungeon:m123', seat, 0);
  assert.equal(seatIn().events.carry, carry, "the table hands the character's carries to its next seat");
});
