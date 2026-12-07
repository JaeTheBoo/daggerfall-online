// A private server on a player's own PC (app/lib/privateHost.mjs) and the page's side of it
// (src/net/privateServer.js). The host's minter, the address a player types, the join code, the front's player cap,
// the bridge and the page's address and sign-in are driven here; the relay in local workerd with two real game pages
// is tools/privateHostProbe.mjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
import net from 'node:net';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

import {
  tokenMinter, parseAddress, frontServer, startBridge, probe, makeJoinCode, normalJoinCode, shownJoinCode,
  JOIN_CODE_HEADER, PRIVATE_PORT,
} from '../../app/lib/privateHost.mjs';
import { privateServer, privateMinter, privateSubject, startPrivateRun } from '../../src/net/privateServer.js';
import { serviceBase, PRIVATE_NO_SERVICE, DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';
import { verifyToken, importPublicKeyB64, _b64url } from '../../src/net/identityToken.js';

const subtle = globalThis.crypto.subtle;
const keys = async () => {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = _b64url.encode(new Uint8Array(await subtle.exportKey('raw', kp.publicKey)));
  return { kp, verify: await importPublicKeyB64(pub, { subtle }) };
};

test('the host mints guest tokens its relay verifies, never the same bytes twice, and refuses a name no relay takes', async () => {
  const { kp, verify } = await keys();
  const mint = tokenMinter(kp.privateKey, { now: () => 1_800_000_000_000 });
  const a = await mint({ s: 'p0123456789abcdef01234567', n: 'Sir Host' });
  const b = await mint({ s: 'p0123456789abcdef01234567', n: 'Sir Host' });
  assert.ok(a && b && a !== b, 'one subject minted twice in one second is two signatures (the relay spends each once)');
  const r = await verifyToken(a, verify, { subtle, nowS: 1_800_000_000 });
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.equal(r.claims.n, 'Sir Host');
  assert.equal(r.claims.k, 'guest');
  assert.equal(await mint({ s: 'p0123456789abcdef01234567', n: '' }), null);
  assert.equal(await mint({ s: 'x', n: 'Fine Name' }), null, 'a subject outside ID_RE');
});

test('an address a player types: host, host:port, a bracketed IPv6, with or without a scheme', () => {
  assert.deepEqual(parseAddress('192.168.1.20'), { host: '192.168.1.20', port: PRIVATE_PORT });
  assert.deepEqual(parseAddress(' 100.64.0.7:9000 '), { host: '100.64.0.7', port: 9000 });
  assert.deepEqual(parseAddress('ws://my-pc.tail1234.ts.net:7777/'), { host: 'my-pc.tail1234.ts.net', port: 7777 });
  assert.deepEqual(parseAddress('[fd7a:115c::1]:7777'), { host: 'fd7a:115c::1', port: 7777 });
  for (const bad of ['', 'a b', 'host:0', 'host:70000', 'host:port']) assert.equal(parseAddress(bad), null, bad);
});

const CODE = 'K7QMR3XP';

/** One HTTP request, answered as { status, body, headers }. */
const httpAsk = ({ port, path, method = 'GET', headers = {}, body, localAddress }) => new Promise((resolve, reject) => {
  const req = http.request({ host: '127.0.0.1', port, path, method, headers, localAddress, agent: false }, (res) => {
    let text = '';
    res.on('data', (chunk) => { text += chunk; });
    res.on('end', () => resolve({ status: res.statusCode, body: text ? JSON.parse(text) : null, headers: res.headers }));
  });
  req.on('error', reject);
  req.end(body === undefined ? undefined : JSON.stringify(body));
});

/** A WebSocket upgrade's first bytes sent raw to `port`; answers the first bytes that come back, or '' after 5 s. */
const upgradeAsk = (port, headers = {}) => new Promise((resolve, reject) => {
  const sock = net.connect(port, '127.0.0.1', () => {
    const extra = Object.entries(headers).map(([key, value]) => `${key}: ${value}\r\n`).join('');
    sock.write(`GET /room HTTP/1.1\r\nHost: x\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n${extra}\r\n`);
  });
  const quiet = setTimeout(() => { sock.destroy(); resolve(''); }, 5000);
  sock.once('data', (chunk) => { clearTimeout(quiet); sock.destroy(); resolve(String(chunk)); });
  sock.on('error', (e) => { clearTimeout(quiet); reject(e); });
});

/** A stand-in relay: it answers every connection's first bytes with a 101 and keeps them in `heads`. */
async function fakeRelay() {
  const heads = [];
  const server = net.createServer((sock) => {
    sock.once('data', (chunk) => { heads.push(String(chunk)); sock.end('HTTP/1.1 101 Switching Protocols\r\n\r\n'); });
    sock.on('error', () => {});
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  return { port: server.address().port, heads, close: () => server.close() };
}

test('the front counts a player per address and refuses a new one past the cap', async () => {
  const { kp } = await keys();
  const { server, players } = frontServer({ relayPort: 1, mint: tokenMinter(kp.privateKey), code: CODE, maxPlayers: 2 });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const port = server.address().port;
  const ask = (path, body, localAddress) => httpAsk({ port, path, method: body ? 'POST' : 'GET', headers: { [JOIN_CODE_HEADER]: CODE }, body: body ?? undefined, localAddress })
    .then((r) => ({ ...r, cors: r.headers['access-control-allow-origin'] }));
  try {
    const one = await ask('/private/token', { s: 'p0123456789abcdef01234567', n: 'One' }, '127.0.0.1');
    assert.equal(one.status, 200);
    assert.equal(typeof one.body.tok, 'string');
    assert.equal(one.cors, undefined, 'no page reaches the front: a bridge does, and it answers the page');
    assert.equal((await ask('/private/token', { s: 'p1123456789abcdef01234567', n: 'Two' }, '127.0.0.2')).status, 200);
    assert.equal(players().size, 2);
    assert.deepEqual((await ask('/private/token', { s: 'p2123456789abcdef01234567', n: 'Three' }, '127.0.0.3')).body, { error: 'full' });
    assert.equal((await ask('/private/token', { s: 'p0123456789abcdef01234567', n: 'One' }, '127.0.0.1')).status, 200, 'a player already in is never refused');
    const info = await ask('/private/info', null, '127.0.0.1');
    assert.deepEqual({ players: info.body.players, max: info.body.max }, { players: 2, max: 2 });
    assert.equal((await ask('/private/token', { s: 'p0123456789abcdef01234567', n: '' }, '127.0.0.1')).status, 400);
  } finally { server.close(); }
});

test('a join code is eight letters a player can read, typed in any case, with a space or a hyphen', () => {
  let at = 0;
  const code = makeJoinCode(() => at++ % 32);
  assert.equal(code, 'ABCDEFGH');
  assert.equal(shownJoinCode('K7QMR3XP'), 'K7QM-R3XP');
  for (const typed of ['K7QM-R3XP', 'k7qm-r3xp', ' K7QM R3XP ', 'K7QMR3XP']) assert.equal(normalJoinCode(typed), 'K7QMR3XP', typed);
  for (const bad of ['', 'K7QMR3X', 'K7QMR3XPP', 'K7QMR3X0', 'K7QMR3XO', 'K7QMR3X1', 'K7QMR3XI', 'K7QM_R3XP', null, undefined]) {
    assert.equal(normalJoinCode(bad), null, String(bad));
  }
  assert.notEqual(makeJoinCode(), makeJoinCode(), 'new each time a server starts');
  assert.match(makeJoinCode(), /^[A-HJ-NP-Z2-9]{8}$/);
  assert.throws(() => frontServer({ relayPort: 1, mint: async () => null }), /join code/, 'no front stands open');
});

test('the front answers nothing without the join code - no info, no token, no socket - whatever address asks', async () => {
  const { kp } = await keys();
  const relay = await fakeRelay();
  const name = { s: 'p0123456789abcdef01234567', n: 'Stranger' };
  let server = null;
  try {
    const front = frontServer({ relayPort: relay.port, mint: tokenMinter(kp.privateKey), code: CODE });
    server = front.server;
    const players = front.players;
    await new Promise((r) => server.listen(0, '127.0.0.1', r));
    const port = server.address().port;
    for (const headers of [{}, { [JOIN_CODE_HEADER]: 'ABCDEFGH' }, { [JOIN_CODE_HEADER]: 'K7QM-R3XP' }, { [JOIN_CODE_HEADER]: `${CODE}X` }]) {
      const what = JSON.stringify(headers);
      assert.deepEqual((await httpAsk({ port, path: '/private/info', headers })).body, { error: 'code' }, `info ${what}`);
      const token = await httpAsk({ port, path: '/private/token', method: 'POST', headers, body: name });
      assert.deepEqual([token.status, token.body], [403, { error: 'code' }], `token ${what}`);
      assert.match(await upgradeAsk(port, headers), /^HTTP\/1\.1 403 Forbidden/, `socket ${what}`);
    }
    assert.equal((await httpAsk({ port, path: '/private/token', method: 'OPTIONS' })).status, 403, 'no preflight answered either');
    assert.equal(relay.heads.length, 0, 'the relay heard nothing');
    assert.equal(players().size, 0, 'and nobody took a place');
    assert.match(await upgradeAsk(port, { [JOIN_CODE_HEADER]: CODE }), /^HTTP\/1\.1 101/, 'the code opens the socket');
    assert.equal(relay.heads.length, 1);
    assert.doesNotMatch(relay.heads[0], new RegExp(JOIN_CODE_HEADER, 'i'), 'and the relay never sees the code');
  } finally { server?.close(); relay.close(); }
});

test('a bridge carries the join code to the host, answers the game\'s origin alone, and tells a wrong code from no server', async () => {
  const { kp } = await keys();
  const relay = await fakeRelay();
  const { server } = frontServer({ relayPort: relay.port, mint: tokenMinter(kp.privateKey), code: CODE, name: 'Friends' });
  const origin = 'dagger://game';
  const name = { s: 'p0123456789abcdef01234567', n: 'Friend' };
  let bridge = null;
  let wrong = null;
  try {
    await new Promise((r) => server.listen(0, '127.0.0.1', r));
    const hostPort = server.address().port;
    bridge = await startBridge({ host: '127.0.0.1', port: hostPort, code: 'k7qm-r3xp', origin });
    wrong = await startBridge({ host: '127.0.0.1', port: hostPort, code: 'ABCD-EFGH', origin });
    const port = bridge.port;
    await assert.rejects(startBridge({ host: '127.0.0.1', port: hostPort, code: 'nope', origin }).then((loose) => loose.stop()), /join code/);
    const asked = await httpAsk({ port, path: '/private/token', method: 'POST', headers: { Origin: origin, 'Content-Type': 'application/json' }, body: name });
    assert.equal(asked.status, 200);
    assert.equal(typeof asked.body.tok, 'string', 'the code as typed, carried for the page');
    assert.equal(asked.headers['access-control-allow-origin'], origin, 'the game page reads the answer');
    const preflight = await httpAsk({ port, path: '/private/token', method: 'OPTIONS', headers: { Origin: origin, 'Access-Control-Request-Method': 'POST' } });
    assert.deepEqual([preflight.status, preflight.headers['access-control-allow-origin']], [204, origin]);
    const site = await httpAsk({ port, path: '/private/token', method: 'POST', headers: { Origin: 'https://example.com', 'Content-Type': 'application/json' }, body: name });
    assert.deepEqual([site.status, site.body, site.headers['access-control-allow-origin']], [403, { error: 'origin' }, undefined], 'a website the player has open gets nothing');
    assert.match(await upgradeAsk(port, { Origin: 'https://example.com' }), /^HTTP\/1\.1 403 Forbidden/, 'and opens no socket');
    assert.equal(relay.heads.length, 0);
    assert.match(await upgradeAsk(port, { Origin: origin }), /^HTTP\/1\.1 101/, 'the game\'s own socket reaches the relay');
    assert.match(relay.heads[0], /^GET \/room HTTP\/1\.1\r\n/);
    assert.deepEqual(await probe(bridge.url), { ok: true, name: 'Friends', players: 1, max: 10 });
    assert.deepEqual(await probe(wrong.url), { error: 'code' }, 'a wrong code is told apart');
    await wrong.stop();
    assert.equal(await probe(wrong.url, 1000), null, 'from nothing answering');
  } finally { await bridge?.stop(); await wrong?.stop(); server.close(); relay.close(); }
});

test('the shell hosts and joins with the join code, and tells its bridges the game page\'s origin', () => {
  const main = readFileSync(new URL('../../app/main.cjs', import.meta.url), 'utf8');
  assert.match(main, /const \{[^}]*\bgameOrigin\b[^}]*\} = require\('\.\/lib\/pagePermissions\.cjs'\);/, 'the game origin the permissions use');
  assert.match(main, /host\.startHost\(\{[^}]*origin: gameOrigin\(\) \}\);/);
  assert.match(main, /privateTell\(\{ status: 'hosting', port: h\.port, code: h\.code,/, 'the host sees the code to give');
  assert.match(main, /const code = host\.normalJoinCode\(typed\.code\);\n\s+if \(!code\) \{ privateTell\(\{ status: 'failed'/);
  assert.match(main, /host\.startBridge\(\{ \.\.\.where, code, origin: gameOrigin\(\) \}\);/);
  assert.match(main, /if \(info\.error === 'code'\) \{ await b\.stop\(\); privateTell\(\{ status: 'failed'/, 'a wrong code says so');
});

test('the page plays on the private server the shell names - a loopback ws:// address alone', () => {
  assert.deepEqual(privateServer({ privateServer: { url: 'ws://127.0.0.1:7777' } }), { url: 'ws://127.0.0.1:7777' });
  assert.equal(privateServer({ privateServer: null }), null);
  assert.equal(privateServer(undefined), null);
  assert.equal(privateServer({ privateServer: { url: 'ws://192.168.1.20:7777' } }), null, 'a LAN address is the bridge\'s to reach, never the page\'s');
  assert.equal(privateServer({ privateServer: { url: 'wss://relay.daggerfalljs.dev' } }), null, 'never the main relay');
});

test('on a private server the page asks the host for its token and reaches no account service', async () => {
  const calls = [];
  const fetch = async (u, init) => { calls.push({ u, body: JSON.parse(init.body) }); return { ok: true, json: async () => ({ tok: 'T' }) }; };
  const mint = privateMinter({ url: 'ws://127.0.0.1:7777' }, { fetch, subject: () => 'p0123456789abcdef01234567', name: () => 'Sir  Host' });
  assert.equal(await mint('world:1,1'), 'T');
  assert.equal(calls[0].u, 'http://127.0.0.1:7777/private/token');
  assert.equal(calls[0].body.s, 'p0123456789abcdef01234567');
  assert.equal(typeof calls[0].body.n, 'string');
  const down = privateMinter({ url: 'ws://127.0.0.1:7777' }, { fetch: async () => { throw new Error('refused'); }, subject: () => 'p0', name: () => 'x' });
  assert.equal(await down(), null);
  const store = new Map();
  const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) };
  const s = privateSubject(storage);
  assert.match(s, /^p[0-9a-f]{24}$/);
  assert.equal(privateSubject(storage), s, 'one subject a device');

  // the title menu still reaches the service (Copy to offline brings a realm character as a copy); the world's boot
  // starts the run, and from then on nothing does
  assert.equal(serviceBase(storage), DEFAULT_ACCOUNT_SERVICE);
  startPrivateRun();
  assert.equal(serviceBase(storage), PRIVATE_NO_SERVICE);
});

test('the launcher shows the private server: host, join, the addresses and the join code a friend types', () => {
  const require = createRequire(import.meta.url);
  const L = require('../../app/lib/launcherState.cjs');
  let s = L.initialState({ current: '1.0.0', checkEnabled: false });
  assert.equal(L.viewOf(s).options.privateServer.on, false);
  s = L.reduce(s, { type: 'private', priv: { status: 'hosting', port: 7777, max: 10, players: 3, addresses: ['192.168.1.5', '100.64.0.7'], code: 'K7QM-R3XP' } });
  const v = L.viewOf(s).options.privateServer;
  assert.equal(v.on, true);
  assert.match(v.note, /3 of 10 players/);
  assert.match(v.note, /192\.168\.1\.5:7777 or 100\.64\.0\.7:7777/);
  assert.match(v.note, /join code K7QM-R3XP\./);
  s = L.reduce(s, { type: 'private', priv: { status: 'joining', address: 'x:1' } });
  assert.equal(L.viewOf(s).options.privateServer.enabled, false, 'no second press while it is reaching the host');
});
