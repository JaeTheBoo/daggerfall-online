// The play tour under GS_DECLARED=refuse, for the powers a worn piece answers a blow with (game-server/src/
// seatPowers.js). A fighter who swings Earthshaker at a held orc shakes the orc beside it by the server's quake,
// and one in thorned plate wears down the held orc that strikes it by the server's thorns; Ruhn's Cleave and Spite
// of the Spurned do the same from a set worn at the seat's Renown. No page tells a number, so nothing is refused,
// and the struck foes fall or wear down as they did when the page landed the powers.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CELL, CELL_HOME } from '../../tools/lib/playStage.mjs';
import { staged, skip, story, honest, heldFoe, untilFell, NAMES } from '../../tools/lib/playTour.mjs';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';

const ORC = 7;
const told = (stage) => stage.lines.map((l) => l.line).filter((l) => l.startsWith('declared: '));
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
function legendary(id) {
  const rec = LR.legendaryById(id);
  return Object.assign(LR.applyRarity(createWeapon(rec.templates[0], 3, () => 0.5), 'legendary', lcg(1), [rec]), { isIdentified: true });
}
const thorned = (t) => Object.assign(mintCondition({ group: 'Armor', templateIndex: t, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { rarity: 'rare', affixes: [{ id: 'thorns', value: 5 }], isIdentified: true });
const followUps = (bot) => bot.heardLog.filter((h) => h.f?.t === 'fu').map((h) => h.f);

test('play tour: under GS_DECLARED=refuse Earthshaker’s quake on a held orc shakes the held orc beside it by the server’s roll, and the page hears each number by the power’s name', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000, kit: { worn: [legendary('orsiniums-anvil')] } }, home: CELL_HOME });
  const here = bot.at();
  const struck = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay' });
  const beside = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2] + 2], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, struck.key);
  const next = stage.serverFoe(CELL, beside.key);
  theirs.entity.maxHealth = theirs.entity.health = 120;
  next.entity.maxHealth = next.entity.health = 5000;
  bot.brain = (b, now) => b.swingAt(struck.key, now);
  assert.ok(await untilFell(stage, struck, 3000), `the struck orc fell\n${story(stage, bot)}`);
  bot.brain = null;
  const shaken = 5000 - next.entity.health;
  assert.ok(shaken > 0, 'the orc beside it took the quake, struck by no swing');
  const heard = followUps(bot);
  assert.ok(heard.length > 0 && heard.every((f) => f.w === 'Earthshaker' && f.i === beside.i), JSON.stringify(heard));
  assert.equal(heard.reduce((n, f) => n + f.d, 0), shaken, 'what the page heard is what the orc beside took');
  assert.equal(next.by, stage.seat(bot), 'and the quake is the fighter’s blow');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a held orc that strikes a fighter in thorned plate is worn down by the server’s thorns, and never killed by them', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 4000, kit: { worn: [thorned(102), thorned(107)] } }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.2, here[1], here[2]], leads: 'stay', asks: true });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 25;
  const hurt = () => bot.heardLog.filter((h) => h.f?.t === 'harm' && h.f.dmg > 0).length;
  assert.ok(await stage.until(() => hurt() >= 4, 3000), `the orc struck the fighter\n${story(stage, bot)}`);
  assert.ok(theirs.entity.health < 25, `the thorns wore it down: ${theirs.entity.health}`);
  assert.ok(theirs.entity.health >= 1 && !theirs.dead, 'but never killed it');
  assert.equal(theirs.by, stage.seat(bot), 'the thorns are the fighter’s');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

const setPiece = (t, set) => Object.assign(mintCondition({ group: 'Armor', templateIndex: t, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set, party: 1, xp: 0 }, isIdentified: true });
const fourOf = (set) => [107, 106, 105, 102].map((t) => setPiece(t, set));

test('play tour: under GS_DECLARED=refuse Ruhn’s Cleave shares a fighter’s sword blow at a held orc with the held orc beside it by the server’s roll', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 2000, renown: 1, kit: { worn: fourOf('ruhn') } }, home: CELL_HOME });
  const here = bot.at();
  const struck = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2]], leads: 'stay' });
  const beside = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.5, here[1], here[2] + 1.5], leads: 'stay' });
  const theirs = stage.serverFoe(CELL, struck.key);
  const next = stage.serverFoe(CELL, beside.key);
  theirs.entity.maxHealth = theirs.entity.health = 120;
  next.entity.maxHealth = next.entity.health = 5000;
  bot.brain = (b, now) => b.swingAt(struck.key, now);
  assert.ok(await untilFell(stage, struck, 3000), `the struck orc fell\n${story(stage, bot)}`);
  bot.brain = null;
  assert.ok(next.entity.health < 5000, 'the orc beside it took the Cleave’s share, struck by no swing');
  assert.equal(next.by, stage.seat(bot), 'and the share is the fighter’s blow');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});

test('play tour: under GS_DECLARED=refuse a held orc that strikes a fighter in Malacath’s Bulwark is paid Spite’s share by the server, and never killed by it', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { declared: 'refuse' });
  const bot = await stage.enter({ name: NAMES.fighter, room: CELL, character: { kind: 'fighter', health: 4000, renown: 1, kit: { worn: fourOf('malacath') } }, home: CELL_HOME });
  const here = bot.at();
  const orc = await heldFoe(stage, bot, { m: ORC, at: [here[0] + 1.2, here[1], here[2]], leads: 'stay', asks: true });
  const theirs = stage.serverFoe(CELL, orc.key);
  theirs.entity.maxHealth = theirs.entity.health = 25;
  const hurt = () => bot.heardLog.filter((h) => h.f?.t === 'harm' && h.f.dmg > 0 && h.f.w).length;
  assert.ok(await stage.until(() => hurt() >= 4, 3000), `the orc struck the fighter\n${story(stage, bot)}`);
  assert.ok(theirs.entity.health < 25, `Spite wore it down: ${theirs.entity.health}`);
  assert.ok(theirs.entity.health >= 1 && !theirs.dead, 'but never killed it');
  assert.equal(theirs.by, stage.seat(bot), 'Spite is the fighter’s');
  assert.deepEqual(told(stage), []);
  honest(t, stage);
});
