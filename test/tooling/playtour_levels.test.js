// The play tour, skills, levels and Renown as the server gives them: bots on a real game server in this process
// (tools/lib/playStage.mjs) and a character's home under `ownMode` `skills:server` (test/skillHome.mjs). A held
// foe's first meeting is the server's language roll (game-server/src/seatDeeds.js heldTongue): the page sees the foe
// detect its player and says so, the server rolls the check and counts the tongue, and a meeting told again, of a
// foe the server senses itself, or of no foe at all is no roll. Two partymates then fight, cast at and fell a held
// orc: the server counts their skills and pays each its kill's Renown with the party's share, and through a home and
// the server's own judge the fighter raises a skill and levels on what the server counted. A cheat's skills, uses,
// level, stats, health, lessons and Renown do not stick.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CEMETERY, characterSave } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, heldFoe, untilFell, ARENA2 } from '../../tools/lib/playTour.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { SKILLS, levelUpSkillSum } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { stood, usesOf, sheetOf } from '../skillHome.mjs';
import { standHome } from '../homeHarness.mjs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { gsEvDoor } from '../../server/src/characterHome.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER } from '../../src/net/gsEvLaw.js';
import { renownKillXp, renownPartyXp } from '../../src/net/renown.js';
import { onlineLevelFor } from '../../src/systems/levelClimb.js';
import { skillUsesForAdvancement, SKILL_ADVANCEMENT_MULTIPLIER } from '../../src/systems/advancement.js';
import { ONLINE_BONUS_POOL } from '../../src/systems/levelEven.js';
import { foeStrikers } from '../../src/systems/party/partyScale.js';
import { seatRegionOk, seatWeekOf } from '../../src/net/townSeatLaw.js';

const S = SKILLS;
const ORC = 7;

/** What the server counted of skill `i` for the bot: every use it sent the bot's home. */
const counted = (stage, bot, i) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use').reduce((n, ev) => n + (ev.u?.[i] ?? 0), 0);
/** The server's answers to the bot's meetings, by the bot's number for each. */
const tongues = (bot) => new Map(bot.heardLog.map((h) => h.f).filter((f) => f?.t === 'deed' && f.k === 'tg').map((f) => [f.q, f]));

test('play tour, levels: a held orc\'s first meeting is the server\'s Orcish roll and count; told twice, of a foe the server senses or of none, it is no roll; the home folds the count', { skip, timeout: 300_000 }, async (t) => {
  const stage = await staged(t, {});
  t.after(() => holdAllSkills(false));
  const bot = await stage.enter({ name: 'Grusk', room: CELL, character: { level: 10, skill: 60, health: 2000 } });
  await stage.tick(20);
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 6, here[1], here[2]], leads: 'stay' });
  const send = (/** @type {object} */ f) => bot.send({ t: 'deed', ...f });
  send({ k: 'tg', q: 1, i: orc.i, xs: 1 });
  // the cheat's: the same meeting again, a foe the room does not hold
  send({ k: 'tg', q: 2, i: orc.i, xs: 1 });
  send({ k: 'tg', q: 3, i: 999_999, xs: 1 });
  await stage.tick(80);
  const said = tongues(bot);
  t.diagnostic(`meetings: ${JSON.stringify([...said.values()])}`);
  const first = said.get(1);
  assert.ok(first && (first.ok === 0 || first.ok === 1) && first.s === S.Orcish && first.no === undefined, `the meeting was rolled by the server in Orcish\n${story(stage, bot)}`);
  assert.equal(said.get(2)?.no, 1, 'a foe met before is no roll');
  assert.equal(said.get(3)?.no, 1, 'no foe is no roll');
  const orcish = counted(stage, bot, S.Orcish);
  assert.equal(orcish, first.ok === 1 ? 3 : 1, 'three uses for a foe talked down, one for a tongue tried, as DFU tallies it');
  if (first.ok === 1) assert.equal(stage.serverFoe(bot.room, orc.key)?.ai.isHostile, false, 'and the server calmed its foe');

  // a dungeon's own foes are the server's brains: their meetings are its own, and a page's word of one is none
  const down = await stage.enter({ name: 'GruskII', room: CEMETERY, character: { level: 10, skill: 60, health: 2000 } });
  await stage.tick(20);
  down.send({ t: 'deed', k: 'tg', q: 4, i: 0 });
  await stage.tick(20);
  assert.equal(tongues(down).get(4)?.no, 1, 'a layout foe\'s meeting is the server\'s own');

  // the count through a home that holds every skill, and through one that holds the five
  for (const mode of ['skills:server', undefined]) {
    const { player, hello, ck, post } = await stood(mode);
    const a = await player('Grusk');
    const { home, ws } = await hello(a);
    const base = sheetOf(ws.ready());
    const ours = stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use');
    const evs = ours.map((ev) => ({ ...ev, ci: a.character, n: ours[0].n }));
    assert.equal((await post(evs)).body.applied, evs.length);
    // its page writes Orcish uses of its own
    const page = { ...base, skillUses: [...base.skillUses] };
    page.skillUses[S.Orcish] = 5_000;
    await ck(home, ws, 1, page, 0);
    const kept = JSON.parse(home.held.save);
    if (mode) assert.equal(usesOf(kept, S.Orcish), usesOf(base, S.Orcish) + orcish, 'Orcish rose by what the server counted, and the page\'s uses did not stick');
    else assert.equal(usesOf(kept, S.Orcish), 5_000, 'under page the page\'s count stood, as before');
  }
});

const { subtle } = globalThis.crypto;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const waitFor = async (/** @type {() => boolean} */ ok, n = 200) => {
  for (let i = 0; i < n && !ok(); i++) await new Promise((r) => setTimeout(r, 10));
  return ok();
};
/** The fighter's character: a newborn's class with every skill at 24, so its class sum is its start's 144. */
const FIGHTER = Object.freeze({ level: 1, skill: 24, magic: 24, health: 3000 });

/**
 * The home's character a war guild's guildmaster, its guild pledged this week at a seat in `region` with the seats
 * open: the Renown it earns there is kept for the guild (server-account/src/seatInfluence.js creditRenown). Answers
 * the reader of what the account's Renown keeps for its guild.
 * @param {any} H @param {number} region
 */
function warGuildOf(H, region) {
  const raw = H.S.env.DB._raw;
  H.S.env.SEATS_OPEN = 'on';
  const gid = 'g-levels-share';
  raw.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, founded_at) VALUES (?, 'Silver Hand', 'silver hand', 'SH', '[]', 0)").run(gid);
  raw.prepare('INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, ?, 0, ?, 0)').run(H.a.id, H.a.character, gid, 'Brakka');
  raw.prepare('INSERT INTO town_seat_pledges (week, guild_id, region, key, set_by, at) VALUES (?, ?, ?, ?, ?, 0)').run(seatWeekOf(Date.now()), gid, region, 3000 + region, H.a.id);
  return () => Number(raw.prepare('SELECT COALESCE(SUM(xp), 0) AS n FROM town_seat_renown WHERE account = ?').get(H.a.id).n);
}

/** A home holding the character of `save` under `skills:server` with claims on, the server's judge, and the game server's feed. */
async function homeOf(/** @type {any} */ save, /** @type {string} */ name, /** @type {any} */ beside = null) {
  const A = await standHome('on', save, { name, beside });
  if (!beside) {
    A.env.OWN_MODE = 'skills:server';
    A.S.env.OWN_MODE = 'skills:server';
    A.env.GS_JUDGE_KEY = 'k'.repeat(40);
    A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
    const gs = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    A.env.GS_GRANT_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', gs.publicKey))).toString('base64url');
    A.env.GS_GRANT_AUDIENCE = 'beta';
    let seq = 0;
    A.env.post = async (/** @type {any[]} */ evs) => {
      const sealed = await sealGsEvs(evs.map((ev) => ({ s: ++seq, ...ev })), gs.privateKey, { subtle, nowMs: Date.now(), producer: '0011223344556677', audience: 'beta' });
      const res = await gsEvDoor(new Request(`https://relay${GS_EV_PATH}`, { method: 'POST', headers: { [GS_EV_SIG_HEADER]: sealed.sig }, body: sealed.body }), A.env);
      return /** @type {any} */ (await res.json());
    };
  }
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  const renown = () => A.S.env.DB._raw.prepare('SELECT xp FROM renown_tracks WHERE player = ? AND char_id = ?').get(A.a.id, A.a.character)?.xp ?? 0;
  return { ...A, ask, renown, post: A.env.post };
}

test("play tour, levels: partymates fight, cast and fell a held orc; the server counts their skills and pays each its Renown, the fighter's war guild its share; the fighter raises and levels on the server's count through the judge; a cheat's skills, uses, level, stats, health, lesson and Renown do not stick", { skip, timeout: 400_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  t.after(() => holdAllSkills(false));
  const fighter = await stage.enter({ name: 'Brakka', room: CELL, character: FIGHTER });
  const here = fighter.at();
  const mage = await stage.enter({ name: 'Mirelle', room: CELL, character: { kind: 'mage' }, home: [here[0] + 4, 0, here[2] - 5] });
  await stage.tick(10);
  // the relay's word that the two share a party (game-server/src/seatKin.js)
  stage.seat(fighter).events.kin = new Set([mage.account]);
  stage.seat(mage).events.kin = new Set([fighter.account]);
  const orc = await heldFoe(stage, fighter, { m: ORC, at: [here[0] - 6, here[1], here[2]] });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 2500;
  const did = { fighter: {}, mage: {} };
  fighter.brain = PLAYS.fighter(() => orc.key, did.fighter);
  mage.brain = PLAYS.mage(() => orc.key, did.mage, { ward: false, closes: true });
  // both landed a blow on it lately, by the server's own list of who struck it
  const struck = () => foeStrikers(theirs, stage.clock.now, 8);
  const fought = () => counted(stage, mage, S.Destruction) >= 1 && [fighter, mage].every((b) => struck().includes(b.account));
  assert.ok(await stage.until(fought, 1600), `both fought the orc: ${JSON.stringify(did)}\n${story(stage, fighter)}\n${story(stage, mage)}`);
  theirs.entity.health = 1;
  assert.ok(await untilFell(stage, orc, 800), `the orc fell\n${story(stage, fighter)}`);
  fighter.brain = mage.brain = null;
  await stage.tick(20);
  const kills = stage.events.filter((ev) => ev.k === 'kill');
  t.diagnostic(`did ${JSON.stringify(did)}; kills ${JSON.stringify(kills)}`);
  const killer = kills.find((ev) => ev.as === undefined);
  const helper = kills.find((ev) => ev.as === 1);
  assert.ok(killer && helper && killer.ci !== helper.ci, "one seat's kill, and the other's Renown for fighting it");
  assert.deepEqual([killer.p, helper.p, helper.l], [2, 2, killer.l], 'each paid for the party of two that fought it');
  assert.ok(seatRegionOk(killer.rg) && helper.rg === killer.rg, `each kill names the cell's region: ${killer.rg}`);

  // the fighter's home: a record whose next Long Blade raise is one use away, and whose class sum is one point short
  // of level 2 (Medical, which the fight does not train, carries the rest)
  const save = JSON.parse(await characterSave(ARENA2, { name: 'Brakka', ...FIGHTER }));
  const start = save.startingLevelUpSkillSum;
  let short = 0;
  while (onlineLevelFor(start, levelUpSkillSum(save) + short + 1) < 2) short++;
  save.skills[S.Medical] += short;
  save.currentLevelUpSkillSum = levelUpSkillSum(save);
  const needed = skillUsesForAdvancement(save.skills[S.LongBlade], SKILL_ADVANCEMENT_MULTIPLIER[S.LongBlade], save.career.advancementMultiplier, 1);
  save.skillUses = new Array(35).fill(0);
  save.skillUses[S.LongBlade] = needed - 1;
  // a played character's record: past creation, its last skill check long ago
  Object.assign(save, { chargenDone: true, lastSkillCheckTime: 0 });
  const mageSave = JSON.parse(await characterSave(ARENA2, { name: 'Mirelle', kind: 'mage' }));
  const F = await homeOf(save, 'Brakka');
  const M = await homeOf(mageSave, 'Mirelle', F);
  const share = warGuildOf(F, killer.rg);
  const before = F.kept();
  assert.equal(onlineLevelFor(start, levelUpSkillSum(before)), 1, 'no level is owed yet');
  const spread = [0, 0, 0, 0, ONLINE_BONUS_POOL, 0, 0, 0];
  // the honest page asks a level before the server counted anything: none is owed
  assert.equal((await F.ask('levelUp', { s: spread, to: 2 }))?.ok, false, 'no level');
  // the game server's events reach each home
  const mine = (/** @type {any} */ bot, /** @type {any} */ H) => stage.events.filter((ev) => ev.ci === bot.ci).map((ev) => ({ ...ev, ci: H.a.character }));
  const sent = [...mine(fighter, F), ...mine(mage, M)];
  assert.equal((await F.post(sent)).applied, sent.length);
  await settle();
  // each honest page's next checkpoint: the home folds what the server counted into the save it holds
  const blade = counted(stage, fighter, S.LongBlade);
  assert.equal(usesOf(await F.checkpoint(F.kept()), S.LongBlade), needed - 1 + blade, 'Long Blade by what the server counted');
  assert.equal(usesOf(await M.checkpoint(M.kept()), S.Destruction), usesOf(mageSave, S.Destruction) + counted(stage, mage, S.Destruction), "the mage's casts by the server's count");
  // each one's Renown: the kill or the fight it shared, at the party's share, priced by the account service
  const paid = renownPartyXp(renownKillXp(killer.l, 1), 2);
  assert.ok(await waitFor(() => F.renown() === paid && M.renown() === paid), `each paid ${paid}: ${F.renown()}, ${M.renown()}`);
  assert.ok(await waitFor(() => share() === paid), `the fighter's war guild keeps the Renown earned in its seat's region: ${share()} of ${paid}`);

  // the raise and the level, on the server's uses and skills alone
  const raised = await F.ask('raise', {});
  assert.equal(raised?.ok, true, JSON.stringify(raised));
  assert.equal(F.kept().skills[S.LongBlade], save.skills[S.LongBlade] + 1, "Long Blade rose on the server's uses");
  const lv = await F.ask('levelUp', { s: spread, to: 2 });
  assert.equal(lv?.ok, true, JSON.stringify(lv));
  const leveled = F.kept();
  assert.equal(leveled.level, 2);
  assert.equal(leveled.stats.endurance, before.stats.endurance + ONLINE_BONUS_POOL, 'the spread the judge took');
  assert.ok(leveled.maxHealth > before.maxHealth, "the judge's seeded health roll");

  // the cheat's page writes the sheet it wants, asks a level and a lesson, and reports Renown of its own
  const forged = { ...leveled, level: 30, maxHealth: 99_999, stats: Object.fromEntries(Object.keys(leveled.stats).map((k) => [k, 100])), skills: leveled.skills.map(() => 100), skillUses: leveled.skillUses.map(() => 9_999), currentLevelUpSkillSum: 999, startingLevelUpSkillSum: 1 };
  const kept = await F.checkpoint(forged);
  for (const f of ['level', 'maxHealth', 'stats', 'skills', 'skillUses', 'currentLevelUpSkillSum', 'startingLevelUpSkillSum'])
    assert.deepEqual(kept[f], leveled[f], `the home's ${f}`);
  assert.equal((await F.ask('levelUp', { s: spread, to: 3 }))?.ok, false, "no level owed on the server's skills");
  const lesson = await F.ask('lesson', { k: S.LongBlade });
  assert.deepEqual([lesson?.ok, lesson?.why], [false, 'lesson'], "no lesson a quest of the server's owes");
  assert.equal(usesOf(F.kept(), S.LongBlade), usesOf(leveled, S.LongBlade));
  const rep = await F.S.call('/v1/renown/xp', { character: F.a.character, xp: 5000, rid: '0123456789abcdef', region: killer.rg }, F.a.secret);
  assert.deepEqual([rep.body.credited, F.renown(), share()], [0, paid, paid], "the page's Renown credits nothing, nor its guild's share");
});
