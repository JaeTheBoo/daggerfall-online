// A power's follow-up the game server rolled on a blow it rolled (`fu`, game-server/src/seatPowers.js), as the page
// shows it (scenes/gsShadowHost.js showServedFollowUp): its number on the enhanced HUD, tagged with the power's name,
// as the page's own follow-up raises one. A malformed one raises nothing.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { mountHitNumbers, unmountHitNumbers } from '../../src/ui/hitNumbers.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const KEY = 'dungeon:4242';
/** The numbers' layer on a stub document: every number raised, as [its text, its tag]. */
function numbers() {
  const nodes = [];
  const el = (tag) => {
    const e = {
      tag, children: [], style: { setProperty(k, v) { this[k] = v; } }, dataset: {}, className: '', textContent: '', listeners: {},
      append(...c) { this.children.push(...c); }, isConnected: true, addEventListener(n, f) { this.listeners[n] = f; }, remove() { this.isConnected = false; }, setAttribute() {},
    };
    nodes.push(e);
    return e;
  };
  globalThis.document = { createElement: el, getElementById: () => null, body: el('body') };
  return () => nodes.filter((n) => n.className?.startsWith('hitnum ')).map((n) => [n.textContent, n.children[0]?.textContent ?? null]);
}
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

test('follow-up: a power\'s number the server rolled shows on the page by the power\'s name, and a malformed one shows nothing', async (t) => {
  const had = globalThis.document;
  const raised = numbers();
  t.after(() => {
    unmountHitNumbers();
    globalThis.document = had;
  });
  mountHitNumbers();
  const floor = colliderOfPlace({ v: 1, room: KEY, buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
  const motor = new PlayerMotor(floor, { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [], weaponRig: () => ({ playerWeapon: {} }), actions: { collectSaveData: () => [] } }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const session = { room: 'dungeon:m4242', mintToken: async () => 'tok' };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => 0, log() {} });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await new Promise((r) => setImmediate(r));
  const sock = FakeSocket.last;
  sock.onopen();
  const hear = (frame) => sock.onmessage({ data: JSON.stringify(frame) });
  hear({ t: 'welcome', stats: { speed: 50, running: 30, swimming: 30 }, foes: true });
  hear({ t: 'fu', i: 2, d: 5, w: 'Earthshaker' });
  assert.deepEqual(raised(), [['5', 'Earthshaker']]);
  hear({ t: 'fu', i: 2, d: 5 });
  hear({ t: 'fu', i: 2, d: 0, w: 'Open Hand' });
  assert.deepEqual(raised(), [['5', 'Earthshaker']], 'one with no name, or no number, raises none');
});
