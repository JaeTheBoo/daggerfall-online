// The play tour under GS_DECLARED=refuse, for the blows between foes and the rider's charge (game-server/src/
// allyBlows.js, heldCasts.js, seatCharge.js). An honest page tells no number for any of them: a crew hand its record
// holds on a boat's roster, taken ashore since the record was read, swings, shoots and casts at a held orc by the
// server's rolls; a held shaman's area and a spell turned back off a warded player land from the server's own copy
// of the caster; a rider's charge is rolled from the rider's sheet. Each foe falls, nothing honest is refused, and a
// page that names what it cannot have is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, refusedBlowsFor, NAMES } from '../../tools/lib/playTour.mjs';
import { BLOW_REFUSALS } from '../../game-server/src/refusalTally.js';
import { TRANSPORT_MODES } from '../../src/systems/transport.js';
import { RR_TRAMPLE_REACH } from '../../src/systems/roleplayRealism/rrRidingHost.js';

const ORC = 7;
/** A Warrior, a crew hand's kind with a bow, and an Orc Shaman, whose kind casts Fire Storm about itself. */
const WARRIOR = 144;
const SHAMAN = 21;
/** The stock Spell Reflection, a ring of which casts it while held. */
const SPELL_REFLECTION = 46;
const told = (stage) => stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));
const flat = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
/** How many of a bot's blows on the room's foes the server refused, as its leave line counts them. */
const refusedOf = (stage, bot) => stage.foes(bot.room)?.seats.get(stage.seat(bot))?.refused ?? 0;

/** Where held foe `h` stands: in a cell, the room's own frame is the world's metres. */
const feetOf = (bot, h) => bot.feetOf(h.key);

test('play tour: under GS_DECLARED=refuse a crew hand of the record’s roster, ashore since the record was read, swings, shoots and casts at a held orc by the server’s rolls until it falls', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000, kit: { crew: [WARRIOR, SHAMAN] } }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 3, here[1], here[2]], leads: 'stay', asks: false });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 150;
  const allies = stage.foes(CELL).allies;
  const kinds = { swing: 0, shaft: 0, spell: 0 };
  bot.brain = (b, now) => {
    if (now - (b.handAt ?? -Infinity) < 900) return;
    b.handAt = now;
    const at = feetOf(b, orc);
    if (!at) return;
    // the hand beside the orc swings; from ten metres off it looses a shaft; the shaman's Fire Storm goes off by it
    const kind = ['swing', 'shaft', 'spell'][(kinds.swing + kinds.shaft + kinds.spell) % 3];
    const beside = [at[0] - 1.2, at[1], at[2]];
    const part = { swing: { n: 1, m: WARRIOR, f: beside }, shaft: { n: 1, m: WARRIOR, f: [at[0] - 10, at[1], at[2]], sh: 1 }, spell: { n: 2, m: SHAMAN, f: beside, sp: SPELL.fireStorm } }[kind];
    b._say({ t: 'ally', i: orc.i, xs: 1, ...part }, now);
    kinds[kind]++;
  };
  assert.ok(await untilFell(stage, orc, 3000), `the orc fell to the crew: ${JSON.stringify(kinds)}\n${story(stage, bot)}`);
  bot.brain = null;
  const state = allies.seats.get(stage.seat(bot));
  t.diagnostic(`${JSON.stringify(kinds)}; ${allies.summary(stage.seat(bot))}`);
  assert.ok(kinds.shaft > 0 && kinds.spell > 0, 'each kind of blow went up');
  assert.equal(state.refused, 0, `no blow of the crew was refused${allies.summary(stage.seat(bot))}`);
  assert.equal(theirs.killedBy, stage.seat(bot), 'the kill is the crew’s player’s');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a companion of a kind the record does not hold is refused; under log it fights a held orc and the log names it', { skip, timeout: 240_000 }, async (t) => {
  for (const declared of ['refuse', 'log']) {
    const stage = await staged(t, { declared });
    const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
    const here = bot.at();
    const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 3, here[1], here[2]], leads: 'stay', asks: false });
    const theirs = stage.serverFoe(CELL, orc.key);
    theirs.entity.maxHealth = theirs.entity.health = 5000;
    for (let k = 0; k < 4; k++) {
      const at = feetOf(bot, orc);
      bot._say({ t: 'ally', i: orc.i, xs: 1, n: 1, m: WARRIOR, f: [at[0] - 1.2, at[1], at[2]] }, stage.clock.now);
      await stage.tick(20);
    }
    const state = stage.foes(CELL).allies.seats.get(stage.seat(bot));
    const lines = stage.lines.map((l) => l.line).filter((l) => l.startsWith('ally: '));
    if (declared === 'refuse') {
      assert.equal(state.landed, 0, 'refused');
      assert.equal(theirs.entity.health, 5000);
      assert.ok(lines.some((l) => l.endsWith('the last for a species none of its record\'s companions is')), lines.join('\n'));
    } else {
      assert.equal(state.refused, 0, 'it fights');
      assert.ok(state.landed === 4 && theirs.entity.health < 5000, `the server rolled its blows: ${theirs.entity.health}`);
      assert.ok(lines.some((l) => /companion of species 144 its record does not list, which GS_DECLARED=refuse refuses$/.test(l)), lines.join('\n'));
    }
    await stage.close();
  }
});

test('play tour: under GS_DECLARED=refuse a held ally shaman’s Fire Storm fells a held orc from the server’s own copy of the shaman; one it does not cast, or one from a page that does not lead it, is refused', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const mate = await stage.enter({ name: NAMES.mage, room: CELL, character: { kind: 'mage', health: 2000 }, home: [CELL_HOME[0] + 4, 0, CELL_HOME[2] - 5] });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 8, here[1], here[2]], leads: 'stay', asks: false });
  const shaman = bot.standHeld({ m: SHAMAN, at: [here[0] + 6, here[1], here[2]], wild: false, leads: 'stay', asks: false, marks: { al: 1 } }, stage.clock.now);
  assert.ok(await stage.until(() => shaman.i != null && shaman.health != null, 300), `the server holds the shaman\n${story(stage, bot)}`);
  const caster = stage.serverFoe(CELL, shaman.key);
  assert.ok(caster.entity.spells?.some((s) => s.index === SPELL.fireStorm), 'the server’s copy of the shaman casts Fire Storm');
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 5000;
  // what the page cannot say: a spell its kind does not cast, and another page's word of the bot's own shaman
  bot._say({ t: 'fcast', i: shaman.i, sp: SPELL.fireball, on: [orc.i] }, stage.clock.now);
  mate._say({ t: 'fcast', i: shaman.i, sp: SPELL.fireStorm, on: [orc.i] }, stage.clock.now);
  await stage.tick(20);
  assert.equal(theirs.entity.health, 5000, 'neither landed');
  assert.deepEqual([refusedOf(stage, bot), refusedOf(stage, mate)], [1, 1], 'each word was refused');
  theirs.entity.maxHealth = theirs.entity.health = 30;
  caster.entity.magicka = caster.entity.maxMagicka = 10_000;
  let casts = 0;
  bot.brain = (b, now) => {
    if (now - (b.castAt ?? -Infinity) < 1500) return;
    b.castAt = now;
    casts++;
    b._say({ t: 'fcast', i: shaman.i, sp: SPELL.fireStorm, on: [orc.i] }, now);
  };
  assert.ok(await untilFell(stage, orc, 2400), `the orc fell to the shaman's Fire Storm after ${casts} casts\n${story(stage, bot)}`);
  bot.brain = null;
  assert.equal(theirs.killedBy, stage.seat(bot), 'an ally’s spell on a foe is its asker’s blow');
  assert.ok(caster.entity.magicka < 10_000, 'each cast was spent off the server’s copy');
  assert.deepEqual(told(stage), []);
  assert.equal(refusedOf(stage, bot), 1, 'no honest cast was refused');
  // the two words above are the leave lines' only refusals, as counted
  honest(t, stage, { allow: refusedBlowsFor(BLOW_REFUSALS.foeSpell, 1) });
});

test('play tour: under GS_DECLARED=refuse a held orc shaman’s spell turned back off a warded player lands on the shaman from the server’s copy; with no ward the server sees, it is refused', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const warded = await stage.enter({ name: NAMES.mage, room: CELL, character: { kind: 'mage', health: 2000, kit: { ring: SPELL_REFLECTION } }, home: CELL_HOME });
  const bare = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: [CELL_HOME[0] + 30, 0, CELL_HOME[2]] });
  const shamanOf = async (bot) => {
    const here = bot.at();
    const h = await heldFoe(stage, bot, { m: SHAMAN, at: [here[0] + 10, here[1], here[2]], leads: 'stay', asks: false });
    const theirs = stage.serverFoe(CELL, h.key);
    theirs.entity.maxHealth = theirs.entity.health = 5000;
    theirs.entity.magicka = 10_000;
    return { h, theirs };
  };
  const a = await shamanOf(warded);
  const b = await shamanOf(bare);
  warded._say({ t: 'fcast', i: a.h.i, sp: SPELL.fireStorm, on: [], rf: 1 }, stage.clock.now);
  bare._say({ t: 'fcast', i: b.h.i, sp: SPELL.fireStorm, on: [], rf: 1 }, stage.clock.now);
  await stage.tick(20);
  t.diagnostic(`the warded player's shaman ${a.theirs.entity.health}, the bare one's ${b.theirs.entity.health}`);
  assert.ok(a.theirs.entity.health < 5000, 'the spell landed on its caster');
  assert.equal(b.theirs.entity.health, 5000, 'no ward the server sees, no spell turned back');
  assert.deepEqual(told(stage), []);
  assert.deepEqual([refusedOf(stage, warded), refusedOf(stage, bare)], [0, 1], 'only the bare fighter’s word was refused');
  honest(t, stage, { allow: [/took a held foe's blow its page did not ask for/, ...refusedBlowsFor(BLOW_REFUSALS.foeSpell, 1)] });
});

test('play tour: under GS_DECLARED=refuse a rider’s charge into a held orc is the server’s roll from the rider’s sheet, once a foe; a charge on foot is refused', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000 }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 30, here[1], here[2]], leads: 'stay', asks: false });
  const walked = await heldFoe(stage, bot, { m: ORC, at: [here[0] - 4, here[1], here[2] + 2], leads: 'stay', asks: false });
  const theirs = stage.serverFoe(CELL, orc.key);
  const other = stage.serverFoe(CELL, walked.key);
  theirs.entity.maxHealth = theirs.entity.health = other.entity.maxHealth = other.entity.health = 5000;
  // on foot, standing by the orc: no mount explains a charge
  bot._say({ t: 'charge', i: walked.i }, stage.clock.now);
  await stage.tick(10);
  assert.equal(other.entity.health, 5000, 'a charge on foot is refused');
  // mounted at a run, straight through the other orc
  bot.motor.setTransportMode(TRANSPORT_MODES.Horse);
  bot.run = true;
  const through = feetOf(bot, orc);
  bot.goal = [through[0] + 20, through[1], through[2]];
  let charges = 0;
  bot.brain = (b, now) => {
    const at = feetOf(b, orc);
    if (at && flat(b.at(), at) <= RR_TRAMPLE_REACH && charges < 2) {
      charges++;
      b._say({ t: 'charge', i: orc.i }, now);
    }
  };
  assert.ok(await stage.until(() => charges >= 2, 600), `the rider reached the orc\n${story(stage, bot)}`);
  await stage.tick(10);
  bot.brain = null;
  const took = 5000 - theirs.entity.health;
  t.diagnostic(`the charge took ${took}`);
  assert.ok(took > 0, `the charge landed\n${story(stage, bot)}`);
  assert.ok(theirs.charged, 'and the foe is charged once');
  assert.equal(refusedOf(stage, bot), 2, 'the charge on foot and the second charge of one foe were refused');
  assert.deepEqual(told(stage), []);
  honest(t, stage, { allow: [/took a held foe's blow its page did not ask for/, ...refusedBlowsFor(BLOW_REFUSALS.charge, 2)] });
});
