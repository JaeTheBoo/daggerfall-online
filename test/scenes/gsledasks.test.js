// The page's asks for a held foe that go unanswered, the health a foe held again takes, and the word on a body the
// server gave no list for (scenes/gsLedHost.js, systems/loot/serverBodies.js, scenes/corpseMarker.js). A foe whose
// ask was lost stayed the page's own for the room's life, and a copy weaker than the server's fell first: each left
// an honest kill with an empty body, and nothing said why.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ledRig, ROOM, me } from './ledPoolRig.mjs';
import { LED_REPORT_MS, LED_ASK_AGAIN_MS, LED_ASK_LOST_MS } from '../../src/scenes/gsLedHost.js';
import { unservedBody } from '../../src/systems/loot/serverBodies.js';
import { setStoodRoom } from '../../src/systems/ledDoor.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { openCorpseLoot } from '../../src/scenes/corpseMarker.js';
import { GS_UNSERVED_BODY_TEXT } from '../../src/systems/gsWords.js';

/** The page's frames from `from` to `to`, a report apart. */
const run = (R, from, to) => {
  for (let at = from; at <= to; at += LED_REPORT_MS) R.step(at);
};
const stands = (R) => R.sent.filter((f) => f.t === 'stand');

test('held foes: an ask is given five seconds for its answer', () => {
  assert.equal(LED_ASK_LOST_MS, 5000);
});

test('held foes: an ask no answer came to is forgotten into the refusal’s wait and said again, so no foe stays unasked for good', async (t) => {
  const R = ledRig(t);
  R.host.welcome(true, ROOM);
  R.step(0);
  const rat = await R.pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: 0 });
  assert.equal(stands(R).length, 1);
  const n = stands(R)[0].n;
  run(R, LED_REPORT_MS, LED_ASK_LOST_MS - LED_REPORT_MS);
  assert.equal(stands(R).length, 1, 'while the answer may still come, the ask is not said twice');
  assert.equal(rat._gsAsk, n);
  // the answer is lost: the ask is let go, and the wait of a refusal runs before it is said again
  run(R, LED_ASK_LOST_MS, LED_ASK_LOST_MS + 2 * LED_REPORT_MS);
  assert.deepEqual([rat._gsAsk, stands(R).length], [null, 1]);
  // an answer that comes now names a copy this page no longer waits on: the server is told to let it go
  assert.equal(R.host.stood({ t: 'stood', n, i: 9 }), false);
  assert.deepEqual(R.last('gone'), { t: 'gone', i: 9 });
  assert.equal(R.host.door.held(rat), false);
  // its answer said once more, and one to a number this page never asked with, are left alone: another asker's
  const gones = R.sent.filter((f) => f.t === 'gone').length;
  R.host.stood({ t: 'stood', n, i: 9 });
  R.host.stood({ t: 'stood', n: n + 4000, i: 11 });
  assert.equal(R.sent.filter((f) => f.t === 'gone').length, gones);
  run(R, LED_ASK_LOST_MS + 3 * LED_REPORT_MS, LED_ASK_LOST_MS + LED_ASK_AGAIN_MS + 4 * LED_REPORT_MS);
  assert.equal(stands(R).length, 2, 'asked for again after the wait');
  R.host.stood({ t: 'stood', n: stands(R)[1].n, i: 3 });
  assert.equal(R.host.door.held(rat), true);
  // a held foe's ask is answered: it is never taken for lost
  run(R, 20_000, 20_000 + LED_ASK_LOST_MS + 4 * LED_REPORT_MS);
  assert.deepEqual([R.host.door.held(rat), stands(R).length, rat._gsAsk], [true, 2, stands(R)[1].n]);
});

test('held foes: a refusal’s answer starts the same wait, twice as long each time', async (t) => {
  const R = ledRig(t);
  R.host.welcome(true, ROOM);
  R.step(0);
  await R.pool.spawnFoe(0, [110, 0, 210], { feetGiven: true, yaw: 0 });
  R.host.stood({ t: 'stood', n: stands(R)[0].n, no: 1 });
  run(R, LED_REPORT_MS, LED_ASK_AGAIN_MS - LED_REPORT_MS);
  assert.equal(stands(R).length, 1);
  run(R, LED_ASK_AGAIN_MS, LED_ASK_AGAIN_MS + 2 * LED_REPORT_MS);
  assert.equal(stands(R).length, 2);
  const at = R.clock.now;
  R.host.stood({ t: 'stood', n: stands(R)[1].n, no: 1 });
  run(R, at + LED_REPORT_MS, at + 2 * LED_ASK_AGAIN_MS - LED_REPORT_MS);
  assert.equal(stands(R).length, 2, 'the second wait is twice the first');
  run(R, at + 2 * LED_ASK_AGAIN_MS, at + 2 * LED_ASK_AGAIN_MS + 2 * LED_REPORT_MS);
  assert.equal(stands(R).length, 3);
});

test('held foes: a foe let go and held again takes the health the server holds whole, and is never raised after', async (t) => {
  const R = ledRig(t);
  const rat = await R.heldFoe({ health: 30 });
  R.host.foes({ x: [{ i: 1, h: 24, d: 0 }] });
  assert.equal(rat.entity.health, 24);
  // a new room: the foe is the page's own, and the page's own blow lands on its copy alone
  R.host.welcome(true, ROOM);
  assert.equal(R.host.door.held(rat), false);
  R.pool.damageFoe(rat, 9, me, null, { kind: 'melee' });
  assert.equal(rat.entity.health, 15);
  R.step(1000);
  R.host.stood({ t: 'stood', n: R.last('stand').n, i: 2 });
  R.host.foes({ x: [{ i: 2, ld: 1, an: R.last('stand').n, ao: 'mac-0001', h: 24, k: 30, d: 0 }] });
  assert.equal(rat.entity.health, 24, 'the copy stands on the server’s health, so it cannot fall before the server’s foe');
  R.host.foes({ x: [{ i: 2, h: 20, d: 0 }] });
  R.host.foes({ x: [{ i: 2, h: 22, d: 0 }] });
  assert.equal(rat.entity.health, 20, 'held, it follows the server down and is not raised');
});

test('held foes: a body the server gave no list for says so the first time it is opened, and a plain empty body says its own line', (t) => {
  setStoodRoom('world:3,4');
  setActHome({ act: async () => ({}) }, {});
  t.after(() => {
    setActHome(null);
    setStoodRoom(null);
  });
  const said = [];
  const body = { dead: true, corpse: true, entity: { items: [{ name: 'a page’s own roll' }] } };
  assert.equal(unservedBody(body.entity), true);
  assert.deepEqual([body.entity.items.length, body.entity._gsUnserved], [0, true]);
  openCorpseLoot(body, { playerEntity: { items: [] }, say: (line) => said.push(line) });
  assert.deepEqual(said, [GS_UNSERVED_BODY_TEXT]);
  assert.equal(body.corpseDisabled, true, 'and it is no target after, as any emptied body');
  const plain = { dead: true, corpse: true, entity: { items: [] } };
  openCorpseLoot(plain, { playerEntity: { items: [] }, say: (line) => said.push(line) });
  assert.equal(said[1], 'The body has no treasure.');
  assert.ok(GS_UNSERVED_BODY_TEXT.split(/\s+/).length <= 25);
});
