// A quest's questor faction where the server holds the guilds (`guilds:server`) and the home's claims are `on`: the
// take keeps the faction the game itself would hand the script to (game-server/src/questorFaction.js), so a quest's
// success raises its own questor's regard and never one a page points it at. Played through the real home, vault,
// account service and judge. Honest bots take guild, temple and social quests from their own questors; cheating bots
// point a quest at another of the twenty-two.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { GUILD_FACTION_IDS, DIVINES } from '../../src/systems/guild/guildFactions.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { ensureFactionRep, setReputation } from '../../src/systems/faction/factionRep.js';
import { questorOf } from '../../game-server/src/questorFaction.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { guildGroupOfFaction } from '../../src/systems/guild/guilds.js';
import { GUILD_GROUPS } from '../../src/formats/factionFile.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = /** @type {Map<number, any>} */ (skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict);
const HALL = `interior:m233992630.${266 + 3 * 0x1000000}`;
const OTHER = `interior:m4326545.${0x1020d + 3 * 0x1000000}`;
const DUNGEON = 'dungeon:m233992630';
const { FightersGuild: FIGHTERS, MagesGuild: MAGES, ThievesGuild: THIEVES } = GUILD_FACTION_IDS;
const ARKAY = DIVINES.Arkay;
/** A merchants' faction no rank reads, and a prince of Oblivion. */
const MERCHANT = skip ? 0 : [...dict.values()].find((x) => x.sgroup === 1 && !GUILD_REP_FACTIONS.includes(x.id))?.id;
const PRINCE = skip ? 0 : [...dict.values()].find((x) => /^hircine$/i.test(x.name))?.id;
/** A coven, which offers a prince's quest. */
const COVEN = skip ? 0 : [...dict.keys()].find((f) => guildGroupOfFaction(dict, f) === GUILD_GROUPS.Witches);

async function homeOn() {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 1000, items: [], skills: Array.from({ length: 35 }, () => 30), guildMemberships: { mortal: {}, vampire: {} },
  });
  const store = /** @type {any} */ (ensureFactionRep(e, dict));
  for (const f of GUILD_REP_FACTIONS) setReputation(store, f, 10);
  const A = await standHome('on', snapshotPlayer(e));
  A.env.OWN_MODE = 'guilds:server';
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(HALL, true);
  let q = 0;
  let ev = 0;
  /**
   * Take script `s` from a questor of faction `f` and play its steps as a player does: each foe it names slain (the
   * game server's word), its pieces packed, another building and a dungeon sat in, and back at the questor's hall.
   * Then its success. Answers the faction the take kept.
   */
  const won = async (/** @type {string} */ s, /** @type {number} */ f) => {
    await A.send({ t: 'quest', q: ++q, k: 'take', s, n: questBookHeld(A.home.held)?.n ?? 0, f, rp: 1000 });
    const took = A.ws.last('quested');
    assert.equal(took?.ok, true, JSON.stringify(took));
    const take = questBookHeld(A.home.held)?.t?.find((t) => t.s === s);
    for (const t of take?.fo ?? []) await A.home._events('f'.repeat(16), [{ s: ++ev, ci: A.a.character, k: 'kill', t, l: 9 }]);
    const pieces = Object.values(took.items ?? {}).map((it, i) => ({ i: (0x100 + ev * 16 + i).toString(16).padStart(16, '0'), k: 'quest', it }));
    if (pieces.length) await A.send({ t: 'pack', q: ++q, as: pieces });
    await A.home._seat(OTHER, true);
    await A.home._seat(DUNGEON, true);
    await A.home._seat(HALL, true);
    await A.send({ t: 'quest', q: ++q, k: 'end', s, ok: 1 });
    return take?.f ?? 0;
  };
  const rep = (/** @type {number} */ f) => {
    const r = A.kept().factionRep;
    return r.rep[r.ids.indexOf(f)];
  };
  return { ...A, won, rep };
}

test("the judge's rule: a guild's list goes to a questor of its group, a social list to one of its social group, a script on no list to a questor whose success raises none of the twenty-two (mutants: the list's group not read; the social group not read; the unlisted not asked; no book taken for none)", { skip }, () => {
  assert.equal(questorOf('M0B00Y16', FIGHTERS, dict), FIGHTERS, "a Fighters Guild quest from the Guild's questor");
  assert.equal(questorOf('M0B00Y16', MAGES, dict), 0, 'pointed at the Mages Guild');
  assert.equal(questorOf('C0B10Y15', ARKAY, dict), ARKAY, "a temple's quest from Arkay's temple");
  assert.equal(questorOf('C0B10Y15', FIGHTERS, dict), 0);
  assert.equal(questorOf('O0A0AL00', THIEVES, dict), THIEVES, "the Thieves Guild's letter");
  assert.equal(questorOf('K0C00Y00', MERCHANT, dict), MERCHANT, "a merchant's quest from a merchant");
  assert.equal(questorOf('K0C00Y00', FIGHTERS, dict), 0);
  assert.equal(questorOf('S0000001', FIGHTERS, dict), 0, 'the story pointed at a guild');
  assert.equal(questorOf('X0C00Y00', COVEN, dict), COVEN, "Hircine's quest from the coven that called him");
  assert.equal(questorOf('X0C00Y00', FIGHTERS, dict), 0);
  for (const f of dict.keys()) if (guildGroupOfFaction(dict, f) === GUILD_GROUPS.Witches) assert.equal(questorOf('X0C00Y00', f, dict), f, `coven ${f}`);
  assert.equal(questorOf('S0000001', 0, dict), 0, 'the story has no questor');
  assert.equal(questorOf('S0000001', PRINCE, dict), 0, "a prince's success raises some of the 22");
  assert.equal(questorOf('S0000001', MERCHANT, dict), 0, "a merchant's success raises the Fighters Guild, its ally");
  assert.equal(questorOf('M0B00Y16', FIGHTERS, null), 0, 'no book, no telling');
  assert.equal(questorOf('M0B00Y16', 999_999, dict), 0, 'a faction the book lacks');
});

test("honest: a quest's success raises its own questor's regard, for a guild, a temple and the Thieves Guild (mutants: the take keeps the page's faction)", { skip }, async (t) => {
  t.after(() => holdGroups([]));
  const X = await homeOn();
  assert.equal(await X.won('M0B00Y16', FIGHTERS), FIGHTERS);
  assert.equal(X.rep(FIGHTERS), 15);
  assert.equal(await X.won('C0B10Y15', ARKAY), ARKAY);
  assert.equal(X.rep(ARKAY), 15);
  assert.equal(await X.won('O0A0AL00', THIEVES), THIEVES);
  assert.equal(X.rep(THIEVES), 15);
});

test("cheats: a quest's success pointed at another of the twenty-two raises nothing there (mutants: the take keeps the page's faction)", { skip }, async (t) => {
  t.after(() => holdGroups([]));
  const X = await homeOn();
  assert.equal(await X.won('M0B00Y16', MAGES), 0);
  assert.equal(await X.won('K0C00Y00', FIGHTERS), 0);
  assert.equal(await X.won('S0000001', THIEVES), 0);
  for (const f of [MAGES, FIGHTERS, THIEVES]) assert.equal(X.rep(f), 10, `faction ${f}`);
});
