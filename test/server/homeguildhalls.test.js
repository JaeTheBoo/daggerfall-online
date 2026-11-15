// Every hall a character joins by asking, played where the server holds the guilds (`guilds:server`) and the home's
// claims are `on`: the Fighters and Mages Guilds, the eight temples and the ten knightly orders. Each is joined through
// the page's own Join (guildHeld.js), reviewed, promoted and expelled on the judge's word (guildActs.js), through the
// real home, vault, account service and judge. Honest bots join and climb on earned regard; cheating bots ask a
// promotion without the regard or a join without the skills, and are refused.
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
import { guildOfFaction, joinGuild, isJoinableByApplication, membershipKey } from '../../src/systems/guild/guilds.js';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { installGuildJoinAsk } from '../../src/systems/guildHeld.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { ensureFactionRep, setReputation } from '../../src/systems/faction/factionRep.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { resolveVariantGuild } from '../../src/systems/guild/guildVariants.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict;
const HALL = `interior:m233992630.${266 + 3 * 0x1000000}`;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** The halls a character asks to join: every guild of the twenty-two but the two of invitation. */
const halls = () => GUILD_REP_FACTIONS.map((f) => guildOfFaction(f, resolveVariantGuild(dict), dict)).filter((g) => g && isJoinableByApplication(g));

/** A character of skills `skill` and regard `rep` with guild `g`, a member at `member` (a membership's fields) or not. */
function sheetOf(/** @type {any} */ g, /** @type {number} */ rep, skill = 100, /** @type {any} */ member = null) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 1000, items: [], skills: Array.from({ length: 35 }, () => skill), guildMemberships: { mortal: {}, vampire: {} },
  });
  setReputation(/** @type {any} */ (ensureFactionRep(e, dict)), g.factionId, rep);
  if (member) e.guildMemberships.mortal[membershipKey(g)] = { guild: g.name, ...member };
  return e;
}
const memberOf = (/** @type {any} */ save, /** @type {any} */ g) => {
  const m = save?.guildMemberships?.mortal?.[membershipKey(g)];
  return m && m.guild === g.name ? m : null;
};

/** A home under claims `on` holding the guilds, seated in a hall, and the page's character played through it. */
async function hallHome(/** @type {any} */ e) {
  const A = await standHome('on', snapshotPlayer(e));
  A.env.OWN_MODE = 'guilds:server';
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
  // the page's Join: its own write and the act it asks, whose answer is written over it
  let m = 100;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      m += 1;
      await A.send({ t: 'do', n: m, k, a: { ...a, i: (1000 + m).toString(16).padStart(16, '0') } });
      await settle();
      return settled(A.ws.all('did').find((f) => f.n === m), false);
    },
  }, e);
  groupsHeard({ hg: ['guilds'] });
  installGuildJoinAsk();
  return { ...A, ask };
}
const free = () => {
  holdGroups([]);
  setActHome(null);
};

test('the halls: twenty of the twenty-two, the Fighters and Mages Guilds, eight temples and ten knightly orders', { skip }, () => {
  const names = halls().map((g) => g.name);
  assert.equal(names.length, 20, names.join(', '));
  assert.ok(names.includes('FightersGuild') && names.includes('MagesGuild'));
});

test("honest: each hall's Join from the page joins at rank 0, and a review on earned regard promotes to the review's ceiling (mutants: the join not asked; the review not judged)", { skip, timeout: 240_000 }, async (t) => {
  t.after(free);
  for (const g of halls()) {
    const e = sheetOf(g, 100);
    const X = await hallHome(e);
    joinGuild(e.guildMemberships.mortal, g, { year: 405, dayOfYear: 1 });
    await settle();
    await settle();
    assert.equal(memberOf(X.kept(), g)?.rank, 0, `${g.name}: the home's join`);
    const did = await X.ask('guildReview', { f: g.factionId, w: 1 });
    assert.equal(did?.ok, true, `${g.name}: ${JSON.stringify(did)}`);
    assert.equal(memberOf(X.kept(), g)?.rank, 7, `${g.name}: promoted on regard 100 and skills 100`);
    free();
  }
});

test("honest: a member on probation below -10 is expelled at the hall's review, and leaves the guild (mutants: the expulsion not judged)", { skip, timeout: 240_000 }, async (t) => {
  t.after(free);
  for (const g of halls()) {
    const X = await hallHome(sheetOf(g, -20, 100, { rank: 2, lastRankChange: 0, probation: true }));
    const did = await X.ask('guildReview', { f: g.factionId, w: 0 });
    assert.equal(did?.ok, true, `${g.name}: ${JSON.stringify(did)}`);
    assert.equal(memberOf(X.kept(), g), null, `${g.name}: expelled`);
    free();
  }
});

test('cheats: a promotion asked without the regard, a join asked without the skills, a forged rank in a checkpoint, a join asked twice (mutants: the regard not read; the skills not read; the held fields the page\'s)', { skip, timeout: 240_000 }, async (t) => {
  t.after(free);
  for (const g of halls()) {
    assert.equal(GUILD_RULES.guildJoin(sheetOf(g, 0, 0), { f: g.factionId }).ok, false, `${g.name}: no skill`);
    const e = sheetOf(g, 0);
    const X = await hallHome(e);
    assert.equal((await X.ask('guildJoin', { f: g.factionId }))?.ok, true);
    assert.equal((await X.ask('guildJoin', { f: g.factionId }))?.ok, false, `${g.name}: joined already`);
    await X.ask('guildReview', { f: g.factionId, w: 1, c: 7 });
    assert.equal(memberOf(X.kept(), g)?.rank, 0, `${g.name}: no regard, no rank`);
    const forged = structuredClone(X.kept().guildMemberships);
    forged.mortal[membershipKey(g)].rank = 6;
    const save = await X.checkpoint({ ...X.kept(), guildMemberships: forged });
    assert.equal(memberOf(save, g)?.rank, 0, `${g.name}: the home's rank`);
    free();
  }
});
