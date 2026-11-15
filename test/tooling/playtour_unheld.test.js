// The play tour under GS_DECLARED=refuse, for foes the server once left to their page and now holds. A plain foe
// that carries a boss trait, as a hold's captain does where no elite stands, is stood by the server wearing it, and
// a fighter's swings on it are the server's rolls: no number is told, so nothing is refused, and it falls. A
// dungeon's plain foe its page stood at a level of its own, as a revenant's band stands, is held at that level.
// An orc a spawner set on the undead's side, as a treasure's guards stand, strikes a plain orc by the server's roll.
// A held shaman's Heal on itself is the server's to land on its copy, and the page hears the health it gives.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME, HOLD } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, NAMES } from '../../tools/lib/playTour.mjs';

const ORC = 7;
const WARRIOR = 144;
const SHAMAN = 21;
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

test('play tour: under GS_DECLARED=refuse a dungeon’s warrior stood two levels under the fighter, as a revenant’s band stands, is held at that level and falls by the server’s rolls', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: HOLD, character: { kind: 'fighter', level: 10, health: 2000 } });
  const here = bot.at();
  const band = await heldFoe(stage, bot, { m: WARRIOR, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay', marks: { lv: 8 } });
  const theirs = stage.serverFoe(HOLD, band.key);
  assert.equal(theirs.entity.level, 8, `the server’s copy stands at the level its page named
${story(stage, bot)}`);
  theirs.entity.maxHealth = theirs.entity.health = 80;
  bot.brain = (b, now) => b.swingAt(band.key, now);
  assert.ok(await untilFell(stage, band, 3000), `the warrior fell
${story(stage, bot)}`);
  assert.equal(theirs.by, stage.seat(bot));
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse an orc its spawner set on the undead’s side is held on that side, and its blows at a plain orc are the server’s rolls', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 6, here[1], here[2]], leads: 'stay', asks: false });
  // the index of 'Undead' among the teams (enemyTargets.js MOBILE_TEAMS)
  const guard = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 6.8, here[1], here[2]], leads: 'stay', asks: false, marks: { sd: 13 } });
  assert.equal(stage.serverFoe(CELL, guard.key).entity.team, 'Undead');
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 40;
  bot.brain = (b, now) => {
    if (now - (b.guardAt ?? -Infinity) < 1200) return;
    b.guardAt = now;
    b._say({ t: 'swing', i: guard.i, at: orc.i }, now);
  };
  assert.ok(await untilFell(stage, orc, 2400), `the orc fell to the guard
${story(stage, bot)}`);
  bot.brain = null;
  assert.ok(bot.heardLog.some((h) => h.f.t === 'maul' && h.f.i === guard.i && h.f.d > 0), 'the server rolled the guard’s blows');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a held shaman’s Heal on itself lands on the server’s copy from its own spells, and its page hears the health it gives', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  const shaman = await heldFoe(stage, bot, { m: SHAMAN, at: [here[0] + 8, here[1], here[2]], leads: 'stay', asks: false });
  const theirs = stage.serverFoe(CELL, shaman.key);
  if (!theirs.entity.spells.some((s) => s.index === SPELL.heal)) theirs.entity.spells.push(stage.foes(CELL).spells.book.get(SPELL.heal));
  theirs.entity.maxHealth = 500;
  theirs.entity.health = 100;
  theirs.entity.magicka = theirs.entity.maxMagicka = 10_000;
  bot._say({ t: 'fcast', i: shaman.i, sp: SPELL.heal, on: [], me: 1 }, stage.clock.now);
  assert.ok(await stage.until(() => shaman.health > 100, 40), `the page heard the heal\n${story(stage, bot)}`);
  assert.ok(theirs.entity.health > 100 && theirs.entity.health <= 500, `the server healed its copy: ${theirs.entity.health}`);
  assert.equal(shaman.health, theirs.entity.health, 'and the page holds the health the server gave');
  assert.ok(theirs.entity.magicka < 10_000, 'spent off its copy');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});
