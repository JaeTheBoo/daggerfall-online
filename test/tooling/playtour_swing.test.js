// The play tour, a player's own swing at a foe the server holds: the server rolls it with the terms its page's own
// swing had (game-server/src/seatSwing.js). A ranger's blade in an orc's back lands as a backstab, and a fighter's
// Whirlwind reaches past a plain swing's reach, once a cooldown. Each scenario plays it as a page sends it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest, heldFoe, refusedBlowsFor, NAMES } from '../../tools/lib/playTour.mjs';
import { BLOW_REFUSALS } from '../../game-server/src/refusalTally.js';
import { seatBehind } from '../../game-server/src/seatEvents.js';
import { GS_SWING_WAYS } from '../../src/net/gsWire.js';

const ORC = 7;
const WHOLE = 1_000_000;

/** A swing the bot's page sends as a page does, its reach the page's own to judge: the verdict names it. */
function strike(bot, key, now, terms = {}) {
  const f = bot._heldByKey(key);
  const q = (bot.swingQ = (bot.swingQ % 0xffff) + 1);
  bot.swings.set(q, { key, at: now, verdict: null });
  bot.face(key);
  bot._say({ t: 'hit', i: f.i, xs: 1, kind: 'melee', dmg: 0, q, ...terms }, now);
  return bot.swings.get(q);
}

/** The health `n` swings at `h` took off the server's foe, a swing every half second. */
async function swings(stage, bot, h, theirs, n) {
  const was = theirs.entity.health;
  for (let k = 0; k < n; k++) {
    bot.lastSwing = -Infinity;
    assert.ok(bot.swingAt(h.key, stage.clock.now, { sw: GS_SWING_WAYS.indexOf('StrikeRight') }), `swing ${k} went\n${story(stage, bot)}`);
    await stage.tick(12);
  }
  return was - theirs.entity.health;
}

test('play tour: a ranger whose blade takes a held orc from behind lands a backstab’s blows, and from the front plain ones', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const ranger = await stage.enter({ name: NAMES.ranger, room: CELL, character: { kind: 'ranger', health: 2000 }, home: CELL_HOME });
  const at = ranger.at();
  const orc = await heldFoe(stage, ranger, { m: ORC, at: [at[0] + 1.6, at[1], at[2]], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = WHOLE;
  // the orc stands with its back to the ranger: the page reports it so
  orc.yaw = Math.atan2(orc.at[0] - at[0], orc.at[2] - at[2]);
  await stage.tick(10);
  assert.ok(seatBehind(stage.seat(ranger), theirs), 'the server reads the orc’s back to the ranger');
  const behind = await swings(stage, ranger, orc, theirs, 40);
  // it turns to face the ranger, as a foe that hunts it does
  orc.yaw = undefined;
  await stage.tick(10);
  assert.ok(!seatBehind(stage.seat(ranger), theirs), 'the server reads the orc facing the ranger');
  const front = await swings(stage, ranger, orc, theirs, 40);
  t.diagnostic(`forty blows from behind took ${behind}, forty from the front ${front}`);
  assert.ok(front > 0, 'the blows from the front land');
  assert.ok(behind > front * 1.5, `the blows from behind land as backstabs: ${behind} against ${front}`);
  honest(t, stage);
});

test('play tour: a fighter’s Whirlwind reaches a held orc past a plain swing’s reach, once a cooldown, and a technique the blade does not carry swings plain', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const fighter = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000, kit: { technique: 'whirlwind' } }, home: CELL_HOME });
  const at = fighter.at();
  const near = await heldFoe(stage, fighter, { m: ORC, at: [at[0] + 1.6, at[1], at[2]], leads: 'stay', asks: false });
  const far = await heldFoe(stage, fighter, { m: ORC, at: [at[0] - 3.9, at[1], at[2]], leads: 'stay', asks: false });
  for (const h of [near, far]) {
    const theirs = stage.serverFoe(CELL, h.key);
    theirs.entity.maxHealth = theirs.entity.health = WHOLE;
  }
  await stage.tick(10);
  const left = GS_SWING_WAYS.indexOf('StrikeLeft');
  // a plain swing does not reach the orc four metres off
  const plain = strike(fighter, far.key, stage.clock.now, { sw: left });
  await stage.until(() => plain.verdict, 40);
  assert.equal(plain.verdict?.no, true, `a plain swing at four metres is refused: ${JSON.stringify(plain.verdict)}`);
  // that refusal is the scenario's own: the page is told it, and it waits on nothing more
  for (const [q, s] of fighter.swings) if (s === plain) fighter.swings.delete(q);
  await stage.tick(12);
  // the Whirlwind's one press strikes both orcs, the far one by its own reach
  const press = [strike(fighter, near.key, stage.clock.now, { sw: left, tc: 'whirlwind', tu: 1 }), strike(fighter, far.key, stage.clock.now, { sw: left, tc: 'whirlwind', tu: 1 })];
  await stage.until(() => press.every((s) => s.verdict), 40);
  assert.deepEqual(press.map((s) => !!s.verdict?.no), [false, false], `both blows of the Whirlwind are judged: ${JSON.stringify(press.map((s) => s.verdict))}\n${story(stage, fighter)}`);
  // a second press inside its cooldown swings plain, and is said once
  await stage.tick(12);
  const again = strike(fighter, near.key, stage.clock.now, { sw: left, tc: 'whirlwind', tu: 2 });
  await stage.until(() => again.verdict, 40);
  assert.equal(!!again.verdict?.no, false, 'the blow inside the cooldown lands as a plain swing');
  // a technique the blade carries no line of swings plain
  await stage.tick(12);
  const cleave = strike(fighter, near.key, stage.clock.now, { sw: left, tc: 'cleave', tu: 3 });
  await stage.until(() => cleave.verdict, 40);
  const said = stage.linesOf(fighter).filter((l) => l.startsWith('swing: '));
  t.diagnostic(`the server: ${said.join(' | ')}`);
  assert.ok(said.some((l) => l.includes('a technique before its cooldown')), 'the press inside the cooldown is logged');
  assert.ok(said.some((l) => l.includes('a technique its record does not carry')), 'the technique the blade does not carry is logged');
  honest(t, stage, { allow: refusedBlowsFor(BLOW_REFUSALS.outOfReach, 1) });
});

/** The health `n` shafts at `h` took off the server's foe, a shaft a second. */
async function shafts(stage, bot, h, theirs, n) {
  const was = theirs.entity.health;
  for (let k = 0; k < n; k++) {
    bot.lastShot = -Infinity;
    assert.ok(bot.shootAt(h.key, stage.clock.now), `shot ${k} went\n${story(stage, bot)}`);
    await stage.tick(20);
  }
  return was - theirs.entity.health;
}

test('play tour: a ranger’s shafts in a held orc’s back land as backstabs, as its blade’s do', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const ranger = await stage.enter({ name: NAMES.ranger, room: CELL, character: { kind: 'ranger', health: 2000 }, home: CELL_HOME });
  const at = ranger.at();
  const orc = await heldFoe(stage, ranger, { m: ORC, at: [at[0] + 8, at[1], at[2]], leads: 'stay', asks: false });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = WHOLE;
  orc.yaw = Math.atan2(orc.at[0] - at[0], orc.at[2] - at[2]);
  await stage.tick(10);
  assert.ok(seatBehind(stage.seat(ranger), theirs), 'the server reads the orc’s back to the ranger');
  const behind = await shafts(stage, ranger, orc, theirs, 30);
  orc.yaw = undefined;
  await stage.tick(10);
  const front = await shafts(stage, ranger, orc, theirs, 30);
  t.diagnostic(`thirty shafts from behind took ${behind}, thirty from the front ${front}`);
  assert.ok(front > 0, 'the shafts from the front land');
  assert.ok(behind > front * 1.5, `the shafts from behind land as backstabs: ${behind} against ${front}`);
  honest(t, stage);
});
