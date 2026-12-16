// A socket's fault ends that socket alone (game-server/src/socketFault.js): a frame past the server's limit, or bytes
// that are no WebSocket frame, before a hello or after one, and the server and its other seats live on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { Collider } from '../../src/player/collider.js';
import { createGameServer, FRAME_BYTES_MAX } from '../../game-server/src/gameServer.js';
import { socketFaults, faultWords, FAULT_LOG_MS, FAULT_WORDS_MAX } from '../../game-server/src/socketFault.js';

const { subtle } = globalThis.crypto;
const DUNGEON = 'dungeon:m123';
const walled = () => ({ collider: new Collider(() => -Infinity) });

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

const until = async (ok, ms = 3000) => {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 10));
  }
  return ok();
};

/** A socket to the server: its frames, and its close once it comes. With `account` it says hello and is welcomed. */
async function socket(port, privateKey, account = null) {
  const ws = new WebSocket(`ws://127.0.0.1:${port}/play`);
  const frames = [];
  const s = { ws, frames, code: null };
  ws.on('message', (d) => frames.push(JSON.parse(String(d))));
  ws.on('close', (code) => (s.code = code));
  ws.on('error', () => {});
  await new Promise((resolve) => ws.once('open', resolve));
  if (account) {
    ws.send(JSON.stringify({ t: 'hello', tok: await mintToken({ s: account, n: account, k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) }), room: DUNGEON }));
    assert.ok(await until(() => frames.some((f) => f.t === 'welcome')), `${account} is welcomed`);
  }
  return s;
}

/** A frame past the server's limit, as any client may send one. */
const tooLong = (s) => s.ws.send('x'.repeat(FRAME_BYTES_MAX + 1));
/** Bytes that are no client's frame: a text frame with no mask, written past the client's own framing. */
const malformed = (s) => s.ws._socket.write(Buffer.from([0x81, 0x05, 0x68, 0x65, 0x6c, 0x6c, 0x6f]));

/** Whether a seated socket is still answered: an `id` frame's answer comes back. */
async function answered(s, id) {
  const before = s.frames.filter((f) => f.t === 'id').length;
  s.ws.send(JSON.stringify({ t: 'id', id }));
  return until(() => s.frames.filter((f) => f.t === 'id').length === before + 1);
}

for (const [name, fault] of [['a frame past the limit', tooLong], ['a malformed frame', malformed]]) {
  test(`game server: ${name} ends its own socket, before a hello and after one, and the server and another seat live on`, async (t) => {
    const { privateKey, publicKey } = await keys();
    const logs = [];
    const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey, placeOf: walled, log: (l) => logs.push(l) });
    t.after(() => gs.close());
    const players = () => gs.rooms.get(DUNGEON).players;
    const other = await socket(gs.port, privateKey, 'acct-other');

    const stranger = await socket(gs.port, privateKey);
    fault(stranger);
    assert.ok(await until(() => stranger.code !== null), 'the socket that said it is closed');
    assert.ok(await answered(other, 'relay0001'), 'the other seat is still answered');

    const seated = await socket(gs.port, privateKey, 'acct-faulty');
    assert.equal(players().size, 2);
    fault(seated);
    assert.ok(await until(() => seated.code !== null), 'a seated socket that said it is closed');
    assert.ok(await until(() => players().size === 1), 'and its seat left the room at once');
    assert.ok(players().has('acct-other'));
    assert.ok(await answered(other, 'relay0002'), 'the other seat is still answered');

    const late = await socket(gs.port, privateKey, 'acct-late');
    assert.ok(await answered(late, 'relay0003'), 'and a seat that joins afterwards is served');
    const said = logs.filter((l) => l.startsWith('socket: '));
    assert.equal(said.length, 1, 'the faults are logged once a while');
    assert.match(said[0], /^socket: 1 faulted, the last before its hello: WS_ERR_/);
    for (const s of [other, late]) s.ws.close();
  });
}

test('socket faults: each ends its socket; the line is short, names the seat once there is one, and is said once a while with the count', () => {
  const lines = [];
  let now = 1_000_000;
  const hear = socketFaults((l) => lines.push(l), () => now);
  const sock = () => Object.assign(new EventEmitter(), { ended: 0, terminate() { this.ended++; } });
  const a = sock();
  hear(a);
  a.emit('error', Object.assign(new Error(`Max payload\n size ${'y'.repeat(4000)}`), { code: 'WS_ERR_UNSUPPORTED_MESSAGE_LENGTH' }));
  assert.equal(a.ended, 1);
  assert.equal(lines.length, 1);
  assert.ok(lines[0].length <= 2 * FAULT_WORDS_MAX + 60, 'a peer cannot lengthen the line');
  assert.ok(!lines[0].includes('\n'), 'nor break it');
  const b = sock();
  hear(b, () => `Tester in ${'r'.repeat(5000)}`);
  now += FAULT_LOG_MS - 1;
  b.emit('error', new Error('again'));
  b.emit('error', new Error('again'));
  assert.deepEqual([b.ended, lines.length], [2, 1], 'inside the wait a fault is counted and its socket ended, unsaid');
  now += 1;
  b.emit('error', new Error('once more'));
  assert.equal(lines.length, 2);
  assert.match(lines[1], /^socket: 3 faulted, the last Tester in r+: once more$/);
  assert.ok(lines[1].length <= 2 * FAULT_WORDS_MAX + 60);
  assert.equal(faultWords('plain'), 'plain');
});
