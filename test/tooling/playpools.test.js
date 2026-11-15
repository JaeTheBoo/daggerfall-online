// The server's count of a character's fatigue under GS_VITALS=all (game-server/src/poolDue.js, seatVitals.js
// exerted): a bot runs in a dungeon on the real wire to a real game server in this process (tools/lib/playStage.mjs),
// its body replayed by the server. One that pays the game's own band, as a page does, is never cut; one that runs and
// loses nothing is cut what the band owed, and shows the server's count.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, HOLD, CELL } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { VIT_DUE_MS } from '../../game-server/src/seatVitals.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);

/** A bot in the starting dungeon under GS_VITALS=all, holding its run key toward a point far ahead for `s` seconds:
 *  hale enough that its foes do not end the run. */
async function ran(t, { band, s = 40 }) {
  const stage = await openStage({ arena2: ARENA2, files, vitals: 'all' });
  t.after(() => stage.close());
  await stage.enter({ name: 'Ward', room: CELL });
  const bot = await stage.enter({ name: band ? 'Pace' : 'Dash', room: HOLD, character: { level: 10, health: 50_000 } });
  await stage.tick(20);
  assert.ok(await stage.until(() => stage.seat(bot)?.vitals?.f.heard === true, 40), 'the dungeon counts its fatigue');
  const before = bot.entity.fatigue;
  bot.band = band;
  bot.bandS = 2.3;
  const at = bot.at();
  bot.goal = [at[0] + 400, at[1], at[2] + 400];
  bot.run = true;
  await stage.tick(Math.round((s * 1000) / SIM_TICK_MS));
  bot.goal = null;
  await stage.tick(Math.round((VIT_DUE_MS + 2000) / SIM_TICK_MS));
  const cuts = bot.cuts.filter((c) => c.cf > 0);
  return { stage, bot, before, cuts, L: stage.seat(bot).vitals };
}

test('play pools: a bot that runs and pays the game\u2019s own fatigue band is never cut, and the server counts what it shows', { skip, timeout: 180_000 }, async (t) => {
  const { bot, before, cuts, L } = await ran(t, { band: true });
  assert.ok(bot.entity.fatigue < before - 300, `it ran and tired: ${before} to ${bot.entity.fatigue}`);
  assert.deepEqual(cuts, [], 'nothing was cut');
  assert.ok(Math.abs(L.f.v - bot.entity.fatigue) < 1, `the server counts ${L.f.v}, the page shows ${bot.entity.fatigue}`);
  assert.ok(!(L.f.dues ?? []).length, 'and nothing is owed');
});

test('play pools: a bot that runs and loses no fatigue is cut what the band owed past its credit, and shows the server\u2019s count', { skip, timeout: 180_000 }, async (t) => {
  // ten minutes: the band owes more than the bank and its refill hold
  const { bot, before, cuts, L } = await ran(t, { band: false, s: 600 });
  assert.equal(L.deaths, 0, 'it ran the whole while');
  assert.ok(cuts.length > 0, `its fatigue was cut: ${JSON.stringify({ v: L.f.v, max: L.f.max, credit: L.f.credit, unpaid: L.f.unpaid, alive: bot.alive, open: bot.open, deaths: L.deaths, hp: L.hp, room: bot.room })}`);
  assert.ok(bot.entity.fatigue < before, `and it shows less than it claimed: ${before} to ${bot.entity.fatigue}`);
  assert.ok(Math.abs(L.f.v - bot.entity.fatigue) < 1, `the server's ${L.f.v} and the page's ${bot.entity.fatigue}`);
});
