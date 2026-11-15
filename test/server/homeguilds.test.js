// A guild's walk-in join where the server holds the guilds (`ownMode` `guilds:server`; systems/guildActs.js): the
// judge asks Daggerfall's own test of the save the home holds and writes the membership; the memberships and the
// reputation are then the server's, so a checkpoint never writes them, and the home tells the page its own. Played
// through the real home, vault, account service and judge; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { GUILD_RULES } from '../../src/systems/guildActs.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { GUILDS, joinGuild } from '../../src/systems/guild/guilds.js';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { heldPageField } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { installGuildJoinAsk } from '../../src/systems/guildHeld.js';
import { applyServerFields } from '../../src/systems/serverFields.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const HALL = `interior:m233992630.${266 + 3 * 0x1000000}`;
const FIGHTERS = GUILD_FACTION_IDS.FightersGuild;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** A character whose every skill stands at `v`, with no memberships. */
const sheetOf = (/** @type {number} */ v) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 1000, items: [], skills: Array.from({ length: 35 }, () => v), guildMemberships: { mortal: {}, vampire: {} },
  });
const fighters = (/** @type {any} */ save) => save?.guildMemberships?.mortal?.[GUILDS.FightersGuild.guildGroup] ?? null;

async function homeIn(/** @type {string | undefined} */ mode, skill = 30) {
  const A = await standHome('log', snapshotPlayer(sheetOf(skill)));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(HALL, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  return { ...A, ask };
}
const free = () => {
  holdGroups([]);
  setActHome(null);
};

test("the join's rule: Daggerfall's test of the save's standing and skills, rank 0, once a group, never a guild of invitation (mutants: the test not asked; the invitation not read; joined twice; the book not set)", { skip }, () => {
  const e = sheetOf(30);
  assert.equal(GUILD_RULES.guildJoin(e, { f: FIGHTERS }).ok, true);
  assert.equal(fighters(e)?.rank, 0);
  assert.equal(GUILD_RULES.guildJoin(e, { f: FIGHTERS }).ok, false, 'joined already');
  assert.equal(GUILD_RULES.guildJoin(sheetOf(0), { f: FIGHTERS }).ok, false, 'no skill past the bar');
  assert.equal(GUILD_RULES.guildJoin(sheetOf(30), { f: GUILD_FACTION_IDS.ThievesGuild }).ok, false, 'by invitation');
});

test('through the home: the join is the judge\'s, and while the guilds are held a checkpoint never writes a membership; under page it is the page\'s as before (mutants: the held fields still the page\'s; the held set not kept; the held fields not told)', { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('guilds:server');
  assert.equal(heldPageField('guildMemberships'), true);
  const did = await X.ask('guildJoin', { f: FIGHTERS });
  assert.equal(did?.ok, true, JSON.stringify(did));
  assert.equal(fighters(did.set)?.rank, 0);
  assert.equal(fighters(X.kept())?.rank, 0);
  const forged = structuredClone(X.kept().guildMemberships);
  forged.mortal[GUILDS.FightersGuild.guildGroup].rank = 9;
  const save = await X.checkpoint({ ...X.kept(), guildMemberships: forged });
  assert.equal(fighters(save)?.rank, 0, 'the home\'s membership');
  assert.ok(did.hg?.includes('guilds'), 'the home tells the groups it holds');
  free();
  const P = await homeIn(undefined);
  assert.equal((await P.ask('guildJoin', { f: FIGHTERS }))?.ok, false, 'no group held, no set the home keeps');
  const page = structuredClone(P.kept().guildMemberships ?? { mortal: {}, vampire: {} });
  page.mortal[GUILDS.FightersGuild.guildGroup] = { guild: 'FightersGuild', rank: 3, lastRankChange: 0 };
  assert.equal(fighters(await P.checkpoint({ ...P.kept(), guildMemberships: page }))?.rank, 3);
});

test("the hall's Join played where the guilds are held: the page asks the act, and the home's membership lands on the character (mutants: the join not asked)", { skip }, async (t) => {
  t.after(() => {
    free();
    installGuildJoinAsk();
  });
  const X = await homeIn('guilds:server');
  const entity = sheetOf(30);
  let n = 300;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard({ hg: ['guilds'] });
  installGuildJoinAsk();
  joinGuild({}, GUILDS.FightersGuild, { year: 405, dayOfYear: 1 });
  await settle();
  await settle();
  assert.equal(fighters(entity)?.rank, 0, 'the home\'s membership, written by its answer');
  assert.equal(fighters(X.kept())?.rank, 0);
});

test("an answer's held fields land on the character only while the group is held (mutants: the held setter not used)", (t) => {
  t.after(free);
  const m = { mortal: { FightersGuild: { guild: 'FightersGuild', rank: 0, lastRankChange: 9 } }, vampire: {} };
  const e = sheetOf(30);
  assert.deepEqual(applyServerFields(e, { guildMemberships: m }), []);
  assert.deepEqual(e.guildMemberships, { mortal: {}, vampire: {} });
  holdGroups(['guilds']);
  assert.deepEqual(applyServerFields(e, { guildMemberships: m, pendingFactionRep: [{ f: 1 }] }), ['guildMemberships', 'pendingFactionRep']);
  assert.deepEqual(e.guildMemberships, m);
  assert.deepEqual(e.pendingFactionRep, [{ f: 1 }]);
});
