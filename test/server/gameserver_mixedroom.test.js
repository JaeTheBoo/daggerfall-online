// A mixed room: a dungeon the game server runs is the server's for every client. A relay whose GAME_SERVER_FOES
// names the server hosts no layout foe on a client: it fans no client's layout records, routes no blow on a layout
// foe and so carries no kill a client claims. Its welcome names the server, and a page without ?gs= joins it on
// that word. With the var unset, the relay and the client are as they were.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { fakeRoom } from '../fakeRoom.mjs';
import { fakeSocketClass } from '../fakeSocket.mjs';
import { OnlineSession } from '../../src/net/online.js';
import { PIXEL_UNITS, seaVaultRoomMapId } from '../../src/net/wire.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { startGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { gsAddressOf, GS_ADDRESS_MAX } from '../../src/net/gsAddress.js';
import { gsDungeonRoom, gsRunsLayout, gsFoesAddress, layoutBlow, withoutLayout, MAPS_LANE_MAX, PORT_LANES } from '../../server/src/gsDungeons.js';
import { betaRelayToml, BETA_GS } from '../../infra/beta/betaConfigs.mjs';
import { wranglerConfig } from '../../infra/relay/relayConfig.mjs';
import { spawnedMapId, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { isAbyssMapId } from '../../src/world/oceanHoles.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const CEMETERY = 'dungeon:m131233';
const SWITCH = { GAME_SERVER_FOES: BETA_GS };
const STILL = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
const WALK = { ...STILL, forward: 1 };
const read = (p) => readFileSync(new URL('../../' + p, import.meta.url), 'utf8');
const at = (px, pz) => ({ x: px * PIXEL_UNITS + 10, y: 0, z: pz * PIXEL_UNITS + 10, yaw: 0, pitch: 0, mv: 0 });
const ofType = (ws, t) => ws.sent.filter((m) => m.t === t);
const record = (i, more = {}) => ({ i, f: [1, 0, 1], y: 0, h: 10, d: 0, ...more });

/** A room of two, `aaaa-0001` its seat, under the relay's vars `vars`. */
async function pair(key, vars = {}) {
  const r = fakeRoom(key, { vars });
  const seat = r.connect();
  const joiner = r.connect();
  await r.hello(seat, 'aaaa-0001', at(1, 1));
  await r.hello(joiner, 'bbbb-0002', at(1, 1));
  return { r, seat, joiner };
}

const send = (r, ws, t, data) => r.raw(ws, JSON.stringify({ t, data }));

test('mixed room: switch off, a dungeon\'s seat streams its layout and its kills, takes the blows, and the welcome names no game server', async () => {
  const { r, seat, joiner } = await pair(CEMETERY);
  assert.equal(ofType(seat, 'welcome')[0].gs, undefined);
  assert.equal(r.room._layoutHostOf(CEMETERY), 'aaaa-0001');
  const kill = { n: 1, k: 'm131233', f: [record(0, { d: 1, h: 0, v: 'bbbb-0002' })], lc: 1 };
  await send(r, seat, 'foes', kill);
  assert.deepEqual(ofType(joiner, 'foes'), [{ t: 'foes', id: 'aaaa-0001', data: kill }], 'the kill names its striker');
  await send(r, joiner, 'hit', { i: 0, dmg: 9, kind: 'melee' });
  assert.deepEqual(ofType(seat, 'hit').map((m) => m.data.i), [0], 'a layout blow goes to the seat');
});

test('mixed room: switch on, a dungeon elects no layout host - its seat\'s layout and kills reach nobody, and no layout blow goes anywhere', async () => {
  const { r, seat, joiner } = await pair(CEMETERY, SWITCH);
  for (const ws of [seat, joiner]) assert.equal(ofType(ws, 'welcome')[0].gs, BETA_GS, 'the welcome names the game server');
  assert.equal(r.room._hostOf(), 'aaaa-0001', 'the seat is still elected, for the room\'s memory, loot and encounters');
  assert.equal(r.room._layoutHostOf(CEMETERY), null, 'but it hosts no layout foe');

  await send(r, seat, 'foes', { n: 1, k: 'm131233', f: [record(0, { d: 1, h: 0, v: 'bbbb-0002' })], lc: 1 });
  assert.equal(ofType(joiner, 'foes').length, 0, 'a frame of layout alone goes nowhere');
  const encounter = record(7, { v: 'bbbb-0002' });
  await send(r, seat, 'foes', { n: 2, k: 'm131233', f: [record(0, { d: 1, v: 'bbbb-0002' }), record(1)], x: [encounter] });
  assert.deepEqual(ofType(joiner, 'foes'), [{ t: 'foes', id: 'aaaa-0001', data: { n: 2, k: 'm131233', f: [], x: [encounter] } }], 'a shared encounter goes on, the layout out of it');
  await send(r, seat, 'foes', { n: 3, k: 'm131233', f: Array.from({ length: 300 }, (_, i) => record(i)), lc: 300, xf: 1 });
  assert.deepEqual(ofType(joiner, 'foes').at(-1).data, { n: 3, k: 'm131233', f: [], xf: 1, full: 1 }, 'a full frame past the small cap: its encounters\' roster, still full');
  assert.equal(seat.closed, null);

  for (const blow of [{ i: 0, dmg: 9, kind: 'melee' }, { i: 0, dmg: 9999, kind: 'melee', z: 1 }, { i: 2, dmg: 5, kind: 'arrow', ar: 1 }, { i: 3, dmg: 4, kind: 'melee', al: 1 }]) await send(r, joiner, 'hit', blow);
  await send(r, seat, 'hit', { i: 0, dmg: 9, kind: 'melee' });
  assert.equal(ofType(seat, 'hit').length + ofType(joiner, 'hit').length, 0, 'no layout blow reaches anyone');
  await send(r, joiner, 'hit', { i: 7, xs: 1, dmg: 6, kind: 'melee' });
  assert.deepEqual(ofType(seat, 'hit').map((m) => m.data), [{ i: 7, xs: 1, dmg: 6, kind: 'melee' }], 'a shared encounter\'s blow still goes to the seat');
  await send(r, joiner, 'own', { n: 1, full: 1, f: [record(1)] });
  await send(r, seat, 'hit', { own: 1, to: 'bbbb-0002', i: 1, dmg: 3, kind: 'melee' });
  assert.equal(ofType(seat, 'own').length, 1, 'the own lane goes on');
  assert.equal(ofType(joiner, 'hit').length, 1, 'and so does a blow on an owned foe');
  assert.equal((seat.meters.junk ?? 0) + (joiner.meters.junk ?? 0), 0, 'nobody is struck for it');
  assert.equal(joiner.closed, null);
});

test('mixed room: switch on, a building, a Bay spawn the server cannot build and dungeons past the Bay keep their seat', async () => {
  const bay = `dungeon:m${spawnedMapId(WORLD_SALT, 300, 200)}`;
  const past = `dungeon:m${spawnedMapId(WORLD_SALT, 2500, -1200)}`;
  for (const key of ['interior:m131233.4', bay, past, `dungeon:m${lairPlaceId(5)}`]) {
    const { r, seat, joiner } = await pair(key, SWITCH);
    assert.equal(ofType(seat, 'welcome')[0].gs, BETA_GS, `${key}: the welcome names the server all the same`);
    assert.equal(r.room._layoutHostOf(key), 'aaaa-0001', key);
    const frame = { n: 1, f: [record(0, { d: 1, v: 'bbbb-0002' })], lc: 1 };
    await send(r, seat, 'foes', frame);
    assert.deepEqual(ofType(joiner, 'foes').map((m) => m.data), [frame], `${key}: the seat's layout goes on`);
    await send(r, joiner, 'hit', { i: 0, dmg: 9, kind: 'melee' });
    assert.equal(ofType(seat, 'hit').length, 1, `${key}: and the blows on it`);
  }
});

test('mixed room: the rooms the server lays out are MAPS.BSA\'s public dungeons, at any size, never an instance or a place the port made', () => {
  for (const key of [CEMETERY, 'dungeon:m9570447', 'dungeon:m131233.m', 'dungeon:m131233.s', 'dungeon:m131233.m.c2', 'dungeon:m187']) assert.equal(gsDungeonRoom(key), true, key);
  const instance = `${CEMETERY}.i0123456789abcdef.01234567`;
  const abyss = ((PORT_LANES[1] << 20) | 1234) >>> 0;
  const pastLanes = (MAPS_LANE_MAX + 1) * 0x100000 + 1234;
  for (const key of [instance, 'interior:m131233.4', 'world:3,12', 'town:m131233', 'dungeon:m0', 'dungeon:m99999999999', `dungeon:m${abyss}`,
    `dungeon:m${spawnedMapId(WORLD_SALT, 300, 200)}`, `dungeon:m${spawnedMapId(WORLD_SALT, 2500, -1200)}`, `dungeon:m${lairPlaceId(5)}`,
    `dungeon:m${seaVaultRoomMapId(3, 4)}`, `dungeon:m${pastLanes}`, null]) assert.equal(gsDungeonRoom(key), false, String(key));
  assert.equal(spawnedMapId(WORLD_SALT, 300, 200) >>> 20, PORT_LANES[0], 'the Bay\'s spawns\' lane is the first port lane');
  assert.equal(isAbyssMapId(abyss), true, 'and the Bay\'s abyss the second');
  assert.equal(gsRunsLayout({}, CEMETERY), false, 'switch off: no room is the server\'s');
  assert.equal(gsRunsLayout(SWITCH, CEMETERY), true);
});

test('mixed room: every MAPS.BSA dungeon is the server\'s to the relay but the few in a port lane', { skip }, () => {
  const files = loadGameFiles(ARENA2);
  const left = [];
  let dungeons = 0;
  for (let region = 0; region < files.maps.regionCount; region++) {
    const lookup = files.maps.getRegion(region)?.mapIdLookup;
    if (!lookup) continue;
    for (const [id, index] of lookup) {
      if (!files.maps.getLocation(region, index)?.hasDungeon) continue;
      dungeons++;
      const mapId = id >>> 0;
      assert.ok(mapId >>> 20 <= MAPS_LANE_MAX, `${mapId}: MAPS.BSA's lanes end at MAPS_LANE_MAX`);
      if (!gsDungeonRoom(`dungeon:m${mapId}`)) left.push(mapId);
    }
  }
  assert.ok(dungeons > 4000, `${dungeons} dungeons read`);
  assert.ok(left.every((mapId) => PORT_LANES.includes(mapId >>> 20)), 'only a port lane\'s are left to their seat');
  assert.ok(left.length < 20, `${left.length} left to their seat`);
  assert.ok(dungeonLevel(files, CEMETERY), 'the server builds the cemetery');
});

test('mixed room: a foes frame loses its layout run and keeps its encounters; a blow is a layout one unless it is an encounter\'s or an owned foe\'s', () => {
  assert.equal(withoutLayout({ n: 1, f: [record(0)], lc: 1 }), null);
  assert.deepEqual(withoutLayout({ n: 1, f: [record(0)], x: [], full: 1 }), { n: 1, f: [], x: [], full: 1 });
  assert.equal(layoutBlow({ i: 0, kind: 'melee' }), true);
  assert.equal(layoutBlow({ i: 0, al: 1 }), true, 'a companion\'s blow on a layout foe too');
  assert.equal(layoutBlow({ i: 0, xs: 1 }), false);
  assert.equal(layoutBlow({ own: 1, to: 'x' }), false);
});

test('mixed room: the address is a ws or wss URL with a host and no credentials, and a bad one is no switch', async () => {
  assert.equal(gsAddressOf(BETA_GS), BETA_GS);
  assert.equal(gsAddressOf('ws://127.0.0.1:8790'), 'ws://127.0.0.1:8790');
  for (const bad of ['', 'https://beta-gs.daggerfalljs.dev', 'wss://user:pw@beta-gs.daggerfalljs.dev', 'beta-gs', `wss://${'a'.repeat(GS_ADDRESS_MAX)}.dev`, 7, null, undefined]) {
    assert.equal(gsAddressOf(bad), null, String(bad));
    assert.equal(gsFoesAddress({ GAME_SERVER_FOES: bad }), null);
  }
  const { r, seat, joiner } = await pair(CEMETERY, { GAME_SERVER_FOES: 'https://beta-gs.daggerfalljs.dev' });
  assert.equal(ofType(seat, 'welcome')[0].gs, undefined);
  assert.equal(r.room._layoutHostOf(CEMETERY), 'aaaa-0001', 'a bad address leaves the room to its seat');
  await send(r, seat, 'foes', { n: 1, f: [record(0)] });
  assert.equal(ofType(joiner, 'foes').length, 1);
});

/** A session whose room's socket was handed `welcome`. */
function sessionOf(welcome) {
  const { FakeWS, sockets } = fakeSocketClass();
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'aaaa-0001', secret: 'secret-of-aaaa-0001', WebSocketImpl: FakeWS });
  s.join(CEMETERY, at(1, 1));
  sockets[0].open();
  sockets[0].receive(welcome);
  return s;
}

class FakeSocket {
  static made = [];
  constructor(url) {
    this.url = url;
    this.sent = [];
    FakeSocket.made.push(this);
  }
  send(s) {
    this.sent.push(JSON.parse(s));
  }
  close() {}
}

function floorMotor() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const motor = new PlayerMotor(colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }] }), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  return motor;
}

const dungeonModes = (authority = []) => ({
  mode: 'dungeon',
  setDungeonAuthority: (on) => authority.push(on),
  applyDungeonFoes: () => true,
  dungeonCtx: { actions: { collectSaveData: () => [] } },
});

test('mixed room: the session keeps the address its room\'s welcome names, and none from a relay that names none or a bad one', async () => {
  const on = await pair(CEMETERY, SWITCH);
  assert.equal(sessionOf(ofType(on.seat, 'welcome')[0]).gsAt, BETA_GS);
  const off = await pair(CEMETERY);
  assert.equal(sessionOf(ofType(off.seat, 'welcome')[0]).gsAt, null);
  assert.equal(sessionOf({ t: 'welcome', id: 'aaaa-0001', peers: [], host: null, world: null, gs: 'javascript:alert(1)' }).gsAt, null);
});

test('mixed room: a page without ?gs= starts its game server host on the relay\'s word, and the page\'s own address wins', async () => {
  const session = { room: CEMETERY, id: 'aaaa-0001', gsAt: null, mintToken: async () => 'tok' };
  const motor = floorMotor();
  FakeSocket.made = [];
  const started = startGsShadowHost(motor, () => session, dungeonModes(), { url: null, WebSocketImpl: FakeSocket, log: () => {} });
  for (let i = 0; i < 5; i++) motor.update(1 / 60, WALK, 0);
  await new Promise((r) => setImmediate(r));
  assert.equal(started.host, null, 'no word, no host');
  assert.equal(FakeSocket.made.length, 0);
  assert.ok(motor.pos[0] !== 0 || motor.pos[2] !== 0, 'and the motor walks as it did');
  session.gsAt = BETA_GS;
  motor.update(1 / 60, STILL, 0);
  assert.ok(started.host, 'the relay\'s word starts it');
  motor.update(1 / 60, STILL, 0);
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(FakeSocket.made.map((s) => s.url), [`${BETA_GS}/play`], 'on the relay\'s address');
  FakeSocket.made[0].onopen();
  assert.equal(FakeSocket.made[0].sent[0].t, 'hello');
  motor.update(1 / 60, STILL, 0);
  assert.equal(FakeSocket.made.length, 1, 'started once');

  const page = { ...session };
  const pageMotor = floorMotor();
  FakeSocket.made = [];
  const own = startGsShadowHost(pageMotor, () => page, dungeonModes(), { url: 'ws://page-gs:8790', WebSocketImpl: FakeSocket, log: () => {} });
  assert.ok(own.host, 'the page\'s address starts it at once');
  pageMotor.update(1 / 60, STILL, 0);
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(FakeSocket.made.map((s) => s.url), ['ws://page-gs:8790/play'], 'the page\'s address wins');
});

async function keys() {
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  return { privateKey: kp.privateKey, publicKey: await importPublicKeyB64(raw, { subtle }) };
}

async function until(ok, ms = 5000) {
  for (const end = Date.now() + ms; Date.now() < end; ) {
    if (ok()) return true;
    await new Promise((r) => setTimeout(r, 20));
  }
  return ok();
}

test('mixed room: from the relay\'s welcome to the server\'s, a page without ?gs= yields its dungeon\'s foes to the game server', { skip }, async (t) => {
  const files = loadGameFiles(ARENA2);
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes: true });
  t.after(() => gs.close());
  const address = `ws://localhost:${gs.port}`;
  const { seat } = await pair(CEMETERY, { GAME_SERVER_FOES: address });
  const s = sessionOf(ofType(seat, 'welcome')[0]);
  assert.equal(s.gsAt, address);
  const authority = [];
  const motor = floorMotor();
  const mint = () => mintToken({ s: 'acct-one', n: 'Tester', k: 'linked' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  // The host puts the socket's every listener on as it makes it, before anything is awaited.
  const started = startGsShadowHost(motor, () => s, dungeonModes(authority), { url: null, mint, WebSocketImpl: WebSocket, log: () => {} });
  motor.update(1 / 60, STILL, 0);
  motor.update(1 / 60, STILL, 0);
  assert.ok(await until(() => started.host?.foes === true), 'the server\'s welcome says it runs the foes');
  assert.equal(authority.at(-1), false, 'and the dungeon yields them');
  const room = gs.rooms.get(CEMETERY);
  assert.equal(room.players.get('acct-one')?.rid, 'aaaa-0001', 'the seat answers to the relay id');
  await room.foes.ready;
  const before = room.foes.summary(room.players.get('acct-one'));
  assert.equal(s.sendHit({ i: 0, kind: 'melee', dmg: 5 }), true, 'a layout blow goes to the server, not the relay');
  assert.ok(await until(() => room.foes.summary(room.players.get('acct-one')) !== before), 'and the server judges it');
});

test('mixed room: the beta\'s relay config sets the switch and the live one does not', () => {
  const live = read('server/wrangler.toml');
  assert.equal(wranglerConfig(live).vars.GAME_SERVER_FOES, undefined, 'live names no game server');
  assert.equal(gsFoesAddress(wranglerConfig(live).vars), null);
  const beta = wranglerConfig(betaRelayToml(live, 'PUBKEY'));
  assert.equal(beta.vars.GAME_SERVER_FOES, BETA_GS);
  assert.equal(gsFoesAddress(beta.vars), BETA_GS);
  assert.equal(beta.vars.IDENTITY_PUBLIC_KEY, 'PUBKEY');
  assert.match(beta.vars.BOSS_BODY, /"enforce":true/, 'the boss count stays on');
  assert.equal(wranglerConfig(betaRelayToml(live, 'PUBKEY', { gsFoes: false })).vars.GAME_SERVER_FOES, undefined, 'GS_FOES=0 sets none');
  assert.ok(read('infra/beta/beta-page.sh').includes(`q.set('gs','${BETA_GS}')`), 'the address is the one the beta page adds');
  assert.match(read('infra/beta/beta-stack.sh'), /env CHAR_HOME="\$CHAR_HOME" GS_FOES="\$GS_FOES" bash/, 'the config step hears GS_FOES');
  assert.match(read('infra/beta/betaConfigs.mjs'), /gsFoes: process\.env\.GS_FOES !== '0'/);
});
