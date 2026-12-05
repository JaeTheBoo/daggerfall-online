// The staff Events tab's world (server/src/staffWorld.js) on the real hub over fake storage (test/fakeRoom.mjs): the world
// block the staff events look answers - every clock-run event's instants from its own law, the sites players agree on,
// each lane's Abyss Dungeon, the wild dragons only once landed, the Elite Breaches - the law door handing it back, an
// Abyss Dungeon raised now (refused while one stands, on a lane or a region it may not rise in), and the account
// service's doors: the world and the seats' battles passed to the page, the Abyss op, and a Moderator refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server/src/index.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { takeStaffEventOrder, takeStaffEventLaw, STAFF_EVENT_OPS } from '../../server/src/staffEvents.js';
import { worldLook } from '../../server/src/staffWorld.js';
import { SOCIAL_ROOM, SAFE_LAW_PATH, mapPixelOfWire, gateLaneKey } from '../../src/net/wire.js';
import { mintStaffEventOrder, orderValid } from '../../src/net/identityToken.js';
import { gateAt, GATE_LANES_OPEN } from '../../src/net/gate/gateLaw.js';
import { foldGateSite } from '../../src/net/gate/gateHerald.js';
import { serpentAt } from '../../src/net/serpent/serpentLaw.js';
import { SERPENT_SITE_RECORD } from '../../src/net/serpent/serpentHerald.js';
import { ketchVoyageAt, KT_THEATRES, KT_STATION_CITIES } from '../../src/net/ketch/ketchLaw.js';
import { FESTIVALS } from '../../src/net/festivalLaw.js';
import { SD_LANE_SPAN, SD_LIFETIME_MS } from '../../src/net/superDungeon/sdLaw.js';
import { ABYSS_BY_CENSUS, staffAbyssAsk } from '../../src/net/staffEvent/staffEventLaw.js';
import { dragonWatchKeyOf, dragonOmenSeeds } from '../../src/net/dragon/dragonSeed.js';
import { dragonCandidates, isDragonOmen, dragonTimes, dragonCellOf, DRAGON_CELL_PX, DRAGON_CELLS_A_WATCH, DRAGON_WATCH_MS } from '../../src/net/dragon/dragonLaw.js';
import { standService } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { seatBattles } from '../../server-account/src/staffEvents.js';

const { subtle } = globalThis.crypto;
/** A Bay day the festival was open (its starfall's), and a day long after it closed. */
const FESTIVAL_NOW = FESTIVALS[0].fromMs + 3 * 86_400_000 + 20 * 60_000;
const NOW = Date.UTC(2026, 10, 29, 18, 0, 0);
const DRAGON_SECRET = 'a test relay secret for its dragons';

/** The real hub, its staff orders taken through the door the law door calls. */
function hubOf(vars = {}) {
  const world = fakeRooms({ vars });
  const hub = world.room(SOCIAL_ROOM);
  const order = (op, more = {}, now = NOW) => takeStaffEventOrder(hub.room, { o: 'sevent', s: 'acct', op, ...more }, now);
  return { world, hub, order };
}

test('the look carries the world: each lane\'s gate and the serpent by their laws, each ketch, the festival\'s starfall, the Abyss lanes, the Elite Breaches', async () => {
  const { hub, order } = hubOf();
  const answer = await order('look');
  assert.equal(answer.ok, true);
  const world = answer.w;
  assert.equal(world.at, NOW);
  assert.deepEqual(world.gates.map((gate) => gate.lane), [...GATE_LANES_OPEN]);
  for (const gate of world.gates) {
    const times = gateAt(NOW, gate.lane);
    assert.deepEqual([gate.n, gate.omenAt, gate.openAt, gate.wrathAt, gate.site, gate.fell], [times.day, times.omenAt, times.openAt, times.wrathAt, null, false]);
  }
  const serpent = serpentAt(NOW);
  assert.deepEqual([world.serpent.n, world.serpent.omenAt, world.serpent.soundAt, world.serpent.site], [serpent.day, serpent.omenAt, serpent.soundAt, null]);
  assert.deepEqual(world.ketches.map((ketch) => ketch.lane), [...KT_THEATRES]);
  for (const ketch of world.ketches) {
    const voyage = ketchVoyageAt(NOW, ketch.lane);
    assert.deepEqual([ketch.n, ketch.phase, ketch.at, ketch.city], [voyage.n, voyage.phase, voyage.at, KT_STATION_CITIES[ketch.lane]]);
  }
  assert.deepEqual([world.starfall.runs, world.starfall.stars], [false, []], 'no star falls once the festival is over');
  assert.equal(world.abyss.length, 10, 'the Bay\'s lane and every province\'s, Cyrodiil\'s among them');
  assert.ok(world.abyss.every((lane) => lane.phase === 'gone'));
  assert.deepEqual(world.elite, { live: 0, between: true, until: null }, 'none live, so none mid-trial');
  assert.deepEqual(world.dragons, [], 'a relay with no secret brings no dragon down');
  assert.equal(world.raids, null, 'no towns table pinned: the raids are each game\'s');

  // the festival open: tonight's stars on the Bay's lane, from the law
  const during = (await order('look', {}, FESTIVAL_NOW)).w.starfall;
  assert.equal(during.runs, true);
  assert.ok(during.stars.some((star) => star.lane === 0), 'the Bay\'s stars fall');
  assert.ok(during.stars.every((star) => star.endAt > star.fallAt));

  // where two players agree a gate stands, the look names it; a serpent's native point is said as its map pixel
  const day = gateAt(NOW, 0).day;
  let record = null;
  for (const sub of ['a1', 'a2']) record = foldGateSite(record, day, sub, 210, 220, 'Glenpoint');
  await hub.room.state.storage.put(gateLaneKey('gatesite', 0), record);
  hub.room._gateSiteRecs.delete(0);
  const serpentDay = serpentAt(NOW).day;
  let serpentRecord = null;
  for (const sub of ['a1', 'a2']) serpentRecord = foldGateSite(serpentRecord, serpentDay, sub, 6_000_000, 9_000_000, 'the Bay');
  await hub.room.state.storage.put(SERPENT_SITE_RECORD, serpentRecord);
  hub.room._serpentSiteRec = undefined;
  const placed = (await order('look')).w;
  assert.deepEqual(placed.gates[0].site, { px: 210, py: 220, nm: 'Glenpoint' });
  const [serpentX, serpentY] = mapPixelOfWire(6_000_000, 9_000_000);
  assert.deepEqual(placed.serpent.site, { px: serpentX, py: serpentY, nm: 'the Bay' });
});

test('a wild dragon is in the look only from its landing until it climbs away - never before', async () => {
  const { order } = hubOf({ GATE_SIGNING_KEY: DRAGON_SECRET });
  const key = await dragonWatchKeyOf(DRAGON_SECRET, { subtle });
  let found = null;
  for (let watch = Math.floor(NOW / DRAGON_WATCH_MS); !found && watch < Math.floor(NOW / DRAGON_WATCH_MS) + 48; watch++) {
    const seeds = await dragonOmenSeeds(key, watch, DRAGON_CELLS_A_WATCH, { subtle });
    found = dragonCandidates({ w: watch, seeds }).find(isDragonOmen) ?? null;
  }
  assert.ok(found, 'some watch of two days brings one down');
  const times = dragonTimes(found);
  const before = (await order('look', {}, times.landAt - 1)).w.dragons;
  assert.deepEqual(before, [], 'not a moment before it lands');
  const landed = (await order('look', {}, times.landAt)).w.dragons;
  const cell = dragonCellOf(found);
  assert.deepEqual(landed.map((dragon) => [dragon.landAt, dragon.leaveAt, dragon.px, dragon.py, dragon.cell]), [
    [times.landAt, times.leaveAt, cell.cx * DRAGON_CELL_PX + Math.floor(DRAGON_CELL_PX / 2), cell.cy * DRAGON_CELL_PX + Math.floor(DRAGON_CELL_PX / 2), DRAGON_CELL_PX],
  ]);
  assert.deepEqual((await order('look', {}, times.leaveAt + 10 * 60_000)).w.dragons, [], 'gone once it climbed away');
});

test("an Abyss Dungeon raised now: kept, fanned to everyone, in the look; refused while one stands, off its lane's regions, townless, or on no lane", async () => {
  const { hub, order } = hubOf();
  const fanned = [];
  const fan = hub.room._sdFan.bind(hub.room);
  hub.room._sdFan = (said) => {
    fanned.push(said);
    fan(said);
  };
  assert.ok(STAFF_EVENT_OPS.includes('abyss'));
  assert.deepEqual((await order('abyss', { ev: { ln: 0, rg: 2 } })).why, 'abyss-region', 'a region with no town to rise by');
  const raised = await order('abyss', { ev: { ln: 0, rg: 17 } });
  assert.equal(raised.ok, true, JSON.stringify(raised));
  const record = await hub.room._sdOf(0);
  assert.deepEqual([record.ph, record.r, record.s % SD_LANE_SPAN > 0, record.until - record.at], ['risen', 17, true, SD_LIFETIME_MS]);
  assert.deepEqual(fanned.map((said) => [said.s, said.ph]), [[record.s, 'risen']], "fanned through the hub's own fan, to every game online");
  assert.deepEqual(raised.w.abyss[0].phase, 'risen');
  assert.deepEqual((await order('abyss', { ev: { ln: 0, rg: 20 } })).why, 'abyss-standing');
  assert.deepEqual((await order('abyss', { ev: { ln: 2, rg: 17 } })).why, 'abyss-region', "a Bay region is not Hammerfell's lane's");
  assert.deepEqual((await order('abyss', { ev: { ln: 1, rg: 2 } })).why, 'abyss-region');
  assert.deepEqual((await order('abyss', { ev: { ln: 10, rg: -1 } })).why, 'abyss-lane', 'no lane past the theatres');
  const cyrodiil = await order('abyss', { ev: { ln: 9, rg: 70 } });
  assert.equal(cyrodiil.ok, true, `Cyrodiil's lane stands one as every province's: ${JSON.stringify(cyrodiil)}`);
  assert.deepEqual([(await hub.room._sdOf(9)).ph, (await hub.room._sdOf(9)).r], ['risen', 70]);
  assert.deepEqual((await order('abyss', { ev: { ln: 0 } })).why, 'abyss-lane', 'a shape the law refuses');
  // the census's pick on a lane with nobody about: its great cities, as the director's own would be
  const census = await order('abyss', { ev: { ln: 3, rg: ABYSS_BY_CENSUS } });
  assert.equal(census.ok, true);
  assert.equal((await hub.room._sdOf(3)).r, -1);
});

test('the shape of an Abyss order, held the same by the law, the signed order and the page', () => {
  assert.deepEqual(staffAbyssAsk({ ln: 0, rg: -1 }), { ln: 0, rg: -1 });
  assert.deepEqual(staffAbyssAsk({ ln: 4, rg: ABYSS_BY_CENSUS }), { ln: 4, rg: -2 });
  for (const bad of [null, {}, { ln: 10, rg: 0 }, { ln: 0, rg: -3 }, { ln: 0, rg: 71 }, { ln: 0.5, rg: 0 }, { ln: 0, rg: 0, extra: 1 }]) assert.equal(staffAbyssAsk(bad), null, JSON.stringify(bad));
  const base = { o: 'sevent', s: 'acct', i: 1, e: 2 };
  assert.equal(orderValid({ ...base, op: 'abyss', ev: { ln: 0, rg: 17 } }), true);
  assert.equal(orderValid({ ...base, op: 'abyss', ev: { ln: 0, rg: 17 }, ei: 'abcdef12' }), false);
  assert.equal(orderValid({ ...base, op: 'abyss', ev: { ln: 12, rg: 17 } }), false);
});

test('the law door hands the hub\'s world back with its book', async () => {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const world = fakeRooms({ vars: { IDENTITY_PUBLIC_KEY: publicKey } });
  const nowS = Math.floor(Date.now() / 1000);
  const order = await mintStaffEventOrder({ s: 'acct', op: 'look' }, pair.privateKey, { subtle, nowS });
  const response = await worker.fetch(new Request(`https://relay.example${SAFE_LAW_PATH}`, { method: 'POST', body: JSON.stringify({ order }) }), { ROOMS: world.ROOMS, IDENTITY_PUBLIC_KEY: publicKey });
  const body = await response.json();
  assert.equal(response.status, 200, JSON.stringify(body));
  assert.ok(Array.isArray(body.l));
  assert.ok(Array.isArray(body.w?.gates) && Array.isArray(body.w?.ketches), 'the world rides back');
});

// ═══ THE ACCOUNT SERVICE ═══
const PASSWORD = 'a good long one';
const RELAY = 'https://relay.example' + SAFE_LAW_PATH;
const encoder = new TextEncoder();
async function extensionKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  let last = 0;
  return {
    pub,
    proof: async (what, handle) => {
      const ts = Math.max(Math.floor(Date.now() / 1000), last + 1);
      last = ts;
      const sig = Buffer.from(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, encoder.encode(staffWords(what, handle.toLowerCase(), ts))))).toString('base64url');
      return { pub, ts, sig };
    },
  };
}

/** The Worker with an Admin and a Moderator signed in, its pushed orders taken by the real hub above. */
async function standService_() {
  const chiefKey = await extensionKey();
  const service = await standService({ DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`, RELAY_LAW_URL: RELAY });
  const { hub } = hubOf();
  hub.room._loadKey = async () => {};
  hub.room._verifyKey = service.identityPublic;
  const realFetch = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    if (String(url) !== RELAY) return realFetch(url, init);
    const said = await takeStaffEventLaw(hub.room, JSON.parse(init.body).order, Date.now());
    return Response.json(said.ok ? said : { ...said, error: 'not taken' }, { status: said.ok ? 200 : 409 });
  };
  const call = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.1', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  for (const handle of ['SirMcMobdon', 'Asynian']) await service.registered(handle);
  const chief = (await call('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const invite = await call('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const moderatorKey = await extensionKey();
  const moderator = (await call('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) })).body;
  return { ...service, hub, call, chief, moderator, database: service.env.DB._raw, restore: () => (globalThis.fetch = realFetch) };
}

test("the service hands the page the hub's world and the seats' battles, raises an Abyss Dungeon for an Admin, and refuses a Moderator", async () => {
  const service = await standService_();
  try {
    const listed = await service.call('/v1/staff/events', {}, service.chief.session);
    assert.equal(listed.status, 200, JSON.stringify(listed.body));
    assert.ok(Array.isArray(listed.body.world?.gates), "the hub's world");
    assert.deepEqual(listed.body.seats, [], 'no battle this week');
    assert.deepEqual(await service.call('/v1/staff/events', {}, service.moderator.session), { status: 403, body: { error: 'staff-admin' } });
    assert.deepEqual(await service.call('/v1/staff/event', { op: 'abyss', lane: 0, region: 17 }, service.moderator.session), { status: 403, body: { error: 'staff-admin' } });

    const raised = await service.call('/v1/staff/event', { op: 'abyss', lane: 0, region: 17 }, service.chief.session);
    assert.equal(raised.status, 200, JSON.stringify(raised.body));
    assert.equal(raised.body.world.abyss[0].phase, 'risen');
    assert.deepEqual(await service.call('/v1/staff/event', { op: 'abyss', lane: 0, region: 17 }, service.chief.session), { status: 409, body: { error: 'event-abyss-standing' } });
    assert.deepEqual(await service.call('/v1/staff/event', { op: 'abyss', lane: 0, region: 99 }, service.chief.session), { status: 400, body: { error: 'event-abyss-lane' } });
    assert.deepEqual(await service.call('/v1/staff/event', { op: 'abyss', lane: 2, region: 17 }, service.chief.session), { status: 400, body: { error: 'event-abyss-region' } });
    const rows = service.database.prepare("SELECT detail, outcome FROM staff_audit WHERE act = 'abyss-start' ORDER BY id").all().map((row) => [JSON.parse(row.detail), row.outcome]);
    assert.deepEqual(rows[0], [{ lane: 0, region: 17 }, 'ok']);
    assert.deepEqual(rows.slice(1).map(([detail, outcome]) => [detail.error, outcome]), [['event-abyss-standing', 'failed'], ['event-abyss-region', 'failed']]);
  } finally {
    service.restore();
  }
});

test("the seats' battles: those not over that start within the week, each with its confirmed seat's place, a seat no longer confirmed with none", async () => {
  const service = await standService({});
  const database = service.env.DB._raw;
  const nowS = 1_900_000_000;
  const battle = (week, key, kind, startsAt, endsAt, state = 'scheduled') =>
    database
      .prepare("INSERT INTO town_seat_battles (week, key, kind, tier, attacker, defender, starts_at, ends_at, state, at) VALUES (?, ?, ?, 'palace', 'g1', 'g2', ?, ?, ?, 1)")
      .run(week, key, kind, startsAt, endsAt, state);
  battle(1, 101, 'siege', nowS + 3600, nowS + 5400);
  battle(1, 102, 'tourney', nowS - 600, nowS + 600);
  battle(1, 103, 'revolt', nowS - 9000, nowS - 60, 'scheduled');
  battle(1, 104, 'siege', nowS + 8 * 86400, nowS + 8 * 86400 + 1800);
  battle(1, 105, 'siege', nowS + 60, nowS + 1800, 'void');
  const listed = await seatBattles(service.env.DB, nowS);
  assert.deepEqual(listed.map((row) => [row.key, row.kind, row.startsAt, row.px]), [[102, 'tourney', nowS - 600, null], [101, 'siege', nowS + 3600, null]]);
});
