// The game server's read of the gathering tables, for a body's herb and a pile's: the ask's law
// (src/net/gsGatherTablesLaw.js), the account service's door (server-account/src/gatherTables.js gsGatherTables), the
// reader each room thread keeps and the ground it reads a container's herbs off (game-server/src/lootGround.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import worker from '../../server-account/src/index.js';
import { standService } from '../accountDb.mjs';
import { keys, until, skip, roomFoes, PARITY } from './gsLootSeats.mjs';
import { HERB_LANDS } from '../../src/net/herbLands.js';
import { ROUTES } from '../../server-account/src/service.js';
import { regionalTablesSave } from '../../server-account/src/gatherTables.js';
import {
  sealGsGatherTables,
  openGsGatherTables,
  GS_GATHER_TABLES_PATH,
  GS_GATHER_TABLES_SIG_HEADER,
  GS_GATHER_TABLES_AGE_MAX_MS,
} from '../../src/net/gsGatherTablesLaw.js';
import { sealGsChapters, openGsChapters } from '../../src/net/gsChaptersLaw.js';
import { createTablesRead, lootTablesFromEnv, containerGround, setLootTables, lootTablesAt, pixelGround } from '../../game-server/src/lootGround.js';
import { createGemWordPull, gemWordPullFromEnv } from '../../game-server/src/gemWordPull.js';
import { judgePost } from '../../game-server/src/actVerdict.js';
import { ENEMY_GEM_SHARE_FIRST, enemyGemShare, setEnemyGemShare } from '../../src/net/enemyGemShare.js';
import { imprintGemsOpen, setImprintGemSwitch } from '../../src/net/imprintGemSwitch.js';
import { newAffixesOpen, setNewAffixBook, toolAffixesOpen } from '../../src/net/newAffixSwitch.js';
import { lootGroundAt } from '../../src/systems/loot/foeParts.js';
import { REGIONAL_DEFAULTS, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { herbTableAt } from '../../src/net/nodeLaw.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { worldLaneMapId, ABYSS_WORLD_LANE } from '../../src/world/worldWide/worldLanes.js';
import { regionHolding, herbAt } from '../regionalTables.mjs';
import { armourCostOn, setArmourCostBook } from '../../src/net/armourCostSwitch.js';
import { setJewelPart } from '../../server-account/src/jewelParts.js';
import { specialGemPart } from '../../src/net/jewelParts.js';
import { gemWordOf } from '../../server-account/src/gemHarvest.js';
import { COMMON_WEIGHT_MOST } from '../../src/net/commonDraws.js';

const { subtle } = globalThis.crypto;
const NOW_MS = 1_800_000_000_000;
const SERVICE_URL = 'https://accounts.invalid';
const WAYREST = 23;
const MORROWIND = regionOfTheatre(4);
/** Chokeweed: Morrowind's own Common, which no Bay region grows by the code's own tables. */
const CHOKEWEED = 742;
const MOUNTAIN = CLIMATES.Mountain;
/** Saved tables where Wayrest's mountains grow Chokeweed, at the heaviest weight. */
const CHOKEWEED_IN_WAYREST = regionHolding(WAYREST, [herbAt(CHOKEWEED, 1, COMMON_WEIGHT_MOST, [MOUNTAIN])]);
/** Every herb's template: Daggerfall's plants, Resin and the new herbs. */
const HERB_TEMPLATES = new Set(HERB_LANDS.map((land) => land.herb));

/** The service holding the game server's public half, and a fetch to it that counts its asks. */
async function stand() {
  const pair = await keys();
  const service = await standService({ GS_GRANT_PUBLIC_KEY: pair.raw });
  const asks = [];
  const fetch = (url, init) => {
    asks.push(url);
    return worker.fetch(new Request(url, init), service.env);
  };
  return { service, pair, fetch, asks };
}

/** The door's answer to an ask sealed with `privateKey` at `nowMs`, or to `sig` in place of the ask's own. */
async function askDoor(stood, { privateKey = stood.pair.privateKey, nowMs = Date.now(), sig = undefined, method = 'POST' } = {}) {
  const sealed = await sealGsGatherTables(privateKey, { subtle, nowMs });
  const headers = sig === null ? {} : { [GS_GATHER_TABLES_SIG_HEADER]: sig ?? sealed.sig };
  const res = await stood.fetch(`${SERVICE_URL}${GS_GATHER_TABLES_PATH}`, method === 'POST' ? { method, headers, body: sealed.body } : { method });
  return { status: res.status, body: await res.json() };
}

/** Saves `raw` in the service's database now: its number and when it comes in force. @param {any} service @param {unknown} raw */
const save = (service, raw) => regionalTablesSave({ db: service.env.DB, nowS: Math.floor(Date.now() / 1000) }, raw, 'staff');

test("gathering tables' law: an ask opens for its audience while young; the chapters' ask never opens it, nor it the chapters' (mutants: the version shared; the age unread)", async () => {
  const pair = await keys();
  const sealed = await sealGsGatherTables(pair.privateKey, { subtle, nowMs: NOW_MS, audience: 'beta' });
  const open = (body, sig, options = {}) => openGsGatherTables(body, sig, pair.publicKey, { subtle, nowMs: options.now ?? NOW_MS, audience: options.audience ?? 'beta' });
  assert.deepEqual(await open(sealed.body, sealed.sig), { ok: true });
  assert.deepEqual(await open(sealed.body, sealed.sig, { now: NOW_MS + GS_GATHER_TABLES_AGE_MAX_MS + 1 }), { error: 'gs-stale' });
  assert.deepEqual(await open(sealed.body, sealed.sig, { audience: 'live' }), { error: 'gs-signature' });
  const chapters = await sealGsChapters(pair.privateKey, { subtle, nowMs: NOW_MS, audience: 'beta' });
  assert.deepEqual(await open(chapters.body, chapters.sig), { error: 'gs-signature' });
  assert.deepEqual(await openGsChapters(sealed.body, sealed.sig, pair.publicKey, { subtle, nowMs: NOW_MS, audience: 'beta' }), { error: 'gs-signature' });
});

test("gathering tables' door: the game server reads the versions a page reads; a stranger's, unsigned, stale or keyless ask is refused (mutants: the door unproven; the versions not the page's)", async () => {
  assert.ok(ROUTES.has(GS_GATHER_TABLES_PATH));
  const stood = await stand();
  const saved = await save(stood.service, CHOKEWEED_IN_WAYREST);
  const read = await askDoor(stood);
  assert.equal(read.status, 200);
  assert.deepEqual(read.body.versions.map((version) => [version.v, version.from]), [[saved?.v, saved?.from]]);
  assert.ok(Number.isSafeInteger(read.body.until));
  assert.deepEqual(read.body.gems, { enemyShare: ENEMY_GEM_SHARE_FIRST, spellCost: true, newAffixes: true, harderEnemies: true, toolAffixes: true, imprintGems: true, unknownGems: true, closedGems: [] }, "and the share of the enemies' gems, armour's spell cost, the newer affixes and harder enemies, with no player's word");
  const stranger = await keys();
  assert.deepEqual(await askDoor(stood, { privateKey: stranger.privateKey }), { status: 401, body: { error: 'gs-signature' } });
  assert.deepEqual(await askDoor(stood, { sig: null }), { status: 401, body: { error: 'gs-signature' } });
  assert.deepEqual(await askDoor(stood, { nowMs: Date.now() - GS_GATHER_TABLES_AGE_MAX_MS - 1000 }), { status: 409, body: { error: 'gs-stale' } });
  assert.equal((await askDoor(stood, { method: 'GET' })).status, 405);
  const keyless = await standService({});
  const closed = await askDoor({ ...stood, fetch: (url, init) => worker.fetch(new Request(url, init), keyless.env) });
  assert.deepEqual(closed, { status: 503, body: { error: 'gs-closed' } });
});

test("a special gem's switch: its id is told as closed to all but developers at dev, to everyone at off, and the Unknown Gems' with it", async () => {
  for (const [state, developer, page] of /** @type {const} */ ([
    ['on', false, true],
    ['dev', false, false],
    ['dev', true, true],
    ['off', true, false],
  ])) {
    const stood = await stand();
    for (const part of [specialGemPart('fire-opal'), 'unknownGems'])
      assert.ok(await setJewelPart(stood.service.env.DB, part, state, 1, 'Admin'));
    const nowS = Math.floor(Date.now() / 1000);
    const env = developer ? { DEVELOPER_HANDLES: 'smith' } : {};
    const said = await gemWordOf({ db: stood.service.env.DB, nowS }, { id: 'a'.repeat(24), handle: 'smith' }, env);
    assert.deepEqual([said.closedGems, said.unknownGems], [page ? [] : ['fire-opal'], page], `${state}, ${developer}`);
    const { gems } = (await askDoor(stood)).body;
    assert.deepEqual([gems.closedGems, gems.unknownGems], [state === 'on' ? [] : ['fire-opal'], state === 'on'], state);
  }
});

test("armour's spell cost and the imprint gems at each state of their switches: a page hears whether each is its player's, and the game server only whether it is everyone's", async () => {
  const cases = /** @type {const} */ ([
    ['on', false, true, true],
    ['dev', false, false, false],
    ['dev', true, true, false],
    ['off', true, false, false],
  ]);
  for (const [state, developer, page, server] of cases) {
    const stood = await stand();
    for (const part of ['spellCost', 'imprintGems']) assert.ok(await setJewelPart(stood.service.env.DB, part, state, 1, 'Admin'));
    const nowS = Math.floor(Date.now() / 1000);
    const env = developer ? { DEVELOPER_HANDLES: 'smith' } : {};
    const said = await gemWordOf({ db: stood.service.env.DB, nowS }, { id: 'a'.repeat(24), handle: 'smith' }, env);
    assert.deepEqual([said.spellCost, said.imprintGems], [page, page], `${state}, ${developer ? 'a developer' : 'a player'}`);
    const { gems } = (await askDoor(stood)).body;
    assert.deepEqual([gems.spellCost, gems.imprintGems], [server, server], `the game server at ${state}`);
  }
});

test("the threads that price a cast hear it: a room's, and the main one with rooms of its own or without", async () => {
  const stood = await stand();
  const read = createTablesRead({ url: SERVICE_URL, key: stood.pair.privateKey, fetch: stood.fetch, log: () => assert.fail('nothing failed') });
  try {
    setArmourCostBook(read);
    assert.equal(armourCostOn(), false, 'not before the first answer');
    await until(() => armourCostOn());
    assert.equal(stood.asks.length, 1, 'one ask, however many casts are priced');
  } finally {
    setArmourCostBook(null);
  }
  const source = (/** @type {string} */ file) => readFileSync(new URL(`../../game-server/src/${file}`, import.meta.url), 'utf8');
  assert.match(source('roomWorker.js'), /^setArmourCostBook\(lootTables\);$/m);
  assert.match(source('gameServer.js'), /^ {2}setArmourCostBook\(lootTables\);$/m, 'whatever the workers');
});

test("the Jewelcrafting switches for the judge: read at once and again on its beat, posted to its threads, a failed read posts nothing, and nothing after it closes", async () => {
  /** @type {any[]} */
  const posted = [];
  const answers = [{ ok: true, data: { until: 1, gems: { enemyShare: 12 } } }, { ok: false }, { ok: true, data: { until: 1, gems: { enemyShare: 0 } } }];
  const pull = createGemWordPull({ ask: async () => answers.shift() ?? { ok: false }, post: (gems) => posted.push(gems), pullMs: 5 });
  await until(() => posted.length === 2);
  pull.close();
  assert.deepEqual(posted, [{ enemyShare: 12 }, { enemyShare: 0 }]);
  answers.push({ ok: true, data: { until: 1, gems: { enemyShare: 90 } } });
  await pull.pull();
  assert.equal(posted.length, 2);
  assert.equal(await gemWordPullFromEnv({}, { url: SERVICE_URL, post: () => assert.fail('no key, no read'), log: () => {} }), null);
});

test("a thread of the judge told the switches rolls and rules by them, and an older service's answer leaves the share and opens what a page would", () => {
  const held = () => [enemyGemShare(), newAffixesOpen(), toolAffixesOpen(), imprintGemsOpen()];
  try {
    judgePost('gemWord', { enemyShare: 12, newAffixes: false, toolAffixes: true, imprintGems: false });
    assert.deepEqual(held(), [0.12, false, true, false]);
    judgePost('gemWord', { enemyShare: 12, newAffixes: true, toolAffixes: false, imprintGems: true });
    assert.deepEqual(held(), [0.12, true, false, true]);
    judgePost('gemWord', undefined);
    assert.deepEqual(held(), [0.12, true, false, true]);
  } finally {
    setEnemyGemShare(ENEMY_GEM_SHARE_FIRST);
    setNewAffixBook(null);
    setImprintGemSwitch(null);
  }
});

test("gathering tables' reader: the code's own until a read lands, then the version in force; a failing service is said; off with no key (mutants: the read unsigned; the answer unread)", async () => {
  const stood = await stand();
  const saved = await save(stood.service, CHOKEWEED_IN_WAYREST);
  const read = createTablesRead({ url: SERVICE_URL, key: stood.pair.privateKey, fetch: stood.fetch, log: () => assert.fail('nothing failed') });
  assert.equal(read.tablesAt(Date.now()), REGIONAL_DEFAULTS, 'nothing read yet');
  await until(() => read.tablesAt(/** @type {number} */ (saved?.from)) !== REGIONAL_DEFAULTS);
  assert.deepEqual(read.tablesAt(/** @type {number} */ (saved?.from)).regions, regionalTablesOf(CHOKEWEED_IN_WAYREST)?.regions);
  assert.equal(read.tablesAt(Date.now()), REGIONAL_DEFAULTS, 'before it comes in force, the code\'s own');

  const lines = [];
  const down = createTablesRead({ url: SERVICE_URL, key: stood.pair.privateKey, fetch: () => Promise.reject(new TypeError('fetch failed')), log: (line) => lines.push(line) });
  down.tablesAt(Date.now());
  await until(() => lines.length === 1);
  assert.match(lines[0], /^gathering tables: the account service gave none \(TypeError\)/);

  const said = [];
  assert.equal(await lootTablesFromEnv({}, { url: SERVICE_URL, log: (line) => said.push(line) }), null);
  assert.deepEqual(said, ["gathering tables: off (no GS_GRANT_KEY): a body's herb and a pile's draw by the code's own tables"]);
  const original = globalThis.fetch;
  globalThis.fetch = stood.fetch;
  try {
    const fromEnv = await lootTablesFromEnv({ GS_GRANT_KEY: stood.pair.pkcs8 }, { url: SERVICE_URL, log: () => {} });
    assert.ok(fromEnv);
    setLootTables(fromEnv);
    fromEnv.tablesAt(Date.now());
    await until(() => lootTablesAt(/** @type {number} */ (saved?.from)) !== REGIONAL_DEFAULTS);
  } finally {
    globalThis.fetch = original;
    setLootTables(null);
  }
  assert.equal(lootTablesAt(Date.now()), REGIONAL_DEFAULTS, 'no reader: the code\'s own');
});

/** A container's loot ground on `level` at `pos`, by `tables`, as the server's roll reads it.
 *  @param {any} level @param {any} pos @param {any} tables */
const groundOf = (level, pos, tables) => lootGroundAt(containerGround(level, pos), tables);

/** Where a body stands in a cell's frame, in metres, at the middle of map pixel (x, y). @param {number} x @param {number} y */
const metresAt = (x, y) => [(x * PIXEL_UNITS + PIXEL_UNITS / 2) / STEP_UNITS_PER_M, 0, ((499 - y) * PIXEL_UNITS + PIXEL_UNITS / 2) / STEP_UNITS_PER_M];

test("a container's ground: a dungeon's above it, in the Bay and past it, and a cell's body its own pixel's, by the tables in force; none where it cannot be read (mutants: a cell's body at the cell's middle; the tables ignored; the region unread)", () => {
  const tables = /** @type {any} */ (regionalTablesOf(CHOKEWEED_IN_WAYREST));
  const herbsOf = (ground) => ground?.herbs?.map((entry) => entry.herb);
  // a Bay dungeon in Wayrest's mountains grows the saved Chokeweed beside the mountains' own
  const bayDungeon = { location: { climate: { worldClimate: MOUNTAIN }, regionIndex: WAYREST, mapTableData: { mapId: 187853213, dungeonType: 0 } } };
  const bay = groundOf(bayDungeon, null, tables);
  assert.equal(bay?.region, WAYREST);
  assert.ok(herbsOf(bay)?.includes(CHOKEWEED));
  assert.deepEqual(herbsOf(bay), herbsOf({ herbs: herbTableAt(MOUNTAIN, WAYREST, true, tables) }));
  assert.ok(!herbsOf(groundOf(bayDungeon, null, REGIONAL_DEFAULTS))?.includes(CHOKEWEED), "the code's own tables grow none there");
  // a dungeon past the Bay stands on its own record's ground
  const farDungeon = { location: { climate: { worldClimate: CLIMATES.Swamp }, regionIndex: MORROWIND, mapTableData: { mapId: 3_000_000_123, dungeonType: 0 } } };
  const far = groundOf(farDungeon, null, REGIONAL_DEFAULTS);
  assert.equal(far?.region, MORROWIND);
  assert.deepEqual(herbsOf(far), herbsOf({ herbs: herbTableAt(CLIMATES.Swamp, MORROWIND, true, REGIONAL_DEFAULTS) }));
  // a body in a cell lies on its own pixel: Wayrest's mountain at (300, 200), the sea beside it
  const maps = { getClimateIndex: (x, y) => (x === 300 && y === 200 ? MOUNTAIN : CLIMATES.Ocean), getRegionIndexAt: (x, y) => (x === 300 && y === 200 ? WAYREST : -1) };
  const cell = { field: true, maps, location: { field: true, regionIndex: 0, mapTableData: {} } };
  assert.ok(herbsOf(groundOf(cell, metresAt(300, 200), tables))?.includes(CHOKEWEED));
  const sea = groundOf(cell, metresAt(301, 200), tables);
  assert.deepEqual(sea, { herbs: null, region: null }, 'the sea grows nothing');
  assert.equal(groundOf(cell, null, tables), null, 'no body, no ground');
  assert.equal(groundOf({ ...cell, maps: null }, metresAt(300, 200), tables), null, 'no maps, no ground');
  // an abyss names its pit's ground, as its page does, where its level holds the maps; with none, its template's
  const abyss = { groundMaps: maps, location: { ...farDungeon.location, mapTableData: { mapId: worldLaneMapId(ABYSS_WORLD_LANE, 300, 200), dungeonType: 0 } } };
  assert.deepEqual(containerGround(abyss, null), { climate: MOUNTAIN, region: WAYREST });
  assert.deepEqual(containerGround({ ...abyss, groundMaps: null }, null), { climate: CLIMATES.Swamp, region: MORROWIND });
  // a pixel past the Bay is read only once the continent stands
  assert.equal(pixelGround(maps, -120, 640), null);
});

test("the server's room hands each roll its ground: a Bay dungeon's piles carry its own ground's herbs and no other plant, by the tables in force when the pile was minted (mutants: the ground unhanded; a pile's plants left open; the server's tables unhanded; the tables at now; the abyss's pit unread)", { skip }, async () => {
  const { foes } = await roomFoes(PARITY, { level: 30 });
  assert.ok(foes.level.groundMaps, "a dungeon's level holds the maps an abyss's pit is read off");
  const herbs = new Set(groundOf(foes.level, null, REGIONAL_DEFAULTS)?.herbs?.map((entry) => entry.herb));
  assert.ok(herbs.size > 5, 'the dungeon\'s ground grows herbs');
  const box = foes.loot.boxes.get('loot:0');
  const found = [];
  for (let g = 1; g <= 120; g++) {
    box.base = null;
    box.terms = { ...box.terms, g };
    found.push(...foes.loot._base(box).items.filter((item) => HERB_TEMPLATES.has(item.templateIndex)));
  }
  assert.ok(found.length >= 5, `its plants drawn (${found.length})`);
  assert.deepEqual(found.filter((item) => !herbs.has(item.templateIndex)).map((item) => item.templateIndex), [], 'every one its ground\'s');
  const asked = [];
  setLootTables({ tablesAt: (ms) => (asked.push(ms), REGIONAL_DEFAULTS) });
  try {
    box.base = null;
    foes.loot._base(box);
  } finally {
    setLootTables(null);
  }
  assert.deepEqual(asked, [box.terms.tm], "the thread's tables, as they stood when the pile was minted");
});
