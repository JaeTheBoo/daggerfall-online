// A Renown level signed while the player stands in a room, on the page (src/net/gsRenownUp.js): the session keeps
// the newest order while the relay would take it (net/online.js heldRenown), and the shadow host sends it up the game
// server's socket once a level, before the report that may show what the layer moved, and again on a new socket.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { OnlineSession } from '../../src/net/online.js';
import { RENOWN_ORDER_KEEP_MS } from '../../src/net/wire.js';

const floor = () => colliderOfPlace({ v: 1, room: 'dungeon:m4242', buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
class FakeSocket {
  static last = null;
  constructor() {
    this.sent = [];
    FakeSocket.last = this;
  }
  send(s) {
    this.sent.push(JSON.parse(s));
  }
  close() {}
}

test('renown, the shadow host: a held order goes up the socket once a level, before the report, and again on a new socket (mutants: the order unsent)', async () => {
  const motor = new PlayerMotor(floor(), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [], weaponRig: () => ({ playerWeapon: { sheathed: false } }), actions: { collectSaveData: () => [] } }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  let clock = 0;
  let held = null;
  const entity = { health: 50, maxHealth: 100, magicka: 0, maxMagicka: 0, fatigue: 10, stats: {} };
  const session = { room: 'dungeon:m4242', mintToken: async () => 'tok', heldRenown: () => held };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => clock, log() {}, entity });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  const hear = (frame) => sock.onmessage({ data: JSON.stringify(frame) });
  hear({ t: 'welcome', stats: { speed: 50, running: 30, swimming: 30 }, foes: true, vt: 1 });
  const tick = () => {
    clock += 300;
    motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  };
  const told = () => sock.sent.filter((f) => f.t === 'renown');
  tick();
  assert.deepEqual(told(), [], 'no order held, none sent');
  held = { order: 'ord-9', lv: 9 };
  entity.health = 60;
  tick();
  assert.deepEqual(told(), [{ t: 'renown', order: 'ord-9' }]);
  const at = sock.sent.findIndex((f) => f.t === 'renown');
  const vit = sock.sent.findLastIndex((f) => f.t === 'vit');
  assert.ok(vit < 0 || vit > at, 'it goes before the report of the same frame');
  tick();
  tick();
  assert.equal(told().length, 1, 'once a level');
  hear({ t: 'welcome', stats: { speed: 50, running: 30, swimming: 30 }, foes: true, vt: 1 });
  tick();
  assert.equal(told().length, 2, 'a socket welcomed again is told again');
});

test('renown, the session: the newest order is held while the relay would take it, and then let go (mutants: the order’s life)', () => {
  const clock = { t: 1_000_000 };
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'mac-0001', secret: 'secret-of-mac-0001', WebSocketImpl: FakeSocket, now: () => clock.t });
  assert.equal(s.heldRenown(), null);
  s.sendRenownOrder('v1.a.b', 7);
  assert.deepEqual(s.heldRenown(), { order: 'v1.a.b', lv: 7 });
  s.sendRenownOrder('v1.a.c', 5);
  assert.deepEqual(s.heldRenown(), { order: 'v1.a.b', lv: 7 }, 'a lower level keeps the higher order');
  clock.t += RENOWN_ORDER_KEEP_MS;
  assert.equal(s.heldRenown(), null, 'past its life the relay would refuse it, and the next hello carries the level');
});
