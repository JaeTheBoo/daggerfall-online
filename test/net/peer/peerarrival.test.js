// A crowd met all at once is let onto the screen a few players a frame, the nearest first (net/peer/peerArrival.js),
// so no one frame builds every figure. These hold the door itself - who is let in, in what order, who waits, who is
// forgotten - and that the range's cut (net/peer/peerRange.js) passes every list through it, on or off.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createPeerArrival, PEER_ARRIVAL, ARRIVALS_A_FRAME } from '../../../src/net/peer/peerArrival.js';
import { createPeerRange } from '../../../src/net/peer/peerRange.js';

const ME = [517, 3, -260];
const peer = (id, dx, dz = 0, dy = 0) => ({ id, shown: { x: ME[0] + dx, y: ME[1] + dy, z: ME[2] + dz } });
const at = (p) => (p.shown ? [p.shown.x, p.shown.y, p.shown.z] : null);
const ids = (list) => list.map((p) => p.id);
const N = ARRIVALS_A_FRAME;
/** `n` players in a row, the first the farthest: the nearest are the last of the list. */
const row = (n, tag = 'p') => Array.from({ length: n }, (_, i) => peer(`${tag}${i}`, 10 + (n - i)));

test('the count is a few a frame, and the switch is on', () => {
  assert.equal(N, 8);
  assert.equal(PEER_ARRIVAL.aFrame, N);
  assert.equal(PEER_ARRIVAL.on, true);
});

test('a street: no more newcomers than the count are let in at once, the very list handed back, nobody waiting', () => {
  const door = createPeerArrival(), gone = new Set();
  const some = row(N);
  assert.equal(door.admit(some, ME, at, gone), some, 'as many as the count: the very list');
  assert.equal(gone.size, 0);
  assert.equal(door.size, N);
  assert.equal(door.admit(some, ME, at, gone), some, 'and the frame after');
  const more = [...some, ...row(N, 'q')];
  assert.equal(door.admit(more, ME, at, gone), more, 'the count again, beside those already in');
  assert.equal(door.size, 2 * N);
  assert.equal(gone.size, 0);
});

test('a crowd: the count nearest are let in each frame, in the list\'s order, the rest waiting; the last frame hands back the very list', () => {
  const door = createPeerArrival();
  const crowd = row(3 * N + 2);   // 26: the nearest are the last
  const last = (k) => ids(crowd).slice(crowd.length - k);
  for (let f = 1; f <= 3; f++) {
    const gone = new Set();
    const got = door.admit(crowd, ME, at, gone);
    assert.notEqual(got, crowd, `frame ${f}: a list of its own`);
    assert.deepEqual(ids(got), last(f * N), `frame ${f}: the ${f * N} nearest, as the list has them`);
    assert.deepEqual([...gone].sort(), ids(crowd).slice(0, crowd.length - f * N).sort(), 'and the rest are said to wait');
    assert.equal(door.size, f * N);
  }
  const gone = new Set();
  assert.equal(door.admit(crowd, ME, at, gone), crowd, 'the last two: every one in, the very list');
  assert.equal(gone.size, 0);
  // one more than the count waits a frame
  const d2 = createPeerArrival(), nine = row(N + 1);
  assert.deepEqual(ids(d2.admit(nine, ME, at)), ids(nine).slice(1), 'one over the count: the farthest waits, and no set of the waiting is needed');
  assert.equal(d2.admit(nine, ME, at), nine);
});

test('nearest on the ground, wherever I stand: height is not distance, either axis counts, a tie goes by the list, one with no place comes last', () => {
  PEER_ARRIVAL.aFrame = 2;
  try {
    const list = [peer('east', 30), peer('north', 0, -12), peer('high', 5, 0, 400), peer('west', -20)];
    assert.deepEqual(ids(createPeerArrival().admit(list, ME, at)), ['north', 'high'], 'the two nearest on the ground');
    const d = createPeerArrival();
    d.admit(list, ME, at);
    assert.equal(d.admit(list, ME, at), list, 'and the other two the frame after');
    const tie = [peer('a', 7), peer('b', -7), peer('c', 0, 7)];
    assert.deepEqual(ids(createPeerArrival().admit(tie, ME, at)), ['a', 'b'], 'at one distance, the first of the list');
    const lost = [{ id: 'nowhere', shown: null }, peer('x', 900), peer('y', 950)];
    assert.deepEqual(ids(createPeerArrival().admit(lost, ME, at)), ['x', 'y'], 'no place: after the farthest');
    assert.deepEqual(ids(createPeerArrival().admit([peer('x', 900), peer('y', 5), peer('z', 1)], null, at)), ['x', 'y'], 'no place of mine: the list\'s order');
  } finally {
    PEER_ARRIVAL.aFrame = N;
  }
});

test('one already in stays in while a crowd arrives, and takes none of the count', () => {
  const door = createPeerArrival();
  const old = [peer('old', 500), peer('older', 800)];
  door.admit(old, ME, at);
  const crowd = [old[0], ...row(2 * N), old[1]];
  const got = ids(door.admit(crowd, ME, at));
  assert.equal(got.length, 2 + N, 'the two and the count');
  assert.equal(got[0], 'old');
  assert.equal(got[got.length - 1], 'older');
  assert.equal(door.admit(crowd, ME, at), crowd, 'the rest the frame after');
});

test('one who leaves the list is forgotten: back with a crowd, they wait their turn as a newcomer', () => {
  const door = createPeerArrival();
  const first = row(N), second = row(N, 'q');
  door.admit(first, ME, at);
  door.admit([...first, ...second], ME, at);
  assert.equal(door.size, 2 * N);
  // the second eight leave on a quiet frame: forgotten
  assert.equal(door.admit(first, ME, at), first);
  assert.equal(door.size, N, 'those gone are not kept');
  // they come back with one more: nine newcomers, so eight this frame
  const back = [...first, ...second, peer('late', 2000)];
  const got = door.admit(back, ME, at);
  assert.equal(got.length, 2 * N, 'the eight who left are newcomers again');
  assert.ok(!ids(got).includes('late'));
  // and one who leaves while a crowd is still arriving is forgotten too
  const d2 = createPeerArrival(), crowd = row(3 * N);
  const in1 = d2.admit(crowd, ME, at)[0];
  const without = crowd.filter((p) => p !== in1);
  d2.admit(without, ME, at);
  assert.equal(d2.size, 2 * N - 1, 'the leaver dropped as the next eight came');
  const again = ids(d2.admit(crowd, ME, at));
  assert.equal(again.length, 3 * N - 1, 'back among nine newcomers: eight are let in');
  assert.ok(again.includes(in1.id), 'the leaver, the nearest of them, among the eight');
});

test('the switch off: every list whole, and nobody remembered when it is turned on again', () => {
  const door = createPeerArrival(), crowd = row(3 * N);
  door.admit(crowd, ME, at);
  PEER_ARRIVAL.on = false;
  try {
    const gone = new Set();
    assert.equal(door.admit(crowd, ME, at, gone), crowd);
    assert.equal(gone.size, 0);
    assert.equal(door.size, 0);
  } finally {
    PEER_ARRIVAL.on = true;
  }
  assert.equal(door.admit(crowd, ME, at).length, N, 'on again: a crowd arrives afresh');
});

test('a count of nothing still lets one in a frame', () => {
  PEER_ARRIVAL.aFrame = 0;
  try {
    const door = createPeerArrival(), three = row(3);
    assert.deepEqual(ids(door.admit(three, ME, at)), ['p2']);
    assert.deepEqual(ids(door.admit(three, ME, at)), ['p1', 'p2']);
    assert.equal(door.admit(three, ME, at), three);
  } finally {
    PEER_ARRIVAL.aFrame = N;
  }
});

test('the range\'s cut passes its list through the door: within the range, past it, and with the cut off', () => {
  // every one within the range: the nearest eight, the rest not on this screen yet
  const near = row(2 * N + 3);
  const pr = createPeerRange();
  const got = pr.cut(near, { me: ME, at, range: 300 });
  assert.deepEqual(ids(got), ids(near).slice(near.length - N), 'the eight nearest of a crowd within the range');
  assert.equal(pr.shows('p0'), false, 'one waiting is not there to press or hear');
  assert.equal(pr.shows(near[near.length - 1].id), true);
  assert.equal(pr.held().size, near.length, 'the range still holds every one within it');
  pr.cut(near, { me: ME, at, range: 300 });
  assert.equal(pr.cut(near, { me: ME, at, range: 300 }), near, 'three frames: the very list');
  assert.equal(pr.shows('p0'), true);
  // some past the range: those are cut for distance, the rest arrive by the count
  const mixed = [...row(N + 1), peer('far', 900), peer('farther', 0, 1200)];
  const p2 = createPeerRange();
  assert.equal(p2.cut(mixed, { me: ME, at, range: 300 }).length, N);
  assert.equal(p2.shows('far'), false, 'cut for distance');
  assert.equal(p2.shows('p0'), false, 'and the farthest newcomer waits');
  assert.deepEqual(ids(p2.cut(mixed, { me: ME, at, range: 300 })), ids(mixed).slice(0, N + 1), 'then every one within the range');
  // the cut off - the travel view, everyone on the card: nobody cut for distance, a crowd still arrives by the count
  for (const [why, o] of [['the travel view', { on: false, me: ME, at, range: 300 }], ['everyone on the card', { me: ME, at, range: 0 }]]) {
    const p3 = createPeerRange(), wide = [...row(N + 2), peer('far', 900)];
    assert.deepEqual(ids(p3.cut(wide, o)), ids(wide).slice(2, N + 2), `${why}: the eight nearest`);
    assert.equal(p3.shows('far'), false, `${why}: the far one waits its turn`);
    assert.equal(p3.cut(wide, o), wide, `${why}: every one the frame after`);
    assert.equal(p3.shows('far'), true);
  }
});
