// The `deed` frame's law (src/net/gsDeedLaw.js), the page's door to it (src/systems/deedDoor.js) and the page's
// pocket shown from the server's roll (src/systems/talk/talk.js pickpocket `told`): what a page writes the server
// reads, a malformed frame is refused, a pocket waits for the server's roll and shows exactly it, and where the
// server runs nothing the page sends nothing and rolls as before.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsDeed, readGsDeedAnswer, deedMarkOf, DEED_ANSWER_MS } from '../../src/net/gsDeedLaw.js';
import { setDeedDoor, deedServed, tellDeed, askPocket, deedHeard, markOf } from '../../src/systems/deedDoor.js';
import { pickpocket } from '../../src/systems/talk/talk.js';
import { PICKPOCKET_DISTANCE } from '../../src/player/activate.js';
import { PICKPOCKET_REACH_M } from '../../game-server/src/seatDeeds.js';

test('deed law: each kind reads as the server takes it, and a malformed frame is refused (mutants: a tone outside the two; a foe\'s number not whole)', () => {
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'pp', q: 3, m: 'p7.1' }), { k: 'pp', q: 3, m: 'p7.1' });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'pp', q: 4, i: 12, xs: 1 }), { k: 'pp', q: 4, i: 12, xs: true });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'tk', m: 's9', c: 2, o: 2 }), { k: 'tk', q: 0, m: 's9', c: 2, o: 2 });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'pl', c: 5, o: 0 }), { k: 'pl', q: 0, c: 5, o: 0 });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'dr', m: '12:3456', sn: 3 }), { k: 'dr', q: 0, m: '12:3456', sn: 3 });
  for (const bad of [
    { k: 'xx', m: 'a' },
    { k: 'pp' },
    { k: 'pp', i: 1.5 },
    { k: 'pp', i: 2, xs: 2 },
    { k: 'pp', m: 'has space' },
    { k: 'pp', m: 'x'.repeat(97) },
    { k: 'tk', m: 's', c: 1, o: 1 },
    { k: 'tk', c: 1, o: 0 },
    { k: 'pl', c: -1, o: 0 },
    { k: 'dr', m: 'd', sn: 256 },
    { k: 'pp', q: -1, m: 'p' },
  ])
    assert.equal(readGsDeed({ t: 'deed', ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsDeedAnswer({ t: 'deed', k: 'pp', q: 1, ok: 1, g: 4 }), { q: 1, ok: true, g: 4, no: false });
  assert.deepEqual(readGsDeedAnswer({ t: 'deed', k: 'pp', q: 1, ok: 0, g: 0, no: 1 }), { q: 1, ok: false, g: 0, no: true });
  assert.equal(readGsDeedAnswer({ t: 'deed', k: 'pp', q: 1, ok: 1, g: 7 }), null, 'past the game\'s six gold');
  assert.equal(deedMarkOf('front door 7'), 'front_door_7');
  assert.equal(PICKPOCKET_REACH_M, Math.round(PICKPOCKET_DISTANCE * 100) / 100, 'steal mode\'s reach, as the page measures it');
});

test('deed door: unserved, nothing goes up; served, a pocket waits for the server\'s roll and a tone is told with its conversation (mutants: the door\'s live word not read)', async () => {
  const sent = [];
  let live = false;
  setDeedDoor({ live: () => live, send: (f) => (sent.push(f), true) });
  try {
    assert.equal(deedServed(), false);
    assert.equal(tellDeed({ k: 'tk', m: 's1', o: 0 }), false);
    assert.equal(await askPocket({ person: {} }), null);
    assert.equal(sent.length, 0, 'nothing went up where the server runs nothing');
    live = true;
    assert.equal(tellDeed({ k: 'tk', m: 's1', o: 0 }), true);
    assert.equal(readGsDeed(sent[0])?.k, 'tk', 'the told frame is one the server reads');
    const who = { _talkSeed: 42 };
    assert.equal(markOf(who), markOf(who), 'a person keeps one mark');
    const waiting = askPocket({ person: who });
    const ask = sent.at(-1);
    assert.deepEqual([ask.k, ask.m, readGsDeed(ask)?.m], ['pp', markOf(who), markOf(who)]);
    assert.equal(deedHeard({ t: 'deed', k: 'pp', q: ask.q, ok: 1, g: 5 }), true);
    assert.deepEqual(await waiting, { ok: true, g: 5 });
    const refused = askPocket({ foe: 3, xs: true });
    assert.deepEqual([sent.at(-1).i, sent.at(-1).xs], [3, 1]);
    deedHeard({ t: 'deed', k: 'pp', q: sent.at(-1).q, ok: 0, g: 0, no: 1 });
    assert.equal(await refused, null, 'no attempt is shown as nothing');
    assert.ok(DEED_ANSWER_MS >= 1000);
  } finally {
    setDeedDoor(null);
  }
});

test('the page\'s pocket shows the server\'s roll exactly, and rolls nothing of its own then (mutants: told not read)', () => {
  const player = { level: 5, skills: Array(35).fill(5), goldPieces: 0, items: [] };
  const dice = () => {
    throw new Error('the page cast a die');
  };
  const gold = pickpocket(player, { rolls: dice, told: { ok: true, g: 3 } });
  assert.deepEqual([gold.success, gold.gold], [true, 3]);
  const nothing = pickpocket(player, { rolls: dice, told: { ok: true, g: 0 }, nothingText: () => 'none' });
  assert.deepEqual([nothing.success, nothing.gold, nothing.message], [true, 0, 'none']);
  const caught = pickpocket({ ...player, crimeCommitted: 0 }, { rolls: dice, told: { ok: false, g: 0 } });
  assert.equal(caught.success, false);
});
