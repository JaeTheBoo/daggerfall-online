// A countryside home past the Bay claimed on an older land names other ground now. The service's minute clock gives it
// back whole: the gold paid for it to the buyer's bank, everything kept in it to the account's mailbox, a piece each.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { standService, T0 } from '../accountDb.mjs';
import { seatRealm, recordOf, realmAt, realmJoinAt } from '../realmSeat.mjs';
import {
  refundMovedHomes,
  LAND_HELD_RETRY_S,
  LAND_QUIET_S,
  LAND_REFUND_POST,
  landRefundLetter,
  _resetLandRefundsForTests,
} from '../../server-account/src/landRefunds.js';
import { runCron, CRON_MINUTE, MINUTE_JOBS } from '../../server-account/src/cron.js';
import {
  COUNTRY_LANE_FIRST,
  COUNTRY_LANE_COUNT,
  LAND_MOVED_SQL,
  claimLandOk,
  countryHomeId,
  landMovedUnder,
  landRefundBatch,
  takeHomeScenes,
} from '../../src/net/landRefundLaw.js';
import { COUNTRY_LANE, COUNTRY_LANES, LAIR_LANE, countryPlaceId } from '../../src/world/tamrielCountry.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { arenaPlaceId } from '../../src/world/arenaLocations.js';
import { homeSceneName } from '../../src/net/homeScene.js';
import { POST_BATCH_RE, POST_SENDER } from '../../src/net/postLaw.js';
import { LAND_LAW } from '../../src/world/tamriel/landLaw.js';
import { realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';

const COUNTRY = countryPlaceId(123_456);
const KEY = 0x10203;
const NOW = T0 + 1000;
const BAY_HOME = 1291010263;
const item = (/** @type {string} */ name) => ({ name, group: 'MiscItems', templateIndex: 1, value: 5, stackCount: 1 });
const banked = () => new Array(62).fill(0).map(() => ({ accountGold: 0 }));
const SCENE = homeSceneName(COUNTRY, KEY);
const OTHER = homeSceneName(BAY_HOME, KEY);

/** A save keeping things in the countryside home and in a Bay home. */
const keeper = (name, { bank = true } = {}) => ({
  name,
  level: 9,
  goldPieces: 100,
  items: [],
  bankAccounts: bank ? banked() : [],
  sceneCache: {
    permanentScenes: [SCENE, OTHER],
    scenes: [
      {
        sceneName: SCENE,
        decorOwn: { p1: item('Ruby') },
        lootContainers: [
          { key: 'c0', items: [item('Rope')] },
          { key: 'shelf2', items: [item('Stock')] },
        ],
        decorItems: { p2: [item('Gem')] },
        droppedPiles: [{ items: [item('Boot')] }],
      },
      { sceneName: `${SCENE}|beautiful`, decorItems: { p2: [item('Pearl')] } },
      { sceneName: OTHER, decorItems: { q1: [item('Kept')] } },
    ],
  },
});

/** A home's row as an older land's claim wrote it. */
function homeRow(
  raw,
  { mapId = COUNTRY, key = KEY, player, charId, paid = 50_000, rentDue = 0, land = 0, guildId = null },
) {
  raw
    .prepare(
      `INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at, paid, rent_due, guild_id, land)
      VALUES (?, ?, ?, ?, 'Owner', 62, 'private', ?, ?, ?, ?, ?, ?)`,
    )
    .run(mapId, key, player, charId, paid, T0, paid, rentDue, guildId, land);
}
const piece = (raw, id, paid, { mapId = COUNTRY } = {}) =>
  raw
    .prepare(
      `INSERT INTO home_decor (map_id, building_key, id, model, place, placed_at, paid) VALUES (?, ?, ?, 41000, ?, ?, ?)`,
    )
    .run(mapId, KEY, id, JSON.stringify({ paid }), T0, paid);
const binGood = (raw, uid, good, { mapId = COUNTRY } = {}) =>
  raw
    .prepare('INSERT INTO decor_bin (map_id, building_key, piece_id, uid, item) VALUES (?, ?, ?, ?, ?)')
    .run(mapId, KEY, 'p3', uid, JSON.stringify(good));
const postsOf = (raw, to) => raw.prepare('SELECT * FROM server_post WHERE to_id = ? ORDER BY batch').all(to);
const homeThere = (raw, mapId = COUNTRY) =>
  !!raw.prepare('SELECT 1 FROM homes WHERE map_id = ? AND building_key = ?').get(mapId, KEY);
const ctxOf = (env, nowS = NOW) => ({ db: env.DB, bucket: env.SAVES, nowS, rand: (b) => crypto.getRandomValues(b) });

test("LAND-REFUND the law: only the countryside lanes are owed, a claim there names today's land, and the lanes are the country's (mutants: a lair or a capital counted; the bit unread; the land unread)", () => {
  assert.equal(COUNTRY_LANE_FIRST, COUNTRY_LANE);
  assert.equal(COUNTRY_LANE_COUNT, COUNTRY_LANES);
  assert.equal(COUNTRY_LANE_FIRST + COUNTRY_LANE_COUNT, LAIR_LANE);
  for (const n of [0, 1, 123_456, (COUNTRY_LANES << 19) - 1])
    assert.ok(countryHomeId(countryPlaceId(n)), `country ${n}`);
  assert.ok(!countryHomeId(((LAIR_LANE << 20) | 0x80000 | 5) >>> 0), 'a lair keeps no home');
  assert.ok(!countryHomeId(capitalPlaceId(0)), "a capital's id carries");
  assert.ok(!countryHomeId(arenaPlaceId({ provinceIndex: 2, id: 3 })), "an Arena place's id carries");
  assert.ok(!countryHomeId(((COUNTRY_LANE << 20) | 5) >>> 0), 'no country id without its bit');
  assert.ok(!countryHomeId(BAY_HOME) && !countryHomeId('x') && !countryHomeId(1.5));
  assert.ok(landMovedUnder(COUNTRY, 0) && landMovedUnder(COUNTRY, null) && !landMovedUnder(COUNTRY, LAND_LAW));
  assert.ok(!landMovedUnder(BAY_HOME, 0));
  assert.ok(claimLandOk(BAY_HOME, undefined) && claimLandOk(COUNTRY, LAND_LAW));
  assert.ok(!claimLandOk(COUNTRY, undefined) && !claimLandOk(COUNTRY, 0));
  // the SQL agrees with the law, row by row
  const db = new DatabaseSync(':memory:');
  db.exec('CREATE TABLE homes (map_id INTEGER, land INTEGER)');
  const ids = [
    COUNTRY,
    countryPlaceId(0),
    countryPlaceId((COUNTRY_LANES << 19) - 1),
    capitalPlaceId(0),
    BAY_HOME,
    ((LAIR_LANE << 20) | 0x80000) >>> 0,
    ((COUNTRY_LANE << 20) | 5) >>> 0,
  ];
  for (const id of ids) for (const land of [0, LAND_LAW]) db.prepare('INSERT INTO homes VALUES (?, ?)').run(id, land);
  const owed = db.prepare(`SELECT map_id, land FROM homes h WHERE ${LAND_MOVED_SQL} ORDER BY map_id, land`).all();
  const want = ids.flatMap((id) =>
    [0, LAND_LAW].filter((land) => landMovedUnder(id, land)).map((land) => ({ map_id: id, land })),
  );
  assert.deepEqual(
    owed.map((r) => ({ ...r })),
    want.sort((a, b) => a.map_id - b.map_id),
  );
});

test("LAND-REFUND a save gives up one home's scene and its visits in other layouts, every good in it but a shelf's, and its permanence; another home's stays (mutants: a shelf taken; a layout visit kept; the permanence kept)", () => {
  const save = keeper('Aldric');
  const taken = takeHomeScenes(save, COUNTRY, KEY);
  assert.deepEqual(
    taken?.map((it) => it.name),
    ['Ruby', 'Rope', 'Gem', 'Boot', 'Pearl'],
  );
  assert.deepEqual(
    save.sceneCache.scenes.map((s) => s.sceneName),
    [OTHER],
  );
  assert.deepEqual(save.sceneCache.permanentScenes, [OTHER]);
  assert.equal(takeHomeScenes(save, COUNTRY, KEY), null, 'nothing left of it: untouched');
  assert.equal(takeHomeScenes({ goldPieces: 1 }, COUNTRY, KEY), null);
  const kept = { sceneCache: { permanentScenes: [SCENE], scenes: [] } };
  assert.deepEqual(takeHomeScenes(kept, COUNTRY, KEY), [], 'a permanence alone is let go');
  assert.deepEqual(kept.sceneCache.permanentScenes, []);
});

test("LAND-REFUND the mail: every batch name is the mailbox's shape, and the letter says where the gold went", () => {
  const home = {
    map_id: (((COUNTRY_LANE + COUNTRY_LANES - 1) << 20) | 0xfffff) >>> 0,
    building_key: 0xffffff,
    bought_at: 4_000_000_000,
  };
  for (const part of ['letter', 'gold', 0, 9999]) assert.match(landRefundBatch(home, part), POST_BATCH_RE);
  const bank = landRefundLetter({ gold: 51_800, where: 'bank', goods: 3, trader: true });
  for (const words of [LAND_REFUND_POST.where.bank, LAND_REFUND_POST.goods, LAND_REFUND_POST.trader, '51800 gold'])
    assert.ok(bank.includes(words), words);
  const bare = landRefundLetter({ gold: 0, where: 'mail', goods: 0, trader: false });
  assert.ok(
    !bare.includes(LAND_REFUND_POST.where.mail) &&
      !bare.includes(LAND_REFUND_POST.goods) &&
      !bare.includes(LAND_REFUND_POST.trader),
  );
  assert.ok(
    landRefundLetter({ hall: true, gold: 5, where: 'hall', goods: 0, trader: false }).includes("your guild's hall"),
  );
});

test("LAND-REFUND a home on moved ground goes whole: the gold to the buyer's bank, every good of every character of the account to the mailbox, its trader closed - and the clock does it once (mutants: the decor's cost left out; the rent left out; the other character unread; the chest goods dropped; the listings left open)", async () => {
  _resetLandRefundsForTests();
  const s = await standService();
  const raw = s.env.DB._raw;
  const al = await s.seated('Aldric', { save: keeper('Aldric') });
  const second = await seatRealm(s.env, al.secret, 'Aldra', keeper('Aldra'));
  homeRow(raw, { player: al.id, charId: al.character, rentDue: 300 });
  homeRow(raw, { mapId: BAY_HOME, player: al.id, charId: al.character });
  homeRow(raw, { mapId: countryPlaceId(9), player: al.id, charId: al.character, land: LAND_LAW });
  piece(raw, 'p1', 1000);
  piece(raw, 'p2', 500);
  binGood(raw, 'a'.repeat(16), item('Shared'));
  raw
    .prepare(
      `INSERT INTO decor_access (map_id, building_key, piece_id, kind, mode) VALUES (?, ?, 'p3', 'storage', 'guild')`,
    )
    .run(COUNTRY, KEY);
  raw
    .prepare(
      `INSERT INTO market_listings (id, seller, char_id, region, kind, units, own, bought, price, fee, at, expires_at, rid, n, currency, item, state, vendor_map, vendor_id)
    VALUES ('vend0001', ?, ?, 62, 'item', 1, 0, 0, 10, 1, 1, ?, 'rid-vend-00000001', 'n', 'gold', '{}', 'open', ?, 'p1')`,
    )
    .run(al.id, al.character, NOW + 99_999, COUNTRY);
  const before = recordOf(s.env, al.character).bankAccounts[17].accountGold;
  const otherSeq = realmAt(s.env, second.id).seq;

  const [ran] = await runCron(s.env, {
    cron: CRON_MINUTE,
    nowS: NOW,
    jobs: MINUTE_JOBS.filter(([name]) => name === 'yard-cells'),
  });
  assert.ok(ran.ok && ran.changed >= 1, JSON.stringify(ran));
  assert.ok(!homeThere(raw), 'the home is gone');
  assert.ok(homeThere(raw, BAY_HOME) && homeThere(raw, countryPlaceId(9)), "the Bay's home and today's land's stay");
  const gold = 50_000 + 1000 + 500 + 300;
  const buyer = recordOf(s.env, al.character);
  assert.equal(buyer.bankAccounts[17].accountGold, before + gold);
  assert.deepEqual(
    buyer.sceneCache.scenes.map((sc) => sc.sceneName),
    [OTHER],
  );
  assert.deepEqual(buyer.sceneCache.permanentScenes, [OTHER]);
  assert.equal(realmAt(s.env, second.id).seq, otherSeq + 1, "the account's other character gave up its own");
  assert.deepEqual(
    recordOf(s.env, second.id).sceneCache.scenes.map((sc) => sc.sceneName),
    [OTHER],
  );
  const posts = postsOf(raw, al.id);
  const goods = posts
    .filter((p) => p.item)
    .map((p) => JSON.parse(p.item).name)
    .sort();
  assert.deepEqual(goods, ['Boot', 'Boot', 'Gem', 'Gem', 'Pearl', 'Pearl', 'Rope', 'Rope', 'Ruby', 'Ruby', 'Shared']);
  for (const p of posts) assert.match(p.batch, POST_BATCH_RE);
  const letter = posts.find((p) => !p.item);
  assert.equal(letter.sender, POST_SENDER);
  assert.ok(
    letter.body.includes(`${gold} gold`) &&
      letter.body.includes(LAND_REFUND_POST.where.bank) &&
      letter.body.includes(LAND_REFUND_POST.trader),
  );
  assert.equal(raw.prepare("SELECT state FROM market_listings WHERE id = 'vend0001'").get().state, 'removed');
  for (const table of ['home_decor', 'decor_bin', 'decor_access'])
    assert.equal(
      raw.prepare(`SELECT COUNT(*) AS n FROM ${table} WHERE map_id = ? AND building_key = ?`).get(COUNTRY, KEY).n,
      0,
      table,
    );
  const row = raw.prepare('SELECT * FROM land_refunds').get();
  assert.deepEqual(
    { ...row, id: 0 },
    {
      id: 0,
      map_id: COUNTRY,
      building_key: KEY,
      player: al.id,
      guild_id: null,
      char_id: al.character,
      region: 62,
      state: 'done',
      why: null,
      gold,
      goods: 11,
      at: NOW,
    },
  );
  assert.equal(raw.prepare("SELECT gold FROM realm_faucets WHERE kind = 'land'").get().gold, gold);

  // once: the clock finds nothing more, and rests
  _resetLandRefundsForTests();
  assert.equal(await refundMovedHomes(ctxOf(s.env, NOW + 60)), 0);
  assert.equal(postsOf(raw, al.id).length, posts.length);
  // a piece of the mail claimed into the character playing, once its game joins again (the seizure let its lease go)
  const ruby = posts.find((p) => p.item && JSON.parse(p.item).name === 'Ruby');
  const claimed = await s.call(
    '/v1/post/claim',
    { id: ruby.id, character: al.character, realm: await realmJoinAt(s.env, al.secret, al.character) },
    al.secret,
  );
  assert.equal(claimed.status, 200, JSON.stringify(claimed.body));
  assert.ok(recordOf(s.env, al.character).items.some((it) => it.name === 'Ruby'));
});

test('LAND-REFUND a buyer with no bank account takes a letter of credit in the pack; one gone takes it by mail (mutants: the letter unwritten; the gold lost with the character)', async () => {
  _resetLandRefundsForTests();
  const s = await standService();
  const raw = s.env.DB._raw;
  const al = await s.seated('Aldric', { save: keeper('Aldric', { bank: false }) });
  homeRow(raw, { player: al.id, charId: al.character, paid: 7000 });
  assert.equal(await refundMovedHomes(ctxOf(s.env)), 1);
  assert.deepEqual(recordOf(s.env, al.character).items[0], realmLetterOfCredit(7000));
  assert.ok(
    postsOf(raw, al.id)
      .find((p) => !p.item)
      .body.includes(LAND_REFUND_POST.where.pack),
  );

  _resetLandRefundsForTests();
  const bo = await s.seated('Boris', { save: { name: 'Boris', level: 1, goldPieces: 1, items: [] } });
  homeRow(raw, { player: bo.id, charId: `r${'0'.repeat(20)}`, paid: 9000 });
  const seq = realmAt(s.env, bo.character).seq;
  assert.equal(await refundMovedHomes(ctxOf(s.env)), 1);
  assert.equal(realmAt(s.env, bo.character).seq, seq, 'a character that keeps nothing of it is never seized');
  const mail = postsOf(raw, bo.id);
  assert.deepEqual(JSON.parse(mail.find((p) => p.item).item), realmLetterOfCredit(9000));
  assert.ok(mail.find((p) => !p.item).body.includes(LAND_REFUND_POST.where.mail));
  assert.equal(raw.prepare('SELECT char_id FROM land_refunds WHERE player = ?').get(bo.id).char_id, null);
});

test("LAND-REFUND a guild's hall pays its treasury, and its shared chests' goods go to its guildmaster (mutants: the treasury unpaid; the goods to the hall's anchor)", async () => {
  _resetLandRefundsForTests();
  const s = await standService();
  const raw = s.env.DB._raw;
  const gm = await s.registered('Gwen', { renown: 12 });
  assert.equal((await s.found(gm, { name: 'The Silver Hand', tag: 'SH' })).status, 200);
  const gid = raw.prepare('SELECT guild_id FROM guild_members WHERE player = ?').get(gm.id).guild_id;
  const anchor = await s.registered('Otto');
  const treasury = raw.prepare('SELECT treasury FROM guilds WHERE id = ?').get(gid).treasury;
  homeRow(raw, { player: anchor.id, charId: `gu${'1'.repeat(15)}`, paid: 20_000, guildId: gid });
  piece(raw, 'h1', 1000);
  binGood(raw, 'b'.repeat(16), item('Banner'));
  assert.equal(await refundMovedHomes(ctxOf(s.env)), 1);
  assert.equal(raw.prepare('SELECT treasury FROM guilds WHERE id = ?').get(gid).treasury, treasury + 21_000);
  const line = raw
    .prepare('SELECT kind, amount FROM guild_ledger WHERE guild_id = ? ORDER BY seq DESC LIMIT 1')
    .get(gid);
  assert.deepEqual({ ...line }, { kind: 'hall-sale', amount: 21_000 });
  const mail = postsOf(raw, gm.id);
  assert.deepEqual(
    mail.filter((p) => p.item).map((p) => JSON.parse(p.item).name),
    ['Banner'],
  );
  assert.ok(mail.find((p) => !p.item).body.includes(LAND_REFUND_POST.where.hall));
  assert.equal(postsOf(raw, anchor.id).length, 0);
  assert.ok(!homeThere(raw));
});

test('LAND-REFUND a record that will not move holds the home back a day, and a piece placed under the read leaves it for the next minute (mutants: a held home tried every minute; the pieces unread in the write)', async () => {
  _resetLandRefundsForTests();
  const s = await standService();
  const raw = s.env.DB._raw;
  const al = await s.seated('Aldric', { save: keeper('Aldric') });
  homeRow(raw, { player: al.id, charId: al.character });
  piece(raw, 'p1', 1000);
  const objects = s.env.SAVES._map.size;
  // the other request lands between the refund's read and its write
  const batch = s.env.DB.batch.bind(s.env.DB);
  let calls = 0;
  s.env.DB.batch = async (list) => {
    if (++calls === 2) piece(raw, 'p9', 1);
    return batch(list);
  };
  const seq = realmAt(s.env, al.character).seq;
  assert.equal(await refundMovedHomes(ctxOf(s.env)), 0);
  s.env.DB.batch = batch;
  assert.ok(homeThere(raw));
  assert.equal(realmAt(s.env, al.character).seq, seq);
  assert.equal(s.env.SAVES._map.size, objects, 'the record written for it is dropped');
  assert.equal(postsOf(raw, al.id).length, 0);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM land_refunds').get().n, 0);

  const obj = raw.prepare('SELECT obj FROM realm_characters WHERE id = ?').get(al.character).obj;
  const good = s.env.SAVES._map.get(obj);
  s.env.SAVES._map.set(obj, new TextEncoder().encode('not a save'));
  assert.equal(await refundMovedHomes(ctxOf(s.env)), 0);
  assert.deepEqual({ ...raw.prepare('SELECT state, why FROM land_refunds').get() }, { state: 'held', why: 'no-data' });
  _resetLandRefundsForTests();
  assert.equal(await refundMovedHomes(ctxOf(s.env, NOW + 60)), 0);
  assert.equal(
    raw.prepare('SELECT COUNT(*) AS n FROM land_refunds').get().n,
    1,
    'held: not tried again within the day',
  );
  s.env.SAVES._map.set(obj, good);
  _resetLandRefundsForTests();
  const later = NOW + LAND_HELD_RETRY_S + 1;
  assert.equal(await refundMovedHomes(ctxOf(s.env, later)), 1, 'tried again a day on');
  assert.ok(!homeThere(raw));
  // none owed: the isolate rests before it looks again
  assert.equal(await refundMovedHomes(ctxOf(s.env, later + 1)), 0);
  homeRow(raw, { key: KEY + 1, player: al.id, charId: al.character });
  assert.equal(await refundMovedHomes(ctxOf(s.env, later + 2)), 0, 'resting');
  assert.equal(await refundMovedHomes(ctxOf(s.env, later + 1 + LAND_QUIET_S)), 1, 'and looks again an hour on');
});

test("LAND-REFUND a claim in the countryside names today's land and is stamped with it; a page from before is asked to update (mutants: the land unread at the claim; the stamp unwritten)", async () => {
  const s = await standService();
  const al = await s.registered('Aldric');
  const home = { mapId: COUNTRY, buildingKey: KEY, region: 62, price: 42_000 };
  const old = await s.seatHome(al, home);
  assert.equal(old.body?.error, 'home-update');
  const now = await s.seatHome(al, { ...home, land: LAND_LAW });
  assert.equal(now.status, 200, JSON.stringify(now.body));
  assert.equal(s.env.DB._raw.prepare('SELECT land FROM homes WHERE map_id = ?').get(COUNTRY).land, LAND_LAW);
  const bay = await s.seatHome(await s.registered('Boris'), {
    mapId: BAY_HOME,
    buildingKey: KEY,
    region: 17,
    price: 42_000,
  });
  assert.equal(bay.status, 200, 'a Bay claim names no land');
});

test("LAND-REFUND the client's claim, deed and hall say the land they were made on (mutants: a claim, a deed or a hall that names none)", async () => {
  const { accountHomes, accountGuilds, SESSION_KEY } = await import('../../src/net/accountClient.js');
  const { sessionStorageOf } = await import('../accountDb.mjs');
  /** @type {any[]} */
  const sent = [];
  const fetch = async (/** @type {any} */ _url, /** @type {any} */ init) => {
    sent.push(JSON.parse(init.body));
    return new Response(JSON.stringify({ ok: true }), { status: 200, headers: { 'content-type': 'application/json' } });
  };
  const storage = sessionStorageOf(SESSION_KEY, { secret: 'a-secret', id: 'an-account' });
  const at = { mapId: COUNTRY, buildingKey: KEY, region: 62, character: `r${'a'.repeat(20)}` };
  await accountHomes({ fetch, storage }).claim({ ...at, price: 42_000 });
  await accountHomes({ fetch, storage }).deed(at);
  await accountGuilds({ fetch, storage }).hallBuy({ ...at, price: 42_000 });
  assert.equal(sent.length, 3);
  for (const body of sent) assert.equal(body.land, LAND_LAW, JSON.stringify(body));
});

test("LAND-REFUND a deed held and a guild hall bought in the countryside name today's land and are stamped with it (mutants: the land unread at the deed or the hall; either stamp unwritten)", async () => {
  const { createHouses, allocateHouseToPlayer } = await import('../../src/systems/banking.js');
  const s = await standService();
  const raw = s.env.DB._raw;
  const houses = createHouses(71);
  allocateHouseToPlayer(
    houses,
    62,
    { buildingKey: KEY, mapId: COUNTRY, location: 'Somewhere' },
    { playerName: 'Arde' },
  );
  const arde = await s.seated('Arde', { save: { name: 'Arde', level: 30, goldPieces: 1000, items: [], houses } });
  const deed = { mapId: COUNTRY, buildingKey: KEY, region: 62, character: arde.character, layout: null };
  assert.equal((await s.call('/v1/homes/deed', deed, arde.secret)).body?.error, 'home-update');
  const held = await s.call('/v1/homes/deed', { ...deed, land: LAND_LAW }, arde.secret);
  assert.equal(held.status, 200, JSON.stringify(held.body));
  assert.equal(
    raw.prepare('SELECT land FROM homes WHERE map_id = ? AND building_key = ?').get(COUNTRY, KEY).land,
    LAND_LAW,
  );

  const gm = await s.registered('Gwen', { renown: 12 });
  assert.equal((await s.found(gm, { name: 'The Silver Hand', tag: 'SH' })).status, 200);
  const paid = await s.call(
    '/v1/guilds/deposit',
    { character: gm.character, gold: 60_000, realm: gm.at(), region: 17 },
    gm.secret,
  );
  assert.equal(paid.status, 200, JSON.stringify(paid.body));
  const hall = {
    character: gm.character,
    mapId: COUNTRY,
    buildingKey: KEY + 1,
    region: 62,
    price: 20_000,
    layout: null,
  };
  assert.equal((await s.call('/v1/guilds/hall/buy', hall, gm.secret)).body?.error, 'home-update');
  const bought = await s.call('/v1/guilds/hall/buy', { ...hall, land: LAND_LAW }, gm.secret);
  assert.equal(bought.status, 200, JSON.stringify(bought.body));
  assert.equal(
    raw.prepare('SELECT land FROM homes WHERE map_id = ? AND building_key = ?').get(COUNTRY, KEY + 1).land,
    LAND_LAW,
  );
});
