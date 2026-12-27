// The play tour under GS_DECLARED=refuse (game-server/src/ledTold.js): a told number on a held foe stands only where
// the server backs it. An honest page tells none: a fighter, a ranger and a mage each fell a held orc to their kind,
// a party of two fells one together, a held ally fells one by the server's roll, and a wand's missile is cast from
// the wand itself. A page that tells numbers is refused whatever reason it names; a quest's kill of its own foe stands.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { PLAYS, SPELL } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, refusedBlowsFor, NAMES, KIND_NAMES } from '../../tools/lib/playTour.mjs';
import { BLOW_REFUSALS } from '../../game-server/src/refusalTally.js';
import { GS_TOLD_WHY } from '../../src/net/gsWire.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';

const ORC = 7;
/** The lines an honest seat's play leaves under refuse: none that names a told number. */
const told = (stage) => stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));
const stories = (stage) => stage.bots.map((b) => story(stage, b)).join('\n');
/** Every act's verdict on `key` came, and none refused it. */
const answered = (bot, key) => bot.verdicts.filter((v) => v.key === key).every((v) => !v.no && v.known);

for (const kind of KIND_NAMES) {
  test(`play tour: under GS_DECLARED=refuse a ${kind} fells a held orc to its kind, and its page tells no number`, { skip, timeout: 240_000 }, async (t) => {
    const stage = await staged(t, { declared: 'refuse', heldSwings: 'server' });
    const bot = await stage.enter({ name: NAMES[kind], room: CELL, character: { kind, renown: 45 }, home: CELL_HOME });
    const here = bot.at();
    const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 10, here[1], here[2]] });
    const did = {};
    bot.brain = PLAYS[kind](() => orc.key, did, { ward: false });
    assert.ok(await untilFell(stage, orc), `the orc fell to the ${kind}: ${JSON.stringify(did)}\n${story(stage, bot)}`);
    bot.brain = null;
    t.diagnostic(`${kind}: ${JSON.stringify(did)}`);
    assert.ok(answered(bot, orc.key), `each act was the server's roll\n${story(stage, bot)}`);
    assert.deepEqual(told(stage), []);
    honest(t, stage, { allow: [/took a held foe's blow its page did not ask for/] });
  });
}

test('play tour: under GS_DECLARED=refuse a party of two fells the fighter’s held orc together, and neither page tells a number', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse', heldSwings: 'server' });
  const fighter = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter' }, home: CELL_HOME });
  const mage = await stage.enter({ name: NAMES.mage, room: CELL, character: { kind: 'mage' }, home: [CELL_HOME[0] + 4, 0, CELL_HOME[2] - 5] });
  await stage.tick(10);
  const at = fighter.at();
  const orc = await heldFoe(stage, fighter, { m: ORC, at: [at[0] - 8, at[1], at[2]] });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 400;
  assert.ok(await stage.until(() => mage.foes.get(orc.key)?.ld, 60), `the orc is in the mate's stream\n${stories(stage)}`);
  const did = { fighter: {}, mage: {} };
  fighter.brain = PLAYS.fighter(() => orc.key, did.fighter);
  mage.brain = PLAYS.mage(() => orc.key, did.mage, { ward: false, closes: true });
  assert.ok(await untilFell(stage, orc), `the orc fell to the two: ${JSON.stringify(did)}\n${stories(stage)}`);
  fighter.brain = mage.brain = null;
  t.diagnostic(`did ${JSON.stringify(did)}`);
  for (const b of [fighter, mage]) assert.ok(b.verdicts.some((v) => v.key === orc.key && v.d > 0) && answered(b, orc.key), `${b.name} struck it by the server's roll\n${story(stage, b)}`);
  assert.deepEqual(told(stage), []);
  honest(t, stage, { allow: [/took a held foe's blow its page did not ask for/] });
});

test('play tour: under GS_DECLARED=refuse a held ally fells a held orc by the server’s roll of its blows, and its page tells no number', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 6, here[1], here[2]], leads: 'stay', asks: false });
  // an ally's ask names no foe of the wilds, as its page's has it
  const ally = bot.standHeld({ m: ORC, at: [here[0] + 6.8, here[1], here[2]], wild: false, leads: 'stay', asks: false, marks: { al: 1 } }, stage.clock.now);
  assert.ok(await stage.until(() => ally.i != null && ally.health != null, 300), `the server holds the ally
${story(stage, bot)}`);
  stage.serverFoe(CELL, orc.key).entity.maxHealth = stage.serverFoe(CELL, orc.key).entity.health = 40;
  const before = stage.serverFoe(CELL, orc.key).entity.health;
  let swings = 0;
  bot.brain = (b, now) => {
    if (now - (b.allyAt ?? -Infinity) < 1200) return;
    b.allyAt = now;
    swings++;
    b._say({ t: 'swing', i: ally.i, at: orc.i }, now);
  };
  assert.ok(await untilFell(stage, orc, 2400), `the orc fell to the ally after ${swings} swings\n${story(stage, bot)}`);
  bot.brain = null;
  const mauls = bot.heardLog.filter((h) => h.f.t === 'maul' && h.f.i === ally.i).map((h) => h.f.d ?? 0);
  t.diagnostic(`${swings} swings asked; the server's rolls ${JSON.stringify(mauls)} of the orc's ${before}`);
  assert.ok(mauls.some((d) => d > 0), 'the server rolled the ally’s blows');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a wand’s missile at a held orc is cast from the wand, by the server’s roll, until it falls', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000, kit: { wand: SPELL.wizardsFire } }, home: CELL_HOME });
  const wand = bot.entity.items.find((it) => it?.enchantments?.some((e) => e.type === ENCHANTMENT_TYPES.CastWhenUsed));
  assert.ok(wand, 'the wand is in the pack');
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 8, here[1], here[2]], leads: 'stay', asks: false });
  stage.serverFoe(CELL, orc.key).entity.maxHealth = stage.serverFoe(CELL, orc.key).entity.health = 30;
  const { spellsByIndex } = await magicFiles({ arena2: process.env.ARENA2_PATH });
  const spell = spellsByIndex.get(SPELL.wizardsFire);
  const magicka = bot.entity.magicka;
  bot.brain = (b, now) => void b.useAt(wand, spell, orc.key, now);
  assert.ok(await untilFell(stage, orc, 2400), `the orc fell to the wand\n${story(stage, bot)}`);
  bot.brain = null;
  const casts = [...bot.casts.values()].filter((c) => c.item);
  t.diagnostic(`${casts.length} uses; landed ${casts.map((c) => c.blows.map((b) => b.d).join('+')).join(', ')}`);
  assert.ok(casts.length >= 1 && casts.some((c) => c.blows.some((b) => b.d > 0)), `the server landed the wand’s spell\n${story(stage, bot)}`);
  assert.ok(casts.every((c) => !c.verdict?.no), 'no use was refused');
  assert.equal(bot.entity.magicka, magicka, 'and it cost no magicka');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a held orc’s blows at a wearer of the Ring of Namira are reflected onto it by the server, and the page tells no number', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000, kit: { namira: true } }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.2, here[1], here[2]], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 5000;
  await stage.until(() => bot.harms.filter((h) => h.key === orc.key && h.dmg > 0).length >= 3, 1200);
  const blows = bot.harms.filter((h) => h.key === orc.key).reduce((n, h) => n + h.dmg, 0);
  t.diagnostic(`the orc's blows took ${blows}; it lost ${5000 - theirs.entity.health}`);
  assert.ok(blows > 0, `the orc struck the bot\n${story(stage, bot)}`);
  assert.equal(5000 - theirs.entity.health, blows, 'an orc’s team takes its blows back whole');
  // a reflection is the wearer's blow, landed through the room's one landing: one that takes the last of it kills it
  theirs.entity.health = 1;
  assert.ok(await untilFell(stage, orc, 1200), `the orc fell to its own blow\n${story(stage, bot)}`);
  assert.equal(theirs.killedBy, stage.seat(bot), 'the kill is the wearer’s');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a page that tells numbers on a held orc is refused whatever reason it names; a quest’s kill of its own foe stands', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.mage, room: CELL, character: { kind: 'mage', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 6, here[1], here[2]], leads: 'stay', asks: false });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 10_000;
  await stage.tick(10);
  const say = async (dmg, more) => {
    bot._say({ t: 'hit', i: orc.i, xs: 1, kind: 'spell', dmg, ...more }, stage.clock.now);
    await stage.tick(6);
  };
  await say(500, {});
  for (const why of GS_TOLD_WHY) await say(500, { wy: GS_TOLD_WHY.indexOf(why) });
  await say(500, { wy: GS_TOLD_WHY.indexOf('world'), fl: 1 });
  await say(500, { wy: GS_TOLD_WHY.indexOf('world'), qk: 1 });
  assert.equal(theirs.entity.health, 10_000, 'nothing the page told landed');
  const lines = told(stage);
  assert.equal(lines.length, 3 + GS_TOLD_WHY.length);
  assert.ok(lines.every((l) => l.endsWith(': refused')), lines.join('\n'));
  // the quest's own foe: its quest's kill is the server's to back, as the foe this seat's account asked for as a quest's
  const quest = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 6, here[1], here[2]], leads: 'stay', asks: false, marks: { q: 1 } });
  bot._say({ t: 'hit', i: quest.i, xs: 1, kind: 'spell', dmg: 1, wy: GS_TOLD_WHY.indexOf('world'), qk: 1 }, stage.clock.now);
  assert.ok(await untilFell(stage, quest, 200), `the quest's kill stood\n${story(stage, bot)}`);
  assert.ok(told(stage).at(-1).endsWith('stands as its quest’s kill'));
  honest(t, stage, { allow: [/^declared: /, ...refusedBlowsFor(BLOW_REFUSALS.unbackedNumber), /damage on led foes as its page said/] });
});
