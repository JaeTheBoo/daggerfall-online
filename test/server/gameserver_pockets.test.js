// The people whose pockets a character may pick (game-server/src/seatDeeds.js pickPocket). The server holds no
// townsfolk, so a person is the page's word, and each character is paid for an allowance of them (allowances.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { seatDeed, PERSON_POCKETS } from '../../game-server/src/seatDeeds.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { SKILLS } from '../../src/systems/skills.js';

const CLOCK = 1_760_000_000_000;
/** A class foe, which has a pocket. */
const BARD = 129;

/** A room whose dice always pinch four coins, on the wall clock `clock`. */
const roomOn = (clock) => {
  const dice = [0, 0.99, 0.5];
  let rolled = 0;
  return { foes: { rolls: () => dice[rolled++ % dice.length], wallMs: () => clock.t, rest: new Map() } };
};
/** A thief on its record, with what the server answers it and what its home is told. */
function thief(store) {
  const seat = { account: 'acct0001', ci: 'r0123456789abcdef0123', name: 'Quill', level: 5, sheet: stockSheet(), sheetFrom: 'record', shadow: { motor: { pos: [0, 0, 0] } }, sent: [], told: [] };
  seat.send = (frame) => seat.sent.push(frame);
  openSeatEvents(seat, (event) => seat.told.push(event), store);
  return seat;
}
const gold = (seat) => seat.told.reduce((sum, event) => sum + (event.gold ?? 0), 0);

test('pockets: made-up people pay the allowance and no more, in any room and on any seat of the character, and a refused one is no attempt', () => {
  const clock = { t: CLOCK };
  const store = new Map();
  const first = thief(store);
  const here = roomOn(clock);
  const pickPeople = (from, to) => {
    for (let k = from; k < to; k++) seatDeed(here, first, { k: 'pp', q: k, m: `nobody:${k}` }, 0);
  };
  pickPeople(0, PERSON_POCKETS.most);
  const uses = first.events.uses.get(SKILLS.Pickpocket);
  assert.ok(uses > 0, 'each was a use of the skill');
  pickPeople(PERSON_POCKETS.most, 5 * PERSON_POCKETS.most);
  assert.equal(gold(first), 4 * PERSON_POCKETS.most);
  assert.equal(first.events.uses.get(SKILLS.Pickpocket), uses);
  assert.deepEqual(first.sent.at(-1), { t: 'deed', k: 'pp', q: 5 * PERSON_POCKETS.most - 1, ok: 0, g: 0, no: 1 });
  // another room and a new socket hand back nothing
  const second = thief(store);
  seatDeed(roomOn(clock), second, { k: 'pp', q: 1, m: 'nobody:0' }, 0);
  assert.equal(gold(second), 0);
  // time does, one at a time
  clock.t += PERSON_POCKETS.everyMs;
  for (let k = 0; k < 3; k++) seatDeed(roomOn(clock), second, { k: 'pp', q: k, m: `someone:${k}` }, 0);
  assert.equal(gold(second), 4);
});

test('pockets: a held foe’s purse is the server’s own to judge, and a person tried before spends nothing', () => {
  const clock = { t: CLOCK };
  const seat = thief(new Map());
  const room = roomOn(clock);
  for (let k = 0; k < 3; k++) seatDeed(room, seat, { k: 'pp', q: k, m: 'p1' }, 0);
  assert.equal(seat.events.carry.allowances[PERSON_POCKETS.name].n, PERSON_POCKETS.most - 1);
  for (let k = 0; k < PERSON_POCKETS.most; k++) seatDeed(room, seat, { k: 'pp', q: k, m: `nobody:${k}` }, 0);
  const spent = gold(seat);
  room.foes.rest.set(3, { t: BARD, dead: false, ai: { feet: [1, 0, 0] }, entity: { level: 5 } });
  seatDeed(room, seat, { k: 'pp', q: 9, i: 3, xs: true }, 0);
  assert.equal(gold(seat), spent + 4);
});
