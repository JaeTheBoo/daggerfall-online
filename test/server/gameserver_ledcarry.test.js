// A seat's led foes and their bodies carried to the next room its character stands in (game-server/src/ledCarry.js,
// restEncounters.js stand). A cell of the open world is a room of its own, so a walk over a cell's edge is a leave
// and a join: the foe at the player's heels keeps the health it had, and the body behind keeps its list.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, dungeonLevel, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { ASKED_STANDING_MAX, LED_ASKED_PER_WINDOW } from '../../game-server/src/restEncounters.js';
import { parkLed, bodyStays, takeCarried, putCarried, LED_CARRY_MAX, LED_CARRY_MS, LED_UNHEARD_MS } from '../../game-server/src/ledCarry.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { MOBILE_TEAMS } from '../../src/characters/enemy/enemyTargets.js';
import { claimOf, take, pieceOf } from './gsLootSeats.mjs';
import { ROT } from './spellRoom.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const CEMETERY = 'dungeon:m131233';
const CELL = 'world:12,27';
/** A cell of Tamriel past the Bay's own thousand pixels. */
const FAR_CELL = 'world:150,27';
/** Where a cell's seats and foes stand in these tests: a cell has no walls, so any spot of it is ground. */
const HERE = [10000, -3, 21800];
const RAT = 0;
const BAT = 3;
const ORC = 7;
/** A crew hand's kind, which fights at its player's side. */
const WARRIOR = 144;
const WALL = 1_700_000_000_000;

// ---- the carries themselves, on a room of plain data ----
const carrier = (account = 'acct-1') => ({ account, events: { carry: { foes: null } } });
const ledFoe = (n, more = {}) => ({ led: true, asker: 'acct-1', askN: n, i: n + 100, rec: { mobileType: RAT }, builtLevel: 5, dead: false, entity: { health: 7, maxHealth: 20 }, ai: { feet: [1, 2, 3], yaw: 0.5 }, ...more });
const plainRoom = (list, boxes = {}) => ({ rest: { byId: new Map(list.map((f) => [f.i, f])) }, loot: { carryOut: (canon) => boxes[canon] ?? null, boxes: new Map(Object.entries(boxes)) } });

test('led carry: a leaving seat carries the foes it asked for that stand, and its bodies but one another seat fought for and still stands by', () => {
  const body = ledFoe(2, { dead: true });
  const fought = ledFoe(7, { dead: true });
  const quest = ledFoe(8, { dead: true });
  const list = [ledFoe(1), body, ledFoe(3, { dead: true }), ledFoe(4, { asker: 'acct-2' }), ledFoe(5, { led: false }), ledFoe(6, { rec: null }), fought, quest];
  const boxes = {
    [`enc:${body.i}`]: { terms: { n: 1 }, pos: [1, 2, 3], only: null },
    [`enc:${fought.i}`]: { terms: { n: 2 }, pos: [4, 5, 6], only: null },
    [`enc:${quest.i}`]: { terms: { n: 2 }, pos: [7, 8, 9], only: 'acct-1' },
  };
  const room = plainRoom(list, boxes);
  const seat = carrier();
  assert.deepEqual([body, fought, quest, ledFoe(3, { dead: true })].map((f) => bodyStays(room, f)), [false, true, false, false], 'only a body another seat fought for, and may take from');
  // another seat stays: the body it fought for lies on for it, and the others go with their asker
  assert.equal(parkLed(room, seat, false, WALL), 3);
  assert.deepEqual(seat.events.carry.foes[0], { n: 1, rec: { mobileType: RAT }, level: 5, health: 7, maxHealth: 20, dead: false, feet: [1, 2, 3], yaw: 0.5, quest: false, box: null, at: WALL });
  assert.deepEqual(seat.events.carry.foes.map((e) => [e.n, e.dead, e.box?.pos ?? null]), [[1, false, null], [2, true, [1, 2, 3]], [8, true, [7, 8, 9]]]);
  // the room is left empty: every body goes with its box, and one with no box left has nothing to carry
  seat.events.carry.foes = null;
  assert.equal(parkLed(room, seat, true, WALL), 4);
  assert.deepEqual(seat.events.carry.foes.map((e) => [e.n, e.dead, e.box?.pos ?? null]), [[1, false, null], [2, true, [1, 2, 3]], [7, true, [4, 5, 6]], [8, true, [7, 8, 9]]]);
  // a seat with no carries, a visitor's, carries nothing
  assert.equal(parkLed(room, { account: 'acct-1' }, true, WALL), 0);
  assert.equal(parkLed(room, { account: 'acct-1', events: {} }, true, WALL), 0);
  assert.equal(parkLed(null, seat, true, WALL), 0);
});

test('led carry: what the character carried before and never asked for is kept while it is young, the newest first, and no more than the most', () => {
  const seat = carrier();
  const old = { n: 50, at: WALL - LED_CARRY_MS, dead: true };
  const young = { n: 51, at: WALL - LED_CARRY_MS + 1, dead: true };
  const again = { n: 1, at: WALL - 5, dead: false, health: 99 };
  const standing = { n: 52, at: WALL - 5 * LED_CARRY_MS, dead: false };
  seat.events.carry.foes = [old, young, again, standing];
  parkLed(plainRoom([ledFoe(1), ledFoe(2)]), seat, true, WALL);
  assert.deepEqual(seat.events.carry.foes.map((e) => [e.n, e.health ?? null]), [[1, 7], [2, 7], [51, null], [52, null]], 'the room’s own first, the same number once, the old body dropped and a foe that stands kept however old');
  // the most a character carries
  const many = Array.from({ length: LED_CARRY_MAX + 3 }, (_, k) => ledFoe(k + 1));
  assert.equal(parkLed(plainRoom(many), seat, true, WALL), LED_CARRY_MAX);
  assert.deepEqual([seat.events.carry.foes[0].n, seat.events.carry.foes.at(-1).n], [1, LED_CARRY_MAX]);
});

test('led carry: a carried foe is taken out by its ask’s number once, one kept too long is none, and one put back is found first', () => {
  const seat = carrier();
  seat.events.carry.foes = [{ n: 1, at: WALL }, { n: 2, at: WALL - LED_CARRY_MS, dead: true }, { n: 3, at: WALL }, { n: 4, at: WALL - 5 * LED_CARRY_MS, dead: false }];
  assert.equal(takeCarried(seat, 9, WALL), null);
  assert.equal(takeCarried(seat, 2, WALL), null, 'a body kept too long');
  assert.equal(takeCarried(seat, 4, WALL)?.n, 4, 'a foe that stands is taken however long it was carried');
  assert.deepEqual(seat.events.carry.foes.map((e) => e.n), [1, 3], 'and gone all the same');
  const one = takeCarried(seat, 1, WALL + LED_CARRY_MS - 1);
  assert.equal(one.n, 1);
  assert.equal(takeCarried(seat, 1, WALL), null, 'once');
  putCarried(seat, one);
  assert.deepEqual(seat.events.carry.foes.map((e) => e.n), [1, 3]);
  seat.events.carry.foes = Array.from({ length: LED_CARRY_MAX }, (_, k) => ({ n: 100 + k, at: WALL }));
  putCarried(seat, one);
  assert.deepEqual([seat.events.carry.foes.length, seat.events.carry.foes[0].n], [LED_CARRY_MAX, 1]);
  // a seat with no carries
  assert.equal(takeCarried({}, 1, WALL), null);
  putCarried({}, one);
});

// ---- two rooms of the server's, and a seat that leaves one for the other ----
/** A seat whose body the server believes stands at `pos`, and what it was sent. With `store`, a room table's
 *  carries, it plays a realm character: each seat of the account goes on with the one set of carries, and what its
 *  home is told is in `told`. */
const seatAt = (pos, store, account = 'acct-1') => {
  const sent = [];
  const seat = { rid: `rid-${account}-${Math.random()}`, account, ci: 'r0123456789abcdef0123', name: account, sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...pos] } }, send: (f) => sent.push(f), sent, told: [] };
  if (store) openSeatEvents(seat, (event) => seat.told.push(event), store);
  return seat;
};
async function roomAt(wall = WALL, level = fieldLevel(files, CELL)) {
  const foes = new RoomFoes({ level, log: () => {} });
  await foes.stand(5);
  foes.loot.clock = () => wall;
  return foes;
}
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
/** The seat's blows on foe `i` of `foes` until the server calls its death. */
const kill = (foes, seat, f) => {
  f.entity.health = 0.001;
  for (let t = 4000; !f.dead && t < 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};

test('led carry: a foe that stood for a group carries its size, and stands at the health the next room\'s group gives it', { skip: !files }, async () => {
  const first = await roomAt();
  const store = new Map();
  const seat = seatAt([...HERE], store);
  const rat = await first.askStand(seat, ask(4, HERE), 1000).stood;
  const alone = rat.entity.maxHealth;
  Object.assign(rat.entity, { groupSize: 3, maxHealth: alone * 2, health: alone });
  first.ledLeft(seat, true);
  assert.deepEqual(seat.events.carry.foes.map((e) => [e.n, e.group]), [[4, 3]]);
  const again = await (await roomAt()).askStand(seatAt([...HERE], store), ask(4, HERE), 1000).stood;
  assert.deepEqual([again.entity.maxHealth, again.entity.health], [alone, Math.round(alone / 2)]);
});

test('led carry: a wounded foe stands in the next room at the health it had, and only for an ask that names the same foe', { skip: !files }, async () => {
  const first = await roomAt();
  const spot = [...HERE];
  const store = new Map();
  const seat = seatAt(spot, store);
  const carry = seat.events.carry;
  const rat = await first.askStand(seat, ask(4, spot), 1000).stood;
  const elite = await first.askStand(seat, ask(5, spot, { elite: true, traits: 1 }), 1000).stood;
  const whole = rat.entity.maxHealth;
  rat.entity.health = 3;
  elite.entity.health = 2;
  assert.equal(first.ledLeft(seat, true), 2);
  assert.deepEqual([first.rest.size, carry.foes.map((e) => [e.n, e.health, e.dead])], [0, [[4, 3, false], [5, 2, false]]]);
  // the next room: the same ask finds the foe it carried
  const next = await roomAt();
  const there = seatAt(spot, store);
  const again = await next.askStand(there, ask(4, spot, { y: 1.25 }), 1000).stood;
  assert.deepEqual([again.entity.health, again.entity.maxHealth, again.led, again.askN, again.ai.yaw, again.i], [3, whole, true, 4, 1.25, 1]);
  assert.deepEqual(there.sent, [{ t: 'stood', n: 4, i: 1 }]);
  assert.deepEqual(carry.foes.map((e) => e.n), [5], 'and it is carried no more');
  // a number its page uses again for a plain foe is another foe: it stands whole, and the elite is carried no more
  const plain = await next.askStand(there, ask(5, spot), 1000).stood;
  assert.deepEqual([plain.entity.health === plain.entity.maxHealth, plain.entity.eliteFoe === true, carry.foes.length], [true, false, 0]);
  // and so is another species under the number
  next.ledLeft(there, true);
  assert.deepEqual(carry.foes.map((e) => [e.n, e.health]), [[4, 3], [5, plain.entity.health]]);
  const third = await roomAt();
  const bat = await third.askStand(seatAt(spot, store), ask(4, spot, { t: BAT }), 1000).stood;
  assert.deepEqual([bat.t, bat.entity.health === bat.entity.maxHealth, carry.foes.map((e) => e.n)], [BAT, true, [5]]);
  // a foe that stood when its room was left is no body: an ask for it as one finds nothing, and it is carried no more
  assert.equal(third.askStand(seatAt(spot, store), ask(5, spot, { carry: true }), 1000).refused, 'nothing carried');
  assert.equal(carry.foes.length, 0);
});

test('led carry: a carried foe the room cannot place yet stays carried for the next ask, and one carried however long stands with its wounds', { skip: !files }, async () => {
  const first = await roomAt();
  const spot = [...HERE];
  const store = new Map();
  const seat = seatAt(spot, store);
  const carry = seat.events.carry;
  const rat = await first.askStand(seat, ask(4, spot), 1000).stood;
  rat.entity.health = 3;
  first.ledLeft(seat, true);
  const next = await roomAt();
  const there = seatAt(spot, store);
  assert.equal(next.askStand(there, ask(4, [spot[0] + 5000, spot[1], spot[2]]), 1000).refused, 'too far from the asker');
  assert.deepEqual(carry.foes.map((e) => [e.n, e.health]), [[4, 3]], 'still carried');
  assert.equal((await next.askStand(there, ask(4, spot), 1000).stood).entity.health, 3);
  // carried longer than a body is kept: a foe that stands stands again with its wounds
  const again = next.rest.get(1);
  again.entity.health = 2;
  next.ledLeft(there, true);
  const late = await roomAt(WALL + LED_CARRY_MS);
  const kept = await late.askStand(seatAt(spot, store), ask(4, spot), 1000).stood;
  assert.deepEqual([kept.entity.health, carry.foes.length], [2, 0]);
  // a visitor's seat has no carries: its foes go with the room, as they did
  const visitor = seatAt(spot, null, 'acct-2');
  const theirs = await late.askStand(visitor, ask(7, spot), 1000).stood;
  theirs.entity.health = 1;
  assert.equal(late.ledLeft(visitor, true), 1);
  const back = await roomAt();
  const built = await back.askStand(seatAt(spot, null, 'acct-2'), ask(7, spot), 1000).stood;
  assert.equal(built.entity.health, built.entity.maxHealth);
});

test('led carry: a body goes with its box from a room left empty, and lies again in the next for an ask that names it a body', { skip: !files }, async () => {
  const first = await roomAt();
  const spot = [...HERE];
  const store = new Map();
  const seat = seatAt(spot, store);
  const carry = seat.events.carry;
  const rat = await first.askStand(seat, ask(4, spot, { quest: true }), 1000).stood;
  kill(first, seat, rat);
  const box = first.loot.boxes.get('enc:1');
  const list = first.loot.carryOut('enc:1').base;
  box.state.taken.add(0);
  first.ledLeft(seat, true);
  assert.deepEqual([first.rest.size, carry.foes.length, carry.foes[0].dead, carry.foes[0].box.taken], [0, 1, true, [0]]);
  assert.deepEqual(structuredClone(carry.foes), carry.foes, 'plain data, for any thread');
  // the next room: an ask that calls it a foe stands a new one, and the body stays carried
  const next = await roomAt();
  const there = seatAt([spot[0] + 30, spot[1], spot[2]], store);
  const fresh = await next.askStand(there, ask(4, spot), 1000).stood;
  assert.deepEqual([fresh.dead === true, fresh.i, carry.foes.length], [false, 1, 1]);
  // an ask that calls it a body lays it where it lay, wherever its asker stands, with what was taken still taken
  const body = await next.askStand(there, ask(4, [spot[0] + 5000, spot[1], spot[2]], { carry: true }), 1000).stood;
  const laid = next.loot.boxes.get(`enc:${body.i}`);
  assert.deepEqual([body.dead, body.entity.health, body.i, body.ai.feet.map(Math.round), carry.foes.length], [true, 0, 2, rat.ai.feet.map(Math.round), 0]);
  assert.deepEqual([[...laid.state.taken], laid.base.h, laid.base.items.length], [[0], list.h, list.items.length], 'the same list, less what was taken');
  assert.deepEqual([laid.only, body.quest], ['acct-1', true], 'and a quest’s foe’s body is still its asker’s alone');
  // another species under the number is no body of the server's
  next.ledLeft(there, true);
  const third = await roomAt();
  assert.equal(third.askStand(seatAt(spot, store), ask(4, spot, { t: BAT, carry: true }), 1000).refused, 'nothing carried');
});

test('led carry: a body its asker alone fought goes with it though another seat stands in the room, and the room keeps none of it', { skip: !files }, async () => {
  const room = await roomAt();
  const spot = [...HERE];
  const seat = seatAt(spot, new Map());
  const rat = await room.askStand(seat, ask(4, spot), 1000).stood;
  kill(room, seat, rat);
  room.frame(1500, true);
  assert.equal(room.loot.boxes.get(`enc:${rat.i}`).terms.n, 1, 'one fighter');
  // a stranger stands somewhere in the cell: the body is still its asker's to carry over the edge
  assert.equal(room.ledLeft(seat, false), 1);
  assert.deepEqual([[...room.rest.byId.keys()], seat.events.carry.foes.map((e) => [e.n, e.dead, !!e.box])], [[], [[4, true, true]]]);
  // a seat with no carries has nowhere to hold it: its bodies lie on as they did
  const visitor = seatAt(spot, null, 'acct-9');
  const bat = await room.askStand(visitor, ask(6, spot), 70_000).stood;
  kill(room, visitor, bat);
  assert.equal(room.ledLeft(visitor, false), 0);
  assert.deepEqual([...room.rest.byId.keys()], [bat.i]);
});

test('led carry: a body carried off is taken from once: the box left behind repeats what it answered and gives nothing more, in the Bay and past it', { skip: !files }, async () => {
  for (const cell of [CELL, FAR_CELL]) {
    const grants = [];
    const room = async () => {
      const foes = await roomAt(WALL, fieldLevel(files, cell));
      foes.loot.onGrant = (grant) => grants.push(grant);
      foes.loot._admit = () => true;
      return foes;
    };
    const first = await room();
    const store = new Map();
    const seat = seatAt(HERE, store);
    const orc = await first.askStand(seat, ask(4, HERE, { t: ORC }), 1000).stood;
    kill(first, seat, orc);
    const left = `enc:${orc.i}`;
    const { p, n } = pieceOf(first, left);
    // answered before the walk: said again, and paid once
    const answered = claimOf(first, left, { q: [take(seat, p, n)] });
    const other = claimOf(first, left, { q: [take(seat, p, n)] });
    const second = await first.askStand(seat, ask(5, HERE, { t: ORC }), 70_000).stood;
    kill(first, seat, second);
    const leftWhole = `enc:${second.i}`;
    const whole = pieceOf(first, leftWhole);
    const late = claimOf(first, leftWhole, { q: [take(seat, whole.p, whole.n)] });
    assert.equal(first.loot.claim(seat, answered)[0][1], n, cell);
    first.ledLeft(seat, true);
    assert.equal(first.loot.claim(seat, answered)[0][1], n, 'the ledger answers again');
    assert.equal(first.loot.claim(seat, other)[0][1], 0);
    assert.equal(first.loot.claim(seat, late)[0][1], 0, 'a whole body, already in the next room’s hands');
    // one who stands in the first room yet opens nothing: no bonus of its own is rolled there
    const stranger = Object.assign(seatAt(HERE, new Map(), 'acct-2'), { ci: 'r00000000000000000002', lootRead: true });
    first.loot.claim(stranger, claimOf(first, leftWhole));
    assert.equal(first.loot.boxes.get(leftWhole).bonus.has(stranger.ci), false, 'an open shows nothing');
    assert.equal(grants.length, 1);
    // the next room holds the body, and gives it once
    const next = await room();
    const there = seatAt(HERE, store);
    const body = await next.askStand(there, ask(5, HERE, { t: ORC, carry: true }), 1000).stood;
    const laid = `enc:${body.i}`;
    assert.equal(next.loot.claim(there, claimOf(next, laid, { q: [take(there, whole.p, whole.n)] }))[0][1], whole.n);
    assert.equal(next.loot.claim(there, claimOf(next, laid, { q: [take(there, whole.p, whole.n)] }))[0][1], 0);
    assert.equal(grants.length, 2, 'one grant a body, however many rooms it lay in');
  }
});

/** How many kills the seat's home was told of. */
const killsTold = (seat) => seat.told.filter((event) => event.k === 'kill').length;
/** An orc of the seat's with a lasting spell of its on it, at `health`, so the next round fells it. */
async function rottingOrc(foes, seat, n, health = 2) {
  const orc = await foes.askStand(seat, ask(n, HERE, { t: ORC }), n * 60_000).stood;
  seat.sheet ??= stockSheet();
  foes.spells._strike(orc, seat, ROT, 5);
  orc.entity.health = health;
  assert.ok(foes.spells.held.has(orc), 'the spell sticks');
  return orc;
}
/** The room's next round of the lasting spells its foes hold. */
const nextRound = (foes) => {
  foes.nowMs = foes.spells.roundAt;
  foes.spells.step(foes.nowMs, 0.05);
};

test('led carry: a foe carried off with a lasting spell on it dies once: the room it left runs its rounds no more, in the Bay and past it', { skip: !files }, async () => {
  for (const cell of [CELL, FAR_CELL]) {
    const first = await roomAt(WALL, fieldLevel(files, cell));
    first.rolls = () => 0.99;
    const store = new Map();
    const seat = seatAt(HERE, store);
    const mate = seatAt(HERE, new Map(), 'acct-2');
    const orc = await rottingOrc(first, seat, 4);
    const mates = await rottingOrc(first, mate, 5);
    seat.left = true;
    first.ledLeft(seat, false);
    nextRound(first);
    assert.deepEqual([mates.dead, killsTold(mate)], [true, 1], 'a foe still here falls to its round, and pays');
    assert.deepEqual([orc.dead === true, orc.entity.health, killsTold(seat)], [false, 2, 0], `the one carried off does not, ${cell}`);
    assert.equal(first.spells.held.size, 0, 'and the room lets go of it');
    // it stands in the next room with the health it had, and pays there, once
    const next = await roomAt(WALL, fieldLevel(files, cell));
    const there = seatAt(HERE, store);
    const again = await next.askStand(there, ask(4, HERE, { t: ORC }), 1000).stood;
    assert.equal(again.entity.health, 2);
    kill(next, there, again);
    nextRound(first);
    assert.deepEqual([killsTold(seat), killsTold(there)], [0, 1]);
  }
});

test('led carry: a foe its page took down falls to no round of a spell it held, and pays nothing', { skip: !files }, async () => {
  const room = await roomAt();
  room.rolls = () => 0.99;
  const seat = seatAt(HERE, new Map());
  const orc = await rottingOrc(room, seat, 4);
  assert.equal(room.ledGone(seat, { i: orc.i }), 1);
  // the numbers have come round, and another foe stands under this one's
  room.rest.seq = orc.i - 1;
  const other = await room.askStand(seat, ask(5, HERE, { t: ORC }), 400_000).stood;
  assert.equal(other.i, orc.i);
  nextRound(room);
  assert.deepEqual([orc.dead === true, other.dead === true, killsTold(seat), room.spells.held.size], [false, false, 0, 0]);
});

test('led carry: a companion’s blow still on its way as its player walks on strikes nothing it left behind', { skip: !files }, async () => {
  for (const leaves of [false, true]) {
    const room = await roomAt();
    room.rolls = () => 0;
    const seat = Object.assign(seatAt(HERE, new Map()), { companions: [WARRIOR] });
    const orc = await room.askStand(seat, ask(4, HERE, { t: ORC }), 1000).stood;
    orc.entity.health = 0.001;
    // the companion's first blow waits for its stand-in to be built
    const blow = room.allies.blow(seat, { i: orc.i, xs: true, n: 1, m: WARRIOR, f: [...HERE] }, 1000);
    assert.equal(typeof blow?.then, 'function');
    if (leaves) room.ledLeft(seat, true);
    const landed = await blow;
    assert.deepEqual([landed > 0, orc.dead === true, killsTold(seat)], leaves ? [false, false, 0] : [true, true, 1]);
  }
});

test('led carry: a body another seat fought for stays where it lies while that seat stands there, and it is its asker’s again when that account asks for it there', { skip: !files }, async () => {
  const room = await roomAt();
  const spot = [...HERE];
  const store = new Map();
  const seat = seatAt(spot, store);
  const carry = seat.events.carry;
  const rat = await room.askStand(seat, ask(4, spot), 1000).stood;
  const live = await room.askStand(seat, ask(5, spot), 1000).stood;
  // a mate strikes it too, so the fight is two players'
  const mate = seatAt(spot, null, 'acct-7');
  rat.entity.health = rat.entity.maxHealth = 1000;
  for (let t = 1200; t < 3900; t += 300) room.hit(mate, { i: rat.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.ok(rat.entity.health < 1000, 'the mate’s blade landed');
  kill(room, seat, rat);
  room.frame(1500, true);
  assert.equal(room.loot.boxes.get(`enc:${rat.i}`).terms.n, 2, 'two fighters');
  // I leave, and the mate stays: the foe that stands goes with me, the body lies on
  assert.equal(room.ledLeft(seat, false), 1);
  assert.deepEqual([[...room.rest.byId.keys()], room.loot.boxes.has('enc:1'), carry.foes.map((e) => e.n)], [[rat.i], true, [live.askN]]);
  // another account's ask for it finds nothing, and so does mine under another species
  assert.equal(room.askStand(seatAt(spot, store, 'acct-2'), ask(4, spot, { carry: true }), 2000).refused, 'nothing carried');
  assert.equal(room.askStand(seatAt(spot, store), ask(4, spot, { t: BAT, carry: true }), 2000).refused, 'nothing carried');
  // I come back on a new seat: the body is told to it as its own
  const back = seatAt(spot, store);
  const found = await room.askStand(back, ask(4, spot, { carry: true }), 2000).stood;
  assert.equal(found, rat);
  assert.deepEqual([rat.askSeat === back, back.sent], [true, [{ t: 'stood', n: 4, i: rat.i }]]);
  // a room with no walls tells each seat its own held foes: the frame as that seat hears it
  const told = room.seatFrame(room.frame(3000, false), back).x.find((r) => r.i === rat.i);
  assert.deepEqual([told.an, told.ao, told.ld, told.d], [4, back.rid, 1, 1], 'named again on the room’s stream');
});

test('led carry: a fight at a cell’s edge crosses it again and again: the foes at the player’s heels stand each time, and count as no new asks of the room', { skip: !files }, async () => {
  const here = await roomAt();
  const there = await roomAt();
  const spot = [...HERE];
  const store = new Map();
  const pack = 5;
  assert.ok(pack <= ASKED_STANDING_MAX && pack * 6 > LED_ASKED_PER_WINDOW, 'a pack whose crossings would spend the room’s asks');
  let seat = seatAt(spot, store);
  for (let n = 1; n <= pack; n++) assert.ok(await here.askStand(seat, ask(n, spot), 1000).stood);
  // six crossings inside one of the room's windows, the pack carried each time
  let room = here;
  for (let k = 0; k < 6; k++) {
    room.ledLeft(seat, true);
    room = room === here ? there : here;
    seat = seatAt(spot, store);
    for (let n = 1; n <= pack; n++) {
      const answer = room.askStand(seat, ask(n, spot), 1000 + k);
      assert.equal(answer.refused ?? null, null, `crossing ${k + 1}, foe ${n}`);
      assert.ok(await answer.stood);
    }
  }
  assert.equal(room.rest.size, pack);
  // a new foe is still a new ask: the room's own count of them stands
  const fresh = (n) => room.askStand(seat, ask(n, spot), 1010).refused ?? null;
  for (const f of room.rest.values()) Object.assign(f, { dead: true, told: true, killedMs: 1005 });
  const taken = [];
  for (let n = 100; n < 100 + LED_ASKED_PER_WINDOW + 2; n++) taken.push(fresh(n));
  for (const f of room.rest.values()) Object.assign(f, { dead: true, told: true, killedMs: 1005 });
  assert.ok(taken.includes('too many asks') || taken.includes('the asker has its most standing'), taken.join(', '));
});

test('led carry: a carried leader, hunter’s mark or mini boss stands again only for an ask that names it as one', { skip: !files }, async () => {
  const first = await roomAt();
  const spot = [...HERE];
  const store = new Map();
  const seat = seatAt(spot, store);
  const leader = await first.askStand(seat, ask(6, spot, { elite: true, traits: 3, leader: 1 }), 1000).stood;
  const boss = await first.askStand(seat, ask(7, spot, { boss: { hp: 900 } }), 1000).stood;
  const mark = await first.askStand(seat, ask(8, spot, { elite: true, traits: 3, leader: 1, ownDrop: true }), 1000).stood;
  leader.entity.health = 4;
  boss.entity.health = 5;
  mark.entity.health = 6;
  assert.equal(first.ledLeft(seat, true), 3);
  const next = await roomAt();
  const there = seatAt(spot, store);
  // the same asks find them, at the health they had
  const again = await next.askStand(there, ask(7, spot, { boss: { hp: 900 } }), 1000).stood;
  assert.deepEqual([again.entity.health, again.entity.maxHealth, !!again.entity.staffBoss], [5, 900, true]);
  const marked = await next.askStand(there, ask(8, spot, { elite: true, traits: 3, leader: 1, ownDrop: true }), 1000).stood;
  assert.deepEqual([marked.entity.health, marked.marks.elite], [6, false], 'a carried mark’s body is still its kind’s own drop');
  // an elite under a leader's number is another foe: it stands whole
  const elite = await next.askStand(there, ask(6, spot, { elite: true, traits: 3 }), 1000).stood;
  assert.deepEqual([elite.entity.health === elite.entity.maxHealth, !!elite.entity.raidLeader], [true, false]);
  // and so is a plain foe under a mini boss's
  assert.equal(next.ledLeft(there, true), 3);
  const third = await roomAt();
  const plain = await third.askStand(seatAt(spot, store), ask(7, spot), 1000).stood;
  assert.deepEqual([plain.entity.health === plain.entity.maxHealth, plain.entity.staffBoss], [true, undefined]);
});

test('led carry: a carried foe on a spawner’s side stands again only for an ask that names that side', { skip: !files }, async () => {
  const UNDEAD = MOBILE_TEAMS.indexOf('Undead');
  const HUMAN = MOBILE_TEAMS.indexOf('Human');
  const spot = [...HERE];
  /** A foe stood on the undead's side, hurt and carried out, and what an ask in the next room stands under its number. */
  const carriedThen = async (more) => {
    const store = new Map();
    const first = await roomAt();
    const sided = await first.askStand(seatAt(spot, store), ask(9, spot, { side: UNDEAD }), 1000).stood;
    sided.entity.health = 3;
    assert.equal(first.ledLeft(seatAt(spot, store), true), 1);
    const next = await roomAt();
    return (await next.askStand(seatAt(spot, store), ask(9, spot, more), 1000).stood).entity;
  };
  const again = await carriedThen({ side: UNDEAD });
  assert.deepEqual([again.health, again.team], [3, 'Undead'], 'the same side finds it, at the health it had');
  for (const more of [{}, { side: HUMAN }]) {
    const other = await carriedThen(more);
    assert.equal(other.health, other.maxHealth, `an ask on ${more.side == null ? 'its kind’s own side' : 'another side'} is another foe: it stands whole`);
  }
});

test('led carry: a foe felled just before its seat left stays dead for an ask that calls it standing, and an older body stays carried while a new foe stands', { skip: !files }, async () => {
  assert.equal(LED_UNHEARD_MS, 2000);
  const spot = [...HERE];
  for (const [late, dead] of [[LED_UNHEARD_MS, true], [LED_UNHEARD_MS + 1, false]]) {
    const first = await roomAt();
    const store = new Map();
    const seat = seatAt(spot, store);
    const rat = await first.askStand(seat, ask(4, spot), 1000).stood;
    kill(first, seat, rat);
    // the seat leaves this long after the blow: its page heard of the death only if a frame had the time to go
    first.nowMs = rat.killedMs + late;
    first.ledLeft(seat, true);
    assert.deepEqual([seat.events.carry.foes[0].unheard, seat.events.carry.foes[0].mine], [dead, true]);
    const next = await roomAt();
    const there = seatAt(spot, store);
    const stood = await next.askStand(there, ask(4, spot), 1000).stood;
    assert.deepEqual([stood.dead === true, next.rest.size, seat.events.carry.foes.length], [dead, 1, dead ? 0 : 1], `left ${late} ms after the blow`);
    assert.equal(stood.killedBy === there, dead, 'the body names its asker’s own blow');
    assert.equal(next.loot.boxes.has(`enc:${stood.i}`), dead, 'and its list came with it');
  }
  // another's kill of my foe is carried as no kill of mine
  const room = await roomAt();
  const store = new Map();
  const seat = seatAt(spot, store);
  const rat = await room.askStand(seat, ask(4, spot), 1000).stood;
  kill(room, seatAt(spot, null, 'acct-7'), rat);
  room.nowMs = rat.killedMs;
  room.ledLeft(seat, true);
  assert.equal(seat.events.carry.foes[0].mine, false);
});
