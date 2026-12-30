// The regional tables in the account service's database (server-account/src/gatherTables.js, migration 0237): with none
// saved the route names none and every roll draws by the code's own; a save is numbered and comes in force at the first
// half hour five minutes past it; a process keeps what it read for a minute; and a harvest draws by the version in force
// when its roll's half hour began, a region's Court writs and the day's Motherlodes by the one at the day's start. In
// the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { veins, trees, herbPatches, nodeKey } from '../../src/net/nodeLaw.js';
import { xpForRank, herbKey } from '../../src/net/professionLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { regionalTablesOf } from '../../src/net/regionalNodes.js';
import { REGIONAL_KNOWN_MS, regionalFromOf, rollStartMs } from '../../src/net/regionalVersions.js';
import { spawnSeed, spawnVoucher } from '../../src/net/realm/spawnLaw.js';
import { regionalTablesSave, regionalTablesAt, GATHER_TABLES_KEEP_S, GATHER_NOTE_MOST } from '../../server-account/src/gatherTables.js';
import { motherlodesOf } from '../../server-account/src/motherlodes.js';
import { forgetJudgedGround } from '../../server-account/src/pixelGround.js';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import { oreAt, woodAt, herbAt, regionHolding, nothingRegional } from '../regionalTables.mjs';
import { COMMON_DEFAULTS } from '../../src/net/commonNodes.js';
import { ENEMY_GEM_SHARE_FIRST } from '../../src/net/enemyGemShare.js';

const KEY = 'vault-key-for-the-regional-tables';
const MINER_RANK = 90;
/** A Common of Morrowind's own that stands all year, which neither place grows by the code's own tables. */
const FAR_HERB = 742;
const DAY = utcDay(T0);
const DAY_START_S = DAY * 86_400;
/** Two minutes into half hour 8 of the day: four in the morning. */
const NOW = DAY_START_S + 4 * 3600 + 120;
/** Wayrest's in the Bay, Hammerfell's past it: neither holds Ebony in the code's own tables. */
const PLACES = /** @type {const} */ ([
  ['in the Bay', { x: 300, y: 200 }, 23],
  ['past the Bay', { x: -120, y: 640 }, regionOfTheatre(2)],
]);

const MOUNTAIN = [CLIMATES.Mountain];
/** Saved tables where every vein of `region`'s mountains is Ebony and nothing else is regional. @param {number} region */
const ebonyIn = (region) => regionHolding(region, [oreAt('ore:ebony', 1, MOUNTAIN)]);
/** The code's own common tables, but FAR_HERB is the only herb every mountain grows. */
const FAR_HERB_ALONE = { ...COMMON_DEFAULTS, herb: { ...COMMON_DEFAULTS.herb, [CLIMATES.Mountain]: [{ herb: FAR_HERB, tier: 1, weight: 1 }] } };
/** ebonyIn's tables, where every tree is Ironwood and every herb patch FAR_HERB. The miner's id, and so each roll's
 *  seed, is new each run: a draw that could give anything else would fail some runs. @param {number} region */
const rareIn = (region) => ({
  ...regionHolding(region, [oreAt('ore:ebony', 1, MOUNTAIN), woodAt('log:ironwood', 1, MOUNTAIN), herbAt(FAR_HERB, 1, 1, MOUNTAIN)]),
  common: FAR_HERB_ALONE,
});
/** Saved tables with no regional material or herb at all. */
const bare = () => nothingRegional();
/** ebonyIn's tables with Adamantium in Ebony's place. @param {number} region */
const adamantiumIn = (region) => regionHolding(region, [oreAt('ore:adamantium', 1, MOUNTAIN)]);

let clockS = NOW;
/** Runs `body` with the clock at NOW; `clockS` moves it. @param {() => Promise<void>} body */
async function atNow(body) {
  const realNow = Date.now;
  clockS = NOW;
  Date.now = () => clockS * 1000;
  try {
    await body();
  } finally {
    Date.now = realNow;
  }
}

/** The service with a judge that reads every pixel of `region`'s mountains, and a gatherer of rank 90 in Mining,
 *  Logging and Herbalism.
 *  @param {number} region @param {object} [extra] */
async function stand(region, extra = {}) {
  forgetJudgedGround();
  const ground = { climate: CLIMATES.Mountain, region, jungle: false };
  const service = await standService({ PROFESSIONS_OPEN: 'on', VAULT_KEY: KEY, GATHER_SPAWNS: 'on', ...judgeBound(fakeJudge(ground)), ...extra });
  const miner = await service.seated('Miner');
  for (const profession of ['mining', 'logging', 'herbalism']) {
    service.env.DB._raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, ?, ?, NULL, NULL, ?)')
      .run(miner.id, miner.character, profession, xpForRank(MINER_RANK), NOW);
  }
  const db = service.env.DB;
  return { service, miner, ground, db, ctx: (nowS = NOW) => ({ db, primary: db, nowS }) };
}

test('the versions: none saved names none, a save is numbered and in force from the first half hour five minutes past it, and a process keeps what it read a minute (mutants: the service\'s versions)', () => atNow(async () => {
  const { service, miner, db, ctx } = await stand(23);
  const ask = async () => {
    const answer = await service.call('/v1/prof/tables', { character: miner.character }, miner.secret);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    return answer.body;
  };
  assert.deepEqual(await ask(), { versions: [], until: NOW * 1000 + REGIONAL_KNOWN_MS, gems: { veins: true, enemyShare: ENEMY_GEM_SHARE_FIRST, crafting: true, sockets: true, chain: true, spellCost: true, newAffixes: true, harderEnemies: true, toolAffixes: true, imprintGems: true, unknownGems: true, closedGems: [] } }, 'none saved, with whether gem veins stand, whether crafts take gems, whether sockets and mail are open and the share of the enemies\' gems');
  assert.deepEqual(await regionalTablesSave(ctx(), { ...ebonyIn(23), surveyor: 0 }, 'staff-account'), null, 'out of bounds: unsaved');
  const first = await regionalTablesSave(ctx(), ebonyIn(23), 'staff-account', 'x'.repeat(GATHER_NOTE_MOST + 50));
  assert.deepEqual(first, { v: 1, from: regionalFromOf(NOW * 1000) });
  assert.deepEqual(await regionalTablesSave(ctx(), bare(), 'other-staff'), { v: 2, from: regionalFromOf(NOW * 1000) });
  const row = db._raw.prepare('SELECT saved_by, saved_at, note, from_s FROM gather_tables WHERE version = 1').get();
  assert.deepEqual({ ...row }, { saved_by: 'staff-account', saved_at: NOW, note: 'x'.repeat(GATHER_NOTE_MOST), from_s: first.from / 1000 }, 'who, when and why');
  assert.deepEqual((await ask()).versions, [], 'the process keeps its read a minute');
  clockS = NOW + GATHER_TABLES_KEEP_S;
  const later = await ask();
  assert.deepEqual(later.versions.map((version) => [version.v, version.from]), [[1, first.from], [2, first.from]], 'then reads both');
  assert.equal(later.until, clockS * 1000 + REGIONAL_KNOWN_MS);
  assert.deepEqual(regionalTablesOf(later.versions[0].tables), regionalTablesOf(ebonyIn(23)), 'with their tables');
  const refused = await service.call('/v1/prof/tables', { character: 'no character' }, miner.secret);
  assert.deepEqual([refused.status, refused.body?.error], [400, 'prof-character'], 'the professions\' first door');
}));

test('a version from before yesterday stands while no later one is whole: a row the code no longer reads is passed over (mutants: the service\'s versions)', () => atNow(async () => {
  const { db, ctx } = await stand(23);
  db._raw.prepare('INSERT INTO gather_tables (version, tables, from_s, saved_at, saved_by) VALUES (1, ?, ?, ?, ?)')
    .run(JSON.stringify(ebonyIn(23)), DAY_START_S - 2 * 86_400, NOW, 'staff');
  db._raw.prepare('INSERT INTO gather_tables (version, tables, from_s, saved_at, saved_by) VALUES (2, ?, ?, ?, ?)')
    .run('not json', DAY_START_S, NOW, 'staff');
  assert.deepEqual(await regionalTablesAt(ctx(), rollStartMs(DAY, 8)), regionalTablesOf(ebonyIn(23)));
}));

for (const [where, pixel, region] of PLACES) {
  test(`a harvest ${where} draws by the version in force when its roll's half hour began (mutants: the harvest's tables)`, () => atNow(async () => {
    const rig = await stand(region);
    // saved at 03:52: in force from 04:00, half hour 8
    assert.deepEqual(await regionalTablesSave(rig.ctx(NOW - 600), rareIn(region), 'staff-account'), { v: 1, from: rollStartMs(DAY, 8) });
    const at = { ...pixel, day: DAY, climate: CLIMATES.Mountain, region, confirmed: true };
    // each kind's first node of the roll, what the harvest names, its act, and its material by the law
    const KINDS = {
      vein: { kind: 'ore', act: { glints: 0, clean: false }, first: (/** @type {number} */ seed) => veins({ ...at, seed })[0], material: (/** @type {any} */ node) => node.material },
      tree: { kind: 'logs', act: { cuts: 0, clean: false }, first: (/** @type {number} */ seed) => trees({ ...at, seed })[0], material: (/** @type {any} */ node) => node.material },
      herb: { kind: 'herbs', act: { clean: false, bruised: false }, first: (/** @type {number} */ seed) => herbPatches({ ...at, seed })[0], material: (/** @type {any} */ node) => herbKey(node.herb, region) },
    };
    let rids = 0;
    const harvestOf = async (/** @type {'vein' | 'tree' | 'herb'} */ nodeKind, /** @type {number} */ w) => {
      const law = KINDS[nodeKind];
      const seed = /** @type {number} */ (await spawnSeed(KEY, rig.miner.character, pixel.x, pixel.y, DAY, w));
      const first = law.first(seed);
      const v = await spawnVoucher(KEY, rig.miner.id, rig.miner.character, { ...pixel, d: DAY, w }, NOW - 30);
      const answer = await rig.service.call('/v1/prof/harvest', {
        character: rig.miner.character, node: nodeKey({ kind: nodeKind, ...pixel, day: DAY, slot: first.slot, w }), kind: law.kind,
        climate: CLIMATES.Mountain, region, act: law.act, at: NOW - 2, rid: `gt-${String(++rids).padStart(6, '0')}`, v,
      }, rig.miner.secret);
      assert.equal(answer.status, 200, JSON.stringify(answer.body));
      return { taken: answer.body.material, byCode: law.material(first) };
    };
    const before = await harvestOf('vein', 7);
    assert.equal(before.taken, before.byCode, 'a roll of 03:30: the code\'s own tables');
    assert.notEqual(before.taken, 'ore:ebony');
    assert.equal((await harvestOf('vein', 8)).taken, 'ore:ebony', 'a roll of 04:00: the saved version');
    assert.equal((await harvestOf('tree', 8)).taken, 'log:ironwood', 'its trees');
    assert.equal((await harvestOf('herb', 8)).taken, herbKey(FAR_HERB, region), 'its herb patches');
  }));

  test(`a region's Court writs and the day's Motherlode ${where} draw by the version in force at the day's start (mutants: the day's tables)`, () => atNow(async () => {
    const lodeLand = new Map([[region, [{ ...pixel, climate: CLIMATES.Mountain }]]]);
    const courtOres = async (/** @type {any} */ rig) => {
      const answer = await rig.service.call('/v1/writs/list', { character: rig.miner.character, region }, rig.miner.secret);
      assert.equal(answer.status, 200, JSON.stringify(answer.body));
      return answer.body.writs.filter((writ) => writ.kind === 'court').map((writ) => writ.material);
    };
    assert.ok(!(await courtOres(await stand(region))).includes('ore:ebony'), 'by the code\'s own: no Ebony writ');
    const saved = await stand(region, judgeBound(fakeJudge({ climate: CLIMATES.Mountain, region, jungle: false }, { lodeLand })));
    // Ebony's tables in force from the day's start, and Adamantium's from 04:00: the day keeps Ebony's
    await regionalTablesSave(saved.ctx(DAY_START_S - 600), ebonyIn(region), 'staff-account');
    assert.equal((await regionalTablesSave(saved.ctx(NOW - 600), adamantiumIn(region), 'staff-account')).from, rollStartMs(DAY, 8));
    assert.ok((await courtOres(saved)).includes('ore:ebony'), 'the day\'s rare writ asks Ebony');
    const [lode] = await motherlodesOf({ ...saved.ctx(), rand: Math.random }, DAY, { clock: true, env: saved.service.env });
    assert.equal(lode.material, 'ore:ebony', 'the Motherlode its main source\'s');
  }));
}
