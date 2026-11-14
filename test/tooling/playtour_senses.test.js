// The play tour, what hides a player from the foes the server runs: the foes hunt with the seat's own senses
// (game-server/src/seatSenses.js senseBag), and what hides the seat is only what the server itself landed or heard
// (game-server/src/seatConceal.js): a self cast it judged, a bottle it heard, a worn piece in the record. Each scenario
// stands its bot by a dungeon foe that does not see through an Invisibility, and plays it as a page sends it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HOLD, recipeOf } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest, recallTo, NAMES } from '../../tools/lib/playTour.mjs';
import { concealOf } from '../../game-server/src/seatConceal.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { WORN_CONCEAL_BACK_ROUNDS } from '../../src/systems/enchantments.js';

/** The stock Invisibility, by its place in SPELLS.STD: a self cast, the normal power. */
const INVISIBILITY = 6;
/** How far from the foe the bot stands: well inside its sight and its ear. */
const BESIDE_M = 3;

/** The nearest hostile foe the bot can stand beside that sees no Invisibility, and the server's own copy of it. */
function blindFoe(stage, bot) {
  const key = bot.hostile((k) => {
    const f = stage.serverFoe(HOLD, k);
    return !!f && !f.dead && !f.led && !f.ai.seesThroughInvisibility;
  }).find((k) => stage.spotBy(bot, k, BESIDE_M));
  return key ? { key, foe: stage.serverFoe(HOLD, key) } : null;
}

/** Whether the server reads the bot's seat as invisible now. */
const unseen = (stage, bot) => concealOf(stage.foes(HOLD), stage.seat(bot), stage.clock.now).invisible;

/** A brain that walks up to the foe and swings at it, as a player who steps in to strike does. */
const strikes = (key) => (b, now) => {
  b.goal = b.feetOf(key);
  b.swingAt(key, now);
};

/** `n` ticks beside the foe: the ticks on which it detected the bot, and the swings it began. */
async function standBy(stage, foe, n) {
  const swings = foe.attack.swingSeq;
  let seen = 0;
  for (let k = 0; k < n; k++) {
    await stage.tick();
    if (foe.ai.detected && foe.target) seen++;
  }
  return { seen, swung: foe.attack.swingSeq - swings };
}

test('play tour: a mage under its own Invisibility stands by a dungeon foe unseen, until its own blow ends the spell', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const mage = await stage.enter({ name: NAMES.mage, room: HOLD, character: { kind: 'mage', health: 3000, spells: [INVISIBILITY] } });
  await stage.tick(20);
  assert.equal(unseen(stage, mage), false, 'the mage stands in plain view at first');
  // the mage casts Invisibility on itself: the server judges the cast and holds the spell on its own target
  assert.ok(mage.cast(mage.spell(INVISIBILITY), null, stage.clock.now), 'the cast goes up');
  assert.ok(await stage.until(() => unseen(stage, mage), 100), `the server holds the mage invisible\n${story(stage, mage)}`);
  const by = blindFoe(stage, mage);
  assert.ok(by && recallTo(stage, mage, by.key, BESIDE_M), 'the mage stands by a foe that sees no Invisibility');
  const quiet = await standBy(stage, by.foe, 100);
  t.diagnostic(`five seconds beside the foe: detected on ${quiet.seen} ticks, ${quiet.swung} swings`);
  assert.deepEqual([quiet.seen, quiet.swung], [0, 0], 'the foe neither detects the mage nor swings at it');
  // the mage's own blow lands and ends its normal Invisibility, as on its page: the foe sees it at once
  stage.serverFoe(HOLD, by.key).entity.maxHealth = stage.serverFoe(HOLD, by.key).entity.health = 50_000;
  mage.brain = strikes(by.key);
  assert.ok(await stage.until(() => !unseen(stage, mage), 200), `the mage's blow ended its Invisibility\n${story(stage, mage)}`);
  mage.brain = null;
  assert.ok(await stage.until(() => by.foe.ai.detected, 60), 'and the foe detects it');
  honest(t, stage);
});

test('play tour: a fighter who drinks a bottle of Invisibility stands by a dungeon foe unseen', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const fighter = await stage.enter({ name: NAMES.fighter, room: HOLD, character: { kind: 'fighter', health: 3000, kit: { potions: { invisibility: 1 } } } });
  await stage.tick(20);
  assert.ok(fighter.drink(recipeOf('invisibility')), 'the fighter drinks the bottle');
  assert.ok(await stage.until(() => unseen(stage, fighter), 100), `the server heard the bottle and holds the fighter invisible\n${story(stage, fighter)}`);
  const by = blindFoe(stage, fighter);
  assert.ok(by && recallTo(stage, fighter, by.key, BESIDE_M), 'the fighter stands by a foe that sees no Invisibility');
  const quiet = await standBy(stage, by.foe, 100);
  t.diagnostic(`five seconds beside the foe: detected on ${quiet.seen} ticks, ${quiet.swung} swings`);
  assert.deepEqual([quiet.seen, quiet.swung], [0, 0], 'the foe neither detects the fighter nor swings at it');
  honest(t, stage);
});

test('play tour: a ranger whose worn ring casts Invisibility is unseen; a blow takes the ring’s power down for its rounds, and it stands again', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t);
  const ranger = await stage.enter({ name: NAMES.ranger, room: HOLD, character: { kind: 'ranger', health: 3000, kit: { ring: INVISIBILITY } } });
  await stage.tick(20);
  assert.equal(unseen(stage, ranger), true, 'the ring the record wears hides the ranger');
  const by = blindFoe(stage, ranger);
  assert.ok(by && recallTo(stage, ranger, by.key, BESIDE_M), 'the ranger stands by a foe that sees no Invisibility');
  const quiet = await standBy(stage, by.foe, 100);
  assert.deepEqual([quiet.seen, quiet.swung], [0, 0], 'the foe neither detects the ranger nor swings at it');
  stage.serverFoe(HOLD, by.key).entity.maxHealth = stage.serverFoe(HOLD, by.key).entity.health = 50_000;
  ranger.brain = strikes(by.key);
  assert.ok(await stage.until(() => !unseen(stage, ranger), 200), `the ranger's blow took the ring's power down\n${story(stage, ranger)}`);
  ranger.brain = null;
  const down = stage.clock.now;
  assert.ok(await stage.until(() => by.foe.ai.detected, 60), 'the foe detects it while the power is down');
  assert.ok(await stage.until(() => unseen(stage, ranger), 400), 'the ring’s power stands again');
  const back = stage.clock.now - down;
  t.diagnostic(`the ring's power stood again ${back} ms after the last blow`);
  assert.ok(back >= WORN_CONCEAL_BACK_ROUNDS * ROUND_MS - 100, 'after its rounds, not before');
  honest(t, stage);
});
