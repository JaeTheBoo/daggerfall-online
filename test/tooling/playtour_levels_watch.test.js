// The play tour, the city watch's talk as the server counts it: a bot on a real game server in this process
// (tools/lib/playStage.mjs). A plain watchman is a foe the server holds (scenes/cityGuards.js asks for him in the
// watch's half of the numbers), so his first meeting with the player is the server's roll, as a held orc's is
// (game-server/src/seatDeeds.js heldTongue): the page tells the meeting, the server rolls the watchman's tongue,
// Etiquette, on the record's own skill, calms him and counts the uses. The same meeting told again, and one with a
// watchman far out of his sight, are no roll and count nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, heldFoe } from '../../tools/lib/playTour.mjs';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { LED_NUMBERS } from '../../src/systems/ledDoor.js';
import { KNIGHT_CITY_WATCH } from '../../src/characters/mobile/mobileTypes.js';

/** What the server counted of skill `i` for the bot: every use it sent the bot's home. */
const counted = (stage, bot, i) => stage.events.filter((ev) => ev.ci === bot.ci && ev.k === 'use').reduce((n, ev) => n + (ev.u?.[i] ?? 0), 0);
/** The server's answers to the bot's meetings, by the bot's number for each. */
const tongues = (bot) => new Map(bot.heardLog.map((h) => h.f).filter((f) => f?.t === 'deed' && f.k === 'tg').map((f) => [f.q, f]));

test("play tour, levels: a held watchman's first meeting is the server's Etiquette roll and count; told twice or from far off, it is none", { skip, timeout: 300_000 }, async (t) => {
  const stage = await staged(t, {});
  t.after(() => holdAllSkills(false));
  const bot = await stage.enter({ name: 'Ysolde', room: CELL, character: { level: 10, skill: 60, health: 2000 } });
  await stage.tick(20);
  const here = bot.at();
  // the watch's own numbers, as its pool names each watchman (ledDoor.js ledWatchNumberOf)
  bot.heldSeq = LED_NUMBERS;
  const near = await heldFoe(stage, bot, { m: KNIGHT_CITY_WATCH, at: [here[0] + 6, here[1], here[2]], leads: 'stay' });
  const far = await heldFoe(stage, bot, { m: KNIGHT_CITY_WATCH, at: [here[0] + 240, here[1], here[2]], leads: 'stay' });
  assert.ok(near.n > LED_NUMBERS && far.n > LED_NUMBERS, 'both asked as watchmen');
  // a courteous player sheathes the blade before a word with the watch
  bot.sheathed = true;
  await stage.tick(10);
  const before = counted(stage, bot, SKILLS.Etiquette);
  // the room's next roll is low: a watchman a courteous player can stand down is stood down
  const foes = stage.foes(bot.room);
  const rolls = foes.rolls;
  foes.rolls = () => 0;
  const send = (/** @type {object} */ f) => bot.send({ t: 'deed', ...f });
  try {
    send({ k: 'tg', q: 1, i: near.i, xs: 1 });
    // the cheat's: the same meeting again, and a watchman too far off to have seen the player
    send({ k: 'tg', q: 2, i: near.i, xs: 1 });
    send({ k: 'tg', q: 3, i: far.i, xs: 1 });
    await stage.tick(80);
  } finally {
    foes.rolls = rolls;
  }
  const said = tongues(bot);
  t.diagnostic(`meetings: ${JSON.stringify([...said.values()])}`);
  const first = said.get(1);
  assert.ok(first && first.ok === 1 && first.s === SKILLS.Etiquette && first.no === undefined, `the server rolled the watchman's Etiquette\n${story(stage, bot)}`);
  assert.equal(stage.serverFoe(bot.room, near.key)?.ai.isHostile, false, 'and stood its watchman down');
  assert.equal(said.get(2)?.no, 1, 'a watchman met before is no roll');
  assert.equal(said.get(3)?.no, 1, 'a watchman out of his sight is no roll');
  assert.equal(counted(stage, bot, SKILLS.Etiquette) - before, 3, 'three uses for a watchman talked down, as DFU tallies it, and none for the cheat');
});
