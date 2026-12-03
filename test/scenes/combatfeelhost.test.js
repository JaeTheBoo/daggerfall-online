// The page's combat feel (src/scenes/combatFeelHost.js): off until `?perf=combat` or the console's getter, then fed by
// the session's blows, a room host's foes and the shadow host's socket; and its readout (src/ui/combatFeelReadout.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { startCombatFeel, perfCombat, COMBAT_FEEL_GLOBAL } from '../../src/scenes/combatFeelHost.js';
import { combatFeelText, mountCombatFeelReadout } from '../../src/ui/combatFeelReadout.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { perfOn } from '../../src/render/perfMeter.js';
import { GS_FOE_OWNER } from '../../src/net/gsWire.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const DUNGEON = 'dungeon:m123';

/** A page's pieces, the frame loop stepped by hand. */
function page({ search = '' } = {}) {
  const clock = { at: 0 };
  const frames = [];
  const mounted = [];
  const blows = [];
  const applied = [];
  const session = { id: 'pme0001', room: DUNGEON, sendHit: (data) => blows.push(data) };
  const modes = { mode: 'dungeon', applyDungeonFoes: (id, data) => applied.push([id, data]) };
  const win = {};
  const host = startCombatFeel({
    session: () => session,
    modes,
    search,
    win,
    raf: (step) => frames.push(step),
    now: () => clock.at,
    mount: (read) => mounted.push(read),
  });
  const frame = (ms = 16) => {
    clock.at += ms;
    frames.shift()?.(clock.at);
  };
  return { host, session, modes, win, frames, mounted, blows, applied, clock, frame };
}

test('combat feel host: off by default - no loop, no readout, no feel, and the socket frames go nowhere', () => {
  const { host, frames, mounted, modes, session, blows } = page();
  assert.equal(host.feel, null);
  assert.equal(frames.length, 0, 'no frame loop');
  assert.equal(mounted.length, 0, 'no readout');
  host.said({ t: 'hit', i: 1, kind: 'melee' });
  host.heard({ t: 'welcome', foes: true, rt: 1 });
  const sent = [];
  host.pump((frame) => sent.push(frame));
  assert.deepEqual(sent, []);
  session.sendHit({ i: 1, kind: 'melee' });
  assert.equal(blows.length, 1);
  assert.equal(modes.applyDungeonFoes.name, 'applyDungeonFoes', 'the door is left alone');
});

test('combat feel host: the console getter turns it on and answers the measures as one plain object', () => {
  const { host, win, frames, mounted } = page();
  const snap = win[COMBAT_FEEL_GLOBAL];
  assert.ok(host.feel, 'on from the first read');
  assert.equal(frames.length, 1, 'its frame loop runs');
  assert.equal(mounted.length, 0, 'the readout is the query door alone');
  assert.deepEqual(Object.keys(snap), ['windowS', 'served', 'fighting', 'measures', 'counts']);
  assert.deepEqual(JSON.parse(JSON.stringify(snap)), snap);
});

test("combat feel host: ?perf=combat shows the readout and measures a room host's blows, foes and frames", () => {
  const { host, mounted, modes, session, frame, blows } = page({ search: '?world&perf=combat' });
  assert.equal(mounted.length, 1);
  frame();
  modes.applyDungeonFoes('phost01', { k: DUNGEON, f: [{ i: 3, h: 20, g: 'pme0001' }] });
  session.sendHit({ i: 3, kind: 'melee' });
  frame(16);
  frame(17);
  modes.applyDungeonFoes('phost01', { k: DUNGEON, f: [{ i: 3, h: 12 }] });
  modes.applyDungeonFoes(GS_FOE_OWNER, { k: DUNGEON, f: [{ i: 3, h: 1 }] });
  const snap = mounted[0]();
  assert.equal(blows.length, 1, 'the blow still goes to the relay');
  assert.deepEqual([snap.measures.blow.n, snap.measures.blow.p50], [1, 33]);
  assert.equal(snap.counts.foesFrames, 2, "the game server's frames are heard on its socket, not through the door");
  assert.equal(snap.measures.frame.n, 2);
  assert.equal(host.feel.served, false);
});

test("combat feel host: a blow is noted once however many times the session's door is wrapped, its own wrap outermost", () => {
  const { host, session, frame, win } = page();
  assert.ok(win[COMBAT_FEEL_GLOBAL]);
  frame();
  const inner = session.sendHit;
  session.sendHit = (data) => (data.kind === 'arrow' ? true : inner(data));
  frame();
  host.heard({ t: 'welcome', foes: true });
  host.said({ t: 'shot', n: 1 });
  session.sendHit({ i: 2, kind: 'arrow' });
  session.sendHit({ i: 2, kind: 'melee' });
  session.sendHit({ i: 2, kind: 'melee', own: 1 });
  host.heard({ t: 'foes', data: { k: DUNGEON, f: [{ i: 2, h: 10 }] } });
  host.heard({ t: 'foes', data: { k: DUNGEON, f: [{ i: 2, h: 4 }] } });
  const snap = win[COMBAT_FEEL_GLOBAL];
  assert.equal(snap.measures.shot.n, 1, 'the arrow the inner door drops still named its foe');
  assert.equal(snap.counts.blows, 0, 'served: a melee blow counts by its hit frame, which the gs foes host sends');
});

test('combat feel host: the shadow host hands it each frame it sends and hears, and asks a round trip through it', async () => {
  const floor = colliderOfPlace({
    v: 1,
    room: DUNGEON,
    buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }],
  });
  const motor = new PlayerMotor(floor, { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const sockets = [];
  class Sock {
    constructor() {
      this.sent = [];
      sockets.push(this);
    }
    send(text) {
      this.sent.push(JSON.parse(text));
    }
    close() {}
  }
  const said = [];
  const heard = [];
  const feel = {
    said: (frame) => said.push(frame.t),
    heard: (frame) => heard.push(frame.t),
    pump: (send) => send({ t: 'rt', n: 1 }),
  };
  const session = { room: DUNGEON, mintToken: async () => 'tok' };
  createGsShadowHost(motor, () => session, null, {
    url: 'ws://gs:1',
    WebSocketImpl: Sock,
    now: () => 0,
    log: () => {},
    feel,
  });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  await new Promise((resolve) => setImmediate(resolve));
  const sock = sockets[0];
  sock.onopen();
  sock.onmessage({ data: JSON.stringify({ t: 'welcome', stats: {}, rt: 1 }) });
  motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
  assert.deepEqual(heard, ['welcome']);
  assert.ok(said.includes('rt'), 'the ask went through the socket');
  assert.ok(sock.sent.some((frame) => frame.t === 'rt'));
});

test('combat feel: the query doors - ?perf=combat is its own, and leaves the GPU meter off', () => {
  assert.equal(perfCombat('?world&perf=combat'), true);
  assert.equal(perfCombat('?perf'), false);
  assert.equal(perfOn('?world&perf=combat'), false);
  assert.equal(perfOn('?perf'), true);
  assert.equal(perfOn('?perf=zones'), true);
  assert.equal(perfOn('?perf=combatant'), true);
});

test('combat feel readout: one short line a measure, p50/p95/p99, a dash for none; mounted, redrawn and taken down', () => {
  const one = (n, p50, p95, p99, unit = 'ms') => ({ unit, n, p50, p95, p99 });
  const none = one(0, null, null, null);
  const snap = {
    windowS: 60,
    served: true,
    fighting: true,
    measures: {
      roundTrip: one(40, 42, 55.5, 80),
      blow: one(12, 95, 150, 190),
      shot: none,
      cast: none,
      take: one(2, 61, 70, 70),
      foeBlow: one(3, 180, 240, 260),
      foeGap: one(90, 100, 120, 180),
      snap: one(50, 0.21, 0.6, 1.4, 'm'),
      fix: none,
      frame: one(500, 16.7, 25, 33.3),
    },
    counts: { unanswered: 1, takesRefused: 0, snapsFar: 0, fixes: 0, fixesPerMinute: 0, cuts: 0 },
  };
  const text = combatFeelText(snap);
  const lines = text.split('\n');
  assert.equal(lines[0], 'combat 60 s, server, fighting');
  assert.equal(lines[1], 'round trip 42/56/80 ms');
  assert.equal(lines[2], 'blow 95/150/190 ms (12, 1 unanswered)');
  assert.equal(lines[3], 'shot -  cast - ms');
  assert.equal(lines[7], 'snap 0.21/0.60/1.4 m (0 far)');
  assert.equal(lines.at(-1), 'frame 17 ms, 1% 33 ms');
  for (const line of lines) assert.ok(line.split(' ').length <= 12, line);
  const children = [];
  const doc = {
    body: { appendChild: (node) => children.push(node) },
    createElement: () => ({
      style: {},
      remove() {
        children.length = 0;
      },
    }),
  };
  let reads = 0;
  const read = () => {
    reads++;
    return snap;
  };
  const dispose = mountCombatFeelReadout(read, { doc, every: 60_000 });
  assert.equal(children.length, 1);
  assert.equal(children[0].textContent, text);
  assert.equal(reads, 1);
  dispose();
  assert.equal(children.length, 0);
  assert.doesNotThrow(() => mountCombatFeelReadout(() => snap, { doc: null })(), 'no page, no readout');
});
