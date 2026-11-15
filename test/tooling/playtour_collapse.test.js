// The collapse from exhaustion where the game server counts the pools (GS_VITALS=all; game-server/src/seatVitals.js
// collapsed): a bot on the real wire to a real game server in this process (tools/lib/playStage.mjs) runs its fatigue
// down with the game's own band, collapses as the page's rest arm does, and the server credits the hour's rest and
// counts its Medical, so under `skills:server` the hour's use is the server's. A page that says it collapsed with
// fatigue left, or twice in one exhaustion, is given nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, SHOP } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { VIT_DUE_MS } from '../../game-server/src/seatVitals.js';
import { sendUses } from '../../game-server/src/seatEvents.js';
import { SKILLS } from '../../src/systems/skills.js';
import { readGsVit } from '../../src/net/gsWire.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const MEDICAL = String(SKILLS.Medical);

/** A bot in a shop under GS_VITALS=all, its fatigue at `f` as it joins: no foe of the server's stands near. */
async function tired(t, f) {
  const stage = await openStage({ arena2: ARENA2, files, vitals: 'all' });
  t.after(() => stage.close());
  const bot = await stage.enter({ name: 'Weary', room: SHOP, character: { level: 10, health: 300 } });
  bot.entity.fatigue = f;
  await stage.tick(20);
  assert.ok(await stage.until(() => stage.seat(bot)?.vitals?.f.heard === true, 40), 'the building counts its fatigue');
  const medical = () => {
    sendUses(stage.seat(bot), Infinity, true);
    return stage.events.filter((e) => e.k === 'use').reduce((n, e) => n + (e.u?.[MEDICAL] ?? 0), 0);
  };
  return { stage, bot, L: () => stage.seat(bot).vitals, medical };
}
const settleTicks = (/** @type {any} */ stage) => stage.tick(Math.round((VIT_DUE_MS + 2000) / SIM_TICK_MS));

test('the wire: a report says a collapse as `x` 1, and nothing else', () => {
  const base = { n: 1, w: 0, h: 10, hm: 10 };
  assert.equal(readGsVit({ ...base, x: 1 })?.x, true);
  assert.equal(readGsVit(base)?.x, undefined);
  assert.equal(readGsVit({ ...base, x: 2 }), null);
});

test('honest: a bot that runs its fatigue to none and collapses is credited the hour and counted a Medical use; its hour is never cut', { skip, timeout: 180_000 }, async (t) => {
  const { stage, bot, L, medical } = await tired(t, 40);
  bot.band = true;
  const at = bot.at();
  bot.goal = [at[0] + 3, at[1], at[2] + 3];
  bot.run = true;
  assert.ok(await stage.until(() => bot.entity.fatigue <= 0, 4000), `it ran itself out: ${bot.entity.fatigue}`);
  bot.goal = null;
  bot.band = false;
  await stage.tick(5);
  const before = { h: bot.entity.health, f: bot.entity.fatigue };
  assert.ok(bot.collapse(stage.clock.now));
  await stage.tick(5);
  await settleTicks(stage);
  assert.equal(medical(), 1, 'the collapse counts one Medical use');
  assert.ok(bot.entity.fatigue > before.f, `the hour raised its fatigue: ${before.f} to ${bot.entity.fatigue}`);
  assert.equal(bot.cuts.filter((c) => c.cf > 0).length, 0, "the hour's fatigue was not cut");
  assert.ok(Math.abs(L().f.v - bot.entity.fatigue) < 1, `the server counts ${L().f.v}, the page shows ${bot.entity.fatigue}`);
});

test('cheats: a collapse said with fatigue left gives nothing; a second collapse before fatigue rises gives nothing', { skip, timeout: 180_000 }, async (t) => {
  const { stage, bot, L, medical } = await tired(t, 400);
  // a page that says it collapsed and raises the hour, fatigue standing at 400
  assert.ok(bot.collapse(stage.clock.now));
  await stage.tick(5);
  await settleTicks(stage);
  assert.equal(medical(), 0, 'no Medical for a collapse the count did not see');
  assert.notEqual(L().f.out, true, 'the server holds no collapse');
  // fatigue to none, said twice at once: one hour, one use
  const two = await tired(t, 0);
  two.bot.outOwed = true;
  two.bot._report(two.stage.clock.now + 1);
  two.bot.outOwed = true;
  two.bot._report(two.stage.clock.now + 2);
  await two.stage.tick(5);
  assert.equal(two.medical(), 1, 'once an exhaustion');
  assert.equal(two.L().f.out, true);
});
