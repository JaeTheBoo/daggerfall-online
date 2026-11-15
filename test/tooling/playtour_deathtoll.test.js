// The play tour, a death's toll: a bot plays its deaths against a real game server in one process
// (tools/lib/playStage.mjs), and what the server told the bot's home goes into a real home on the real vault
// (test/homeHarness.mjs), as the relay's door hands it on. Each death the server called takes a tenth of the purse the
// home holds, a second death a tenth of what is left, and a rise the server refuses is a fresh death that pays again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOLD, CEMETERY } from '../../tools/lib/playStage.mjs';
import { VIT_RISE_MS, VIT_UNRISEN_MS } from '../../game-server/src/seatVitals.js';
import { staged, skip, story, NAMES } from '../../tools/lib/playTour.mjs';
import { standHome } from '../homeHarness.mjs';

const P = '8899aabbccddeeff';

/** The deaths and raises the server told the bot's home, handed to a real home in their order. */
async function intoHome(stage, bot, claims = 'log') {
  const A = await standHome(claims);
  const told = stage.events.filter((ev) => ev.ci === bot.ci && (ev.k === 'death' || ev.k === 'raised'));
  await A.home._events(P, told.map((ev, i) => ({ s: i + 1, ci: A.a.character, k: ev.k })));
  const tolls = A.ws.all('own').filter((f) => f.dl !== undefined || f.dr !== undefined).map((f) => (f.dl !== undefined ? -f.dl : f.dr));
  return { told: told.map((ev) => ev.k), tolls, gold: A.home._goldHeld(A.home.held) };
}

test('play tour: a newcomer who falls in the starting dungeon, rises and falls again pays the toll twice, each a tenth of what its purse held', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: NAMES.ranger, room: HOLD, character: { kind: 'ranger', level: 1, health: 30 } });
  bot.brain = (b) => (b.goal = b.feetOf(b.hostile()[0] ?? '') ?? null);
  assert.ok(await stage.until(() => !bot.alive, 3000), `the newcomer fell\n${story(stage, bot)}`);
  bot.brain = null;
  bot.goal = null;
  // the starting dungeon's own respawn: the page rises in it once the death is old enough
  await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 100);
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.tick(8);
  assert.equal(stage.seat(bot).vitals.dead, false, 'the server takes the rise');
  bot.brain = (b) => (b.goal = b.feetOf(b.hostile()[0] ?? '') ?? null);
  assert.ok(await stage.until(() => bot.deaths.length >= 2, 3000), `it fell again\n${story(stage, bot)}`);
  bot.brain = null;
  await stage.tick(10);
  const { told, tolls, gold } = await intoHome(stage, bot);
  assert.deepEqual(told, ['death', 'death'], 'the server told each death once');
  assert.deepEqual([tolls, gold], [[-10, -9], 81], 'each paid, the second on what the first left');
});

test('play tour: under GS_RISE=refuse a rise in place in an ordinary dungeon is refused, and the death the server calls again pays again', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { rise: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CEMETERY, character: { kind: 'fighter', level: 1 } });
  await stage.tick(10);
  // two falls the page counts itself, the first from full leaving 1 as the page's door does: the next report says it
  bot._hurt(bot.entity.health * 10, stage.clock.now, 'a fall');
  bot._hurt(bot.entity.health * 10, stage.clock.now, 'a fall');
  await stage.tick(10);
  assert.equal(stage.seat(bot).vitals.dead, true, `the server counts the death\n${story(stage, bot)}`);
  await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 100);
  // a page that rises where it fell, with no Resurrect: refused, and once it stays it is called dead again
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.until(() => bot.deaths.length >= 2, Math.ceil(VIT_UNRISEN_MS / 50) + 200);
  await stage.tick(10);
  assert.equal(bot.deaths.length, 2, `its page showed the second death\n${story(stage, bot)}`);
  const { told, tolls, gold } = await intoHome(stage, bot, 'on');
  assert.deepEqual(told, ['death', 'death'], 'the refused rise is a death of its own');
  assert.deepEqual([tolls, gold], [[-10, -9], 81]);
});
