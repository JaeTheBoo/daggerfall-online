// @ts-check
// The staff page's Gathering doors (server-account/src/staffGatherTables.js) on the real service over a stand-in Discord:
// an Admin reads the change log, the code's own tables and what the tables may name; saves a version with its note, in
// the Bay and past it, and with common tables of its own; is refused a save with no note, out of bounds or the same as
// the newest; and starts an edit from any version, one saved before the common tables with the code's own. A Manager, whose grants do not name `gather-tables`, is refused every door.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { standInDiscord, gameSignIn, staffSignIn, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';
import { STAFF_GRANTS, STAFF_POSITIONS } from '../../src/net/staffGrants.js';
import { STAFF_ROUTES, MAX_BODY_BYTES } from '../../server-account/src/service.js';
import { STAFF_READ_ROUTES } from '../../server-account/src/staff.js';
import { GATHER_TABLES_ROUTES, GATHER_LOG_MOST, GATHER_SAVE_BODY_MAX, gatherChoices, provinceClimates } from '../../server-account/src/staffGatherTables.js';
import { commonTablesOf, COMMON_DEFAULTS } from '../../src/net/commonNodes.js';
import { COMMON_TIER_MOST, COMMON_WEIGHT_MOST } from '../../src/net/commonDraws.js';
import { tamrielClimateAt } from '../../src/world/tamriel/tamrielGround.js';
import { tamrielFrameInBay, inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { PROVINCE_OF_ID } from '../../src/world/tamriel/tamrielLand.js';
import { theatreAt } from '../../src/world/worldWide/worldGrid.js';
import { GATHER_NOTE_MOST } from '../../server-account/src/gatherTables.js';
import { REGIONAL_DEFAULTS, REGIONAL_TIER_CHANCE, SURVEYOR_MULT_MOST, regionalTablesOf, regionalTablesToSave } from '../../src/net/regionalNodes.js';
import { regionalFromOf } from '../../src/net/regionalVersions.js';
import { MINED_KEYS } from '../../src/net/professionLaw.js';
import { CLIMATES, BAY_REGION_COUNT, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { asSaved, oreAt, herbAt, regionHolding } from '../regionalTables.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const MANAGER_ROLE = '900000000000000031';
const WITH_MANAGER = Object.freeze({
  ...DISCORD_ONLY,
  DISCORD_LOGIN_ROLES: [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, MANAGER_ROLE].join(','),
  DISCORD_STAFF_ROLES: `manager:${MANAGER_ROLE}`,
});
const READ = '/v1/staff/gather-tables';
const VERSION = '/v1/staff/gather-tables/version';
const SAVE = '/v1/staff/gather-tables/save';
/** Hammerfell's region past the Bay, and Wayrest's in it. */
const HAMMERFELL = regionOfTheatre(2);
const WAYREST = 23;
/** An Uncommon herb the code's own tables give homes. */
const WHITE_ROSE = 22;

/** The code's own tables where `region` holds Ebony as well, at a main source's chance. @param {number} region */
function ebonyAlsoIn(region) {
  const tables = asSaved(REGIONAL_DEFAULTS);
  tables.regions.find((/** @type {any} */ home) => home.region === region).resources.push(oreAt('ore:ebony', REGIONAL_TIER_CHANCE[6], [CLIMATES.Mountain]));
  return tables;
}

/** The service with an Admin and a Manager signed in to the staff site: each one's session. */
async function stand() {
  const service = await standService(WITH_MANAGER);
  /** @type {Record<string, string>} */
  const sessions = {};
  for (const [code, roles] of Object.entries({ ada: [DISCORD_ADMIN_ROLE], mia: [MANAGER_ROLE] })) {
    stood.person(code, [DISCORD_PLAYER_ROLE, ...roles]);
    await gameSignIn(service, stood.discord, code);
    sessions[code] = (await staffSignIn(service, stood.discord, code)).body?.session ?? '';
  }
  const db = service.env.DB._raw;
  const admin = (/** @type {string} */ path, body = {}) => staffCall(service, path, body, sessions.ada);
  const manager = (/** @type {string} */ path, body = {}) => staffCall(service, path, body, sessions.mia);
  const auditRows = (/** @type {string} */ act) => db.prepare('SELECT actor_name, detail, outcome FROM staff_audit WHERE act = ? ORDER BY id').all(act);
  return { service, db, admin, manager, auditRows };
}

/** Runs `body` with the clock held at this second, so a save's start is the one its read said. @param {() => Promise<void>} body */
async function heldClock(body) {
  const realNow = Date.now;
  const heldMs = Math.floor(realNow() / 1000) * 1000;
  Date.now = () => heldMs;
  try {
    await body();
  } finally {
    Date.now = realNow;
  }
}

test('the Gathering tab is a grant of its own that no position holds; it reads at two doors and acts at one', () => {
  assert.ok(STAFF_GRANTS.includes('gather-tables'));
  for (const [position, { grants }] of Object.entries(STAFF_POSITIONS)) assert.ok(!grants.includes('gather-tables'), position);
  for (const path of GATHER_TABLES_ROUTES) assert.ok(STAFF_ROUTES.has(path), path);
  assert.ok(STAFF_READ_ROUTES.has(READ) && STAFF_READ_ROUTES.has(VERSION), 'the read and a version only read');
  assert.ok(!STAFF_READ_ROUTES.has(SAVE), 'a save is an act');
});

test('what the tables may name: every raw tier 4 to 6 ore, metal and log the code takes, and every plant, named, at its land\'s rarity', () => {
  const { materials, herbs } = gatherChoices();
  const takes = (/** @type {object} */ resource) => regionalTablesToSave(regionHolding(WAYREST, [{ chance: 0, climates: [], ...resource }])) !== null;
  for (const choice of materials) {
    assert.ok(/^(ore|metal):/.test(choice.material) ? choice.kind === 'vein' : choice.kind === 'tree' && /^log:/.test(choice.material), choice.material);
    assert.ok([4, 5, 6].includes(choice.tier) && choice.name, choice.material);
  }
  for (const material of MINED_KEYS) {
    for (const kind of ['vein', 'tree']) {
      assert.equal(materials.some((choice) => choice.material === material && choice.kind === kind), takes({ kind, material }), `${material} as a ${kind}`);
    }
  }
  const heldByTheCode = REGIONAL_DEFAULTS.regions.flatMap((home) => home.resources);
  for (const resource of heldByTheCode) {
    const offered = resource.kind === 'herb' ? herbs.some((choice) => choice.herb === resource.herb) : materials.some((choice) => choice.material === resource.material);
    assert.ok(offered, `${JSON.stringify(resource)} the code's own`);
  }
  for (const choice of herbs) assert.ok(takes({ kind: 'herb', herb: choice.herb, tier: choice.rarity, weight: 1 }), `plant ${choice.herb}`);
  assert.ok(!takes({ kind: 'herb', herb: WHITE_ROSE }), 'a herb row by chance alone, as before herbs drew by weight');
  assert.equal(herbs.length, 107, 'every herb the land grows');
  assert.ok(!materials.some((choice) => /^(ingot|plank|wood):/.test(choice.material)), 'never an ingot, a plank or Heartwood');
  assert.deepEqual(herbs.find((choice) => choice.herb === WHITE_ROSE), { herb: WHITE_ROSE, name: 'White Rose', rarity: 2 });
  assert.deepEqual(herbs.find((choice) => choice.herb === 786), { herb: 786, name: 'Hist Sap', rarity: 5 }, 'a herb of the land\'s own');
  assert.equal(gatherChoices(), gatherChoices(), 'worked out once');
});

test("what a climate's common table may name: every raw ore, metal and log of tier 1 to 4 the code takes there, named", () => {
  const { commonMaterials } = gatherChoices();
  /** Whether a common table of `kind` takes `material`: the code's own, Mountain's list made it alone. */
  const takes = (/** @type {'vein' | 'tree'} */ kind, /** @type {string} */ material) => {
    const common = asSaved(COMMON_DEFAULTS);
    common[kind][CLIMATES.Mountain] = [{ material, weight: 1 }];
    return commonTablesOf(common) !== null;
  };
  for (const material of MINED_KEYS) {
    for (const kind of /** @type {const} */ (['vein', 'tree'])) {
      assert.equal(commonMaterials.some((choice) => choice.material === material && choice.kind === kind), takes(kind, material), `${material} as a common ${kind}`);
    }
  }
  for (const choice of commonMaterials) assert.ok(choice.tier >= 1 && choice.tier <= COMMON_TIER_MOST && choice.name, choice.material);
  for (const kind of /** @type {const} */ (['vein', 'tree'])) {
    for (const entries of Object.values(COMMON_DEFAULTS[kind])) {
      for (const entry of entries) assert.ok(commonMaterials.some((choice) => choice.material === entry.material && choice.kind === kind), `${entry.material} the code's own`);
    }
  }
  assert.deepEqual(commonMaterials.find((choice) => choice.material === 'metal:gold'), { material: 'metal:gold', kind: 'vein', tier: 4, name: 'Gold' });
  assert.ok(!commonMaterials.some((choice) => choice.material === 'metal:brass'), 'Brass is smelted, never mined');
});

test("each province's climates are its own zones', every climate its own zones' land stands on; a neighbour's zone reaches in rarely", () => {
  const climates = provinceClimates();
  const regions = Object.keys(climates).map(Number);
  assert.deepEqual(regions, Array.from({ length: 9 }, (_, index) => regionOfTheatre(index + 1)), 'the nine provinces, none of the Bay');
  assert.ok(regions.every((region) => region >= BAY_REGION_COUNT));
  for (const list of Object.values(climates)) assert.deepEqual(list, [...new Set(list)].sort((first, second) => first - second), 'each list once a climate, in climate order');
  assert.deepEqual(climates[regionOfTheatre(3)], [CLIMATES.Mountain, CLIMATES.MountainWoods].sort((first, second) => first - second), 'Skyrim');
  assert.ok(climates[regionOfTheatre(4)].includes(CLIMATES.Swamp), 'Morrowind holds its swamps');
  const frame = tamrielFrameInBay();
  const missing = new Set();
  let read = 0;
  let neighbours = 0;
  for (let y = frame.y0; y < frame.y0 + frame.h; y += 37) {
    for (let x = frame.x0; x < frame.x0 + frame.w; x += 37) {
      if (inBay(x, y)) continue;
      const theatre = theatreAt(x, y);
      const climate = tamrielClimateAt(x, y);
      if (theatre < 1 || climate === CLIMATES.Ocean) continue;
      read++;
      if (tamrielBiomeAt(x, y)?.province !== PROVINCE_OF_ID[/** @type {1} */ (theatre)]) neighbours++;
      else if (!climates[regionOfTheatre(theatre)].includes(climate)) missing.add(`theatre ${theatre} climate ${climate}`);
    }
  }
  assert.ok(read > 1000, `the land read past the Bay: ${read} pixels`);
  assert.deepEqual([...missing], [], "every climate a province's own zones stand on is listed");
  // the lore land's zones are seeded off its cities and its lines are the codex map's: they part at some three in a hundred
  assert.ok(neighbours / read < 0.04, `a neighbour's zone reaches in at ${neighbours} of ${read} pixels`);
  assert.equal(provinceClimates(), provinceClimates(), 'worked out once');
});

test("an Admin reads none saved, saves past the Bay and in it, and is refused a note's lack, bounds and no change (mutants: the Gathering tab's doors)", () =>
  heldClock(async () => {
    const { db, admin, auditRows } = await stand();
    const nowMs = Date.now();
    const first = await admin(READ);
    assert.equal(first.status, 200, JSON.stringify(first.body).slice(0, 200));
    assert.deepEqual(
      { ...first.body, defaults: undefined, choices: undefined, provinceClimates: undefined },
      {
        nowMs,
        saveFrom: regionalFromOf(nowMs),
        surveyorMost: SURVEYOR_MULT_MOST,
        noteMost: GATHER_NOTE_MOST,
        mainChances: { ...REGIONAL_TIER_CHANCE },
        inForce: null,
        latest: null,
        log: [],
        defaults: undefined,
        choices: undefined,
        provinceClimates: undefined,
      },
    );
    assert.deepEqual(first.body.provinceClimates, asSaved(provinceClimates()), "each province's climates");
    assert.deepEqual(first.body.defaults, asSaved(REGIONAL_DEFAULTS), "the code's own tables");
    assert.deepEqual(first.body.choices, asSaved(gatherChoices()));
    await admin(READ);
    assert.equal(auditRows('gather-tables-read').length, 1, 'a read is written once in ten minutes');

    const pastBay = ebonyAlsoIn(HAMMERFELL);
    assert.ok(HAMMERFELL >= BAY_REGION_COUNT, 'Hammerfell is past the Bay');
    const refusals = [
      [{ tables: pastBay }, 'staff-note'],
      [{ tables: pastBay, note: '   ' }, 'staff-note'],
      [{ tables: pastBay, note: 'x'.repeat(GATHER_NOTE_MOST + 1) }, 'staff-note'],
      [{ tables: { ...pastBay, surveyor: SURVEYOR_MULT_MOST + 1 }, note: 'too much' }, 'gather-tables-bad'],
      [{ tables: regionHolding(HAMMERFELL, [oreAt('ingot:ebony', 0.5, [])]), note: 'an ingot' }, 'gather-tables-bad'],
      [{ tables: regionHolding(WAYREST, [{ kind: 'herb', herb: WHITE_ROSE, chance: 1 / 6, climates: [CLIMATES.Mountain] }]), note: 'a herb by chance' }, 'gather-tables-bad'],
      [{ tables: regionHolding(WAYREST, [herbAt(WHITE_ROSE, 2, COMMON_WEIGHT_MOST + 1, [CLIMATES.Mountain])]), note: 'too heavy' }, 'gather-tables-bad'],
      [{ tables: { ...pastBay, common: { ...pastBay.common, vein: { ...pastBay.common.vein, [CLIMATES.Mountain]: [{ material: 'ore:ebony', weight: 1 }] } } }, note: 'Ebony common' }, 'gather-tables-bad'],
      [{ tables: { ...pastBay, common: { ...pastBay.common, tree: {} } }, note: 'no trees' }, 'gather-tables-bad'],
      [{ tables: asSaved(REGIONAL_DEFAULTS), note: "the code's own" }, 'gather-tables-same'],
      [{ tables: { ...asSaved(REGIONAL_DEFAULTS), common: undefined }, note: "the code's own, no common tables" }, 'gather-tables-same'],
    ];
    for (const [body, error] of refusals) {
      const refused = await admin(SAVE, body);
      assert.deepEqual([refused.status, refused.body?.error], [error === 'gather-tables-same' ? 409 : 400, error], JSON.stringify(body).slice(0, 80));
    }
    const tooLarge = await admin(SAVE, { tables: pastBay, note: 'x'.repeat(GATHER_SAVE_BODY_MAX) });
    assert.deepEqual([tooLarge.status, tooLarge.body?.error], [400, 'body'], "past the save's cap");
    const padded = await admin(READ, { pad: 'x'.repeat(MAX_BODY_BYTES) });
    assert.deepEqual([padded.status, padded.body?.error], [400, 'body'], 'every other door keeps the usual cap');
    assert.ok(JSON.stringify(pastBay).length > MAX_BODY_BYTES, 'whole tables pass the usual cap: the save alone reads past it');
    assert.equal(db.prepare('SELECT COUNT(*) AS n FROM gather_tables').get().n, 0, 'no refusal saved a version');

    const saved = await admin(SAVE, { tables: pastBay, note: '  Ebony in Hammerfell too  ' });
    assert.deepEqual([saved.status, saved.body], [200, { ok: true, v: 1, from: regionalFromOf(nowMs) }]);
    const sameAgain = await admin(SAVE, { tables: pastBay, note: 'again' });
    assert.deepEqual([sameAgain.status, sameAgain.body?.error], [409, 'gather-tables-same'], 'the newest version holds these already');
    const [saveRow] = auditRows('gather-tables-save');
    assert.deepEqual(JSON.parse(saveRow.detail), { v: 1, from: regionalFromOf(nowMs), note: 'Ebony in Hammerfell too' });
    assert.equal(saveRow.outcome, 'ok');

    const inBay = ebonyAlsoIn(WAYREST);
    assert.equal((await admin(SAVE, { tables: inBay, note: 'Ebony in Wayrest instead' })).body?.v, 2, 'in the Bay');
    const read = (await admin(READ)).body;
    assert.deepEqual(read.latest, { v: 2, tables: asSaved(regionalTablesOf(inBay)) }, 'the newest starts the edit');
    assert.equal(read.inForce, null, 'neither is in force before its half hour');
    assert.deepEqual(read.log, [
      { v: 2, from: regionalFromOf(nowMs), savedAt: nowMs / 1000, savedBy: saveRow.actor_name, note: 'Ebony in Wayrest instead' },
      { v: 1, from: regionalFromOf(nowMs), savedAt: nowMs / 1000, savedBy: saveRow.actor_name, note: 'Ebony in Hammerfell too' },
    ], 'newest first, with who saved it by name');
    assert.ok(saveRow.actor_name, 'a name, not an id');

    const goldCommon = asSaved(regionalTablesOf(inBay));
    goldCommon.common.vein[CLIMATES.Mountain] = [{ material: 'metal:iron', weight: 1 }, { material: 'metal:gold', weight: 2 }];
    assert.equal((await admin(SAVE, { tables: goldCommon, note: 'More Gold in the mountains' })).body?.v, 3, 'common tables of its own');
    const withGold = (await admin(READ)).body.latest;
    assert.deepEqual(withGold.tables.common.vein[CLIMATES.Mountain], [{ material: 'metal:iron', tier: 1, weight: 1 }, { material: 'metal:gold', tier: 4, weight: 2 }], 'each tier read off its material');
    assert.deepEqual(withGold.tables.common.tree, asSaved(COMMON_DEFAULTS.tree), 'the rest as they were');
  }));

test('the version in force is the newest begun the code accepts; a version starts an edit, or says the code no longer takes it (mutants: the Gathering tab\'s doors)', () =>
  heldClock(async () => {
    const { db, admin } = await stand();
    const nowS = Date.now() / 1000;
    const insert = db.prepare('INSERT INTO gather_tables (version, tables, from_s, saved_at, saved_by, note) VALUES (?, ?, ?, ?, ?, ?)');
    const pastBay = asSaved(regionalTablesOf(ebonyAlsoIn(HAMMERFELL)));
    insert.run(1, JSON.stringify(pastBay), nowS - 3600, nowS - 3700, 'gone-account', 'past the Bay');
    insert.run(2, JSON.stringify({ ...pastBay, surveyor: 0 }), nowS - 1800, nowS - 1900, 'gone-account', 'out of bounds now');
    insert.run(3, JSON.stringify(asSaved(REGIONAL_DEFAULTS)), nowS + 1800, nowS - 60, 'gone-account', 'waits');
    const read = (await admin(READ)).body;
    assert.equal(read.inForce, 1, 'version 2 has begun, but the code no longer takes it');
    assert.deepEqual(read.latest, { v: 3, tables: asSaved(REGIONAL_DEFAULTS) });
    assert.equal(read.log[2].savedBy, 'gone-account', 'an account no longer here is named by its id');

    assert.deepEqual((await admin(VERSION, { v: 1 })).body, { v: 1, from: (nowS - 3600) * 1000, tables: pastBay, accepted: true });
    assert.equal((await admin(VERSION, { v: 2 })).body.accepted, false);
    const { common: _common, ...beforeCommon } = pastBay;
    insert.run(GATHER_LOG_MOST + 10, JSON.stringify(beforeCommon), nowS - 7200, nowS - 7300, 'gone-account', 'saved before the common tables');
    assert.deepEqual((await admin(VERSION, { v: GATHER_LOG_MOST + 10 })).body.tables, pastBay, "a version with no common tables holds the code's own");
    db.prepare('DELETE FROM gather_tables WHERE version = ?').run(GATHER_LOG_MOST + 10);
    const refusals = [[{ v: 9 }, 404, 'no-gather-version'], [{ v: 0 }, 400, 'body'], [{ v: 'one' }, 400, 'body'], [{}, 400, 'body']];
    for (const [body, status, error] of refusals) assert.deepEqual(Object.values(await admin(VERSION, body)), [status, { error }], JSON.stringify(body));

    for (let version = 4; version <= GATHER_LOG_MOST + 5; version += 1) insert.run(version, '{}', nowS + 1800, nowS, 'gone-account', `v${version}`);
    const long = (await admin(READ)).body;
    assert.equal(long.log.length, GATHER_LOG_MOST, 'the log lists the newest hundred');
    assert.equal(long.latest, null, "where the newest four are all versions the code does not take, the edit starts from the code's own");
    assert.equal(long.inForce, 1, 'and the game still draws by version 1');
  }));

test('a Manager, whose grants do not name the Gathering tab, is refused every door', async () => {
  const { manager, db } = await stand();
  for (const path of GATHER_TABLES_ROUTES) assert.deepEqual(Object.values(await manager(path, { v: 1, tables: {}, note: 'x' })), [403, { error: 'staff-grant' }], path);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM gather_tables').get().n, 0);
});
