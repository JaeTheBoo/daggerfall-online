// A hunter's mark carried over a cell's edge (game-server/src/ledCarry.js, restEncounters.js _standAgain): a cell of
// the open world is a room of its own, so the mark at its holder's heels is carried to the next cell and stood there
// again from what it was first built from. Its fall there still tells its holder the mark's flag (`hm`,
// seatEvents.js markOf), which the home's kill rows earn the mark's purse by; another's blow on it tells that one none.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const CELL = 'world:12,27';
const HERE = [10000, -3, 21800];
const RAT = 0;
const WALL = 1_700_000_000_000;

/** A seat of a realm character whose body stands at `pos`, every event the server tells it kept in `told`. */
const seatAt = (/** @type {number[]} */ pos, /** @type {Map<string, any>} */ store, /** @type {any[]} */ told, account = 'acct-1') => {
  const seat = /** @type {any} */ ({ rid: `rid-${account}-${Math.random()}`, account, ci: `r${account.padEnd(20, '0')}`, name: account, sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...pos] } }, send: () => {} });
  openSeatEvents(seat, (/** @type {any} */ ev) => told.push(ev), store);
  return seat;
};
async function roomAt() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  foes.loot.clock = () => WALL;
  return foes;
}
/** The page's ask for the week's mark as gsWire reads it: an elite, a leader, its kind's own drop. */
const markAsk = (/** @type {number} */ n, /** @type {number[]} */ p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, elite: true, traits: 0, leader: 1, ownDrop: true, ...more });
const kill = (/** @type {any} */ foes, /** @type {any} */ seat, /** @type {any} */ f) => {
  f.entity.health = 0.001;
  for (let t = 4000; !f.dead && t < 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};
const kills = (/** @type {any[]} */ told) => told.filter((ev) => ev.k === 'kill').map((ev) => `${ev.k}${ev.as ? ' as' : ''}${ev.hm ? ' hm' : ''}`);

test("a hunter's mark carried over a cell's edge: stood again in the next cell, its fall by its holder's blow still tells the holder the mark's flag; a plain elite carried tells none (mutants: the carried record loses the mark; markOf reads the first build alone)", { skip: !files }, async () => {
  const store = new Map();
  const told = /** @type {any[]} */ ([]);
  const first = await roomAt();
  const seat = seatAt(HERE, store, told);
  const mark = await first.askStand(seat, markAsk(4, HERE), 1000).stood;
  const elite = await first.askStand(seat, markAsk(5, HERE, { leader: undefined, ownDrop: undefined }), 1000).stood;
  assert.ok(mark && elite);
  mark.entity.health = Math.max(1, Math.floor(mark.entity.maxHealth / 2));
  // over the edge: both carried, the room left empty
  assert.equal(first.ledLeft(seat, true), 2);
  const next = await roomAt();
  const there = seatAt(HERE, store, told);
  const again = await next.askStand(there, markAsk(4, HERE), 1000).stood;
  const plain = await next.askStand(there, markAsk(5, HERE, { leader: undefined, ownDrop: undefined }), 1000).stood;
  assert.equal(again.entity.health, mark.entity.health, 'the same mark, with its wounds');
  assert.equal(again.hunt, undefined, 'no new ask stood it: the mark is its carried record');
  kill(next, there, again);
  kill(next, there, plain);
  assert.deepEqual(kills(told), ['kill hm', 'kill'], "the mark's fall tells its holder `hm`; the plain elite's none");
});

test("a hunter's mark carried over a cell's edge and felled there by another's blow: the killer is told no mark's flag, since the copy is the holder's own (mutant: any killer of a carried mark is told `hm`)", { skip: !files }, async () => {
  const store = new Map();
  const told = /** @type {any[]} */ ([]);
  const first = await roomAt();
  const holder = seatAt(HERE, store, told);
  await first.askStand(holder, markAsk(4, HERE), 1000).stood;
  first.ledLeft(holder, true);
  const next = await roomAt();
  const there = seatAt(HERE, store, told);
  const again = await next.askStand(there, markAsk(4, HERE), 1000).stood;
  const other = seatAt(HERE, new Map(), told, 'acct-2');
  kill(next, other, again);
  const theirs = told.filter((ev) => ev.k === 'kill' && ev.ci === other.ci);
  assert.equal(theirs.length, 1);
  assert.equal(theirs[0].hm, undefined, "another's blow on the holder's mark is no mark of the killer's");
});
