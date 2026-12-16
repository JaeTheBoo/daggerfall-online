// A mixed room: a dungeon the game server runs is the server's for every client. A relay whose GAME_SERVER_FOES
// names the server hosts no layout foe on a client: it fans no client's layout records, routes no blow on a layout
// foe and so carries no kill a client claims, and its room memory keeps no layout foe. Its welcome names the server,
// and a page without ?gs= joins it on that word. It leaves to the server only the rooms the server builds. With the
// var unset, the relay and the client are as they were.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, mkdtempSync, mkdirSync, copyFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { fakeRoom } from '../fakeRoom.mjs';
import { fakeSocketClass } from '../fakeSocket.mjs';
import { OnlineSession, roomKeyFor } from '../../src/net/online.js';
import { PIXEL_UNITS, seaVaultRoomMapId, parseClient, GP_RELAY_MIN, relaySupportsGp, RELAY_VERSION } from '../../src/net/wire.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { loadGameFiles, dungeonLevel, bayLocationOf } from '../../game-server/src/levels.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { startGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { gsAddressOf, GS_ADDRESS_MAX } from '../../src/net/gsAddress.js';
import { gsDungeonRoom, gsRunsLayout, gsFoesAddress, layoutBlow, withoutLayout, memoryWithoutLayout, gsPassFor, MAPS_LANE_MAX } from '../../server/src/gsDungeons.js';
import { SPAWN_BAY_LANE, ABYSS_BAY_LANE } from '../../src/net/madeDungeonIds.js';
import { importGsPassKey, openGsPass, gsPassExpiry, GS_PASS_ASK_MS, GS_PASS_TTL_S } from '../../src/net/gsPass.js';
import { realmRelayToml, servedRoomsWrong, BETA_GS } from '../../infra/realm/realmConfigs.mjs';
import { REALM_HOSTS } from '../../infra/realm/realms.mjs';
import { wranglerConfig } from '../../infra/relay/relayConfig.mjs';
import { spawnedMapId, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { isAbyssMapId } from '../../src/world/oceanHoles.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { onlineSizeOfId } from '../../src/world/dungeonSizeDraw.js';
import { dungeonLocationFor, dungeonRoomSize, onlineDungeonSize } from '../../src/world/smallerDungeons.js';
import { undercroftLocation, ARENA_REGION, ARENA_LOCATION, UNDERCROFT_MAP_ID } from '../../src/world/arena/arenaCity.js';

const { subtle } = globalThis.crypto;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** Built whole under a medium draw, as it is too small to shrink: the server builds it, the relay leaves it alone. */
const CEMETERY = 'dungeon:m131233';
/** Drawn whole, so its room is the server's (MAPS.BSA: the server builds it, test below). */
const SERVED = 'dungeon:m22417712';
/** Drawn medium and small, and the whole room of the medium one: a lapsed instance's, which the server never builds. */
const MEDIUM = 'dungeon:m2484750.m';
const SMALL = 'dungeon:m6681069.s';
const WHOLE_OF_MEDIUM = 'dungeon:m2484750';
/** The arena's undercroft, with no MAPS.BSA row: the server builds it as its page builds it, laid whole. */
const UNDERCROFT = `dungeon:m${UNDERCROFT_MAP_ID}`;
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
  const { r, seat, joiner } = await pair(SERVED, SWITCH);
  for (const ws of [seat, joiner]) assert.equal(ofType(ws, 'welcome')[0].gs, BETA_GS, 'the welcome names the game server');
  assert.equal(r.room._hostOf(), 'aaaa-0001', 'the seat is still elected, for the room\'s memory, loot and encounters');
  assert.equal(r.room._layoutHostOf(SERVED), null, 'but it hosts no layout foe');

  await send(r, seat, 'foes', { n: 1, k: 'm22417712', f: [record(0, { d: 1, h: 0, v: 'bbbb-0002' })], lc: 1 });
  assert.equal(ofType(joiner, 'foes').length, 0, 'a frame of layout alone goes nowhere');
  const encounter = record(7, { v: 'bbbb-0002' });
  await send(r, seat, 'foes', { n: 2, k: 'm22417712', f: [record(0, { d: 1, v: 'bbbb-0002' }), record(1)], x: [encounter] });
  assert.deepEqual(ofType(joiner, 'foes'), [{ t: 'foes', id: 'aaaa-0001', data: { n: 2, k: 'm22417712', f: [], x: [encounter] } }], 'a shared encounter goes on, the layout out of it');
  await send(r, seat, 'foes', { n: 3, k: 'm22417712', f: Array.from({ length: 300 }, (_, i) => record(i)), lc: 300, xf: 1 });
  assert.deepEqual(ofType(joiner, 'foes').at(-1).data, { n: 3, k: 'm22417712', f: [], xf: 1, full: 1 }, 'a full frame past the small cap: its encounters\' roster, still full');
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

test('mixed room: switch on, a building and every dungeon room the server does not build keep their seat', async () => {
  // a spawn past the Bay at a size the world does not draw for it is a guest's whole room, as a Bay dungeon's is
  const pastId = spawnedMapId(WORLD_SALT, 2500, -1200);
  const past = `dungeon:m${pastId}${onlineSizeOfId(pastId) === 'small' ? '.m' : '.s'}`;
  const lair = `dungeon:m${lairPlaceId(5)}${onlineSizeOfId(lairPlaceId(5)) === 'small' ? '.m' : '.s'}`;
  for (const key of ['interior:m131233.4', past, lair, WHOLE_OF_MEDIUM, `${UNDERCROFT}.m`, CEMETERY]) {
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

test('mixed room: the server\'s rooms are public dungeons whose tag names the size the online world draws, never an instance or a place the port made but the spawns and castles it builds', () => {
  assert.deepEqual([22417712, 2484750, 6681069].map(onlineSizeOfId), ['full', 'medium', 'small'], 'the fixtures\' draws');
  assert.equal(onlineDungeonSize({ mapTableData: { mapId: 2484750 } }), 'medium', 'the client\'s size is the same draw');
  for (const key of [SERVED, MEDIUM, SMALL, `${MEDIUM}.c2`]) assert.equal(gsDungeonRoom(key), true, key);
  const instance = `${SERVED}.i0123456789abcdef.01234567`;
  const abyss = ((ABYSS_BAY_LANE << 20) | 1234) >>> 0;
  const pastLanes = (MAPS_LANE_MAX + 1) * 0x100000 + 1234;
  for (const key of [instance, 'interior:m131233.4', 'world:3,12', 'town:m131233', 'dungeon:m0', 'dungeon:m99999999999', `dungeon:m${abyss}.c2`,
    `dungeon:m${seaVaultRoomMapId(3, 4)}`, `dungeon:m${pastLanes}`, null,
    WHOLE_OF_MEDIUM, 'dungeon:m6681069', `${SERVED}.m`, `${SERVED}.s`, 'dungeon:m2484750.s', CEMETERY,
    `${UNDERCROFT}.m`, `${UNDERCROFT}.s`]) assert.equal(gsDungeonRoom(key), false, String(key));
  assert.equal(gsDungeonRoom(UNDERCROFT), true, 'the undercroft\'s one room is the server\'s');
  assert.equal(spawnedMapId(WORLD_SALT, 300, 200) >>> 20, SPAWN_BAY_LANE, 'the Bay\'s spawns\' lane is their own');
  // a spawn on a Bay pixel is built as its page builds it (game-server/src/madeDungeons.js): its room at the size the
  // world draws is the server's, and so is a room with a curated block's tag, which only a spawn's drawn build takes
  const spawn = spawnedMapId(WORLD_SALT, 300, 200);
  const tag = { full: '', medium: '.m', small: '.s' }[onlineSizeOfId(spawn)];
  assert.deepEqual([gsDungeonRoom(`dungeon:m${spawn}${tag}`), gsDungeonRoom(`dungeon:m${spawn}.c3`), gsDungeonRoom(`dungeon:m${spawn}${tag}.c3`)], [true, true, true]);
  // and so are a spawn past the Bay, whose id is the world's spawn lane over its world pixel, and a lair past the Bay
  const lair = lairPlaceId(5);
  assert.equal(gsDungeonRoom(`dungeon:m${lair}${{ full: '', medium: '.m', small: '.s' }[onlineSizeOfId(lair)]}`), true, 'a lair');
  const world = spawnedMapId(WORLD_SALT, 2500, -1200);
  const worldTag = { full: '', medium: '.m', small: '.s' }[onlineSizeOfId(world)];
  assert.deepEqual([gsDungeonRoom(`dungeon:m${world}${worldTag}`), gsDungeonRoom(`dungeon:m${world}${worldTag}.c3`)], [true, true]);
  assert.equal(isAbyssMapId(abyss), true, 'the Bay\'s abyss is in the mod\'s own lane');
  // an abyss borrows its template's size, which the relay cannot read: its room at any size is the server's
  assert.deepEqual(['', '.m', '.s'].map((t) => gsDungeonRoom(`dungeon:m${abyss}${t}`)), [true, true, true]);
  assert.equal(gsRunsLayout({}, SERVED), false, 'switch off: no room is the server\'s');
  assert.equal(gsRunsLayout(SWITCH, SERVED), true);
});

test('mixed room: walking MAPS.BSA, every room the relay leaves to the server is the one the server builds', { skip }, () => {
  const files = loadGameFiles(ARENA2);
  const keyOf = (loc, deps) => roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, deps)) });
  const refused = [];
  const lanes = { 1: [0, 0], [0x600]: [0, 0] };
  let dungeons = 0;
  let served = 0;
  let wholeApart = 0;
  for (let region = 0; region < files.maps.regionCount; region++) {
    const lookup = files.maps.getRegion(region)?.mapIdLookup;
    if (!lookup) continue;
    for (const [id, index] of lookup) {
      const loc = files.maps.getLocation(region, index);
      const lane = lanes[(id >>> 0) >>> 20];
      if (lane) lane[loc?.hasDungeon ? 1 : 0]++;
      if (!loc?.hasDungeon) continue;
      dungeons++;
      // The room a page enters, and the whole one a lapsed instance or a guest's quest place enters.
      const entered = keyOf(loc, { online: true });
      const whole = keyOf(loc, { online: true, whole: true });
      // The one room levels.js dungeonLevel builds for the id: its location's, at its online size.
      const own = bayLocationOf(files.maps, id >>> 0);
      const built = own?.hasDungeon ? keyOf(own, { online: true }) : null;
      if (whole !== entered) wholeApart++;
      if (gsDungeonRoom(entered)) served++;
      for (const key of new Set([entered, whole])) if (gsDungeonRoom(key) && key !== built) refused.push(key);
    }
  }
  assert.equal(dungeons, 4232, 'MAPS.BSA\'s dungeons, read whole');
  assert.deepEqual(refused, [], 'the relay strips no room the server refuses');
  assert.equal(wholeApart, 2005, 'dungeons with a whole room the server never builds');
  assert.equal(served, 3095, 'dungeons the relay leaves to the server, the spawns\' lane\'s among them; the rest keep their seat');
  assert.deepEqual(lanes, { 1: [33, 11], [0x600]: [1, 0] }, 'MAPS.BSA has 11 dungeons (and 33 other places) in the spawns\' lane, and one id, no dungeon, in the abyss\'s');
  for (const key of [SERVED, MEDIUM, SMALL, CEMETERY, UNDERCROFT]) assert.ok(dungeonLevel(files, key), `the server builds ${key}`);
  for (const key of [WHOLE_OF_MEDIUM, `${UNDERCROFT}.m`]) assert.equal(dungeonLevel(files, key), null, `the server refuses ${key}`);
  const undercroft = undercroftLocation(files.maps.getLocation(ARENA_REGION, ARENA_LOCATION));
  assert.equal(keyOf(undercroft, { online: true }), UNDERCROFT, 'the undercroft\'s room');
  assert.equal(bayLocationOf(files.maps, undercroft.mapTableData.mapId), null, 'has no MAPS.BSA row');
});

test('mixed room: switch on, the room\'s memory keeps none of its seat\'s layout foes or the loot the server keeps, for a joiner it is handed to or a newcomer\'s welcome', async () => {
  const memory = { locationKey: 'm22417712', stamp: 1, world: { foes: [{ dead: true }, { dead: true }], actions: [{ name: 'door:1', state: 'open' }], loot: [{ k: 'corpse:0' }, { k: 'enc:2' }, { k: 'loot:1' }, { k: 'srch:3' }], camps: [] } };
  for (const [vars, foes, loot] of [[SWITCH, undefined, [{ k: 'srch:3' }]], [{}, memory.world.foes, memory.world.loot]]) {
    const { r, seat, joiner } = await pair(SERVED, vars);
    await send(r, seat, 'world', memory);
    const handed = ofType(joiner, 'world');
    assert.equal(handed.length, 1, 'the joiner is handed the memory');
    assert.deepEqual(handed[0].data.world.foes, foes, vars === SWITCH ? 'with no layout foe' : 'switch off: with its foes');
    assert.deepEqual(handed[0].data.world.actions, memory.world.actions, 'and the rest of it');
    assert.deepEqual(handed[0].data.world.loot, loot, vars === SWITCH ? 'with only a search\'s find' : 'switch off: with all its loot');
    const late = r.connect();
    await r.hello(late, 'cccc-0003', at(1, 1));
    const { world } = ofType(late, 'welcome')[0];
    assert.deepEqual(world.world.foes, foes, 'a newcomer\'s welcome too');
    assert.deepEqual(world.world.loot, loot);
  }
  assert.deepEqual(memoryWithoutLayout({ locationKey: 'k', world: { loot: [{ k: 'corpse:1' }, { k: 'srch:0' }] } }), { locationKey: 'k', world: { loot: [{ k: 'srch:0' }] } });
  assert.deepEqual(memoryWithoutLayout({ locationKey: 'k', world: { foes: [1], actions: [] } }), { locationKey: 'k', world: { actions: [] } });
  for (const data of [null, { a: 1 }, { world: { actions: [] } }]) assert.equal(memoryWithoutLayout(data), data);
});

test('mixed room: a foes frame loses its layout run and keeps its encounters; a blow is a layout one unless it is an encounter\'s or an owned foe\'s', () => {
  assert.equal(withoutLayout({ n: 1, f: [record(0)], lc: 1 }), null);
  assert.deepEqual(withoutLayout({ n: 1, f: [record(0)], x: [], full: 1 }), { n: 1, f: [], x: [], full: 1 });
  assert.equal(layoutBlow({ i: 0, kind: 'melee' }), true);
  assert.equal(layoutBlow({ i: 0, al: 1 }), true, 'a companion\'s blow on a layout foe too');
  assert.equal(layoutBlow({ i: 0, xs: 1 }), false);
  assert.equal(layoutBlow({ own: 1, to: 'x' }), false);
});

test('mixed room: the address is a ws or wss host with no credentials, path, query or hash, and a bad one is no switch', async () => {
  assert.equal(gsAddressOf(BETA_GS), BETA_GS);
  assert.equal(gsAddressOf('ws://127.0.0.1:8790'), 'ws://127.0.0.1:8790');
  assert.equal(gsAddressOf(`${BETA_GS}/`), BETA_GS, 'a bare slash is the host alone');
  for (const bad of ['', 'https://beta-gs.daggerfalljs.dev', 'wss://user:pw@beta-gs.daggerfalljs.dev', 'beta-gs', `wss://${'a'.repeat(GS_ADDRESS_MAX)}.dev`, 7, null, undefined,
    `${BETA_GS}/play`, `${BETA_GS}/?a=b`, `${BETA_GS}?a=b`, `${BETA_GS}/?`, `${BETA_GS}#x`]) {
    assert.equal(gsAddressOf(bad), null, String(bad));
    assert.equal(gsFoesAddress({ GAME_SERVER_FOES: bad }), null);
  }
  const { r, seat, joiner } = await pair(SERVED, { GAME_SERVER_FOES: `${BETA_GS}/?a=b` });
  assert.equal(ofType(seat, 'welcome')[0].gs, undefined);
  assert.equal(r.room._layoutHostOf(SERVED), 'aaaa-0001', 'a bad address leaves the room to its seat');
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

test('mixed room: with GS_PASS_KEY the welcome carries the relay\'s pass for each seat\'s own id, which the game server opens', async () => {
  const KEY = 'e5'.repeat(32);
  const key = await importGsPassKey(KEY);
  const { seat, joiner } = await pair(CEMETERY, { ...SWITCH, GS_PASS_KEY: KEY });
  const nowS = Math.floor(Date.now() / 1000);
  const mine = ofType(seat, 'welcome')[0];
  const theirs = ofType(joiner, 'welcome')[0];
  assert.equal(mine.gs, BETA_GS);
  assert.equal(await openGsPass(key, mine.gp, { s: 'acct-aaaa-0001', room: CEMETERY, nowS }), 'aaaa-0001');
  assert.equal(await openGsPass(key, theirs.gp, { s: 'acct-bbbb-0002', room: CEMETERY, nowS }), 'bbbb-0002');
  assert.equal(await openGsPass(key, mine.gp, { s: 'acct-bbbb-0002', room: CEMETERY, nowS }), null, 'one seat\'s pass is no other seat\'s');
  assert.deepEqual(sessionOf(mine).gsPass, { room: CEMETERY, pass: mine.gp }, 'the session keeps it with its room');
  assert.equal(sessionOf(ofType((await pair(CEMETERY, SWITCH)).seat, 'welcome')[0]).gsPass, null, 'no key, no pass');
  assert.equal(ofType((await pair(CEMETERY, { GS_PASS_KEY: KEY })).seat, 'welcome')[0].gp, undefined, 'no game server, no pass');
  const who = { subject: 'acct-aaaa-0001', ci: null };
  const env = { ...SWITCH, GS_PASS_KEY: KEY };
  assert.equal(await openGsPass(key, await gsPassFor(env, who, CEMETERY, 'aaaa-0001', nowS), { s: 'acct-aaaa-0001', room: CEMETERY, nowS: nowS + GS_PASS_TTL_S - 1 }), 'aaaa-0001', 'a pass stands its life');
  assert.equal(await openGsPass(key, await gsPassFor(env, who, CEMETERY, 'aaaa-0001', nowS), { s: 'acct-aaaa-0001', room: CEMETERY, nowS: nowS + GS_PASS_TTL_S }), null, 'and no longer');
  assert.equal(await gsPassFor(env, who, 'town:m9', 'aaaa-0001'), null, 'a room the game server does not take');
  assert.equal(await gsPassFor({ ...SWITCH, GS_PASS_KEY: 'not hex' }, who, CEMETERY, 'aaaa-0001'), null, 'a key that is no key');
  assert.equal(await gsPassFor(env, { ci: null }, CEMETERY, 'aaaa-0001'), null, 'no account');
});

test('mixed room: a page asks for its pass again (gp) and is sealed a fresh pass for its own id, once in GS_PASS_ASK_MS, and its session takes it', async (t) => {
  const KEY = 'e5'.repeat(32);
  const key = await importGsPassKey(KEY);
  const { r, seat } = await pair(CEMETERY, { ...SWITCH, GS_PASS_KEY: KEY });
  const passes = () => ofType(seat, 'gp');
  const base = Date.now();
  await r.raw(seat, '{"t":"gp"}');
  assert.equal(passes().length, 1, 'answered on its own socket');
  const fresh = passes()[0].gp;
  const nowS = Math.floor(base / 1000);
  assert.equal(await openGsPass(key, fresh, { s: 'acct-aaaa-0001', room: CEMETERY, nowS }), 'aaaa-0001', 'its own account, room and id');
  assert.equal(await openGsPass(key, fresh, { s: 'acct-bbbb-0002', room: CEMETERY, nowS }), null, 'no other account\'s');
  assert.ok(gsPassExpiry(fresh) >= nowS + GS_PASS_TTL_S, 'a pass’s life from the ask');
  const junk = () => r.room._meterOf(seat).junk ?? 0;
  const struck = junk();
  await r.raw(seat, '{"t":"gp"}');
  assert.equal(passes().length, 1, 'asked again within the wait: no answer');
  assert.equal(junk(), struck + 1, 'and struck, as a page waits the wait out');
  t.mock.method(Date, 'now', () => base + GS_PASS_ASK_MS + 1000);
  await r.raw(seat, '{"t":"gp"}');
  assert.equal(passes().length, 2, 'asked once the wait is over: answered');
  const keyless = await pair(CEMETERY, SWITCH);
  await keyless.r.raw(keyless.seat, '{"t":"gp"}');
  assert.deepEqual(ofType(keyless.seat, 'gp'), [], 'no key, no pass');
  assert.deepEqual(parseClient('{"t":"gp"}'), { error: 'gp before hello' });
  assert.deepEqual(parseClient('{"t":"gp","id":"x","gp":"y"}', { hasHello: true }), { t: 'gp' }, 'an ask names no id: the pass is the socket\'s own');
  const { FakeWS, sockets } = fakeSocketClass();
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'aaaa-0001', secret: 'secret-of-aaaa-0001', WebSocketImpl: FakeWS });
  s.join(CEMETERY, at(1, 1));
  sockets[0].open();
  assert.equal(s.askGsPass(), false, 'no ask before the welcome');
  sockets[0].receive(ofType(seat, 'welcome')[0]);
  assert.equal(s.askGsPass(), true);
  assert.equal(sockets[0].sent.at(-1), '{"t":"gp"}');
  sockets[0].receive(passes()[1]);
  assert.deepEqual(s.gsPass, { room: CEMETERY, pass: passes()[1].gp }, 'the answer stands in for the welcome\'s pass');
  sockets[0].receive({ t: 'gp', gp: 7 });
  assert.deepEqual(s.gsPass, { room: CEMETERY, pass: passes()[1].gp }, 'and an answer with no pass leaves it');
  // an older relay answers a gp 'unknown message' and closes the socket, which the page reads as final
  assert.deepEqual([relaySupportsGp(`world${GP_RELAY_MIN - 1}`), relaySupportsGp(`world${GP_RELAY_MIN}`), relaySupportsGp(RELAY_VERSION)], [false, true, true]);
  const older = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'aaaa-0001', secret: 'secret-of-aaaa-0001', WebSocketImpl: FakeWS });
  older.join(CEMETERY, at(1, 1));
  const oldSocket = sockets.at(-1);
  oldSocket.open();
  oldSocket.receive({ ...ofType(seat, 'welcome')[0], v: `world${GP_RELAY_MIN - 1}` });
  assert.equal(older.status, 'open');
  assert.equal(older.askGsPass(), false, 'a welcome from an older relay: no ask');
  assert.ok(!oldSocket.sent.includes('{"t":"gp"}'), 'and nothing sent');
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

test('mixed room: a ?gs= that names no realm\'s game server is read as none, so the sign-in goes to the relay\'s alone', async () => {
  const keptLocation = Object.getOwnPropertyDescriptor(globalThis, 'location');
  try {
    globalThis.location = /** @type {any} */ ({ search: '?gs=wss://evil.example' });
    const session = { room: CEMETERY, id: 'aaaa-0001', gsAt: null, mintToken: async () => 'tok' };
    const motor = floorMotor();
    FakeSocket.made = [];
    const started = startGsShadowHost(motor, () => session, dungeonModes(), { WebSocketImpl: FakeSocket, log: () => {} });
    for (let i = 0; i < 3; i++) motor.update(1 / 60, STILL, 0);
    await new Promise((r) => setImmediate(r));
    assert.equal(started.host, null, 'the link\'s server is never joined');
    assert.equal(FakeSocket.made.length, 0, 'and no socket opens to it');
    session.gsAt = BETA_GS;
    motor.update(1 / 60, STILL, 0);
    motor.update(1 / 60, STILL, 0);
    await new Promise((r) => setImmediate(r));
    assert.deepEqual(FakeSocket.made.map((s) => s.url), [`${BETA_GS}/play`], 'the relay\'s game server is joined instead');

    globalThis.location = /** @type {any} */ ({ search: `?gs=${BETA_GS}` });
    FakeSocket.made = [];
    const own = startGsShadowHost(floorMotor(), () => ({ ...session, gsAt: null }), dungeonModes(), { WebSocketImpl: FakeSocket, log: () => {} });
    assert.ok(own.host, 'a realm\'s own game server on the link starts at once');
  } finally {
    if (keptLocation) Object.defineProperty(globalThis, 'location', keptLocation);
    else delete (/** @type {any} */ (globalThis)).location;
  }
});

test('mixed room: an address the page cannot join starts nothing and is said once, from the page or from the relay', async () => {
  for (const [url, gsAt] of [[`${BETA_GS}/?a=b`, BETA_GS], ['not an address', null], [null, `${BETA_GS}/x?y`]]) {
    const session = { room: CEMETERY, id: 'aaaa-0001', gsAt, mintToken: async () => 'tok' };
    const motor = floorMotor();
    const lines = [];
    FakeSocket.made = [];
    const started = startGsShadowHost(motor, () => session, dungeonModes(), { url, WebSocketImpl: FakeSocket, log: (line) => lines.push(line) });
    for (let i = 0; i < 5; i++) motor.update(1 / 60, STILL, 0);
    await new Promise((r) => setImmediate(r));
    assert.equal(started.host, null, `${url ?? gsAt}: no host`);
    assert.equal(FakeSocket.made.length, 0, 'and no socket');
    assert.equal(lines.filter((line) => line.includes('names no game server address')).length, 1, 'said once');
  }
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
  const mint = () => mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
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
  const beta = wranglerConfig(realmRelayToml(live, 'PUBKEY'));
  assert.equal(beta.vars.GAME_SERVER_FOES, BETA_GS);
  assert.equal(gsFoesAddress(beta.vars), BETA_GS);
  assert.equal(beta.vars.IDENTITY_PUBLIC_KEY, 'PUBKEY');
  assert.match(beta.vars.BOSS_BODY, /"enforce":true/, 'the boss count stays on');
  assert.equal(wranglerConfig(realmRelayToml(live, 'PUBKEY', { gsFoes: false })).vars.GAME_SERVER_FOES, undefined, 'GS_FOES=0 sets none');
  const page = read('infra/realm/realm-page.sh');
  assert.ok(page.includes("const gameServer = `wss://${process.env.GAME_SERVER_HOST}`;") && page.includes("if(!q.get('gs')){q.set('gs','${gameServer}');c=true}"), 'the page adds its realm\'s game server');
  assert.equal(BETA_GS, `wss://${REALM_HOSTS.beta.gameServer}`, 'the address is the one the beta page adds');
  const liveRealm = wranglerConfig(realmRelayToml(live, 'PUBKEY', { realm: 'live' }));
  assert.equal(liveRealm.vars.GAME_SERVER_FOES, `wss://${REALM_HOSTS.live.gameServer}`, "live on the box sends the dungeons to its own game server");
  assert.deepEqual(servedRoomsWrong(realmRelayToml(live, 'PUBKEY', { realm: 'live' }), live, { gsFoes: true, realm: 'live' }), [], 'and the check holds it to that one');
  assert.equal(servedRoomsWrong(realmRelayToml(live, 'PUBKEY'), live, { gsFoes: true, realm: 'live' }).length, 1, "a live relay sending them to the beta's is wrong");
  assert.match(read('infra/realm/realm-stack.sh'), /sudo -u dfo -H env [^\n]*\bGS_FOES="\$GS_FOES" [^\n]*bash -euo pipefail <<'AS_DFO'/, 'the config step hears GS_FOES');
});

test('mixed room: the beta\'s config step sets the relay\'s switch only under GS_FOES=1, as the game server runs foes only then', (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'mixed-betacfg-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  for (const sub of ['server', 'server-account']) {
    mkdirSync(join(dir, sub));
    copyFileSync(fileURLToPath(new URL(`../../${sub}/wrangler.toml`, import.meta.url)), join(dir, sub, 'wrangler.toml'));
  }
  const script = fileURLToPath(new URL('../../infra/realm/realmConfigs.mjs', import.meta.url));
  for (const [value, on] of [['1', true], [undefined, false], ['0', false], ['', false], ['true', false], ['yes', false]]) {
    const env = { ...process.env };
    delete env.GS_FOES;
    if (value !== undefined) env.GS_FOES = value;
    execFileSync(process.execPath, [script, '--relay', 'PUBKEY'], { cwd: dir, env, stdio: 'pipe' });
    const vars = wranglerConfig(readFileSync(join(dir, 'server', 'wrangler.beta.toml'), 'utf8')).vars;
    assert.equal(vars.GAME_SERVER_FOES, on ? BETA_GS : undefined, `GS_FOES=${value}`);
  }
  assert.match(read('game-server/src/gameServer.js'), /const foes = process\.env\.GS_FOES === '1';/, 'the server reads it the same way');
});
