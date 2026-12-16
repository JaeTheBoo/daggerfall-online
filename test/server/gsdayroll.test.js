// The game server's read of a rerolled dungeon's day roll: the ask's law (src/net/gsDayRollLaw.js on
// src/net/gsSignedAsk.js), the account service's door that answers it (server-account/src/dungeonDays.js gsDungeonDay)
// on the real Worker and its node:sqlite database, and the reader each game server thread keeps
// (game-server/src/dayRollReads.js). The door reads a day a page's ask drew and never draws one.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { standService } from '../accountDb.mjs';
import { keys } from './gsLootSeats.mjs';
import { ROUTES } from '../../server-account/src/service.js';
import {
  sealGsDayRoll,
  openGsDayRoll,
  GS_DAY_ROLL_PATH,
  GS_DAY_ROLL_SIG_HEADER,
  GS_DAY_ROLL_AGE_MAX_MS,
  GS_DAY_ROLL_V,
} from '../../src/net/gsDayRollLaw.js';
import { sealGsChapters, openGsChapters } from '../../src/net/gsChaptersLaw.js';
import { createDayRollReads, dayRollReadsFromEnv } from '../../game-server/src/dayRollReads.js';
import { isLairDayRoll, isSpawnDayRoll } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { worldLaneMapId, SPAWN_WORLD_LANE } from '../../src/world/worldWide/worldLanes.js';

const { subtle } = globalThis.crypto;
const LAIR_ID = lairPlaceId(4242);
const OTHER_LAIR_ID = lairPlaceId(4243);
const SPAWN_ID = worldLaneMapId(SPAWN_WORLD_LANE, 1500, 40);
/** Privateer's Hold: a MAPS.BSA dungeon, never drawn again. */
const BAY_ID = 187853213;
const NOW_MS = 1_800_000_000_000;
const SERVICE_URL = 'https://accounts.invalid';

const rowCount = (service) => service.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM dungeon_days').get().n;

/** The service holding the game server's public half, today's rolls of `ids` drawn by a page's ask. */
async function standDrawn(ids = [LAIR_ID, SPAWN_ID]) {
  const pair = await keys();
  const service = await standService({ GS_GRANT_PUBLIC_KEY: pair.raw });
  const page = await service.guest();
  const drawn = await service.call('/v1/dungeons/days', { ids }, page.secret);
  assert.equal(drawn.status, 200, JSON.stringify(drawn.body));
  const asks = [];
  const fetch = (url, init) => {
    asks.push(url);
    return worker.fetch(new Request(url, init), service.env);
  };
  return { service, pair, drawn: drawn.body, fetch, asks };
}

/** The door's answer to an ask sealed with `privateKey` at `nowMs`, or to `sig` in place of the ask's own. */
async function askDoor(stood, { id, day, privateKey = stood.pair.privateKey, nowMs = Date.now(), sig = undefined, method = 'POST' }) {
  const sealed = await sealGsDayRoll(privateKey, { id, day }, { subtle, nowMs });
  const headers = sig === null ? {} : { [GS_DAY_ROLL_SIG_HEADER]: sig ?? sealed.sig };
  const res = await stood.fetch(`${SERVICE_URL}${GS_DAY_ROLL_PATH}`, method === 'POST' ? { method, headers, body: sealed.body } : { method });
  return { status: res.status, body: await res.json() };
}

test("day roll's law: an ask for a rerolled dungeon's day opens for its audience while young; another door's signature never opens it", async () => {
  const pair = await keys();
  const other = await keys();
  const sealed = await sealGsDayRoll(pair.privateKey, { id: LAIR_ID, day: 20437 }, { subtle, nowMs: NOW_MS, audience: 'beta' });
  const open = (body, sig, options = {}) =>
    openGsDayRoll(body, sig, 'key' in options ? options.key : pair.publicKey, { subtle, nowMs: options.now ?? NOW_MS, audience: options.audience ?? 'beta' });
  assert.deepEqual(await open(sealed.body, sealed.sig), { ok: true, id: LAIR_ID, day: 20437 });
  assert.deepEqual(await open(sealed.body, sealed.sig, { now: NOW_MS + GS_DAY_ROLL_AGE_MAX_MS }), { ok: true, id: LAIR_ID, day: 20437 });
  assert.deepEqual(await open(sealed.body, sealed.sig, { now: NOW_MS + GS_DAY_ROLL_AGE_MAX_MS + 1 }), { error: 'gs-stale' });
  assert.deepEqual(await open(sealed.body, sealed.sig, { audience: 'live' }), { error: 'gs-signature' });
  assert.deepEqual(await open(sealed.body, sealed.sig, { key: other.publicKey }), { error: 'gs-signature' });
  assert.deepEqual(await open(sealed.body, sealed.sig, { key: null }), { error: 'gs-closed' });
  const chapters = await sealGsChapters(pair.privateKey, { subtle, nowMs: NOW_MS, audience: 'beta' });
  assert.deepEqual(await open(chapters.body, chapters.sig), { error: 'gs-signature' }, "the chapters' ask opens no roll's");
  assert.deepEqual(await openGsChapters(sealed.body, sealed.sig, pair.publicKey, { subtle, nowMs: NOW_MS, audience: 'beta' }), { error: 'gs-signature' }, "nor a roll's ask the chapters'");
  for (const fields of [{ id: BAY_ID, day: 20437 }, { id: LAIR_ID, day: 0 }, { id: LAIR_ID, day: 1.5 }, { id: String(LAIR_ID), day: 20437 }])
    assert.equal(await sealGsDayRoll(pair.privateKey, fields, { subtle, nowMs: NOW_MS }), null, JSON.stringify(fields));
  // a Bay dungeon's ask signed by hand, its signature good: the door reads no such ask
  const body = new TextEncoder().encode(JSON.stringify({ id: BAY_ID, day: 20437, v: GS_DAY_ROLL_V, at: NOW_MS }));
  const signed = new Uint8Array([...new TextEncoder().encode(`${GS_DAY_ROLL_V}\nbeta\n`), ...body]);
  const sig = Buffer.from(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, signed))).toString('base64url');
  assert.deepEqual(await open(body, sig), { error: 'gs-shape' });
});

test("day roll's door: the game server reads the roll a page was told; a day not drawn answers none and draws nothing", async () => {
  assert.ok(ROUTES.has(GS_DAY_ROLL_PATH));
  const stood = await standDrawn();
  const { day, rolls } = stood.drawn;
  const lair = await askDoor(stood, { id: LAIR_ID, day });
  assert.deepEqual(lair, { status: 200, body: { day, roll: rolls[LAIR_ID] } });
  assert.ok(isLairDayRoll(lair.body.roll));
  const spawn = await askDoor(stood, { id: SPAWN_ID, day });
  assert.ok(isSpawnDayRoll(spawn.body.roll));
  assert.deepEqual(spawn.body, { day, roll: rolls[SPAWN_ID] });
  const kept = rowCount(stood.service);
  assert.ok(isLairDayRoll((await askDoor(stood, { id: OTHER_LAIR_ID, day })).body.roll), 'the whole day is drawn, so a lair no page named has its roll');
  assert.deepEqual(await askDoor(stood, { id: LAIR_ID, day: day + 1 }), { status: 200, body: { day: day + 1, roll: null } }, 'tomorrow is not drawn yet');
  assert.equal(rowCount(stood.service), kept, 'the door draws nothing');
});

test("day roll's door: a stranger's ask, a stale one, an unsigned one and a service with no key are refused", async () => {
  const stood = await standDrawn();
  const { day } = stood.drawn;
  const stranger = await keys();
  assert.deepEqual(await askDoor(stood, { id: LAIR_ID, day, privateKey: stranger.privateKey }), { status: 401, body: { error: 'gs-signature' } });
  assert.deepEqual(await askDoor(stood, { id: LAIR_ID, day, nowMs: Date.now() - GS_DAY_ROLL_AGE_MAX_MS - 1000 }), { status: 409, body: { error: 'gs-stale' } });
  assert.deepEqual(await askDoor(stood, { id: LAIR_ID, day, sig: null }), { status: 401, body: { error: 'gs-signature' } });
  assert.equal((await askDoor(stood, { id: LAIR_ID, day, method: 'GET' })).status, 405);
  const keyless = await standService({});
  const res = await askDoor({ ...stood, fetch: (url, init) => worker.fetch(new Request(url, init), keyless.env) }, { id: LAIR_ID, day });
  assert.deepEqual(res, { status: 503, body: { error: 'gs-closed' } });
});

test("day roll's reader: it reads the page's roll once and keeps it; two asks at once are one; a day not drawn is asked again", async () => {
  const stood = await standDrawn();
  const { day, rolls } = stood.drawn;
  const reads = createDayRollReads({ url: SERVICE_URL, key: stood.pair.privateKey, fetch: stood.fetch, log: () => assert.fail('nothing failed') });
  const [one, other] = await Promise.all([reads.rollOf(LAIR_ID, day), reads.rollOf(LAIR_ID, day)]);
  assert.deepEqual(one, rolls[LAIR_ID]);
  assert.equal(other, one);
  assert.equal(await reads.rollOf(LAIR_ID, day), one, 'kept');
  assert.equal(stood.asks.length, 1, 'one ask for three reads');
  assert.equal(await reads.rollOf(LAIR_ID, day + 1), null);
  assert.equal(await reads.rollOf(LAIR_ID, day + 1), null);
  assert.equal(stood.asks.length, 3, 'a day not drawn is not kept, so once a page draws it the roll is read');
  assert.deepEqual(reads.stats(), { kept: 1, failed: 0 });
});

test("day roll's reader: a failing service answers none and is said once an hour; the oldest roll goes past the bound", async () => {
  const stood = await standDrawn([LAIR_ID, OTHER_LAIR_ID]);
  const { day } = stood.drawn;
  const lines = [];
  let nowMs = Date.now();
  let down = true;
  const fetch = (url, init) => (down ? Promise.reject(new TypeError('fetch failed')) : stood.fetch(url, init));
  const reads = createDayRollReads({ url: SERVICE_URL, key: stood.pair.privateKey, fetch, log: (line) => lines.push(line), nowMs: () => nowMs, keptMax: 1 });
  assert.equal(await reads.rollOf(LAIR_ID, day), null);
  assert.equal(await reads.rollOf(LAIR_ID, day), null);
  assert.equal(lines.length, 1, 'said once');
  assert.match(lines[0], /^day rolls: the account service gave none \(TypeError\)/);
  nowMs += 60 * 60_000;
  assert.equal(await reads.rollOf(LAIR_ID, day), null);
  assert.equal(lines.length, 2, 'and again an hour on');
  assert.deepEqual(reads.stats(), { kept: 0, failed: 3 });
  down = false;
  nowMs = Date.now();
  assert.ok(await reads.rollOf(LAIR_ID, day), 'the service back: read');
  assert.ok(await reads.rollOf(OTHER_LAIR_ID, day));
  assert.equal(reads.stats().kept, 1, 'the bound holds');
  const asked = stood.asks.length;
  await reads.rollOf(LAIR_ID, day);
  assert.equal(stood.asks.length, asked + 1, 'the oldest went, so it is asked again');
});

test("day roll's reader from the environment: off with no grant key, said; with one it reads the service's roll", async () => {
  const lines = [];
  assert.equal(await dayRollReadsFromEnv({}, { url: SERVICE_URL, log: (line) => lines.push(line) }), null);
  assert.equal(await dayRollReadsFromEnv({ GS_GRANT_KEY: 'not a key' }, { url: SERVICE_URL, log: (line) => lines.push(line) }), null);
  assert.deepEqual(lines, Array(2).fill("day rolls: off (no GS_GRANT_KEY): no rerolled dungeon's day room is built here"));
  const stood = await standDrawn();
  const original = globalThis.fetch;
  globalThis.fetch = stood.fetch;
  try {
    const reads = await dayRollReadsFromEnv({ GS_GRANT_KEY: stood.pair.pkcs8 }, { url: SERVICE_URL, log: () => {} });
    assert.ok(reads);
    assert.deepEqual(await reads.rollOf(LAIR_ID, stood.drawn.day), stood.drawn.rolls[LAIR_ID]);
  } finally {
    globalThis.fetch = original;
  }
});
