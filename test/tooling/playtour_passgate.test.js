// The play tour, the relay's pass as the door into a room's fight (game-server/src/seatPassGate.js), on a real game
// server in this process that holds the relay's key (tools/lib/playStage.mjs). A fighter whose hello shows no pass
// is welcomed and sees the dungeon's foes, but its blades land on none, it takes from no body and earns no use: a
// page the relay never let into the room plays nothing there that the server signs. Once its page sends the pass in
// an `id` frame, as a page whose hello beat its relay's welcome does, it fights as any player.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOLD } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, recallTo, NAMES } from '../../tools/lib/playTour.mjs';

const PASS_KEY = 'a7'.repeat(32);

test('play tour: a fighter whose hello shows no pass lands no blow, takes nothing and earns no use, and fights as any player once its page sends the pass', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { passKey: PASS_KEY });
  const bot = await stage.enter({ name: NAMES.fighter, room: HOLD, character: { kind: 'fighter', health: 2000 }, passes: false });
  assert.equal(bot.served, true, 'its page is welcomed, and listens to the server\'s foes');
  assert.equal(stage.seat(bot).unserved, true, 'its seat stands out of the fight');
  const near = () => bot.hostile().find((k) => stage.spotBy(bot, k, 2));
  await stage.until(() => near(), 200);
  const key = near();
  assert.ok(key && recallTo(stage, bot, key, 2), 'a foe of the dungeon stands where the fighter can be placed by it');
  const foe = stage.serverFoe(HOLD, key);
  const whole = foe.entity.health;
  bot.brain = PLAYS.fighter(() => key);
  await stage.tick(160);
  const swung = [...bot.swings.values()].length;
  assert.ok(swung >= 3, `it swung at the foe (${swung})\n${story(stage, bot)}`);
  assert.equal(foe.entity.health, whole, 'no blade of a seat with no pass lands');
  assert.deepEqual([stage.grants.length, stage.events.filter((ev) => ev.ci === bot.ci && ev.k !== 'join').length], [0, 0], 'nothing is granted it, and no use or kill is counted');
  assert.ok(stage.lines.some((l) => l.line.startsWith(`pass: ${NAMES.fighter} in ${HOLD} showed no pass`)), 'the seat held out is logged');
  // its page sends the pass its relay sealed, in an `id` frame on the same socket
  bot.send({ t: 'id', id: bot.rid, pass: await stage.passFor(bot) });
  await stage.tick(4);
  assert.equal(stage.seat(bot).unserved, false, 'the pass lets it into the fight');
  const fell = () => foe.dead || foe.entity.health <= 0;
  assert.ok(await stage.until(() => fell() || foe.entity.health < whole, 600), `its blades land now\n${story(stage, bot)}`);
  assert.ok(stage.lines.some((l) => l.line.startsWith(`pass: ${NAMES.fighter} in ${HOLD} opened its pass`)), 'the pass that let it in is logged');
});
