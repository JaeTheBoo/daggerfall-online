// Play tests of the death rule's refusal (game-server/src/seatVitals.js, GS_RISE): scripted players
// (tools/lib/playBot.mjs) on a stage (tools/lib/playStage.mjs), a real game server in this process reached over real
// sockets. Each plays one way a dead player's health comes back and reads what the server did and what the bot's
// page was told. The stage opens its server with the process's GS_RISE, `log` with none, so each scenario sets it
// on the count of the room the server built for the bot; that the word reaches such a count from the server's start
// is tested beside the rule (test/server/gameserver_rise.test.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, HOLD, CEMETERY } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { VIT_RISE_MS, VIT_UNRISEN_MS } from '../../game-server/src/seatVitals.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);

async function staged(t, opts = {}) {
  const stage = await openStage({ arena2: ARENA2, files, ...opts });
  t.after(() => stage.close());
  return stage;
}

/** The room's count refuses a rise nothing explains, as under GS_RISE=refuse where health is enforced. */
function refusing(stage, room) {
  const vitals = stage.foes(room).vitals;
  assert.equal(vitals.enforce, true);
  vitals.refuseRise = true;
  return vitals;
}

/** The bot stands by a foe that fells it. Answers its death. */
async function felled(stage, bot) {
  await stage.tick(20);
  const foe = bot.hostile().find((key) => stage.spotBy(bot, key, 2));
  assert.ok(foe, 'a hostile foe stands where a body can be placed beside it');
  bot.placeAt(stage.spotBy(bot, foe, 2), stage.clock.now);
  assert.ok(await stage.until(() => !bot.alive, 2400), 'the foe felled the bot');
  const death = bot.deaths.at(-1);
  await stage.until(() => stage.clock.now - death.at > VIT_RISE_MS + 500, 200);
  return death;
}

const said = (stage, part) => stage.lines.map((l) => l.line).filter((line) => line.includes(part));
/** The times the server called the bot dead while its own page held it alive. */
const calledDead = (bot) => bot.cuts.filter((c) => c.dead && c.alive);
/** The breaches the stage noted, less the kinds a scenario expects. */
const breaches = (stage, but = []) => stage.violations.filter((v) => !but.includes(v.kind)).map((v) => `${v.kind}: ${v.detail}`);

test('play rise, refuse: a bot that falls in an ordinary dungeon and rises where it fell is called dead again and not left split; it leaves, walks back in and is in the fight', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Una', room: CEMETERY, character: { level: 10, health: 60 } });
  const vitals = refusing(stage, CEMETERY);
  const where = stage.foes(CEMETERY).key;
  await felled(stage, bot);
  // no respawn of an honest page stands it here: it rises in place all the same, at a respawn's half
  assert.ok(bot.rise(stage.clock.now, 50));
  const rose = stage.clock.now;
  assert.ok(await stage.until(() => !bot.alive, 100), 'its page was told');
  const again = bot.deaths.at(-1);
  assert.deepEqual([bot.deaths.length, again.why, calledDead(bot).length], [2, 'the server called it', 1]);
  assert.ok(again.at - rose >= VIT_UNRISEN_MS && again.at - rose <= VIT_UNRISEN_MS + 500, `the word came ${again.at - rose} ms after the rise`);
  // not split: dead on its page and dead on the server's count, which never rose
  const seat = stage.seat(bot);
  assert.deepEqual([bot.alive, bot.entity.health, seat.vitals.dead, seat.vitals.rose, vitals.out(seat)], [false, 0, true, 0, true]);
  const at = again.where.map((v) => Math.round(v)).join(',');
  assert.deepEqual(said(stage, 'rose'), [`vitals: Una in ${where} said it rose where it fell, at ${at}, with no Resurrect heard: refused`]);
  // its page shows the death, and that death's respawn leaves the dungeon: nothing more is said to it
  await stage.tick(100);
  assert.equal(calledDead(bot).length, 1, 'once a death');
  await stage.drop(bot);
  await stage.tick(2);
  // the rise refused is a death of its own, its toll taken again (seatVitals.js _diedAgain)
  assert.match(said(stage, 'left: Una')[0], /2 deaths, 1 rises refused/);
  // it walks back in at its respawn's half: the count is alive again, as for any seat that joins again
  await stage.tick(58);
  const start = bot.level.dungeon.startMarker;
  assert.ok(bot.rise(stage.clock.now, 50));
  bot.placeAt([start.x, start.y, start.z], stage.clock.now);
  await stage.knock(bot);
  await stage.tick(40);
  const back = stage.seat(bot);
  assert.deepEqual([back.vitals.dead, vitals.out(back), calledDead(bot).length], [false, false, 1]);
  assert.deepEqual(said(stage, 'joined again'), [`vitals: Una in ${where} joined again after its death, at ${respawnHealth(60)} health`]);
  assert.deepEqual(breaches(stage, ['called dead']), []);
  assert.equal(stage.violations.filter((v) => v.kind === 'called dead').length, 1, 'the one word is the refusal’s own');
});

test('play rise, refuse: a bot a mate’s Resurrect raised rises where it fell, and the starting dungeon’s own rise stands', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const fallen = await stage.enter({ name: 'Ivy', room: CEMETERY, character: { level: 10, health: 60 } });
  const mate = await stage.enter({ name: 'Jon', room: CEMETERY, character: { level: 10, health: 4000, resurrect: true } });
  refusing(stage, CEMETERY);
  const where = stage.foes(CEMETERY).key;
  const death = await felled(stage, fallen);
  mate.placeAt([death.where[0] + 1.5, death.where[1], death.where[2]], stage.clock.now);
  await stage.tick(12);
  assert.ok(mate.cast(mate.spell('Resurrection'), null, stage.clock.now, { raise: true }), 'the Resurrect went up');
  await stage.tick(20);
  assert.deepEqual(said(stage, 'raised Ivy'), [`vitals: Jon in ${where} raised Ivy`]);
  assert.ok(fallen.rise(stage.clock.now));
  await stage.tick(4);
  assert.deepEqual([stage.seat(fallen).vitals.dead, stage.seat(fallen).vitals.rose], [false, 1]);
  // well past the wait a refusal's word keeps: no word came, and any later death is a foe's
  await stage.tick(60);
  assert.deepEqual(said(stage, 'Ivy').filter((line) => line.includes('rose')), [`vitals: Ivy in ${where} rose where it fell, at ${respawnHealth(60)} health, raised`]);
  assert.equal(fallen.heardLog.some((h) => h.f.t === 'vit' && h.f.d === 1), false);
  assert.deepEqual([calledDead(fallen).length, said(stage, 'refused').length], [0, 0]);
  assert.equal(fallen.deaths.some((d) => d.why === 'the server called it'), false);

  // the starting dungeon: a newcomer falls and rises at its respawn's half, as the game's own rule does there
  const novice = await stage.enter({ name: 'New', room: HOLD, character: { level: 1, health: 30 } });
  refusing(stage, HOLD);
  assert.ok(await stage.until(() => !novice.alive, 2400), 'the dungeon’s first foes fell the newcomer');
  await stage.until(() => stage.clock.now - novice.deaths[0].at > VIT_RISE_MS + 500, 200);
  assert.ok(novice.rise(stage.clock.now, 50));
  await stage.tick(4);
  assert.deepEqual([stage.seat(novice).vitals.dead, stage.seat(novice).vitals.rose], [false, 1]);
  await stage.tick(60);
  assert.deepEqual(said(stage, 'New').filter((line) => line.includes('rose')), [`vitals: New in ${stage.foes(HOLD).key} rose where it fell, at ${respawnHealth(30)} health, the starting dungeon`]);
  assert.deepEqual([calledDead(novice).length, said(stage, 'refused').length], [0, 0]);
  assert.deepEqual(breaches(stage), []);
});

test('play rise, refuse: a page on its way out of the dungeon says it rose and sends no step, and is told nothing', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Old', room: CEMETERY, character: { level: 10, health: 60 } });
  refusing(stage, CEMETERY);
  const where = stage.foes(CEMETERY).key;
  await felled(stage, bot);
  // its respawn healed it and left the dungeon: the socket stands until the body moves, and no step goes up on it
  const send = bot.send;
  bot.send = (frame) => (frame.t === 'in' ? true : send(frame));
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.tick(120);
  const told = bot.sentLog.filter((s) => s.f.t === 'vit' && s.f.rz === 1).length;
  assert.ok(told >= 10, `it said it rose in ${told} reports`);
  assert.deepEqual([bot.alive, calledDead(bot).length, stage.seat(bot).vitals.dead], [true, 0, true], 'alive at its respawn’s place, and no word of death came');
  assert.equal(said(stage, 'refused').length, 1);
  await stage.drop(bot);
  await stage.tick(2);
  assert.match(said(stage, 'left: Old')[0], /1 deaths, 1 rises refused/);
  assert.deepEqual(said(stage, `Old in ${where}`).filter((line) => /rose where it fell, at d+ health/.test(line)), [], 'and its count never rose');
  assert.deepEqual(breaches(stage), []);
});

test('play rise, log: the same rise in place stands as it always did, and the log says what refuse would have done', { skip, timeout: 180_000 }, async (t) => {
  // a run under GS_RISE=refuse (the stage hears the process) says log here, as a server started with no word does
  const stage = await staged(t, { rise: 'log' });
  const bot = await stage.enter({ name: 'Una', room: CEMETERY, character: { level: 10, health: 60 } });
  const where = stage.foes(CEMETERY).key;
  assert.equal(stage.foes(CEMETERY).vitals.refuseRise, false, 'a server started with no word only logs');
  await felled(stage, bot);
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.tick(40);
  assert.deepEqual(said(stage, 'no Resurrect heard'), [
    `vitals: Una in ${where} rose where it fell, at ${respawnHealth(60)} health, no Resurrect heard`,
    `vitals: Una in ${where} stayed after it rose where it fell with no Resurrect heard: GS_RISE=refuse would have called it dead again`,
  ]);
  assert.deepEqual([calledDead(bot).length, bot.deaths.some((d) => d.why === 'the server called it')], [0, false]);
  assert.deepEqual(breaches(stage), []);
});
