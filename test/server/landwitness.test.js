// What the witnesses say of a place past the Bay counts only on today's land, and what they said on the older land went
// at the switch (migration 0240). Driven through the Worker over node:sqlite with every migration applied.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { standService, T0 } from '../accountDb.mjs';
import { LAND_LAW } from '../../src/world/tamriel/landLaw.js';
import {
  PIXEL_LANE_FIRST,
  PIXEL_LANE_LAST,
  hubsOnLand,
  pixelMadeId,
  pixelMadeIdSql,
  placeLandOk,
  witnessLandOk,
} from '../../src/net/landWitnessLaw.js';
import { COUNTRY_LANE, COUNTRY_LANES, LAIR_LANE, countryPlaceId } from '../../src/world/tamrielCountry.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { arenaLocationIndex, arenaPlaceId } from '../../src/world/arenaLocations.js';
import { accountBoard, accountMarket, accountRoll, accountSeats, accountTowns } from '../../src/net/accountClient.js';

const DAY = 86_400;
const MIGRATION = readFileSync(
  new URL('../../server-account/migrations/0240_land_witness.sql', import.meta.url),
  'utf8',
);
/** Cyrodiil, a province's region; Anticlere, a Bay region. */
const CYRODIIL = 70;
const ANTICLERE = 21;
const KVATCH = { provinceIndex: 8, id: 3 };
const ARENA = arenaPlaceId(KVATCH);
const COUNTRY = countryPlaceId(123_456);
const LAIR = lairPlaceId(4_321);
const CAPITAL = capitalPlaceId(0);
/** A Bay town's map id: its pixel, as MAPS.BSA keys it. */
const BAY_TOWN = 212 * 1000 + 207;
const KEY_ID = "CAST(substr(key, instr(key, ':') + 1) AS INTEGER)";

let now = T0;
const realNow = Date.now;
const clock = (s) => {
  now = s;
  Date.now = () => now * 1000;
};
test.after(() => {
  Date.now = realNow;
});
clock(T0);

async function stand() {
  const s = await standService({
    CHAPTERS_OPEN: 'on',
    SEATS_OPEN: 'on',
    BOARD_OPEN: 'on',
    PROFESSIONS_OPEN: 'on',
    MARKS_OPEN: 'on',
  });
  const raw = s.env.DB._raw;
  /** A registered account old enough to witness. */
  const witness = async (handle) => {
    const who = await s.registered(handle);
    raw.prepare('UPDATE players SET registered_at = ? WHERE id = ?').run(now - 9 * DAY, who.id);
    return who;
  };
  const rows = (kind) =>
    raw
      .prepare('SELECT DISTINCT key, region FROM world_witness WHERE kind = ? ORDER BY key')
      .all(kind)
      .map((r) => ({ ...r }));
  return { ...s, raw, witness, rows };
}

test("LAND-WITNESS the law: a pixel-made id is a countryside place's or a lair's, never a capital's, an Arena place's or a Bay place's; a province's report counts on today's land alone; a board off the Bay's map likewise", () => {
  assert.equal(PIXEL_LANE_FIRST, COUNTRY_LANE);
  assert.equal(PIXEL_LANE_LAST, LAIR_LANE);
  assert.equal(PIXEL_LANE_FIRST + COUNTRY_LANES, PIXEL_LANE_LAST);
  for (const n of [0, 123_456, (1 << 25) - 1]) assert.ok(pixelMadeId(countryPlaceId(n)), `country ${n}`);
  for (const c of [0, 4_321, 0x7ffff]) assert.ok(pixelMadeId(lairPlaceId(c)), `lair ${c}`);
  assert.ok(!pixelMadeId(CAPITAL), "a capital's id carries");
  assert.ok(!pixelMadeId(ARENA), "an Arena place's id carries");
  assert.ok(!pixelMadeId(BAY_TOWN), "a Bay place's id is its pixel's own");
  assert.ok(!pixelMadeId(((COUNTRY_LANE << 20) | 5) >>> 0), 'no country without its bit');
  assert.ok(!pixelMadeId('3221749760'), 'a number, not its text');
  const db = new DatabaseSync(':memory:');
  const sql = db.prepare(`SELECT ${pixelMadeIdSql('v')} AS m FROM (SELECT ? AS v)`);
  for (const id of [COUNTRY, LAIR, CAPITAL, ARENA, BAY_TOWN, countryPlaceId(0), ((PIXEL_LANE_LAST + 1) << 20) >>> 0])
    assert.equal(Boolean(sql.get(id).m), pixelMadeId(id), `the SQL reads ${id} as the law does`);
  for (const m of [KEY_ID, 'map', 'map_id'])
    assert.ok(MIGRATION.replace(/\s+/g, ' ').includes(pixelMadeIdSql(m)), `the migration asks the law's test of ${m}`);

  assert.ok(witnessLandOk(ANTICLERE, undefined), "a Bay region's report needs no land");
  assert.ok(witnessLandOk(CYRODIIL, LAND_LAW));
  for (const region of [62, CYRODIIL])
    for (const land of [undefined, 0, String(LAND_LAW), LAND_LAW + 1])
      assert.ok(!witnessLandOk(region, land), `${region} on ${land}`);
  assert.ok(placeLandOk(999, 499, undefined) && placeLandOk(0, 0, undefined), "the Bay's own map");
  assert.ok(!placeLandOk(1000, 0, undefined) && !placeLandOk(0, -1, undefined) && !placeLandOk(5, 500, 0), 'past it');
  assert.ok(placeLandOk(1482, 926, LAND_LAW));
  const hubs = { [ANTICLERE]: [207, 212] };
  assert.deepEqual(hubsOnLand(hubs), { [ANTICLERE]: [207, 212], land: LAND_LAW });
  assert.deepEqual(hubs, { [ANTICLERE]: [207, 212] }, "the caller's hubs untouched");
});

test("LAND-WITNESS the client names today's land with every report and every market request's hubs; a request with no hubs is sent as it was", async () => {
  const seen = [];
  const fetch = async (url, init) => {
    seen.push([String(url).replace(/^.*\/v1/, '/v1'), JSON.parse(init.body)]);
    return new Response('{}', { status: 200 });
  };
  const storage = { getItem: () => JSON.stringify({ secret: 's', id: 'p' }) };
  const hall = { key: ARENA, region: CYRODIIL, factions: [40] };
  await accountRoll({ fetch, storage }).witness(hall);
  await accountTowns({ fetch, storage }).witness({ map: ARENA }, 'receipt');
  await accountBoard({ fetch, storage }).place({ map: ARENA, name: 'Kvatch', px: 1482, py: 926 });
  await accountSeats({ fetch, storage }).witness({ key: ARENA }, { key: CAPITAL });
  const market = accountMarket({ fetch, storage });
  await market.list({ region: CYRODIIL, hubs: { [CYRODIIL]: [1482, 926] } });
  await market.cancel('char-a', 'l1', 'r1');
  assert.deepEqual(seen, [
    ['/v1/chapters/witness', { hall, land: LAND_LAW }],
    ['/v1/towns/witness', { town: { map: ARENA }, receipt: 'receipt', land: LAND_LAW }],
    ['/v1/board/place', { map: ARENA, name: 'Kvatch', px: 1482, py: 926, land: LAND_LAW }],
    ['/v1/seats/witness', { seat: { key: ARENA }, domain: { key: CAPITAL }, land: LAND_LAW }],
    ['/v1/market/list', { region: CYRODIIL, hubs: { [CYRODIIL]: [1482, 926], land: LAND_LAW } }],
    ['/v1/market/cancel', { character: 'char-a', listing: 'l1', rid: 'r1' }],
  ]);
});

test("LAND-WITNESS a hall, a seat and a town past the Bay are counted on today's land alone, and the Bay's on any; nothing is written for one seen on an older land", async () => {
  const s = await stand();
  const who = await s.witness('Vigil');
  const hall = (region, key) => ({ key, region, factions: [40] });

  let r = await s.call('/v1/chapters/witness', { hall: hall(CYRODIIL, ARENA) }, who.secret);
  assert.deepEqual(r.body, { ok: true, counted: false, why: 'land' });
  assert.deepEqual(s.rows('npchall'), [], 'nothing written');
  r = await s.call('/v1/chapters/witness', { hall: hall(CYRODIIL, ARENA), land: LAND_LAW }, who.secret);
  assert.equal(r.body.counted, true, JSON.stringify(r.body));
  r = await s.call('/v1/chapters/witness', { hall: hall(ANTICLERE, BAY_TOWN) }, who.secret);
  assert.equal(r.body.counted, true, "a Bay town's, with no land named");

  const seat = (region, key, pixel) => ({ key, name: 'Kvatch', region, tier: 'palace', pixel });
  const domain = { region: CYRODIIL, key: ARENA };
  r = await s.call('/v1/seats/witness', { seat: seat(CYRODIIL, ARENA, [1482, 926]), domain }, who.secret);
  assert.equal(r.body.counted, false, JSON.stringify(r.body));
  assert.equal(r.body.why, 'land');
  assert.equal(r.body.domain, 'not-counted', "nor its region's seat of power");
  assert.deepEqual(s.rows('seat'), []);
  assert.equal(s.raw.prepare('SELECT COUNT(*) AS n FROM town_domain_witness').get().n, 0);
  r = await s.call('/v1/seats/witness', { seat: seat(CYRODIIL, ARENA, [1482, 926]), land: LAND_LAW }, who.secret);
  assert.equal(r.body.counted, true, JSON.stringify(r.body));
  r = await s.call('/v1/seats/witness', { seat: seat(ANTICLERE, BAY_TOWN, [207, 212]) }, who.secret);
  assert.equal(r.body.counted, true, JSON.stringify(r.body));

  const town = { map: ARENA, px: 1482, py: 926, region: CYRODIIL, location: arenaLocationIndex(KVATCH) };
  r = await s.call('/v1/towns/witness', { town, receipt: 'none' }, who.secret);
  assert.deepEqual(r.body, { ok: true, counted: false, why: 'land' });
  r = await s.call('/v1/towns/witness', { town, receipt: 'none', land: LAND_LAW }, who.secret);
  assert.equal(r.body.error, 'town-unwalked', "on today's land it is asked for its walk");
});

test("LAND-WITNESS a board past the Bay is named on today's land alone; a Bay board on any", async () => {
  const s = await stand();
  const who = await s.registered('Herald');
  const place = (extra) =>
    s.call('/v1/board/place', { map: ARENA, name: 'Kvatch', px: 1482, py: 926, ...extra }, who.secret);
  assert.deepEqual((await place({})).body, { ok: true, named: false });
  assert.equal(s.raw.prepare('SELECT COUNT(*) AS n FROM board_places').get().n, 0);
  assert.equal((await place({ land: LAND_LAW })).body.named, true);
  const bay = await s.call('/v1/board/place', { map: BAY_TOWN, name: 'Anticlere', px: 207, py: 212 }, who.secret);
  assert.equal(bay.body.named, true, JSON.stringify(bay.body));
});

test("LAND-WITNESS a market act witnesses a province's hub only from hubs worked out on today's land; the act itself stands either way", async () => {
  const s = await stand();
  const who = await s.witness('Broker');
  s.raw
    .prepare(
      "INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, 'ore:mithril', 'own', 100)",
    )
    .run(who.id, who.character);
  s.raw.prepare('INSERT INTO marks (account, balance) VALUES (?, 1000)').run(who.id);
  let n = 0;
  const list = (hubs) =>
    s.call(
      '/v1/market/list',
      {
        character: who.character,
        region: CYRODIIL,
        kind: 'material',
        material: 'ore:mithril',
        units: 10,
        price: 8,
        hubs,
        rid: `lw-${String(++n).padStart(6, '0')}`,
      },
      who.secret,
    );
  let r = await list({ [CYRODIIL]: [1482, 926] });
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual(s.rows('hub'), [], "an older land's hub is no witness");
  r = await list({ [CYRODIIL]: [1482, 926], land: LAND_LAW });
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual(s.rows('hub'), [{ key: String(CYRODIIL), region: CYRODIIL }]);
});

test("LAND-WITNESS the switch: a countryside place's and a lair's halls, towns, trade and strikes go; every province's town, seat, seat of power and hub report goes; boards past the Bay go; the Bay's, a capital's and an Arena place's halls stand; the kept facts are counted again", async () => {
  const s = await stand();
  const raw = s.raw;
  const ids = [];
  for (const h of ['Ash', 'Birch', 'Cedar']) ids.push((await s.registered(h)).id);
  const answer = (kind, key, region, report) => {
    for (const [i, id] of ids.entries())
      raw
        .prepare('INSERT INTO world_witness (kind, key, account, report, region, at) VALUES (?, ?, ?, ?, ?, ?)')
        .run(kind, key, id, report, region, now + i);
  };
  for (const [key, region] of [
    [COUNTRY, CYRODIIL],
    [LAIR, CYRODIIL],
    [ARENA, CYRODIIL],
    [CAPITAL, CYRODIIL],
    [BAY_TOWN, ANTICLERE],
  ])
    answer('npchall', `1:${key}`, region, `[${key},${region},[40]]`);
  answer('seat', String(ARENA), CYRODIIL, 'kvatch');
  answer('seat', String(BAY_TOWN), ANTICLERE, 'anticlere');
  answer('town', `1:${ARENA}`, CYRODIIL, 'kvatch');
  answer('town', `1:${COUNTRY}`, CYRODIIL, 'farm');
  answer('town', `1:${BAY_TOWN}`, ANTICLERE, 'anticlere');
  answer('hub', String(CYRODIIL), CYRODIIL, '1482,926');
  answer('hub', String(ANTICLERE), ANTICLERE, '207,212');
  const confirmed = (kind) =>
    raw
      .prepare('SELECT key FROM witness_confirmed WHERE kind = ? AND report IS NOT NULL ORDER BY key')
      .all(kind)
      .map((r) => r.key);
  assert.equal(confirmed('npchall').length, 5, 'three agreeing confirm each');
  const put = (sql, ...rows) => {
    for (const r of rows) raw.prepare(sql).run(...r);
  };
  put(
    'INSERT INTO town_econ_towns (map, px, py, region, location, at) VALUES (?, ?, ?, ?, ?, ?)',
    [ARENA, 1482, 926, CYRODIIL, -5, now],
    [COUNTRY, 1300, 900, CYRODIIL, -6, now],
    [BAY_TOWN, 207, 212, ANTICLERE, 7, now],
  );
  put("INSERT INTO town_econ_days (map, day, src, n) VALUES (?, 1, 'watch', 1)", [ARENA], [COUNTRY], [BAY_TOWN]);
  put(
    "INSERT INTO town_econ_acts (account, map, day, src, n) VALUES (?, ?, 1, 'watch', 1)",
    [ids[0], COUNTRY],
    [ids[0], BAY_TOWN],
  );
  put('INSERT INTO town_econ_struck (map, by, at) VALUES (?, NULL, 1)', [LAIR], [BAY_TOWN + 1]);
  put('INSERT INTO npc_hall_strikes (map_id, by, at) VALUES (?, NULL, 1)', [COUNTRY], [BAY_TOWN + 1]);
  put(
    "INSERT INTO npc_hall_regions (region, chapters, ver, done, at) VALUES (?, '[]', 3, 3, 1)",
    [CYRODIIL],
    [ANTICLERE],
  );
  put(
    "INSERT INTO town_domain_witness (region, account, report, at) VALUES (?, ?, 'x', 1)",
    [CYRODIIL, ids[0]],
    [ANTICLERE, ids[0]],
  );
  put("INSERT INTO seat_facts_kept (id, at, facts) VALUES (1, ?, '{}')", [now]);
  put("INSERT INTO town_econ_kept (id, at, towns, regions) VALUES (1, ?, '[]', '[]')", [now]);
  put(
    'INSERT INTO board_places (map_id, name, name_lc, px, py, by, at) VALUES (?, ?, ?, ?, ?, NULL, 1)',
    [ARENA, 'Kvatch', 'kvatch', 1482, 926],
    [COUNTRY, 'Farm', 'farm', 500, 300],
    [BAY_TOWN, 'Anticlere', 'anticlere', 207, 212],
  );

  raw.exec(MIGRATION);

  const keys = (kind) => s.rows(kind).map((r) => r.key);
  assert.deepEqual(
    keys('npchall'),
    [`1:${BAY_TOWN}`, `1:${ARENA}`, `1:${CAPITAL}`].sort(),
    'the halls that stand where they stood',
  );
  assert.deepEqual(
    confirmed('npchall'),
    [`1:${BAY_TOWN}`, `1:${ARENA}`, `1:${CAPITAL}`].sort(),
    'and their confirmations',
  );
  assert.deepEqual(keys('seat'), [String(BAY_TOWN)]);
  assert.deepEqual(confirmed('seat'), [String(BAY_TOWN)]);
  assert.deepEqual(keys('town'), [`1:${BAY_TOWN}`]);
  assert.deepEqual(keys('hub'), [String(ANTICLERE)]);
  const col = (sql) =>
    raw
      .prepare(sql)
      .all()
      .map((r) => Object.values(r)[0]);
  assert.deepEqual(col('SELECT map FROM town_econ_towns'), [BAY_TOWN]);
  assert.deepEqual(
    col('SELECT map FROM town_econ_days ORDER BY map'),
    [BAY_TOWN, ARENA].sort((a, b) => a - b),
    "an Arena town's trade waits for it",
  );
  assert.deepEqual(col('SELECT map FROM town_econ_acts'), [BAY_TOWN]);
  assert.deepEqual(col('SELECT map FROM town_econ_struck'), [BAY_TOWN + 1]);
  assert.deepEqual(col('SELECT map_id FROM npc_hall_strikes'), [BAY_TOWN + 1]);
  assert.deepEqual(
    raw
      .prepare('SELECT region, ver, done FROM npc_hall_regions ORDER BY region')
      .all()
      .map((r) => ({ ...r })),
    [
      { region: ANTICLERE, ver: 3, done: 3 },
      { region: CYRODIIL, ver: 4, done: 3 },
    ],
    "a province's chapters counted again",
  );
  assert.deepEqual(col('SELECT region FROM town_domain_witness'), [ANTICLERE]);
  assert.deepEqual(col('SELECT COUNT(*) FROM seat_facts_kept'), [0]);
  assert.deepEqual(col('SELECT COUNT(*) FROM town_econ_kept'), [0]);
  assert.deepEqual(col('SELECT map_id FROM board_places'), [BAY_TOWN]);
});
