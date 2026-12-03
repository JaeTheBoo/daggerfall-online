// The staff page's chat box, the relay's half (server/src/staffChat.js), driven through the real Worker's law door over a
// real hub Room and a real Ed25519 key: a red line said to every socket and kept, World's lines kept for the read and no
// other room's, a /red line kept too, a read answered, a replay said once, the hub's own pace, and a forged order
// waking no room.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server/src/index.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { CHAT_WORLD_ROOM, SAFE_LAW_PATH, CHAT_MAX } from '../../src/net/wire.js';
import { mintStaffChatOrder, staffChatTextOk, STAFF_CHAT_TEXT_BYTES, orderValid } from '../../src/net/identityToken.js';
import { WORLD_RING_MAX, STAFF_RED_BURST, keepWorldLine } from '../../server/src/staffChat.js';

const subtle = globalThis.crypto.subtle;
const framesOf = (socket, type) => socket.sent.filter((frame) => frame.t === type);
const STAFF = 'acct-chief-000000001';

/** A world of rooms with the hub, two players in it, and the Worker's law door over them. */
async function stand() {
  const world = fakeRooms();
  const hub = world.room(CHAT_WORLD_ROOM);
  const keys = await hub.signer();
  const alice = hub.connect();
  await hub.hello(alice, 'alice-01', null, { acct: 'acct-alice-00000001', asecret: 'secret-of-acct-alice-00000001', name: 'Alice' });
  const bob = hub.connect();
  await hub.hello(bob, 'bob-0002', null, { acct: 'acct-bobby-00000002', asecret: 'secret-of-acct-bobby-00000002', name: 'Bob' });
  const env = { ROOMS: world.ROOMS, IDENTITY_PUBLIC_KEY: hub.env.IDENTITY_PUBLIC_KEY };
  const post = async (order) => {
    const response = await worker.fetch(new Request(`https://relay.example${SAFE_LAW_PATH}`, { method: 'POST', body: JSON.stringify({ order }) }), env);
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const nowS = () => Math.floor(Date.now() / 1000);
  const order = (claims, privateKey = keys.privateKey) => mintStaffChatOrder({ s: STAFF, ...claims }, privateKey, { subtle, nowS: nowS() });
  return { world, hub, alice, bob, env, post, order };
}

test('the order: a say carries its words within chat\'s bound and the door\'s, a look carries none, and no other kind carries either', async () => {
  assert.equal(staffChatTextOk('x'.repeat(CHAT_MAX)), true);
  assert.equal(staffChatTextOk('x'.repeat(CHAT_MAX + 1)), false, "past chat's own bound");
  assert.equal(staffChatTextOk('   '), false, 'no words');
  assert.equal(staffChatTextOk('€'.repeat(STAFF_CHAT_TEXT_BYTES / 3 + 1)), false, 'past the bytes the door can carry');
  assert.equal(staffChatTextOk('"'.repeat(STAFF_CHAT_TEXT_BYTES / 2 + 1)), false, 'a quote is two bytes in the order');
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const nowS = Math.floor(Date.now() / 1000);
  for (const words of ['x'.repeat(CHAT_MAX), 'é'.repeat(CHAT_MAX), '"'.repeat(STAFF_CHAT_TEXT_BYTES / 2), '\u{1F600}'.repeat(CHAT_MAX / 2)]) {
    const sealed = await mintStaffChatOrder({ s: 'x'.repeat(40), cw: 'say', tx: words }, keys.privateKey, { subtle, nowS });
    assert.ok(sealed.length <= 1024, `the longest say fits the law door (${sealed.length})`);
  }
  await assert.rejects(mintStaffChatOrder({ s: STAFF, cw: 'look', tx: 'words' }, keys.privateKey, { subtle, nowS }));
  await assert.rejects(mintStaffChatOrder({ s: STAFF, cw: 'shout', tx: 'words' }, keys.privateKey, { subtle, nowS }));
  assert.equal(orderValid({ o: 'mute', s: STAFF, mu: 0, tx: 'words', i: nowS, e: nowS + 10 }), false, 'a mute carries no words');
  assert.equal(orderValid({ o: 'schat', s: STAFF, cw: 'look', mu: 0, i: nowS, e: nowS + 10 }), false, 'a chat order carries nothing else');
});

test('a red line said through the door reaches every socket as /red reaches it, is kept, and the read answers World\'s lines', async () => {
  const { world, hub, alice, bob, post, order } = await stand();
  await hub.chat(alice, 'hello all');
  const region = world.room('chat:region.17');
  await region.signer();
  const carol = region.connect();
  await region.hello(carol, 'carol-03', null, { acct: 'acct-carol-00000003', asecret: 'secret-of-acct-carol-00000003', name: 'Carol' });
  await region.chat(carol, 'only the region hears this');

  const said = await post(await order({ cw: 'say', tx: 'The server restarts soon.' }));
  assert.equal(said.status, 200, JSON.stringify(said.body));
  assert.equal(said.body.n, 2, 'both sockets');
  for (const socket of [alice, bob]) {
    const red = framesOf(socket, 'red');
    assert.equal(red.length, 1);
    assert.equal(red[0].text, 'The server restarts soon.');
    assert.ok(!('name' in red[0]) && !('id' in red[0]), 'a red line names nobody');
  }
  const read = await post(await order({ cw: 'look' }));
  assert.equal(read.status, 200);
  assert.deepEqual(read.body.l.map((line) => [line.name ?? null, line.text, line.red === true]), [['Alice', 'hello all', false], [null, 'The server restarts soon.', true]], "World's lines, oldest first, and no region's");
  assert.equal(read.body.l[0].sub, 'acct-alice-00000001');
  const again = await post(await order({ cw: 'look' }));
  assert.equal(again.status, 200, 'a read is asked again and answered again');
});

test("a /red line is kept among World's, a replayed say is said once, the hub keeps its own pace, and the ring keeps the newest", async () => {
  const { hub, alice, bob, post, order } = await stand();
  const developer = hub.connect();
  await hub.hello(developer, 'dev-0004', null, { acct: 'acct-devel-00000004', asecret: 'secret-of-acct-devel-00000004', name: 'Dev', glyphs: ['dev'] });
  await hub.raw(developer, JSON.stringify({ t: 'say', text: 'a developer speaks' }));
  assert.equal(framesOf(alice, 'red').at(-1)?.text, 'a developer speaks');
  const sealed = await order({ cw: 'say', tx: 'said once' });
  assert.equal((await post(sealed)).status, 200);
  const replay = await post(sealed);
  assert.equal(replay.status, 200);
  assert.equal(framesOf(bob, 'red').filter((frame) => frame.text === 'said once').length, 1, 'the replay reached nobody');
  const lines = (await post(await order({ cw: 'look' }))).body.l;
  assert.deepEqual(lines.map((line) => line.text), ['a developer speaks', 'said once']);
  for (let index = 1; index < STAFF_RED_BURST; index++) await post(await order({ cw: 'say', tx: `line ${index}` }));
  const over = await post(await order({ cw: 'say', tx: 'one too many' }));
  assert.deepEqual([over.status, over.body.why], [409, 'rate'], "the hub's own pace, every staff member together");
  // World chat's own pace keeps one player from filling the ring quickly: the ring's bound is held directly
  for (let index = 0; index < WORLD_RING_MAX + 5; index++) keepWorldLine(hub.room, { at: Date.now(), name: 'Filler', text: `line number ${index}` });
  const ring = (await post(await order({ cw: 'look' }))).body.l;
  assert.equal(ring.length, WORLD_RING_MAX);
  assert.equal(ring.at(-1).text, `line number ${WORLD_RING_MAX + 4}`, 'the newest kept, the oldest let go');
});

test('a forged order wakes no room, and a staff chat order is refused unsigned', async () => {
  const { hub, env } = await stand();
  const lonely = fakeRooms();
  const stranger = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const forged = await mintStaffChatOrder({ s: STAFF, cw: 'say', tx: 'not ours' }, stranger.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const answer = await worker.fetch(new Request(`https://relay.example${SAFE_LAW_PATH}`, { method: 'POST', body: JSON.stringify({ order: forged }) }), { ROOMS: lonely.ROOMS, IDENTITY_PUBLIC_KEY: env.IDENTITY_PUBLIC_KEY });
  assert.equal(answer.status, 403);
  assert.equal(lonely.made.size, 0, 'no room woken');
  assert.equal(hub.sockets.flatMap((socket) => framesOf(socket, 'red')).length, 0);
});
