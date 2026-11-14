// The play tour, where a body stands: a fighter on an accelerated journey across a cell of the open world, on a real
// game server in this process (tools/lib/playStage.mjs). The server's body of a cell is held to the character's own
// pace at the most a journey's pace counts for there (game-server/src/fieldBody.js fieldMps), so it is where the page
// is the moment the journey ends, and the foe that ended it is stood, fought and looted at once.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_M, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, lootsHeld, claimLine } from '../../tools/lib/playTour.mjs';
import { setTimeScale, resetTimeScale } from '../../src/systems/timeScale.js';
import { FieldBody, FIELD_SLACK_M, fieldMps } from '../../game-server/src/fieldBody.js';
import { STEP_MPS, STEP_HEADROOM, STEP_PACE_MAX } from '../../src/net/realm/stepLaw.js';

const ORC = 7;
const apart = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

/**
 * The bot's page runs an accelerated journey at `pace`, as the world's frame does: the clock is the journey's while
 * the motor steps (systems/timeScale.js), so each step covers that much more ground and the batch goes up free.
 * Answers the journey's end.
 */
function journey(bot, pace) {
  const update = bot.motor.update.bind(bot.motor);
  bot.motor.update = (dt, input, yaw, pitch) => {
    setTimeScale(pace);
    try {
      return update(dt, input, yaw, pitch);
    } finally {
      resetTimeScale();
      bot.free = true;
    }
  };
  return () => {
    delete bot.motor.update;
  };
}

test('field: a cell\'s body is held to the character\'s own pace at the most a journey counts for in a cell', () => {
  // the game's top speeds where the character has no pace, the fastest carrier, at a cell's journey pace
  assert.equal(fieldMps(null, CELL), STEP_MPS.wing * STEP_PACE_MAX);
  assert.equal(fieldMps(null, 'dungeon:m131233'), STEP_MPS.wing, 'no journey runs indoors');
  // a character whose gallop is past every carrier's top is held to its own
  assert.equal(fieldMps({ foot: 30, ride: 80 }, CELL), 80 * STEP_HEADROOM * STEP_PACE_MAX);
  const HERE = [12 * CELL_M + 100, 0, CELL_HOME[2]];
  const body = new FieldBody({ level: { roomKey: CELL } });
  const batch = (x, at) => ({ frames: [[0.05, 0, 0, 1, 0, 0]], pos: [x, 0, HERE[2]], anchor: false, at });
  body.push(batch(HERE[0], 1000));
  body.step(1000);
  // a gallop at a journey's top pace for a second is believed whole
  body.push(batch(HERE[0] + 3000, 2000));
  body.step(2000);
  assert.deepEqual([body.motor.pos[0], body.far], [HERE[0] + 3000, 0]);
  // ten kilometres in a second is not: the body goes only as far as the pace and the slack
  body.push(batch(HERE[0] + 13_000, 3000));
  body.step(3000);
  assert.ok(Math.abs(body.motor.pos[0] - (HERE[0] + 3000 + fieldMps(null, CELL) + FIELD_SLACK_M)) < 1e-6, String(body.motor.pos[0]));
  assert.equal(body.far, 1);
});

for (const pace of [60, 100]) {
  test(`play tour: a fighter on a journey at x${pace} across a cell stands where the server believes it when the journey ends, and fights and loots the foe that ended it`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t, { heldSwings: 'server' });
    const start = [12 * CELL_M + 100, 0, CELL_HOME[2]];
    const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: start });
    await stage.tick(20);
    const seat = stage.seat(bot);
    const end = journey(bot, pace);
    bot.goal = [start[0] + 700, 0, start[2]];
    bot.run = true;
    let trail = 0;
    const arrived = await stage.until(() => {
      trail = Math.max(trail, apart(bot.at(), seat.shadow.motor.pos));
      return apart(bot.at(), bot.goal) < 60;
    }, 400);
    assert.ok(arrived, `the journey ran\n${story(stage, bot)}`);
    // a foe comes in sight: the journey stops where the body stands, and the foe is stood at once
    end();
    bot.goal = null;
    await stage.tick();
    const here = bot.at();
    t.diagnostic(`x${pace}: the server's body trailed the page's by ${trail.toFixed(1)} m at most; ${seat.shadow.summary()}`);
    assert.ok(apart(here, seat.shadow.motor.pos) <= FIELD_SLACK_M, `the server's body is where the page's is: ${seat.shadow.motor.pos} against ${here}`);
    assert.equal(seat.shadow.far, 0, 'no batch of the journey was past the pace');
    const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 10, here[1], here[2]] });
    const did = {};
    bot.brain = PLAYS.fighter(() => orc.key, did, { ward: false });
    assert.ok(await untilFell(stage, orc), `the orc fell: ${JSON.stringify(did)}\n${story(stage, bot)}`);
    bot.brain = null;
    const claims = await lootsHeld(stage, bot, orc);
    assert.ok(claims?.length, 'the bot stood by the body');
    assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece was granted\n${story(stage, bot)}`);
    honest(t, stage, { allow: [/took a held foe's blow its page did not ask for/] });
  });
}
