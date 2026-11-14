// The play tour, where a body stands: a fighter on an accelerated journey across a cell of the open world, on a real
// game server in this process (tools/lib/playStage.mjs). The server's body of a cell is held to the character's own
// pace at the most a journey's pace counts for there (game-server/src/fieldBody.js fieldMps), so it is where the page
// is the moment the journey ends, and the foe that ended it is stood, fought and looted at once. Then Mantellan Crux,
// a maze of teleporters: each ride's far end is a cause the server knows (placeCause.js), so a player who rides many
// in a quarter minute is never put back, and under the law a warp with none is. Last, a long placement in a cell is
// asked its cause too: one with none is said and stands, and under the law is held to the pace.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_M, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, lootsHeld, claimLine } from '../../tools/lib/playTour.mjs';
import { setTimeScale, resetTimeScale } from '../../src/systems/timeScale.js';
import { FieldBody, FIELD_SLACK_M, fieldMps } from '../../game-server/src/fieldBody.js';
import { SEND_MS } from '../../src/scenes/gsShadowHost.js';
import { STEP_MPS, STEP_HEADROOM, STEP_PACE_MAX } from '../../src/net/realm/stepLaw.js';
import { ACTION_FLAGS } from '../../src/world/rdbLayout.js';
import { JUMP_BANK } from '../../game-server/src/shadow.js';
import { PlaceCauses } from '../../game-server/src/placeCause.js';

const ORC = 7;
/** Mantellan Crux. */
const CRUX = 'dungeon:m1001';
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

/** Each teleporter's far end in the bot's dungeon, as the page's ActionSystem resolves one (actionSystem.js _runRelay). */
function farEnds(level) {
  const out = [];
  for (const b of level.dungeon.blocks)
    for (const link of b.layout.actionLinks.values()) {
      if (link.action?.actionFlag !== ACTION_FLAGS.Teleport) continue;
      const e = b.layout.objectPositions.get(link.action.nextObject);
      if (e) out.push([e.x + b.originX, e.y, e.z + b.originZ]);
    }
  return out;
}

test('play tour: a fighter rides Mantellan Crux’s teleporters, twice the old bank in a quarter minute, and is never put back', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CRUX, character: { kind: 'fighter' } });
  await stage.tick(30);
  // the page's own teleports: no test hand gives the server a cause
  bot.onPlaced = null;
  const ends = farEnds(bot.level).slice(0, 2 * JUMP_BANK);
  assert.ok(ends.length === 2 * JUMP_BANK, 'a maze (guard)');
  for (const e of ends) {
    assert.ok(bot.placeAt(e, stage.clock.now));
    await stage.tick(30);
  }
  const seat = stage.seat(bot);
  t.diagnostic(`${ends.length} rides in ${(ends.length * 1.5).toFixed(1)} s: ${seat.shadow.summary()}, ${seat.shadow.caused} placed by a cause`);
  assert.deepEqual(bot.fixes, [], 'never put back');
  assert.ok(seat.shadow.caused >= ends.length, 'each ride had its cause');
  assert.equal(seat.shadow.jumps, JUMP_BANK, 'and none spent a banked jump');
  honest(t, stage);
});

test('play tour: under the placement law a page that warps its body where nothing explains it is put back where it stood', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CRUX, character: { kind: 'fighter' } });
  const seat = stage.seat(bot);
  seat.shadow.placeLaw = 'on';
  await stage.tick(30);
  const here = bot.at();
  // a floor by a foe's marker deep in the maze, which no cause explains
  const causes = new PlaceCauses({ level: bot.level });
  const marks = bot.level.dungeon.blocks.flatMap((b) => b.layout.markers.filter((m) => m.archive == null && (m.record === 15 || m.record === 16)).map((m) => [m.x + b.originX, m.y, m.z + b.originZ]));
  const deep = marks.map((m) => stage.spotNear(bot, m, 1)).find((p) => p && causes.of(p, 0, 0) === null && Math.hypot(p[0] - here[0], p[2] - here[2]) > 30);
  assert.ok(deep, 'a floor no cause explains (guard)');
  bot.onPlaced = null;
  bot.placeAt(deep, stage.clock.now);
  await stage.tick(60);
  assert.deepEqual(bot.fixes.map((f) => f.why), ['jump'], 'put back');
  assert.ok(Math.hypot(bot.at()[0] - here[0], bot.at()[2] - here[2]) < 3, `back where it stood: ${bot.at()} against ${here}`);
  honest(t, stage, { but: ['fix', 'flag'], allow: [/^1 flags/, /^1 fixes/] });
});

test('play tour: a fighter put across a cell with no cause the server knows stands there under the log law, fights and loots there, and under the law is held to the pace and catches up', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const start = [12 * CELL_M + 100, 0, CELL_HOME[2]];
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: start });
  await stage.tick(20);
  const seat = stage.seat(bot);
  assert.ok(seat.shadow instanceof FieldBody && seat.shadow.causes, 'the cell’s body is asked causes (guard)');
  // the log law, as the beta runs: the body stands where it was put, and the log says it had no cause
  const far = [start[0] + 700, 0, start[2]];
  bot.placeAt(far, stage.clock.now);
  await stage.tick(10);
  assert.ok(apart(seat.shadow.motor.pos, bot.at()) <= FIELD_SLACK_M, `stands where it was put: ${seat.shadow.motor.pos} against ${bot.at()}`);
  assert.equal(seat.shadow.uncaused, 1);
  assert.ok(stage.lines.some((l) => /^shadow: Brakka in world:12,27 placed with no cause the server knows 7\d\d\.\d m at /.test(l.line)), 'the log says it');
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 10, here[1], here[2]] });
  const did = {};
  bot.brain = PLAYS.fighter(() => orc.key, did, { ward: false });
  assert.ok(await untilFell(stage, orc), `the orc fell: ${JSON.stringify(did)}\n${story(stage, bot)}`);
  bot.brain = null;
  const claims = await lootsHeld(stage, bot, orc);
  assert.ok(claims?.length, 'the bot stood by the body');
  assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], `every piece was granted\n${story(stage, bot)}`);
  // back where it stood is a cause, under either law
  seat.shadow.placeLaw = 'on';
  bot.placeAt(here, stage.clock.now);
  await stage.tick(10);
  assert.equal(seat.shadow.uncaused, 1, 'where it stood');
  // under the law a placement with none is a step: further than a batch's pace carries it, it is held, then catches up
  const across = [12 * CELL_M + 40, 0, start[2]];
  assert.ok(apart(here, across) > (fieldMps(null, CELL) * 2 * SEND_MS) / 1000 + FIELD_SLACK_M, 'past the pace of a batch (guard)');
  const before = seat.shadow.far;
  bot.placeAt(across, stage.clock.now);
  await stage.tick();
  assert.ok(apart(seat.shadow.motor.pos, bot.at()) > FIELD_SLACK_M, 'held to the pace');
  await stage.tick(10);
  assert.ok(apart(seat.shadow.motor.pos, bot.at()) <= FIELD_SLACK_M, `caught up: ${seat.shadow.motor.pos} against ${bot.at()}`);
  assert.deepEqual([seat.shadow.uncaused, seat.shadow.far > before], [2, true]);
  honest(t, stage, { allow: [/took a held foe's blow its page did not ask for/, /past the pace/] });
});
