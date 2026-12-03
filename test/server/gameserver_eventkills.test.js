// A world event's held foes on the game server (game-server/src/restEncounters.js, seatEvents.js tellKill): the
// foe keeps the event's tag from its ask, its kill is told with the tag, and an event's pack is counted apart from
// every other foe a page asks for, so no foe of an honest event is refused for the pack's size.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { LED_ASKED_STANDING_MAX, LED_OWN_TOLD_MAX } from '../../game-server/src/restEncounters.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { ownEventValid } from '../../src/net/realm/ownedFields.js';
import { eventKillOf, EVENT_STANDING_MAX, EVENT_ASKS_PER_WINDOW, EVENT_ASKS_WINDOW_MS, EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { SHARED_FOES_MAX } from '../../src/systems/dungeon/roomEncounters.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const skip = !files;
const CELL = 'world:12,27';
const HERE = [10000, -3, 21800];
const RAT = 0;
const RAID = '3:7:600';

/** A seat whose body stands at `pos`, with the events its room tells for it. */
const seatAt = (pos, account) => {
  const sent = [];
  const told = [];
  const seat = { rid: `rid-${account}`, account, ci: `r${'0a'.repeat(10)}`, roomKey: CELL, name: account, sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...pos] } }, send: (f) => sent.push(f), sent, told };
  openSeatEvents(seat, (ev) => told.push(ev), new Map());
  return seat;
};
async function cell() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}
/** An ask as the wire reads it off a page's frame. */
const ask = (n, more = {}) => readGsStand({ t: 'stand', n, m: RAT, p: [...HERE], ld: 1, ...more });
const kill = (foes, seat, f, from = 4000) => {
  f.entity.health = 0.001;
  for (let t = from; !f.dead && t < from + 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};
const kills = (seat) => seat.told.filter((ev) => ev.k === 'kill');

test('event kills: a held foe keeps its event’s tag, and its kill is told with the tag, the room, the account, its health and who else struck it', { skip }, async () => {
  const room = await cell();
  const me = seatAt(HERE, 'acct-me');
  const mate = seatAt(HERE, 'acct-mate');
  const raider = await room.askStand(me, ask(1, { ek: RAID }), 1000).stood;
  assert.deepEqual(raider.evt, { k: RAID, r: EVENT_ROLE_PACK });
  const plain = await room.askStand(me, ask(2), 1000).stood;
  assert.equal(plain.evt, undefined);
  // my mate strikes it, then my blow kills it
  room._land(raider, mate, 1, 2000);
  assert.equal(raider.dead, false);
  kill(room, me, raider);
  const told = kills(me);
  assert.equal(told.length, 1);
  const h = Math.round(raider.entity.maxHealth);
  assert.deepEqual(told[0], { ci: me.ci, k: 'kill', t: RAT, l: told[0].l, rg: told[0].rg, e: RAID, r: EVENT_ROLE_PACK, q: CELL, a: 'acct-me', h, w: ['acct-mate'] });
  assert.ok(ownEventValid({ s: 1, ...told[0] }), 'the feed and the door take it');
  assert.deepEqual(eventKillOf({ s: 1, ...told[0] }), { s: 1, ci: me.ci, a: 'acct-me', e: RAID, r: EVENT_ROLE_PACK, t: RAT, h, w: ['acct-mate'] });
  assert.equal(kills(mate).length, 0, 'the kill is its killer’s');
  // a foe of no event is told as it always was
  kill(room, me, plain, 70_000);
  assert.deepEqual(Object.keys(kills(me)[1]).sort(), ['ci', 'k', 'l', 'rg', 't']);
});

test('event kills: the chief’s role is the server’s own mark where it holds one, and its page’s word where it holds none', { skip }, async () => {
  const room = await cell();
  const me = seatAt(HERE, 'acct-me');
  const leader = await room.askStand(me, ask(1, { ek: RAID, z: 1, rl: 1 }), 1000).stood;
  assert.equal(leader.evt.r, EVENT_ROLE_CHIEF, 'a raid’s leader by the mark the server built it with');
  const boss = await room.askStand(me, ask(2, { ek: 's.ab12cd34ef', sb: 1, hp: 500 }), 1000).stood;
  assert.equal(boss.evt.r, EVENT_ROLE_CHIEF);
  const named = await room.askStand(me, ask(3, { ek: 's.ab12cd34ef', er: 1 }), 1000).stood;
  assert.equal(named.evt.r, EVENT_ROLE_NAMED, 'a plain foe its page calls the chief is told as that and no more');
  kill(room, me, boss);
  assert.deepEqual([kills(me)[0].r, kills(me)[0].h], [EVENT_ROLE_CHIEF, 500], 'the health it stood on');
});

test('event kills: a death no seat’s blow gave is told for the seat that asked for the foe, marked as no blow of its own', { skip }, async () => {
  const room = await cell();
  const me = seatAt(HERE, 'acct-me');
  const raider = await room.askStand(me, ask(1, { ek: RAID }), 1000).stood;
  const plain = await room.askStand(me, ask(2), 1000).stood;
  room._land(raider, null, 1e9, 5000);
  room._land(plain, null, 1e9, 5000);
  assert.equal(raider.dead && plain.dead, true);
  assert.equal(kills(me).length, 1, 'a foe of no event that fell to nobody is told to nobody');
  assert.deepEqual([kills(me)[0].e, kills(me)[0].nb, kills(me)[0].a], [RAID, 1, 'acct-me']);
  // an asker that has left hears nothing
  const gone = seatAt(HERE, 'acct-gone');
  const theirs = await room.askStand(gone, ask(1, { ek: RAID }), 1000).stood;
  gone.left = true;
  room._land(theirs, null, 1e9, 6000);
  assert.equal(kills(gone).length, 0);
});

test('event kills: an event’s pack stands whole beside a full pack of plain foes, each bound its own, and the asker’s frame carries every one', { skip }, async () => {
  const room = await cell();
  const me = seatAt(HERE, 'acct-me');
  const PLAIN = LED_ASKED_STANDING_MAX;
  for (let n = 1; n <= PLAIN; n++) assert.ok(await room.askStand(me, ask(n), 1000 + n * 2000).stood, `plain ${n}`);
  assert.equal(room.askStand(me, ask(99), 70_000).refused, 'the asker has its most standing');
  // the event's foes are not held to the plain pack's bound, nor to its pace
  for (let n = 1; n <= EVENT_STANDING_MAX; n++) assert.ok(await room.askStand(me, ask(100 + n, { ek: RAID }), 70_000).stood, `event foe ${n}`);
  assert.deepEqual([room.rest.eventsOf('acct-me', false), room.rest.held('acct-me')], [EVENT_STANDING_MAX, EVENT_STANDING_MAX + PLAIN]);
  assert.equal(room.askStand(me, ask(200, { ek: RAID }), 70_000).refused, 'the asker has its most standing', 'the event’s own bound');
  assert.equal(room.askStand(me, ask(201), 90_000).refused, 'the asker has its most standing', 'and the plain pack’s');
  // another account's pack is its own
  const mate = seatAt(HERE, 'acct-mate');
  assert.ok(await room.askStand(mate, ask(1, { ek: RAID }), 70_000).stood);
  // every one of mine rides my frame, past what one frame carried before
  assert.ok(LED_OWN_TOLD_MAX >= EVENT_STANDING_MAX + 2 * PLAIN && EVENT_STANDING_MAX + PLAIN > SHARED_FOES_MAX);
  const data = room.frame(71_000, true);
  const mine = (room.seatFrame(data, me)?.x ?? []).filter((r) => r.ao === me.rid);
  assert.equal(mine.length, EVENT_STANDING_MAX + PLAIN);
  // one of the event's falls: its place is free at once, before any frame tells its body
  const one = [...room.rest.values()].find((f) => f.evt && f.asker === 'acct-me');
  kill(room, me, one, 80_000);
  assert.ok(await room.askStand(me, ask(300, { ek: RAID }), 150_000).stood, 'a body takes no foe’s place in the pack');
});

test('event kills: asks for an event’s foes are bounded by a window an event’s pace never meets', { skip }, async () => {
  const room = await cell();
  const me = seatAt(HERE, 'acct-me');
  let stood = 0;
  let refused = null;
  // each foe is taken down as soon as it stands, so only the window can refuse
  for (let n = 1; n <= EVENT_ASKS_PER_WINDOW + 1; n++) {
    const answer = room.askStand(me, ask(n, { ek: RAID }), 1000);
    if (answer.refused) {
      refused = answer.refused;
      break;
    }
    const f = await answer.stood;
    stood++;
    room.ledGone(me, { i: f.i });
  }
  assert.deepEqual([stood, refused], [EVENT_ASKS_PER_WINDOW, 'too many asks']);
  assert.ok(await room.askStand(me, ask(999, { ek: RAID }), 1000 + EVENT_ASKS_WINDOW_MS).stood, 'and again once the window has passed');
  assert.ok(await room.askStand(me, ask(998), 1000).stood, 'a plain foe’s asks are counted apart');
});
