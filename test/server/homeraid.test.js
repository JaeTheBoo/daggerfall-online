// A raid's cleanse where the server holds the guilds (`ownMode` `guilds:server`): the relay's town cell tells the home
// of each character who earned it on the town's pixel (server/src/raidRegard.js), and the judge gives what
// Daggerfall's GrantReputation gives on the save the home holds (systems/guildActs.js raidStood), once a raid. Played
// through the real home, vault, account service and judge; the town cell's sockets and the home's state are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow, askHome } from '../../server/src/characterHome.js';
import { tellRaidRegard, raidRegionOfKey } from '../../server/src/raidRegard.js';
import { raidStood } from '../../src/systems/guildActs.js';
import { GUILD_FACTION_IDS, ORDERS } from '../../src/systems/guild/guildFactions.js';
import { ensureFactionRep, getReputation } from '../../src/systems/faction/factionRep.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict;
const FIGHTERS = GUILD_FACTION_IDS.FightersGuild;
/** Daggerfall's region, whose first knightly order is the Knights of the Dragon. */
const DAGGERFALL = 17;
const DRAGON = ORDERS.Dragon;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const sheet = () =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 100, items: [], guildMemberships: { mortal: {}, vampire: {} },
  });
const repOf = (/** @type {any} */ save, /** @type {number} */ f) => save.factionRep.rep[save.factionRep.ids.indexOf(f)] ?? 0;
/** A socket's binding in a town cell, standing on map pixel `px`, `py`. */
const bound = (/** @type {string} */ ci, /** @type {string} */ sub, /** @type {number} */ px, /** @type {number} */ py) => ({
  ci, sub, id: ci, pose: { x: px * PIXEL_UNITS + 5, z: (499 - py) * PIXEL_UNITS + 5 },
});
const cellOf = (/** @type {any} */ env, /** @type {any[]} */ binds) => ({ env, _all: () => new Map(binds.map((b, i) => [{ i }, b])) });

async function homeIn(/** @type {string | undefined} */ mode) {
  const e = sheet();
  if (dict) ensureFactionRep(e, dict);
  const A = await standHome('log', snapshotPlayer(e));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  return A;
}

test("the judge's raid regard: GrantReputation's in the raid's region, the Fighters Guild's and the region's first order's, and nothing for a region no raid stands in (mutants: the region not read; the grant not given)", { skip }, () => {
  const e = sheet();
  const store = /** @type {any} */ (ensureFactionRep(e, dict));
  assert.equal(raidStood(e, DAGGERFALL), true);
  assert.deepEqual([getReputation(store, FIGHTERS), getReputation(store, DRAGON)], [3, 3]);
  for (const r of [-1, 71, 1.5, '17']) assert.equal(raidStood(e, r), false, `region ${r}`);
  assert.equal(getReputation(store, FIGHTERS), 3);
  assert.equal(raidStood(e, 62), true, 'past the Bay: the guild, and no order of the Bay');
  assert.deepEqual([getReputation(store, FIGHTERS), getReputation(store, DRAGON)], [6, 3]);
});

test("the town cell tells the homes of its earners on the town's pixel, once a character, and none where the homes are off (mutants: the pixel not read; an earner not asked for; told twice; the homes' switch not read)", async () => {
  assert.deepEqual([raidRegionOfKey('17:5:100'), raidRegionOfKey('64:-3:100'), raidRegionOfKey('s.ev1'), raidRegionOfKey(7)], [17, 64, -1, -1]);
  /** @type {any[]} */
  const asked = [];
  const env = { CHAR_HOME: 'on', VAULT_KEY: 'v', CHARACTERS: { idFromName: (/** @type {string} */ id) => id, get: (/** @type {string} */ id) => ({ fetch: async (/** @type {Request} */ req) => (asked.push([id, await req.json()]), Response.json({ ok: true })) }) } };
  const ci = (/** @type {number} */ n) => `r${String(n).padStart(20, '0')}`;
  const led = { key: '17:5:100', px: 200, py: 300 };
  const earned = [['sub-a', {}], ['sub-b', {}], ['sub-d', {}]];
  const binds = [bound(ci(1), 'sub-a', 200, 300), bound(ci(1), 'sub-a', 200, 300), bound(ci(2), 'sub-b', 201, 300), bound(ci(3), 'sub-c', 200, 300), bound(ci(4), 'sub-d', 200, 300)];
  assert.deepEqual(tellRaidRegard(cellOf(env, binds), led, earned), [ci(1), ci(4)]);
  await settle();
  assert.deepEqual(asked, [[ci(1), { t: 'raid', w: '17:5:100' }], [ci(4), { t: 'raid', w: '17:5:100' }]]);
  assert.deepEqual(tellRaidRegard(cellOf({ ...env, CHAR_HOME: 'off' }, binds), led, earned), []);
  assert.deepEqual(tellRaidRegard(cellOf(env, binds), { ...led, key: 's.ev1' }, earned), []);
});

test("a raid's cleanse where the guilds are held: the town cell's word is the judge's regard on the home's save, once a raid; where the page holds the guilds the home gives none (mutants: the raid not asked; given twice; given where the page holds them)", { skip }, async (t) => {
  t.after(() => holdGroups([]));
  const X = await homeIn('guilds:server');
  const me = X.a.character;
  tellRaidRegard(cellOf(X.env, [bound(me, 'sub-a', 200, 300)]), { key: '17:5:100', px: 200, py: 300 }, [['sub-a', {}]]);
  await settle();
  await settle();
  assert.deepEqual([repOf(X.kept(), FIGHTERS), repOf(X.kept(), DRAGON)], [3, 3]);
  assert.deepEqual(await askHome(X.env, me, { t: 'raid', w: '17:5:100' }), { ok: true, again: true });
  assert.equal(repOf(X.kept(), FIGHTERS), 3, 'once a raid');
  assert.deepEqual(await askHome(X.env, me, { t: 'raid', w: 's.ev1' }), { error: 'body' });
  const P = await homeIn(undefined);
  assert.deepEqual(await askHome(P.env, P.a.character, { t: 'raid', w: '17:5:101' }), { ok: true, page: true });
  assert.equal(repOf(P.kept(), FIGHTERS), 0, "the page's own grant stands");
});
