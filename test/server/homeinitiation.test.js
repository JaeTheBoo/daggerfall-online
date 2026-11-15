// The Thieves Guild's and the Dark Brotherhood's one door where the server holds the guilds (`guilds:server`) and the
// home's claims are `on`: the initiation quest's success joins at rank 0 on the judge, once the home holds the take
// and the steps of every reward it gives (server/src/homeQuests.js questEndAsk, src/systems/guildActs.js
// initiationJoined). Played through the real home, vault, account service and judge; honest bots finish each
// initiation, cheating bots ask the hall, end with no take, with steps undone, or end another quest.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { GUILDS, joinGuild, guildInitiationQuestEnded } from '../../src/systems/guild/guilds.js';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { installGuildJoinAsk } from '../../src/systems/guildHeld.js';
import { setQuestHome, questOver } from '../../src/systems/questHome.js';
import { GUILD_INITIATIONS, questStepsAllDone } from '../../src/net/realm/questBook.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { ensureFactionRep } from '../../src/systems/faction/factionRep.js';
import { initiationJoined } from '../../src/systems/guildActs.js';
import { actSetOf, STANDING_KIND } from '../../src/net/realm/actKinds.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict;
const HALL = `interior:m233992630.${266 + 3 * 0x1000000}`;
const MANSION = `interior:m4326545.${0x1020d + 3 * 0x1000000}`;
const TG = GUILDS.ThievesGuild;
const DB = GUILDS.DarkBrotherhood;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** A character with the game's faction store, as every played character has, and no memberships. */
const sheet = () => {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 1000, items: [], skills: Array.from({ length: 35 }, () => 30), guildMemberships: { mortal: {}, vampire: {} },
  });
  ensureFactionRep(e, dict);
  return snapshotPlayer(e);
};
const memberOf = (/** @type {any} */ save, /** @type {any} */ g) => save?.guildMemberships?.mortal?.[g.guildGroup] ?? null;
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');

/** A home under claims `on` with the guilds held, its judge the real one, seated in a hall. */
async function homeOn(mode = 'guilds:server') {
  const A = await standHome('on', sheet());
  A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(HALL, true);
  let q = 0;
  const quest = async (/** @type {any} */ f) => {
    q += 1;
    await A.send({ t: 'quest', q, ...f });
    return A.ws.all('quested').find((x) => x.q === q);
  };
  const take = (/** @type {string} */ s, f = 0) => quest({ k: 'take', s, n: questBookHeld(A.home.held)?.n ?? 0, f, rp: 1000 });
  return { ...A, quest, take };
}
const free = () => {
  holdGroups([]);
  setActHome(null);
  setQuestHome(null);
};

test("the initiation names the home reads are the guilds' own (mutants: a name not the guild's)", () => {
  assert.deepEqual(GUILD_INITIATIONS, [TG.initiationQuest, DB.initiationQuest]);
  assert.equal(questStepsAllDone(null, []), false, 'no take, no steps');
  const take = { s: 'O0A0AL00', n: 1, at: 0, f: 0, st: { _letter_: [[]], _gold_: [['b']] } };
  assert.equal(questStepsAllDone(/** @type {any} */ (take), []), false, "a letter in hand is one reward's steps, not every one's");
  assert.equal(questStepsAllDone(/** @type {any} */ ({ ...take, sb: 1 }), []), true);
});

test("honest: the Thieves Guild's examination played to its end joins at rank 0 on the home's date, and the page is told the home's memberships (mutants: the join not asked; the steps not held; the join not judged; the memberships not kept; the page not told)", { skip }, async (t) => {
  t.after(free);
  const X = await homeOn();
  const took = await X.take(TG.initiationQuest);
  assert.equal(took?.ok, true, JSON.stringify(took));
  // the mansion is another building, and the clothing is packed: the judge's own piece
  await X.home._seat(MANSION, true);
  await X.send({ t: 'pack', q: 90, as: [{ i: id(1), k: 'quest', it: took.items._clothing_ }] });
  assert.ok(!X.ws.last('packed').rs[0].no, JSON.stringify(X.ws.last('packed')));
  const end = await X.quest({ k: 'end', s: TG.initiationQuest, ok: 1 });
  assert.equal(end?.ok, true);
  assert.equal(memberOf(X.kept(), TG)?.rank, 0, JSON.stringify(X.kept().guildMemberships));
  assert.equal(memberOf(end.set, TG)?.rank, 0, "the page is told the home's memberships");
  // the page's own end, through the page's quest home: the home's memberships land on the character
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { guildMemberships: { mortal: {}, vampire: {} } });
  setActHome({ act: async () => null }, entity);
  groupsHeard({ hg: ['guilds'] });
  installGuildJoinAsk();
  setQuestHome({ quest: async () => end }, { sd: 'a'.repeat(16), n: 0 });
  questOver({ questName: TG.initiationQuest, questSuccess: true });
  await settle();
  assert.equal(memberOf(entity, TG)?.rank, 0);
});

test("honest: the Dark Brotherhood's errand played to its end joins at rank 0 (mutants: the join not judged)", { skip }, async (t) => {
  t.after(free);
  const X = await homeOn();
  assert.equal((await X.take(DB.initiationQuest))?.ok, true);
  await X.home._seat(MANSION, true);
  const end = await X.quest({ k: 'end', s: DB.initiationQuest, ok: 1 });
  assert.equal(end?.ok, true);
  assert.equal(memberOf(X.kept(), DB)?.rank, 0);
});

test("cheats: the hall asked for either guild, an end with no take, with the steps undone, a failure, or another quest's end join nothing (mutants: the page asks the hall; the take not read; every step not asked; a failure joins; any script joins)", { skip }, async (t) => {
  t.after(free);
  const X = await homeOn();
  // the hall's Join: the page asks nothing for a guild of invitation, and the judge refuses it asked
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  /** @type {string[]} */
  const asked = [];
  setActHome({ act: async (/** @type {string} */ k) => (asked.push(k), null) }, entity);
  groupsHeard({ hg: ['guilds'] });
  installGuildJoinAsk();
  joinGuild({}, TG, { year: 405, dayOfYear: 1 });
  guildInitiationQuestEnded({}, DB.initiationQuest, true, { year: 405, dayOfYear: 1 });
  await settle();
  assert.deepEqual(asked, [], 'no join asked for a guild of invitation');
  let n = 0;
  for (const g of [TG, DB]) {
    n += 1;
    await X.send({ t: 'do', n, k: 'guildJoin', a: { f: g.factionId } });
    await settle();
    assert.equal(X.ws.all('did').find((f) => f.n === n)?.ok, false, 'by invitation');
  }
  // an end with no take, then with the take but no step played
  assert.equal((await X.quest({ k: 'end', s: TG.initiationQuest, ok: 1 }))?.set?.guildMemberships?.mortal?.[TG.guildGroup], undefined);
  assert.equal(memberOf(X.kept(), TG), null, 'no take');
  await X.take(TG.initiationQuest);
  const early = await X.quest({ k: 'end', s: TG.initiationQuest, ok: 1 });
  assert.equal(memberOf(X.kept(), TG), null, 'the steps undone');
  assert.deepEqual(early.set?.guildMemberships?.mortal, {}, "the page is told it is no member");
  // a failure, and another quest's success
  await X.take(DB.initiationQuest);
  await X.home._seat(MANSION, true);
  await X.quest({ k: 'end', s: DB.initiationQuest, ok: 0 });
  assert.equal(memberOf(X.kept(), DB), null, 'a failure');
  await X.take('M0B00Y16', GUILD_FACTION_IDS.FightersGuild);
  await X.home._seat(HALL, true);
  await X.quest({ k: 'end', s: 'M0B00Y16', ok: 1 });
  assert.deepEqual(X.kept().guildMemberships?.mortal ?? {}, {}, 'another quest joins nothing');
});

test("the judge's join: an initiation's script joins its guild at rank 0 once; a member keeps the rank held, and another script joins nothing (mutants: a member joined again)", { skip }, () => {
  const e = /** @type {any} */ (Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), sheet()));
  assert.equal(initiationJoined(e, 'M0B00Y16'), false, 'no guild of invitation is joined by it');
  assert.equal(initiationJoined(e, TG.initiationQuest), true);
  assert.equal(e.guildMemberships.mortal[TG.guildGroup]?.rank, 0);
  e.guildMemberships.mortal[TG.guildGroup].rank = 5;
  assert.equal(initiationJoined(e, TG.initiationQuest), false, 'a member ends it again');
  assert.equal(e.guildMemberships.mortal[TG.guildGroup].rank, 5);
});

test("a standing answer the guilds' join gives keeps the faction store and the memberships, and nothing beside them (mutants: any field kept)", (t) => {
  t.after(() => holdGroups([]));
  holdGroups(['guilds']);
  const set = { factionRep: { ids: [41], rep: [3] }, guildMemberships: { mortal: {}, vampire: {} } };
  assert.ok(actSetOf(STANDING_KIND, set), 'the join');
  assert.equal(actSetOf(STANDING_KIND, { ...set, level: 6 }), null, 'a level beside them');
});

test("where the page holds the guilds the home joins nothing and tells nothing: the page's own join stands (mutants: the hold not read)", { skip }, async (t) => {
  t.after(free);
  const X = await homeOn('guilds:page');
  await X.take(TG.initiationQuest);
  await X.home._seat(MANSION, true);
  const end = await X.quest({ k: 'end', s: TG.initiationQuest, ok: 1 });
  assert.equal(end?.ok, true);
  assert.equal(end.set, undefined);
  assert.equal(memberOf(X.kept(), TG), null);
});
