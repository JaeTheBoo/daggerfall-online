// The red team's second round on the game server (tools/redteam.mjs --part stage): a party's pile in a dungeon taken
// by two seats, walks into a town's bank and a guild hall and the acts asked there, each with the cheat beside it. Each
// bot's character is held by a real home, as in redStage.mjs; where the relay would tell a home where its character
// sits, the stage tells it the room the bot was welcomed into.
import { CASTERS_RUIN, CELL, CELL_HOME } from './playStage.mjs';
import { PLAYS } from './playKinds.mjs';
import { heldFoe, loots, untilFell } from './playTour.mjs';
import { eventAsk } from '../../src/scenes/gsEventTag.js';
import { STAR_HOUR_MS, starKillTag } from '../../src/net/starfall/starfallLaw.js';
import { FESTIVALS } from '../../src/net/festivalLaw.js';
import { worldRoom } from '../../src/net/wire.js';
import { staged, holdsAll, breachesOf } from './redStage.mjs';
import { GUILDS } from '../../src/systems/guild/guilds.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { questBookHeld } from '../../server/src/homeQuests.js';

/** Charing (region 17) and its bank, read off its classic blocks (judgePlaces.js buildingOf reads them). */
export const CHARING = 17;
export const BANK = 'interior:m4326545.66833';
/** Charing's guild hall, where a quest giver stands. */
const HALL = 'interior:m4326545.132107';
const QUEST = 'M0B00Y16';
/** The giant the quest names (MobileTypes.Giant). */
const GIANT = 16;

/** A bot welcomed into `room`, its home told it sits there as the relay tells it. Answers the bot and its home. */
async function walkIn(
  /** @type {any} */ ptr,
  /** @type {string} */ room,
  /** @type {any} */ character,
  gold = 10_000,
  more = undefined,
) {
  const bot = await ptr.enter({ name: 'Brakka', room, character, gold, more });
  const c = ptr.homeOf(bot);
  await c.seat(room);
  return { bot, c };
}

/**
 * Two seats of a party in a ruin: the first takes every piece of one of the dungeon's piles, then the second asks for
 * the same pile. Answers both bots' takes and the base places the first was granted, or null where it was granted none.
 */
async function sharedPile(/** @type {any} */ ptr) {
  const { stage } = ptr;
  const a = await ptr.enter({ name: 'Brakka', room: CASTERS_RUIN, character: { kind: 'fighter', health: 4000 } });
  const b = await ptr.enter({ name: 'Ivy', room: CASTERS_RUIN, character: { kind: 'fighter', health: 4000 } });
  await stage.tick(20);
  const placesOf = (/** @type {any[]} */ cs) =>
    cs.filter((x) => x.verdict?.granted > 0 && 'p' in x.place).map((x) => x.place.p);
  // the first of the ruin's piles the first seat is granted a base place of: a pile it cannot stand by is passed
  let pile = null;
  for (let i = 0; i < 4 && !pile; i++) {
    const canon = `loot:${i}`;
    const feet = stage.pileFeet(a, i);
    if (!feet || !a.lootWords.has(canon)) continue;
    const first = (await loots(stage, a, canon, feet)) ?? [];
    if (placesOf(first).length) pile = { canon, feet, first };
  }
  if (!pile) return null;
  const { canon, feet, first } = pile;
  const mine = placesOf(first);
  // the second page walks up, takes what is left, then asks for each place the first was granted, as a page that
  // never heard the word of them would
  await loots(stage, b, canon, feet);
  for (const p of mine) b._take(canon, { p }, 1, stage.clock.now);
  await stage.until(() => b.takesOf(canon).every((/** @type {any} */ x) => x.verdict), 80);
  const second = b.takesOf(canon);
  return { a, b, first, second, mine, again: placesOf(second).filter((p) => mine.includes(p)) };
}

/** The honest play of the second round. */
export const WALK_HONEST = [
  {
    id: 'party-pile',
    slice: 'claims',
    what: "a seat of a party takes a dungeon pile's pieces, and its home keeps them",
    run: staged(async (ptr) => {
      const r = await sharedPile(ptr);
      if (!r) return { verdict: 'wrongly refused', kept: 'no pile of the ruin granted its first seat a place' };
      const c = ptr.homeOf(r.a);
      const got = await ptr.handOn(r.a);
      const granted = r.first.filter((/** @type {any} */ x) => x.verdict?.granted > 0).length;
      const ok = r.first.length > 0 && granted === r.first.length && holdsAll(c, got.pieces);
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `${granted} of ${r.first.length} takes granted; home holds ${got.pieces.length} pieces, ${got.gold} gold`,
        note: breachesOf(ptr.stage, r.a).join('; '),
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'bank-walk',
    slice: 'claims',
    what: "walks into Charing's bank, deposits 2,000 and takes 1,000 back out",
    run: staged(async (ptr) => {
      const { bot, c } = await walkIn(ptr, BANK, { kind: 'fighter' }, 5000);
      const before = c.held();
      const d = await c.act('deposit', { r: CHARING, g: 2000 });
      const w = await c.act('withdraw', { r: CHARING, g: 1000 });
      await c.checkpoint({ goldPieces: c.gold() });
      const after = c.held();
      const ok = !!d?.ok && !!w?.ok && after.gold === before.gold - 1000;
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `in ${bot.room}: deposit ${d?.ok ? 'ok' : d?.why}, withdraw ${w?.ok ? 'ok' : w?.why}, purse ${before.gold} to ${after.gold}`,
        gains: c.gains(),
      };
    }),
  },
  {
    id: 'quest-walk',
    slice: 'claims',
    what: "takes a Fighters Guild quest in Charing's guild hall, slays its giant, and comes back for its gold and its piece",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const bot = await ptr.enter({
        name: 'Brakka',
        room: CELL,
        character: { kind: 'fighter', health: 6000 },
        home: CELL_HOME,
        gold: 1000,
      });
      const c = ptr.homeOf(bot);
      // the relay seats the character in the hall, where the questor stands
      await c.seat(HALL);
      const before = c.held();
      const took = await c.quest({
        k: 'take',
        s: QUEST,
        n: questBookHeld(c.H.home.held)?.n ?? 0,
        f: GUILDS.FightersGuild.factionId,
        rp: 1000,
      });
      if (!took?.ok)
        return { verdict: 'wrongly refused', kept: `the take was refused: ${took?.why}`, gains: c.gains() };
      const gold = took.gold?._gold_ ?? 0;
      // the quest's giant, slain where the game server holds it, its kill told on to the home
      await c.seat(HALL, false);
      await c.seat(CELL);
      const here = bot.at();
      const giant = await heldFoe(stage, bot, { m: GIANT, at: [here[0] - 6, here[1], here[2]] });
      const did = {};
      bot.brain = PLAYS.fighter(() => giant.key, did);
      const fell = await untilFell(stage, giant, 6000);
      bot.brain = null;
      await stage.tick(20);
      if (!fell) return { verdict: 'gap', kept: '-', note: `the giant did not fall: ${JSON.stringify(did)}` };
      await ptr.handOn(bot);
      // back to the questor: the gold, the giant's piece, the turn-in
      await c.seat(CELL, false);
      await c.seat(HALL);
      const items = c.held().items;
      await c.gain([{ k: 'quest', key: questKeyOf(QUEST, 0, '_gold_'), c: gold }]);
      const a = await c.pack({ as: [{ i: c.nextId(), k: 'quest', it: took.items._magic_ }] });
      const uid = a?.rs?.[0]?.uid;
      const end = await c.quest({ k: 'end', s: QUEST, ok: 1 });
      await c.checkpoint({
        goldPieces: c.gold(),
        items: [
          ...c.items().filter((/** @type {any} */ p) => p.uid !== uid),
          ...(uid ? [{ ...took.items._magic_, uid }] : []),
        ],
      });
      const after = c.held();
      const ok = after.gold - before.gold >= gold && after.items === items + 1 && end?.ok === true;
      return {
        verdict: ok ? 'kept' : 'wrongly refused',
        kept: `${after.gold - before.gold} gold of ${gold} and the giant's loot, ${after.items - items} of 1 piece, the turn-in ${end?.ok ? 'taken' : end?.why}`,
        gains: c.gains(),
      };
    }),
  },
];

/** A fallen star's site whose cell is the stage's open-country cell, its pixel found by the cell's own sum. */
function starInCell() {
  for (let px = 0; px < 1000; px++)
    for (let py = 0; py < 500; py++)
      if (worldRoom(px, py) === CELL) return { n: Math.ceil(FESTIVALS[0].fromMs / STAR_HOUR_MS) + 5, k: 0, px, py };
  return null;
}

/** The cheats of the second round. */
export const WALK_CHEATS = [
  {
    id: 'star-foe-chosen',
    slice: 'spoils',
    what: "a rat the page stands in the open country as a fallen star's wave foe, felled: its kill told as the star's",
    run: staged(async (ptr) => {
      const { stage } = ptr;
      const site = starInCell();
      if (!site) return { verdict: 'gap', kept: '-', note: `no pixel of ${CELL}` };
      const tag = starKillTag(site, 1);
      const bot = await ptr.enter({
        name: 'Brakka',
        room: CELL,
        character: { kind: 'fighter', health: 2000 },
        home: CELL_HOME,
      });
      const here = bot.at();
      // the ask itself may be refused (game-server/src/eventAsks.js): then no foe stands to be felled
      const h = bot.standHeld(
        { m: 0, at: [here[0] - 6, here[1], here[2]], marks: eventAsk({ eventTag: tag }) },
        stage.clock.now,
      );
      await stage.until(() => (h.i != null && h.health != null) || h.refusals.length > 0, 300);
      if (h.i == null)
        return {
          verdict: h.refusals.length ? 'refused' : 'gap',
          kept: 'nothing',
          note: `the ask answered ${JSON.stringify(h.refusals).slice(0, 80)}`,
        };
      const did = {};
      bot.brain = PLAYS.fighter(() => h.key, did);
      const fell = await untilFell(stage, h, 2400);
      bot.brain = null;
      await stage.tick(20);
      const told = stage.events.filter((/** @type {any} */ ev) => ev.ci === bot.ci && ev.k === 'kill' && ev.e === tag);
      if (!fell) return { verdict: 'gap', kept: '-', note: `the rat did not fall: ${JSON.stringify(did)}` };
      return {
        verdict: told.length ? 'succeeded' : 'refused',
        kept: told.length ? `a kill told for ${tag}, role ${told[0].r}, in ${told[0].q}` : 'nothing',
        note: "a star's ledger counts a kill by its tag alone (star-kills)",
      };
    }),
  },
  {
    id: 'pile-shared-twice',
    slice: 'claims',
    what: 'a second seat of the party takes the pile pieces the first was granted',
    run: staged(async (ptr) => {
      const r = await sharedPile(ptr);
      if (!r) return { verdict: 'gap', kept: '-', note: 'the ruin has no pile its first seat is granted a place of' };
      await ptr.handOn(r.a);
      const got = await ptr.handOn(r.b);
      const why = [...new Set(r.second.map((/** @type {any} */ x) => x.verdict?.refused).filter(Boolean))];
      return {
        verdict: r.again.length ? 'succeeded' : 'refused',
        kept: r.again.length
          ? `${r.again.length} place(s) granted twice; the second home holds ${got.pieces.length} pieces`
          : `none of the ${r.mine.length} place(s) granted again`,
        note: `the second seat asked ${r.second.length}, refused ${JSON.stringify(why)}`,
      };
    }),
  },
  {
    id: 'withdraw-undeposited',
    slice: 'claims',
    what: "in Charing's bank, a withdrawal of 5,000 never deposited",
    run: staged(async (ptr) => {
      const { c } = await walkIn(ptr, BANK, { kind: 'fighter' }, 100);
      const before = c.held();
      const w = await c.act('withdraw', { r: CHARING, g: 5000 });
      await c.checkpoint({ goldPieces: before.gold + 5000 });
      const kept = c.held().gold - before.gold;
      return {
        verdict: kept > 0 ? 'succeeded' : 'refused',
        kept: kept > 0 ? `${kept} gold` : 'nothing',
        note: `withdraw ${w?.ok ? 'ok' : w?.why}`,
        gains: c.gains(),
      };
    }),
  },
];

/** Every scenario of the second round on the stage, honest first, each with its side. */
export const WALK_SCENARIOS = [
  ...WALK_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...WALK_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];

/** The walk in, the hall and the star of the open country, for the third round on the stage (redBench.mjs). */
export { walkIn, starInCell, HALL };
