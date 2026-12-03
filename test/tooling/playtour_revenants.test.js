// The play tour under GS_DECLARED=refuse, for revenants the server once left to their page and now holds. An orc
// the server holds takes a revenant's name as it stands, as a foe that kills its player does: the page tells the
// server so, and the server's copy keeps its health, wears the name and goes down at no health for its page's
// kneel, as the page's own body does. A dungeon's warrior stood as a revenant at its rank's level is held with its
// terms and no level, unscaled, and goes down by the fighter's swings.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME, HOLD } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest, heldFoe, NAMES } from '../../tools/lib/playTour.mjs';
import { REVENANT_LEVEL_PER_RANK } from '../../src/systems/revenant/revenantSheet.js';
import { adaptMask } from '../../src/systems/revenant/revenantFeud.js';

const ORC = 7;
const WARRIOR = 144;
const told = (stage) => stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));

test('play tour: under GS_DECLARED=refuse a held orc that takes a revenant’s name as it stands is told so: the server’s copy keeps its health, goes down at no health with no body, and kneels on its page’s word', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 80;
  bot._say({ t: 'named', i: orc.i, rv: { id: 'rv-play', rk: 1, ad: adaptMask(['mailed']), nm: 1 } }, stage.clock.now);
  assert.ok(await stage.until(() => theirs.rev != null, 40), `the server took the name\n${story(stage, bot)}`);
  assert.deepEqual([theirs.entity.revenant.id, theirs.entity.revenant.learned, theirs.entity.maxHealth, theirs.entity.health], ['rv-play', ['mailed'], 80, 80]);
  bot.brain = (b, now) => b.swingAt(orc.key, now);
  assert.ok(await stage.until(() => theirs.rev.down > 0, 3000), `it went down\n${story(stage, bot)}`);
  bot.brain = null;
  const room = stage.foes(CELL);
  assert.deepEqual([theirs.dead, orc.dead, room.loot.boxes.has(`enc:${orc.i}`)], [false, false, false], 'down, not dead, and no body');
  bot._say({ t: 'fate', i: orc.i, k: 2 }, stage.clock.now);
  assert.ok(await stage.until(() => theirs.rev.knelt, 40), `it knelt\n${story(stage, bot)}`);
  bot._say({ t: 'gone', i: orc.i }, stage.clock.now);
  assert.ok(await stage.until(() => room.rest.get(orc.i) == null, 40), 'taken away');
  assert.equal(room.loot.boxes.has(`enc:${orc.i}`), false);
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a dungeon’s warrior stood as a revenant at its rank’s level is held with its terms and no level, unscaled, and goes down by the fighter’s swings', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: HOLD, character: { kind: 'fighter', level: 10, health: 2000 } });
  const here = bot.at();
  const rev = await heldFoe(stage, bot, { m: WARRIOR, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay', marks: { rv: { id: 'rv-hold', rk: 2 } } });
  const theirs = stage.serverFoe(HOLD, rev.key);
  assert.deepEqual([theirs.entity.level, theirs.rec.street.dungeon ?? null, theirs.entity.revStood?.id], [10 + 2 * REVENANT_LEVEL_PER_RANK, null, 'rv-hold'], `its rank's level, unscaled\n${story(stage, bot)}`);
  theirs.entity.maxHealth = theirs.entity.health = 80;
  bot.brain = (b, now) => b.swingAt(rev.key, now);
  assert.ok(await stage.until(() => theirs.rev.down > 0, 3000), `it went down\n${story(stage, bot)}`);
  bot.brain = null;
  assert.deepEqual([theirs.dead, theirs.by, stage.foes(HOLD).loot.boxes.has(`enc:${rev.i}`)], [false, stage.seat(bot), false]);
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});
