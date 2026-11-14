// A world event's foe asked of the game server with its event's tag (scenes/gsEventTag.js, scenes/gsLedHost.js
// `stand`): a raid's raider and a staff event's monster carry their event's key from the spawner that stood them,
// and the server tells the event's ledger each one it kills. The spawner tags its foe just after the pool asks for
// it, so the first ask of a foe no save carries waits one report.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsLedHost } from '../../src/scenes/gsLedHost.js';
import { eventAsk, eventTagOf, eventRetagged, eventKey } from '../../src/scenes/gsEventTag.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { staffEventKey } from '../../src/net/staffEvent/staffEventLaw.js';
import { EVENT_ROLE_PACK } from '../../src/net/eventKillLaw.js';

const RAID = '3:7:600';
const CELL = 'world:12,27';

/** A led host in a cell of the open world, its frames kept, and a pool that numbers its foes in order. */
function cell() {
  const sent = [];
  const host = createGsLedHost({ mode: 'exterior' }, { send: (f) => sent.push(f) > 0, selfId: () => 'me', frameOf: () => ({ at: [0, 0, 0] }), now: () => 0, log: () => {} });
  host.welcome(true, CELL);
  const foes = [];
  const pool = { list: () => foes, numberOf: (f) => foes.indexOf(f) + 1 };
  const foe = (more = {}) => {
    const f = { mobileType: 7, entity: {}, ai: { feet: [5, 0, 5], yaw: 0 }, gender: 'male', ...more };
    foes.push(f);
    return f;
  };
  return { host, pool, foe, sent, asks: () => sent.filter((f) => f.t === 'stand') };
}

test('event tag: a raid’s raider and a staff event’s monster name their event, and nothing else does', () => {
  assert.equal(eventTagOf({ raidKey: RAID }), RAID);
  assert.equal(eventTagOf({ raidKey: staffEventKey('ab12cd34ef') }), 's.ab12cd34ef');
  for (const none of [{}, { raidKey: null }, { raidKey: 'a b' }, null]) assert.equal(eventTagOf(none), null);
  assert.deepEqual(eventAsk({ raidKey: RAID }), { ek: RAID });
  assert.deepEqual(readGsStand({ t: 'stand', n: 1, m: 7, p: [0, 0, 0], ld: 1, ...eventAsk({ raidKey: RAID }) }).event, { k: RAID, r: EVENT_ROLE_PACK }, 'the wire reads what the page asks');
});

test('event tag: a foe no save carries is asked a report after it stands, with the tag its spawner gave it then', () => {
  const { host, pool, foe, asks } = cell();
  const raider = foe({ transient: true });
  assert.equal(host.door.stand(raider, pool), false, 'its spawner has not tagged it yet');
  raider.raidKey = RAID;
  assert.equal(host.door.stand(raider, pool), true);
  assert.equal(asks().at(-1).ek, RAID);
  // a foe of no event waits the one report too, and is asked as it always was
  const plain = foe({ transient: true });
  assert.equal(host.door.stand(plain, pool), false);
  assert.equal(host.door.stand(plain, pool), true);
  assert.equal(asks().at(-1).ek, undefined);
  // a foe a save stands is asked at once
  const kept = foe();
  assert.equal(host.door.stand(kept, pool), true);
});

test('event tag: my held foe tagged after its ask is let go, so the copy the server holds is the event’s', () => {
  const f = { _gsOwn: true, dead: false, raidKey: null };
  f._gsEvent = eventKey(f);
  assert.equal(eventRetagged(f), false);
  f.raidKey = RAID;
  assert.equal(eventRetagged(f), true);
  assert.equal(eventRetagged({ ...f, _gsOwn: false }), false, 'a puppet is its owner’s to ask for');
  assert.equal(eventRetagged({ ...f, dead: true }), false);
});
