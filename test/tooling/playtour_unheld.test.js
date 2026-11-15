// The play tour under GS_DECLARED=refuse, for foes the server once left to their page and now holds. A plain foe
// that carries a boss trait, as a hold's captain does where no elite stands, is stood by the server wearing it, and
// a fighter's swings on it are the server's rolls: no number is told, so nothing is refused, and it falls.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, NAMES } from '../../tools/lib/playTour.mjs';

const ORC = 7;
const told = (stage) => stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));

test('play tour: under GS_DECLARED=refuse a plain orc with a boss trait is held wearing it, and falls to a fighter’s swings by the server’s rolls', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  // the mask of 'flameproof', the second trait: no elite's mark beside it
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay', marks: { bt: 2 } });
  const theirs = stage.serverFoe(CELL, orc.key);
  assert.deepEqual(theirs.entity.bossTraits, ['flameproof'], 'the server’s copy wears its trait');
  assert.notEqual(theirs.entity.eliteFoe, true);
  theirs.entity.maxHealth = theirs.entity.health = 80;
  bot.brain = (b, now) => b.swingAt(orc.key, now);
  assert.ok(await untilFell(stage, orc, 3000), `the orc fell\n${story(stage, bot)}`);
  assert.equal(theirs.by, stage.seat(bot));
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});
