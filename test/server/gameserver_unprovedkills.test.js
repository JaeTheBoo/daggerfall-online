// Kills no player's work is proved for (game-server/src/unprovedKills.js): what took a foe's health is kept as numbers
// a page stated, blows of strikers it called up, and blows the server lays to a player. A foe that lost less than half
// to the last is paid from its character's allowance (allowances.js); past that it dies, pays nobody and holds nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { takeAllowance } from '../../game-server/src/allowances.js';
import { noteHealthLost, judgeUnprovedKill, STATED_KILLS, CALLED_KILLS } from '../../game-server/src/unprovedKills.js';
import { openSeatEvents, carryOut, carryIn } from '../../game-server/src/seatEvents.js';
import { AllyBlows } from '../../game-server/src/allyBlows.js';
import { setDeclared } from '../../game-server/src/ledFoes.js';
import { files, skip, seatAt, claimOf, take, pieceOf, CLOCK } from './gsLootSeats.mjs';

const BAY_CELL = 'world:12,27';
/** A cell of Tamriel past the Bay's own thousand pixels. */
const FAR_CELL = 'world:150,27';
const HERE = [10000, -3, 21800];
const ORC = 7;
const HOUR_MS = 3_600_000;

/** A cell's foes on a wall clock the test turns, and every grant and log line of theirs. */
async function cellRoom(cell = BAY_CELL) {
  const grants = [];
  const lines = [];
  const foes = new RoomFoes({ level: fieldLevel(files, cell), log: (line) => lines.push(line), onGrant: (grant) => grants.push(grant) });
  const clock = { t: CLOCK };
  foes.loot.clock = () => clock.t;
  foes.wallMs = () => clock.t;
  foes.loot._admit = () => true;
  await foes.stand(5);
  return { foes, clock, grants, lines };
}

/** A realm character's seat at the test's spot, with what its home is told in `told`. */
function player({ account = 'acct0001', store = new Map() } = {}) {
  const seat = seatAt(HERE, { account, rid: `rid-${account}` });
  seat.told = [];
  openSeatEvents(seat, (event) => seat.told.push(event), store);
  return seat;
}

let asked = 0;
/** A foe the seat's page asks for at its feet, with the health `health`. */
async function standFoe(foes, seat, more = {}, health = 100) {
  const foe = await foes.askStand(seat, { n: ++asked, t: ORC, p: [...HERE], y: null, gender: 'unspecified', passive: false, led: true, ...more }, asked * 60_000).stood;
  foe.entity.health = foe.entity.maxHealth = health;
  return foe;
}
/** The page states `damage` on the foe. */
const state = (foes, seat, foe, damage) => foes.hit(seat, { i: foe.i, xs: true, kind: 'spell', dmg: damage, wy: 'other' }, asked * 60_000 + 1000);
/** A blow the server rolled for the seat takes `damage` off the foe. */
const prove = (foes, seat, foe, damage) => foes._land(foe, seat, damage, asked * 60_000 + 2000);
/** The seat's allowance spent, so its next kill of that kind pays nothing. */
function spend(seat, allowance, nowMs) {
  while (takeAllowance(seat, allowance, nowMs));
}
const kills = (seat) => seat.told.filter((event) => event.k === 'kill');

// ---- the parts and the allowance, on plain data ----
test('unproved kills: what took a foe’s health is laid to the number stated, the striker called or the player, and a round no seat is named for to none', () => {
  const foe = {};
  const seat = {};
  noteHealthLost(foe, seat, { told: 'other' }, 5);
  noteHealthLost(foe, null, { told: 'world' }, 1);
  noteHealthLost(foe, seat, { companion: 1, called: true }, 7);
  noteHealthLost(foe, null, null, 2);
  noteHealthLost(foe, seat, { companion: 1 }, 11);
  noteHealthLost(foe, seat, { round: true }, 3);
  noteHealthLost(foe, null, { round: true }, 100);
  noteHealthLost(foe, seat, null, 0);
  assert.deepEqual(foe.healthLost, { stated: 6, called: 9, proved: 14 });
});

test('unproved kills: a character is paid for its allowance, one comes back with time and never past the most, and its carries take what is left to the next room and thread', () => {
  const store = new Map();
  const seat = player({ store });
  const small = { name: 'small', most: 3, everyMs: 1000 };
  const takes = (who, n, nowMs) => Array.from({ length: n }, () => takeAllowance(who, small, nowMs));
  assert.deepEqual(takes(seat, 4, CLOCK), [true, true, true, false]);
  assert.deepEqual(takes(seat, 2, CLOCK + 1000), [true, false], 'one came back');
  // a new seat of the character goes on where the last left off, and so does one on another thread or after a restart
  assert.equal(takeAllowance(player({ store }), small, CLOCK + 1500), false);
  const elsewhere = { events: { carry: carryIn(JSON.parse(JSON.stringify(carryOut(seat.events.carry)))) } };
  assert.equal(takeAllowance(elsewhere, small, CLOCK + 1500), false);
  assert.deepEqual(takes(elsewhere, 4, CLOCK + HOUR_MS), [true, true, true, false], 'never past the most');
  // another character has its own, and a seat that plays none is never short
  assert.equal(takeAllowance(player({ account: 'acct0002', store }), small, CLOCK), true);
  assert.deepEqual(takes({}, 5, CLOCK), [true, true, true, true, true]);
});

test('unproved kills: only a foe its page asked for is judged, by the greater part, and the seat that stated its damage pays for it while it is here', () => {
  const lines = [];
  const room = { key: BAY_CELL, wallMs: () => CLOCK, log: (line) => lines.push(line) };
  const unpaid = (foe) => (judgeUnprovedKill(room, foe), foe.unpaid === true);
  const spent = (account) => {
    const seat = player({ account });
    spend(seat, STATED_KILLS, CLOCK);
    return seat;
  };
  const cheat = spent('acct0001');
  const honest = player({ account: 'acct0002' });
  const stated = { stated: 60, called: 0, proved: 40 };
  assert.equal(unpaid({ led: true, healthLost: stated, statedBy: cheat, killedBy: honest }), true);
  assert.equal(unpaid({ led: false, healthLost: stated, statedBy: cheat }), false, 'a foe of the server’s own');
  assert.equal(unpaid({ led: true, healthLost: { stated: 50, called: 0, proved: 50 }, statedBy: cheat }), false, 'half was proved');
  assert.equal(unpaid({ led: true, healthLost: { stated: 10, called: 50, proved: 40 }, statedBy: cheat }), false, 'the called part is the greater: the other allowance pays');
  // a seat that left is charged nothing, so the killer is
  cheat.left = true;
  assert.equal(unpaid({ led: true, healthLost: stated, statedBy: cheat, killedBy: honest }), false);
  assert.equal(honest.events.carry.allowances[STATED_KILLS.name].n, STATED_KILLS.most - 1);
  assert.equal(unpaid({ led: true, healthLost: stated, statedBy: cheat }), true, 'nobody is here to charge');
  assert.match(lines[0], /^unproved kill: acct0001 in world:12,27 felled a \S+ with 60 stated, 0 called and 40 proved, past its allowance: it pays nothing$/);
});

// ---- a room's foes, in the Bay and past it ----
for (const cell of [BAY_CELL, FAR_CELL]) {
  test(`unproved kills, ${cell}: a page's stated numbers fell a foe and pay while the allowance lasts; past it the foe falls all the same, no home hears of it and nothing is taken off the body`, { skip }, async () => {
    const { foes, clock, grants } = await cellRoom(cell);
    const seat = player();
    /** The kill of a foe of the seat's by one stated number: what its body gives and what the home hears. */
    const felled = async (more) => {
      const foe = await standFoe(foes, seat, more);
      state(foes, seat, foe, 1e4);
      assert.equal(foe.dead, true);
      const canon = `enc:${foe.i}`;
      const { p, n } = pieceOf(foes, canon);
      const before = { grants: grants.length, kills: kills(seat).length };
      const [[, got]] = foes.loot.claim(seat, claimOf(foes, canon, { q: [take(seat, p, n)] }));
      return { got, granted: grants.length - before.grants, bonus: foes.loot._bonus(foes.loot.boxes.get(canon), { ...seat }), told: before.kills };
    };
    const paid = await felled();
    assert.ok(paid.got > 0);
    assert.deepEqual([paid.granted, kills(seat).length], [1, 1]);
    spend(seat, STATED_KILLS, clock.t);
    const unpaid = await felled();
    assert.deepEqual([unpaid.got, unpaid.granted, unpaid.bonus, kills(seat).length], [0, 0, null, 1]);
    // a quest's own kill is the page's word too
    assert.equal((await felled({ quest: true })).got, 0);
    // time gives one back
    clock.t += STATED_KILLS.everyMs;
    assert.ok((await felled()).got > 0);
    assert.equal(kills(seat).length, 2);
  });
}

test('unproved kills: a player who did half the work is paid with no allowance left, and a stated number that only finishes what the server rolled costs none', { skip }, async () => {
  const { foes, clock } = await cellRoom();
  const seat = player();
  spend(seat, STATED_KILLS, clock.t);
  const half = await standFoe(foes, seat);
  prove(foes, seat, half, 50);
  state(foes, seat, half, 1e4);
  assert.deepEqual([half.dead, half.healthLost, half.unpaid], [true, { stated: 50, called: 0, proved: 50 }, undefined], 'only the health it had is counted, however large the number');
  const under = await standFoe(foes, seat);
  prove(foes, seat, under, 49);
  state(foes, seat, under, 1e4);
  assert.equal(under.unpaid, true);
  // the last blow does not decide it
  const finished = await standFoe(foes, seat);
  state(foes, seat, finished, 99);
  prove(foes, seat, finished, 1e4);
  assert.equal(finished.unpaid, true);
  assert.equal(kills(seat).length, 1);
});

test('unproved kills: under GS_DECLARED=refuse a quest’s kill still stands, and spends the allowance of the seat that told it', { skip }, async (t) => {
  t.after(() => setDeclared('log'));
  setDeclared('refuse');
  const { foes, clock } = await cellRoom();
  const seat = player();
  const fell = async () => {
    const foe = await standFoe(foes, seat, { quest: true });
    foes.hit(seat, { i: foe.i, xs: true, kind: 'spell', dmg: 0, wy: 'world', qk: 1 }, asked * 60_000 + 1000);
    assert.equal(foe.dead, true);
    return foes.loot.boxes.get(`enc:${foe.i}`).bare;
  };
  assert.equal(await fell(), false);
  assert.equal(seat.events.carry.allowances[STATED_KILLS.name].n, STATED_KILLS.most - 1);
  spend(seat, STATED_KILLS, clock.t);
  assert.equal(await fell(), true);
});

test('unproved kills: an ally its page called up, and foes that fight each other, are paid from their own allowance, and past it from nothing', { skip }, async () => {
  const { foes, clock } = await cellRoom();
  const seat = player();
  const ally = await standFoe(foes, seat, { ally: true, level: 5 }, 1e6);
  const strike = async () => {
    const foe = await standFoe(foes, seat, {}, 1);
    for (let k = 1; !foe.dead && k < 400; k++) foes.swing(seat, { i: ally.i, at: foe.i }, asked * 60_000 + k * 600);
    assert.equal(foe.dead, true);
    return foes.loot.boxes.get(`enc:${foe.i}`).bare;
  };
  assert.equal(await strike(), false);
  assert.deepEqual([kills(seat).length, seat.events.carry.allowances], [1, { [CALLED_KILLS.name]: { n: CALLED_KILLS.most - 1, at: clock.t } }]);
  spend(seat, CALLED_KILLS, clock.t);
  assert.equal(await strike(), true);
  assert.equal(kills(seat).length, 1);
  // the ally a hostile foe fells is nobody's work either
  ally.entity.health = 1;
  const foe = await standFoe(foes, seat, {}, 1e6);
  for (let k = 1; !ally.dead && k < 400; k++) foes.swing(seat, { i: foe.i, at: ally.i }, asked * 60_000 + k * 600);
  assert.deepEqual([ally.dead, ally.unpaid], [true, true]);
});

test('unproved kills: a companion the record lists is the player’s own work, and one it does not list is a called striker', () => {
  const sources = [];
  const foe = { i: 1, led: true, dead: false, trailN: 0, trail: [], ai: { feet: [1, 0, 0], height: 1.8 }, entity: { level: 1, health: 1e9, maxHealth: 1e9, armorValues: new Array(7).fill(60), stats: {}, skills: [] } };
  const room = { key: BAY_CELL, nowMs: 0, foes: [null, foe], rest: { get: () => foe }, log: () => {}, sees: () => true, rolls: () => 0.5, _seat: () => ({ bank: { n: 100, at: 0 } }), _land: (_foe, _seat, dmg, _nowMs, _how, source) => (sources.push(source), dmg) };
  const blows = new AllyBlows(room);
  const WARRIOR = 144;
  const seat = { level: 5, companions: [WARRIOR], shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  blows._standIn = async (species) => ({ mobileType: species, level: 5, career: {}, stats: { strength: 50, agility: 50, luck: 50 }, skills: new Array(35).fill(50), items: [], armorValues: new Array(7).fill(60), minDamage: 1, maxDamage: 2 });
  const strike = (species, n) => blows.blow(seat, { i: 1, xs: true, n, m: species, f: [0, 0, 0] }, 5000 * n);
  return Promise.all([strike(WARRIOR, 1), strike(ORC, 2)]).then(() => assert.deepEqual(sources, [{ companion: WARRIOR }, { companion: ORC, called: true }]));
});

test('unproved kills: a foe walked over a cell’s edge keeps what took its health, and a body no kill was paid for lies empty in the next cell', { skip }, async () => {
  const { foes, clock } = await cellRoom();
  const store = new Map();
  const seat = player({ store });
  spend(seat, STATED_KILLS, clock.t);
  const foe = await standFoe(foes, seat);
  state(foes, seat, foe, 90);
  const body = await standFoe(foes, seat);
  state(foes, seat, body, 1e4);
  const { rec, askN } = foe;
  foes.ledLeft(seat, true);
  const next = await cellRoom(FAR_CELL);
  const there = player({ store });
  const askAgain = (n, more = {}) => next.foes.askStand(there, { n, t: ORC, p: [...HERE], y: null, gender: rec.gender, passive: false, led: true, ...more }, 1000).stood;
  const again = await askAgain(askN);
  assert.deepEqual(again.healthLost, { stated: 90, called: 0, proved: 0 });
  prove(next.foes, there, again, 1e4);
  assert.deepEqual([again.dead, again.unpaid, kills(there).length], [true, true, 0], 'the edge cleared nothing');
  const laid = await askAgain(body.askN, { carry: true });
  assert.deepEqual([laid.dead, laid.unpaid, next.foes.loot.boxes.get(`enc:${laid.i}`).bare], [true, true, true]);
});

test('unproved kills: a world event still counts the foe among its dead, and credits neither its killer nor any other striker', { skip }, async () => {
  const { foes, clock } = await cellRoom();
  const seat = player();
  const mate = player({ account: 'acct0002' });
  foes.bodies = [seat, mate].map((who) => ({ seat: who, feet: HERE }));
  spend(seat, STATED_KILLS, clock.t);
  const foe = await standFoe(foes, seat);
  foe.evt = { k: '17:4:20000', r: 0 };
  seat.roomKey = BAY_CELL;
  prove(foes, mate, foe, 10);
  state(foes, seat, foe, 1e4);
  assert.equal(foe.unpaid, true);
  assert.deepEqual(kills(seat).map(({ nb, w, tg }) => ({ nb, w, tg })), [{ nb: 1, w: [], tg: undefined }]);
  assert.deepEqual(kills(mate), [], 'no share of its Renown');
});
