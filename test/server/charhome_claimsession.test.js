// A home judges each page by the claims mode it booted under (server/src/homeClaimSession.js, src/net/realm/
// claimSession.js). Over the real vault and account service, with the home's object state and socket faked: the
// setting moves while a page plays, and the page's own pieces stay, its session ends after a kept checkpoint, and
// its next boot is judged under the new mode.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { CLAIMS_GRACE_MS, CLAIMS_CHECKPOINT_ROOM_MS } from '../../src/net/realm/claimSession.js';
import { sessionClaimMode } from '../../server/src/homeClaimSession.js';
import { standHome, skew, fakeSocket } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const torch = () => ({ group: 'UselessItems2', templateIndex: 247, currentCondition: 30, maxCondition: 30 });
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });

/** A frame `frame` to home `H` on socket `ws`, as a page sends it. @param {any} H @param {any} frame @param {any} [ws] */
const sendOn = (H, frame, ws = H.ws) => H.home.webSocketMessage(ws, JSON.stringify(frame));
/** A checkpoint of `items` on socket `ws`, numbered `n`. @param {any} H @param {number} n @param {any[]} items @param {any} [ws] */
const checkpointOn = (H, n, items, ws = H.ws) =>
  sendOn(H, { t: 'ck', n, ca: H.home.held.owned.tn, i: 0, of: 1, d: JSON.stringify({ ...H.kept(), items }) }, ws);
/** A hello on a new socket: a boot names no change applied, a reconnect names the last. @param {any} H @param {boolean} booting */
async function helloOn(H, booting) {
  const ws = fakeSocket(H.state, H.a.character);
  skew.ms += 1000;
  await sendOn(H, { t: 'hello', hv: HOME_LAW_V, tok: await H.mint(), ...(booting ? {} : { ca: H.home.held.owned.tn }) }, ws);
  return ws;
}

test('claim session: a page booted under off keeps its own pieces when the setting goes to on, and is judged as it booted', async () => {
  const H = await standHome(null, { items: [torch(), sword()] });
  assert.deepEqual(H.home.held.heldClock.cm, { m: 'off' }, 'the boot is on record');
  H.env.CLAIMS = 'on';
  assert.equal(sessionClaimMode(H.home), 'off');
  // its checkpoint holds the torch and sword it had, with no ids, and a torch it picked up: none is the home's to drop
  await checkpointOn(H, 1, [torch(), sword(), torch()]);
  assert.equal(H.ws.last('ckd')?.n, 1);
  assert.equal(H.kept().items.length, 3);
  assert.equal(H.home.held.flags ?? null, null, 'and no rule speaks');
  assert.equal(H.ws.closed, null, 'inside the grace it plays on');
});

test('claim session: a page booted under log is judged log after the setting goes to on, and its reconnect hears log', async () => {
  const H = await standHome('log', { items: [sword()] });
  H.env.CLAIMS = 'on';
  // a find nothing proves is kept and marked, as log keeps it, not refused as on would
  await H.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword({ uid: U(0xf0), material: 7 }) }] });
  assert.equal(H.ws.last('packed').rs[0].uid, U(0xf0));
  const again = await helloOn(H, false);
  assert.equal(again.last('ready')?.claims, 'log');
});

test('claim session: stepping down from on to log takes effect at once and reloads no one', async () => {
  const H = await standHome('on', { items: [sword()] });
  H.env.CLAIMS = 'log';
  assert.equal(sessionClaimMode(H.home), 'log');
  await H.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword({ uid: U(0xf1), material: 7 }) }] });
  assert.equal(H.ws.last('packed').rs[0].uid, U(0xf1), 'kept on the page\'s word');
  skew.ms += CLAIMS_GRACE_MS + CLAIMS_CHECKPOINT_ROOM_MS;
  await checkpointOn(H, 1, H.kept().items);
  assert.equal(H.ws.last('ckd')?.n, 1);
  assert.equal(H.ws.closed, null);
});

test('claim session: after the grace, a stale session ends with reload once its checkpoint is kept, and the next boot is judged under the new mode', async () => {
  const H = await standHome(null, { items: [torch()] });
  H.env.CLAIMS = 'on';
  await checkpointOn(H, 1, [torch()]);
  assert.equal(H.ws.closed, null);
  skew.ms += CLAIMS_GRACE_MS;
  await checkpointOn(H, 2, [torch(), torch()]);
  assert.equal(H.ws.last('ckd')?.n, 2, 'the checkpoint is kept first');
  assert.equal(H.kept().items.length, 2, 'under the mode the page booted with');
  assert.deepEqual(H.ws.closed, { code: 4400, why: 'reload' });
  // the reload is a boot: judged under on from here
  const booted = await helloOn(H, true);
  assert.equal(booted.last('ready')?.claims, 'on');
  assert.deepEqual(H.home.held.heldClock.cm, { m: 'on' });
  assert.equal(sessionClaimMode(H.home), 'on');
});

test('claim session: a stale session that sends no checkpoint in time plays nothing more, and its reconnect is refused', async () => {
  const H = await standHome(null, { items: [torch()] });
  H.env.CLAIMS = 'on';
  await checkpointOn(H, 1, [torch()]);
  skew.ms += CLAIMS_GRACE_MS + CLAIMS_CHECKPOINT_ROOM_MS;
  const frames = H.ws.frames.length;
  await sendOn(H, { t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword() }] });
  assert.deepEqual(H.ws.closed, { code: 4400, why: 'reload' });
  assert.equal(H.ws.all('packed').length, 0, 'the frame is not answered');
  assert.deepEqual(H.ws.frames.slice(frames), [{ t: 'no', why: 'reload' }]);
  const reconnect = await helloOn(H, false);
  assert.deepEqual(reconnect.closed, { code: 4400, why: 'reload' });
  assert.equal(reconnect.all('ready').length, 0);
  const booted = await helloOn(H, true);
  assert.equal(booted.closed, null);
  assert.equal(booted.last('ready')?.claims, 'on');
});

test('claim session: the boot record and its grace outlast the home stopping, so a restart starts neither again', async () => {
  const H = await standHome(null, { items: [torch()] });
  H.env.CLAIMS = 'on';
  await checkpointOn(H, 1, [torch()]);
  const since = H.home.held.heldClock.cm.ss;
  assert.ok(Number.isSafeInteger(since), 'the move is noted');
  const back = await H.restart();
  assert.deepEqual(back.home.held.heldClock.cm, { m: 'off', ss: since });
  assert.equal(sessionClaimMode(back.home), 'off');
  // the clock goes to the vault inside the save, so a later checkout reads it too
  assert.deepEqual(JSON.parse(back.home.held.save).held?.cm, { m: 'off', ss: since });
});

test('claim session: a session with no boot on record, from before the record, plays on under log and reloads under on', async () => {
  const H = await standHome('log', { items: [torch()] });
  delete H.home.held.heldClock.cm;
  assert.equal(sessionClaimMode(H.home), 'log');
  await checkpointOn(H, 1, [torch()]);
  assert.equal(H.home.held.heldClock.cm, undefined, 'nothing to note, nothing written');
  H.env.CLAIMS = 'on';
  assert.equal(sessionClaimMode(H.home), 'log', 'never cut under on');
  await checkpointOn(H, 2, [torch()]);
  assert.deepEqual(H.home.held.heldClock.cm?.m, null);
  skew.ms += CLAIMS_GRACE_MS;
  await checkpointOn(H, 3, [torch()]);
  assert.deepEqual(H.ws.closed, { code: 4400, why: 'reload' });
});
