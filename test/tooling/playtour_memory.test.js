// The play tour, a restart: a fighter (tools/lib/playKinds.mjs) fights in Privateer's Hold on a real game server in
// this process (tools/lib/playStage.mjs) and empties a pile; the server stops, as a deploy stops it, and a new one
// starts on the same state folder (game-server/src/roomMemory.js). The fighter joins again: the foes it felled lie
// dead, the pile is empty and grants nothing, and the dungeon resets at its own time, not before. In the open
// country the foe it wounded stands again at its wounds, and the body it felled lies with its list
// (game-server/src/carryMemory.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openStage, HOLD, CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { ARENA2, skip, story, honest, recallTo, loots, NAMES, heldFoe, untilFell, lootsHeld, claimLine } from '../../tools/lib/playTour.mjs';

const ORC = 7;

test('play tour: a fighter fells foes in the starting dungeon and empties a pile, the game server restarts, and the dead stay dead and the pile empty until the dungeon resets at its own time', { skip, timeout: 300_000 }, async (t) => {
  const files = loadGameFiles(ARENA2);
  const memory = mkdtempSync(join(tmpdir(), 'playtour-memory-'));
  t.after(() => rmSync(memory, { recursive: true, force: true }));
  const stage = await openStage({ arena2: ARENA2, files, memory });
  let closed = false;
  t.after(() => (closed ? undefined : stage.close()));
  const bot = await stage.enter({ name: NAMES.fighter, room: HOLD, character: { kind: 'fighter' } });
  const did = {};
  let idle = 0;
  let recalls = 0;
  const plays = PLAYS.fighter(null, did);
  bot.brain = (b, now) => {
    idle = b.hostile((key) => b.sees(key)).length ? 0 : idle + 1;
    plays(b, now);
  };
  const fell = () => [...bot.foes.values()].filter((f) => !f.xs && f.d).length;
  for (let k = 0; k < 2400 && bot.alive && fell() < 2; k++) {
    await stage.tick();
    if (idle >= 40 && recalls < 8) {
      const next = bot.hostile().find((key) => stage.spotBy(bot, key, 2));
      if (next && recallTo(stage, bot, next, 2)) recalls++;
      idle = 0;
    }
  }
  bot.brain = null;
  bot.goal = null;
  await stage.tick(40);
  assert.ok(bot.alive && fell() >= 2, `the fighter felled two foes\n${story(stage, bot)}`);
  const pile = stage.pileFeet(bot, 0);
  assert.ok(pile && bot.lootWords.has('loot:0'), 'the first pile is told (guard)');
  await stage.until(() => stage.clock.now - (bot.places?.at ?? 0) > 16_000, 340);
  const claims = await loots(stage, bot, 'loot:0', pile);
  assert.ok(claims?.length && claims.every((c) => c.verdict?.granted > 0), `the pile was emptied\n${story(stage, bot)}`);
  await stage.tick(4);
  honest(t, stage);
  const room = stage.foes(HOLD);
  const dead = room.foes.filter((f) => f.dead).map((f) => f.i);
  const word = bot.lootWords.get('loot:0');
  const taken = claims.map((c) => c.place.p).sort();
  // the deploy's stop: the sockets close and the server ends
  await stage.close();
  closed = true;

  const again = await openStage({ arena2: ARENA2, files, memory, startAt: stage.clock.now + 5000 });
  t.after(() => again.close());
  assert.ok(again.lines.some((l) => l.line === `room memory: 1 rooms kept from the last run, in ${memory}`), again.lines.map((l) => l.line).join('\n'));
  const back = await again.enter({ name: NAMES.fighter, room: HOLD, character: { kind: 'fighter' } });
  assert.equal(back.ci, bot.ci, 'the same character (guard)');
  await again.tick(20);
  const there = again.foes(HOLD);
  assert.deepEqual(there.foes.filter((f) => f.dead).map((f) => f.i), dead, 'the foes it felled lie dead, and only they');
  assert.deepEqual(dead.filter((i) => ![...back.foes.values()].find((f) => !f.xs && f.i === i)?.d), [], 'and its page is told they are dead');
  const now = back.lootWords.get('loot:0');
  assert.deepEqual([now?.g, [...(now?.x ?? [])].sort()], [word.g, taken], 'the pile is the same pile, its places taken');
  // a page that asks for a taken place again, as a cheat's would, is granted nothing
  back._take('loot:0', { p: taken[0] }, 1, again.clock.now);
  await again.until(() => back.takesOf('loot:0').every((c) => c.verdict), 80);
  assert.deepEqual(back.takesOf('loot:0').map((c) => c.verdict?.granted), [0], 'a taken place is not given twice');
  assert.equal(again.grants.length, 0, 'nothing granted');

  // the dungeon resets on its own clock: each foe at its death and the pile at its take, plus the respawn time
  const due = there.foes.filter((f) => f.dead).map((f) => f.killedMs + there.respawnMs);
  // the take's stamp is on the room's wall clock, the stage's own clock this far ahead
  const pileDue = there.loot.boxes.get('loot:0').takenAt - (there.loot.clock() - again.clock.now) + there.respawnMs;
  await again.drop(back);
  again.clock.now = Math.min(...due, pileDue) - 5000;
  await again.knock(back, HOLD);
  await again.tick(40);
  assert.deepEqual(again.foes(HOLD).foes.filter((f) => f.dead).map((f) => f.i), dead, 'not before its time');
  assert.equal(back.lootWords.get('loot:0')?.g, word.g, 'nor the pile');
  await again.drop(back);
  again.clock.now = Math.max(...due, pileDue) + 1000;
  await again.knock(back, HOLD);
  await again.tick(80);
  assert.deepEqual(dead.filter((i) => again.foes(HOLD).foes[i].dead), [], 'at its time every foe it felled stands again');
  assert.notEqual(back.lootWords.get('loot:0')?.g, word.g, 'and the pile is minted again');
});

test('play tour: a fighter wounds a held foe in the open country and the game server restarts: the foe stands again at its wounds; it falls, the server restarts again, and its body lies with its list', { skip, timeout: 300_000 }, async (t) => {
  const files = loadGameFiles(ARENA2);
  const memory = mkdtempSync(join(tmpdir(), 'playtour-carries-'));
  t.after(() => rmSync(memory, { recursive: true, force: true }));
  let stage = await openStage({ arena2: ARENA2, files, memory });
  const open = new Set([stage]);
  t.after(() => Promise.all([...open].map((s) => s.close())));
  /** The deploy's stop, and a new server on the same folder: the page stayed open, and joins it. */
  const restart = async () => {
    await stage.close();
    open.delete(stage);
    const again = await openStage({ arena2: ARENA2, files, memory, startAt: stage.clock.now + 5000 });
    open.add(again);
    assert.ok(again.lines.some((l) => l.line === `carry memory: 1 characters' carries kept from the last run, in ${memory}`), again.lines.map((l) => l.line).join('\n'));
    await again.adopt(bot, stage);
    stage = again;
  };
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 1500 }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 6, here[1], here[2]] });
  stage.serverFoe(CELL, orc.key).entity.maxHealth = stage.serverFoe(CELL, orc.key).entity.health = 1200;
  const did = {};
  bot.brain = PLAYS.fighter(() => orc.key, did, { ward: false, closes: true });
  assert.ok(await stage.until(() => stage.serverFoe(CELL, orc.key).entity.health < 1200, 800), `the fighter wounded the orc\n${story(stage, bot)}`);
  bot.brain = null;
  bot.goal = null;
  await stage.tick(4);
  const wounded = stage.serverFoe(CELL, orc.key).entity.health;
  await restart();
  assert.ok(await stage.until(() => orc.i != null && orc.health != null, 200), `the orc is held again after the restart\n${story(stage, bot)}`);
  const again = stage.serverFoe(CELL, orc.key);
  assert.deepEqual([again.entity.health, again.entity.maxHealth, stage.foes(CELL).rest.size], [wounded, 1200, 1], 'the foe kept its wounds, and the room holds the one foe');

  // it falls, and the server restarts with its body unlooted
  bot.brain = PLAYS.fighter(() => orc.key, did, { ward: false, closes: true });
  again.entity.health = Math.min(again.entity.health, 60);
  assert.ok(await untilFell(stage, orc, 1200), `the orc fell: ${JSON.stringify(did)}\n${story(stage, bot)}`);
  bot.brain = null;
  bot.goal = null;
  await stage.tick(20);
  const pieces = orc.pieces;
  assert.ok(pieces > 0, 'the body holds a piece (guard)');
  const list = JSON.stringify(bot.lootLists.get(`enc:${orc.i}`)?.pieces ?? null);
  await restart();
  assert.ok(await stage.until(() => orc.i != null && orc.pieces != null, 200), `the body lies here again after the restart\n${story(stage, bot)}`);
  assert.deepEqual([orc.pieces, JSON.stringify(bot.lootLists.get(`enc:${orc.i}`)?.pieces ?? null)], [pieces, list], 'the body kept its list');
  const rest = await lootsHeld(stage, bot, orc);
  assert.ok(rest?.length, 'the bot took from the body');
  assert.deepEqual(rest.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece on it was granted\n${story(stage, bot)}`);
  await stage.tick(10);
  honest(t, stage);
});
