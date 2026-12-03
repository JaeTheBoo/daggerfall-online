// The page says where it stands before an act the home judges by the road's cell (src/net/online.js sayWhere,
// src/systems/practiceDoor.js sayWhere). A lone page's pose waits a minute and a still one's for its heartbeat, and
// the relay tells a realm character's home its cell from the pose it hears, so the pose goes at once, down the page's
// own cell's socket alone. The relay's side is test/server/homeseats_cells.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { OnlineSession, POSE_HZ } from '../../src/net/online.js';
import { PIXEL_UNITS, WORLD_CELL, cellHaloFor, cellRoomOfWire, RELAY_VERSION } from '../../src/net/wire.js';
import { LONE_POSE_MS } from '../../src/net/loneSleep.js';
import { setPracticeHome, setPracticeRoom, sayWhere, wherePixelArgs } from '../../src/systems/practiceDoor.js';
import { mapPixelOfWire } from '../../src/net/wire.js';
import { fakeSocketClass } from '../fakeSocket.mjs';

const UNITS_PER_M = PIXEL_UNITS / 819.2;
const CELL = WORLD_CELL * PIXEL_UNITS;
const quiet = (fn) => { const keep = { log: console.log, info: console.info, warn: console.warn }; console.log = console.info = console.warn = () => {}; try { return fn(); } finally { Object.assign(console, keep); } };
const isPose = (t) => t.startsWith('{"t":"pose"');

/** A session alone at the corner of four cells, in (1,1), every socket open and welcomed, with a clock. */
function loneSession() {
  const { FakeWS, sockets } = fakeSocketClass();
  const clock = { t: 1_000_000 };
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'mac-0001', secret: 'shh-shh-shh-0001', WebSocketImpl: FakeWS, now: () => clock.t });
  const pose = { x: CELL + 100 * UNITS_PER_M, y: 0, z: CELL + 100 * UNITS_PER_M, yaw: 0, pitch: 0, mv: 1 };
  const welcome = (ws) => quiet(() => { ws.open(); ws.receive({ t: 'welcome', id: 'mac-0001', peers: [], v: RELAY_VERSION, gm: 'measure' }); });
  quiet(() => s.join('world:1,1', { ...pose }));
  welcome(sockets[0]);
  quiet(() => s.setHalo(cellHaloFor(Math.floor(pose.x / PIXEL_UNITS), Math.floor(pose.z / PIXEL_UNITS))));
  for (let i = 1; i < sockets.length; i++) welcome(sockets[i]);
  const poses = (ws) => ws.sent.filter(isPose).map((t) => JSON.parse(t).p);
  return { s, sockets, clock, pose, poses };
}

test("the page's place: a lone page that walked on says its pose at once when asked, down its own cell's socket alone, though its minute is not up (mutants: the pose unsent; sent down a halo)", () => {
  const { s, sockets, clock, pose, poses } = loneSession();
  assert.ok(sockets.length > 1, 'it holds its own cell and halos');
  s.sendPose({ ...pose });
  for (const ws of sockets) ws.sent.length = 0;
  // ten seconds north: a lone page holds every pose until its minute is up
  for (let f = 0; f < 10 * POSE_HZ; f++) { clock.t += 1000 / POSE_HZ; pose.z += (4 * UNITS_PER_M) / POSE_HZ; s.sendPose({ ...pose }); }
  assert.ok(10_000 < LONE_POSE_MS);
  assert.equal(poses(sockets[0]).length, 0, 'held: nobody is near');
  assert.equal(s.sayWhere(), true);
  const said = poses(sockets[0]);
  assert.equal(said.length, 1);
  assert.deepEqual([said[0].x, said[0].z], [pose.x, pose.z], 'where it stands now');
  assert.equal(cellRoomOfWire(said[0].x, said[0].z), cellRoomOfWire(pose.x, pose.z));
  for (const ws of sockets.slice(1)) assert.equal(poses(ws).length, 0, 'no halo hears it');
  // standing still, asked again: said again, since the relay may have held the cell back the first time
  assert.equal(s.sayWhere(), true);
  assert.equal(poses(sockets[0]).length, 2);
});

test("the page's place: nothing is said with no pose yet, in a place room, or with the socket down (mutants: said anywhere)", () => {
  const { FakeWS, sockets } = fakeSocketClass();
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'mac-0001', secret: 'shh-shh-shh-0001', WebSocketImpl: FakeWS, now: () => 5 });
  assert.equal(s.sayWhere(), false, 'no room, no pose');
  quiet(() => s.join('town:m1050578', { x: 1, y: 0, z: 1, yaw: 0, pitch: 0, mv: 0 }));
  quiet(() => { sockets[0].open(); sockets[0].receive({ t: 'welcome', id: 'mac-0001', peers: [], v: RELAY_VERSION, gm: 'measure' }); });
  sockets[0].sent.length = 0;
  assert.equal(s.sayWhere(), false, 'a town is a seat of its own: the relay told it at the hello');
  assert.equal(sockets[0].sent.filter(isPose).length, 0);
  const { FakeWS: Opening, sockets: opening } = fakeSocketClass();
  const road = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'mac-0001', secret: 'shh-shh-shh-0001', WebSocketImpl: Opening, now: () => 5 });
  quiet(() => road.join('world:1,1', { x: CELL + 5, y: 0, z: CELL + 5, yaw: 0, pitch: 0, mv: 0 }));
  assert.equal(road.sayWhere(), false, 'its socket is not welcomed yet');
  assert.equal(opening[0].sent.filter(isPose).length, 0);
});

test("the page's place: the door reaches the session only while a home plays the character (mutants: asked with no home)", () => {
  let said = 0;
  setPracticeRoom(() => ({ sayWhere: () => { said++; } }));
  try {
    sayWhere();
    assert.equal(said, 0, 'no home: no act is judged by a cell');
    setPracticeHome(true);
    sayWhere();
    assert.equal(said, 1);
    setPracticeRoom(() => ({}));
    assert.doesNotThrow(() => sayWhere(), 'a session from before the word');
    setPracticeRoom(null);
    assert.doesNotThrow(() => sayWhere());
  } finally {
    setPracticeRoom(null);
    setPracticeHome(false);
  }
});

test("the page's pixel: in its own cell's room the session names the map pixel its pose stands on, the one the relay reads the cell from; elsewhere none, and none with no home (mutants: the pixel named in a place room; named with no home)", () => {
  const { s, pose } = loneSession();
  const pixel = s.wherePixel();
  assert.deepEqual(pixel, mapPixelOfWire(pose.x, pose.z));
  assert.equal(cellRoomOfWire(pose.x, pose.z), `world:${Math.floor(pixel[0] / WORLD_CELL)},${Math.floor(pixel[1] / WORLD_CELL)}`);
  const { FakeWS } = fakeSocketClass();
  const indoors = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'mac-0001', secret: 'shh-shh-shh-0001', WebSocketImpl: FakeWS, now: () => 5 });
  quiet(() => indoors.join('interior:m1050578.3', { x: 1, y: 0, z: 1, yaw: 0, pitch: 0, mv: 0 }));
  assert.equal(indoors.wherePixel(), null, 'a building is its own seat');
  setPracticeRoom(() => s);
  try {
    setPracticeHome(false);
    assert.deepEqual(wherePixelArgs(), {}, 'no home: no act is judged by a cell');
    setPracticeHome(true);
    assert.deepEqual(wherePixelArgs(), { o: pixel });
    setPracticeRoom(() => ({}));
    assert.deepEqual(wherePixelArgs(), {}, 'a session from before the word');
  } finally {
    setPracticeHome(false);
    setPracticeRoom(null);
  }
});
