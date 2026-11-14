// The play tour, what it found: each scenario here plays one thing the server does to an honest player that the
// tour's bots (tools/lib/playKinds.mjs, on tools/lib/playStage.mjs) met and could not put down to themselves. A
// scenario that shows a fault is skipped with the fault as its reason, and fails when run: take its skip away to
// see it. The others show how a rule plays out, where a player may be surprised by it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_EAST, CELL_EDGE_X, CELL_HOME, HOLD } from '../../tools/lib/playStage.mjs';
import { PLAYS } from '../../tools/lib/playKinds.mjs';
import { VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { staged, skip, story, honest, heldFoe, untilFell, loots, claimLine, NAMES } from '../../tools/lib/playTour.mjs';

const ORC = 7;
const BY_EDGE = Object.freeze([CELL_EDGE_X - 12, 0, CELL_HOME[2]]);

test('play tour: a player whose socket drops as it lies dead and joins again is counted dead once, and rises when its death is three seconds old', { skip: skip || 'fault: a page that joins again while it lies dead is counted dead a second time: its home hears two deaths for one, and its rise waits three seconds more', timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: NAMES.ranger, room: HOLD, character: { kind: 'ranger', level: 1, health: 30 } });
  bot.brain = (b) => (b.goal = b.feetOf(b.hostile()[0] ?? '') ?? null);
  assert.ok(await stage.until(() => !bot.alive, 3000), `the newcomer fell\n${story(stage, bot)}`);
  bot.brain = null;
  bot.goal = null;
  await stage.tick(10);
  const heard = () => stage.events.filter((ev) => ev.k === 'death' && ev.ci === bot.ci).length;
  const fell = () => stage.lines.filter((l) => l.line.includes(`${bot.name} in`) && l.line.includes(' fell (')).length;
  assert.deepEqual([heard(), fell()], [1, 1], 'one death, said once');
  // the socket drops as it lies dead and its page joins again two seconds on, still dead
  await stage.drop(bot);
  await stage.tick(40);
  await stage.knock(bot);
  await stage.tick(20);
  t.diagnostic(`after the join: its home heard ${heard()} deaths, the log says it fell ${fell()} times: ${stage.lines.filter((l) => l.line.includes(bot.name) && l.line.startsWith('vitals')).map((l) => l.line).join(' | ')}`);
  // its page rises once the death is as old as the server asks, and the server takes the rise at once
  await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 100);
  assert.ok(bot.rise(stage.clock.now, 50));
  await stage.tick(8);
  assert.equal(stage.seat(bot).vitals.dead, false, 'the server takes the rise of a death more than three seconds old');
  assert.deepEqual([heard(), fell()], [1, 1], 'and the one death was counted once');
});

test('play tour: a shaft at a held foe that a mate fells as it flies is answered, and nothing is logged against its archer', { skip: skip || 'fault: a shaft that reaches a held foe a mate has just felled is refused with no verdict, and logged as a refused shot of an honest archer', timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const fighter = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter' }, home: CELL_HOME });
  const ranger = await stage.enter({ name: NAMES.ranger, room: CELL, character: { kind: 'ranger' }, home: [CELL_HOME[0] + 18, 0, CELL_HOME[2]] });
  const at = fighter.at();
  const orc = await heldFoe(stage, fighter, { m: ORC, at: [at[0] - 1.6, at[1], at[2]], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 5000;
  assert.ok(await stage.until(() => ranger.foes.get(orc.key)?.ld, 60));
  // the ranger looses from twenty metres; as the shaft flies the fighter's blade fells the orc
  await stage.tick(20);
  assert.ok(ranger.shootAt(orc.key, stage.clock.now), 'the shaft is loosed');
  const lands = ranger.later.at(-1).at;
  await stage.until(() => stage.clock.now >= lands - 100, 40);
  theirs.entity.health = 1;
  fighter.lastSwing = -Infinity;
  for (let k = 0; k < 6 && !theirs.dead; k++) {
    fighter.swingAt(orc.key, stage.clock.now);
    await stage.tick();
    fighter.lastSwing = -Infinity;
  }
  await stage.tick(40);
  const shot = [...ranger.shots.values()].at(-1);
  t.diagnostic(`the orc fell at ${orc.diedAt}; the shaft ${shot.sent ? `said its foe at ${shot.sentAt}` : 'was never said: its page saw the foe dead first'}; verdict ${JSON.stringify(shot.verdict)}; server: ${stage.linesOf(ranger).join(' | ') || 'no line'}`);
  assert.ok(theirs.dead, 'the orc fell to the fighter');
  if (shot.sent) assert.ok(shot.verdict, 'a shaft that named its foe is answered');
  honest(t, stage);
});

test('play tour: a body left in a cell where a mate stays is not its owner’s to take from across the cell’s edge, and is again once it walks back', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const fighter = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: BY_EDGE });
  const ranger = await stage.enter({ name: NAMES.ranger, room: CELL, character: { kind: 'ranger' }, home: [BY_EDGE[0] - 6, 0, BY_EDGE[2] + 6] });
  const here = fighter.at();
  let orc = null;
  for (let tries = 0; tries < 8 && !(orc?.pieces >= 2); tries++) {
    if (orc) fighter.letGo(orc, stage.clock.now);
    orc = await heldFoe(stage, fighter, { m: ORC, at: [here[0] + 1.5, here[1], here[2]] });
    stage.serverFoe(CELL, orc.key).entity.health = 1;
    fighter.brain = PLAYS.fighter(() => orc.key);
    assert.ok(await untilFell(stage, orc, 400), `the orc fell\n${story(stage, fighter)}`);
    fighter.brain = null;
  }
  assert.ok(orc.pieces >= 2, `the body holds two pieces: ${orc.pieces}`);
  const was = orc.i;
  // the fighter steps over the cell's edge, twenty metres from the body, while its mate stays by it
  fighter.goal = [CELL_EDGE_X + 8, here[1], here[2]];
  assert.ok(await stage.roam(() => fighter.room === CELL_EAST && Math.abs(fighter.at()[0] - (CELL_EDGE_X + 8)) < 0.5, 400), 'the fighter crossed');
  fighter.goal = null;
  await stage.tick(40);
  const refusals = stage.lines.map((l) => l.line).filter((l) => l.startsWith('stand: '));
  t.diagnostic(`over the edge, ${Math.round(Math.hypot(fighter.at()[0] - orc.at[0], fighter.at()[2] - orc.at[2]))} m from its orc's body: the body ${orc.lost != null ? 'is refused it' : `is held as x${orc.i}`}, its list ${orc.pieces == null ? 'gone from its page' : 'kept'}; the server: ${refusals.join(' | ') || 'no line'}`);
  assert.ok(orc.lost != null && orc.pieces == null, 'across the edge the body is not the fighter’s to take from');
  assert.equal(refusals.length, 1, 'and the ask for it is logged as refused');
  // its mate, who stayed, takes one piece of it where it lies
  assert.equal(ranger.foes.get(`x${was}`)?.d, true, 'the mate still sees the body');
  ranger.goal = orc.at;
  await stage.until(() => Math.hypot(ranger.at()[0] - orc.at[0], ranger.at()[2] - orc.at[2]) < 1.5, 200);
  ranger.goal = null;
  await stage.tick(6);
  assert.ok(ranger.claim(`enc:${was}`, stage.clock.now));
  assert.ok(await stage.until(() => ranger.claims[0].verdict, 60) && ranger.claims[0].verdict.granted > 0, `the mate's take was granted: ${JSON.stringify(ranger.claims[0].verdict)}`);
  // the fighter walks back: the body is its own again, with what is left on it
  fighter.goal = [CELL_EDGE_X - 8, here[1], here[2]];
  assert.ok(await stage.roam(() => fighter.room === CELL && orc.i != null && orc.pieces != null, 400), `back in its cell the body is the fighter's again\n${story(stage, fighter)}`);
  fighter.goal = null;
  const claims = await loots(stage, fighter, `enc:${orc.i}`, orc.at);
  t.diagnostic(`back over the edge the body is x${orc.i} again (it was x${was}); the fighter took ${claims?.filter((c) => c.verdict?.granted > 0).length} of ${claims?.length} claims`);
  assert.ok(claims && claims.length >= 1, 'the fighter takes from it again');
  assert.deepEqual(claims.filter((c) => !(c.verdict?.granted > 0)).map(claimLine), [], 'and what is left is granted');
  honest(t, stage, { allow: [/asked for a \d+: refused, nothing carried/, /1 rest asks refused/] });
});
