// Play tests of what a character wears (game-server/src/seatWear.js): scripted players (tools/lib/playBot.mjs) on a
// stage (tools/lib/playStage.mjs), a real game server in this process reached over real sockets. A bot puts a piece
// on as a page does, its page tells the server, and the scenario reads the server's own copy of the character, what
// its next blow is rolled with, and what another player in the room is told it wears.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openStage, HOLD } from '../../tools/lib/playStage.mjs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { weaponOf } from '../../game-server/src/foes.js';
import { WEAR_WAIT_MS } from '../../game-server/src/seatWear.js';
import { createWeapon, armorOfMaterial, ARMOR_MATERIAL } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { equipItem, EQUIP_SLOTS, equipTableOf, armorValuesOf } from '../../src/systems/equip.js';
import { BODY_PARTS } from '../../src/systems/armorMaterials.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { liveStat } from '../../src/systems/statMods.js';
import { SKILLS } from '../../src/systems/skills.js';
import { hitHand } from '../../src/net/gsWire.js';
import { wornOf } from '../../src/systems/wearLaw.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);

const DAEDRIC = 9;
const CUIRASS = 102;
const AMULET = 133;
/** A blade better than the stock Silver Longsword, of another skill, so the blow it is rolled with is plain to see. */
const axe = () => createWeapon(WEAPONS.War_Axe, DAEDRIC, () => 0.5);
const cuirass = () => armorOfMaterial(CUIRASS, ARMOR_MATERIAL.PLATE_BASE + DAEDRIC);
const amulet = () => mintCondition({ group: 'Jewellery', templateIndex: AMULET, name: 'Amulet', flags: 0, rarity: 'magic', affixes: [{ id: 'stat', param: 'strength', value: 10 }] });
const kit = (pack) => ({ level: 10, health: 400, kit: { ids: true, pack } });

async function staged(t) {
  const stage = await openStage({ arena2: ARENA2, files });
  t.after(() => stage.close());
  return stage;
}

const pieceOf = (entity, group, template) => entity.items.find((it) => it.group === group && it.templateIndex === template);
const handOf = (entity) => equipTableOf(entity)[EQUIP_SLOTS.RightHand];
/** The server's answer to the bot's latest worn set, once it came. */
const answered = (bot) => bot.wornAnswers.find((a) => a.q === bot.wearQ) ?? null;

/** The bot puts its pieces on as a page does, and tells the server: the ticks until the server answered. */
async function putOn(stage, bot, pieces) {
  for (const it of pieces) equipItem(bot.entity, it);
  assert.ok(bot.wear(stage.clock.now), 'the page tells the server the new set');
  assert.ok(await stage.until(() => answered(bot), 400), 'the server answers it');
  return answered(bot);
}

/** The uses of `skill` the server counted for the bot's character: sent to its home, and still to send. */
function usesOf(stage, bot, skill) {
  const sent = stage.events.filter((e) => e.ci === bot.ci && e.k === 'use').reduce((n, e) => n + (e.u?.[skill] ?? 0), 0);
  return sent + (stage.seat(bot)?.events?.uses.get(skill) ?? 0);
}

/** The bot swings at the nearest foe it can reach, its swing naming `blade`, until the server's verdict lands one. */
async function blowWith(stage, bot, blade) {
  const before = bot.swings.size;
  let key = null;
  bot.brain = (b, now) => {
    key ??= b.hostile((k) => b.sees(k))[0] ?? null;
    if (!key || b.foes.get(key)?.dead) return void (key = null);
    b.goal = b.farOf(key) > b.play.meleeM - 0.3 ? b.feetOf(key) : null;
    if (b.farOf(key) <= b.play.meleeM) b.swingAt(key, now, hitHand(blade));
  };
  const landed = () => [...bot.swings.values()].slice(before).some((s) => s.verdict && s.verdict.d > 0);
  for (let k = 0; k < 1200 && !landed(); k++) {
    await stage.tick();
    if (!key && k % 40 === 39) {
      const next = bot.hostile().find((f) => stage.spotBy(bot, f, 1.5));
      if (next) bot.placeAt(stage.spotBy(bot, next, 1.5), stage.clock.now);
    }
  }
  bot.brain = null;
  bot.goal = null;
  return landed();
}

test('play wear: a fighter puts on a stronger blade, plate and an amulet, and the server’s copy wears each at once: its blow, its guard and its Strength', { skip, timeout: 180_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Wearer', room: HOLD, character: kit([axe(), cuirass(), amulet()]) });
  await stage.tick(4);
  const sheet = () => stage.seat(bot).sheet;
  assert.equal(weaponOf(sheet()).templateIndex, WEAPONS.Longsword, 'the record’s blade is in the server’s hand');
  const chest = armorValuesOf(sheet())[BODY_PARTS.Chest];
  const strength = liveStat(sheet(), 'strength');
  const blade = pieceOf(bot.entity, 'Weapons', WEAPONS.War_Axe);
  const was = handOf(bot.entity);
  const said = await putOn(stage, bot, [blade, pieceOf(bot.entity, 'Armor', CUIRASS), pieceOf(bot.entity, 'Jewellery', AMULET)]);
  assert.equal(said.ok, true, JSON.stringify(said));
  assert.deepEqual(wornOf(sheet()), wornOf(bot.entity), 'the server’s copy wears what the page wears');
  assert.equal(weaponOf(sheet()).uid, blade.uid, 'the new blade is in the server’s hand');
  // the guard a foe's blow is rolled against, and the attribute the amulet raises, are the page's own on the server
  assert.ok(armorValuesOf(sheet())[BODY_PARTS.Chest] < chest, 'the plate guards the chest on the server');
  assert.equal(armorValuesOf(sheet())[BODY_PARTS.Chest], armorValuesOf(bot.entity)[BODY_PARTS.Chest], 'as on the page');
  assert.equal(liveStat(sheet(), 'strength'), strength + 10, 'the amulet’s Strength counts on the server');
  assert.equal(liveStat(sheet(), 'strength'), liveStat(bot.entity, 'strength'), 'as on the page');
  // the next blow is rolled with the new blade: an Axe use, no Long Blade
  const [axes, longs] = [usesOf(stage, bot, SKILLS.Axe), usesOf(stage, bot, SKILLS.LongBlade)];
  assert.ok(await blowWith(stage, bot, blade), 'a blow landed');
  assert.ok(usesOf(stage, bot, SKILLS.Axe) > axes, 'the server rolled it with the axe');
  assert.equal(usesOf(stage, bot, SKILLS.LongBlade), longs, 'and not with the blade it took off');
  // a swing that names the blade left in the pack is rolled with the blade in the hand, which the server holds
  const [axes2, longs2] = [usesOf(stage, bot, SKILLS.Axe), usesOf(stage, bot, SKILLS.LongBlade)];
  assert.ok(await blowWith(stage, bot, was), 'a blow landed');
  assert.ok(usesOf(stage, bot, SKILLS.Axe) > axes2, 'a swing naming a piece not in the hand is rolled with the hand’s');
  assert.equal(usesOf(stage, bot, SKILLS.LongBlade), longs2);
  assert.deepEqual(stage.linesOf(bot).filter((l) => l.startsWith('wear:')), [], 'nothing was refused');
  // the home is told the set the server laid, so the next room reads it
  const told = stage.events.filter((e) => e.ci === bot.ci && e.k === 'wear').at(-1);
  assert.deepEqual(told?.worn, wornOf(sheet()));
  assert.deepEqual(stage.audit(), [], stage.report());
});

test('play wear: another player in the room is told what the server holds the character wears, and sees the new blade at once', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Wearer', room: HOLD, character: kit([axe()]) });
  const other = await stage.enter({ name: 'Watcher', room: HOLD, character: kit([]) });
  await stage.tick(4);
  const handSeen = () => other.kits.get(bot.rid)?.find((r) => r.equipSlot === EQUIP_SLOTS.RightHand) ?? null;
  assert.equal(handSeen()?.templateIndex, WEAPONS.Longsword, 'told at its join what the other wears');
  assert.equal(bot.kits.get(other.rid)?.find((r) => r.equipSlot === EQUIP_SLOTS.RightHand)?.templateIndex, WEAPONS.Longsword, 'and the other way about');
  const said = await putOn(stage, bot, [pieceOf(bot.entity, 'Weapons', WEAPONS.War_Axe)]);
  assert.equal(said.ok, true);
  await stage.tick(2);
  assert.deepEqual([handSeen()?.templateIndex, handSeen()?.material], [WEAPONS.War_Axe, DAEDRIC], 'the other sees the new blade');
  await stage.drop(bot);
  await stage.tick(2);
  assert.equal(other.kits.has(bot.rid), false, 'and is told when the character leaves');
  assert.deepEqual(stage.audit(), [], stage.report());
});

test('play wear: a piece bought in the room and worn at once is worn on the server once its home has it', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Buyer', room: HOLD, character: kit([]) });
  await stage.tick(4);
  const bought = { ...axe(), uid: 'b0b0b0b0b0b0b0b0' };
  bot.entity.items.push(structuredClone(bought));
  const piece = bot.entity.items.at(-1);
  equipItem(bot.entity, piece, EQUIP_SLOTS.RightHand);
  assert.ok(bot.wear(stage.clock.now));
  const sentAt = stage.clock.now;
  await stage.tick(6);
  assert.equal(answered(bot), null, 'the server waits on a piece its copy does not hold yet');
  // the home takes the bought piece into its save a moment later: the server's next read of the record finds it
  const save = JSON.parse(stage.saveOf(bot.ci));
  save.items.push(structuredClone(bought));
  stage.setSave(bot.ci, JSON.stringify(save));
  assert.ok(await stage.until(() => answered(bot), 400), 'answered');
  assert.equal(answered(bot).ok, true, JSON.stringify(answered(bot)));
  assert.ok(stage.clock.now - sentAt < WEAR_WAIT_MS, 'within the wait');
  assert.equal(weaponOf(stage.seat(bot).sheet)?.uid, bought.uid, 'the bought blade is in the server’s hand');
  assert.equal(handOf(bot.entity), piece, 'and stays in the page’s');
  assert.deepEqual(stage.audit(), [], stage.report());
});

test('play wear: a set naming a piece the character does not own is refused and undone, and so is one the slot rule refuses', { skip, timeout: 120_000 }, async (t) => {
  const stage = await staged(t);
  const bot = await stage.enter({ name: 'Forger', room: HOLD, character: kit([amulet()]) });
  await stage.tick(4);
  const blade = handOf(bot.entity);
  // a blade made up on the page: its home never had it
  bot.entity.items.push({ ...axe(), uid: 'f0f0f0f0f0f0f0f0' });
  const forged = bot.entity.items.at(-1);
  equipItem(bot.entity, forged, EQUIP_SLOTS.RightHand);
  assert.ok(bot.wear(stage.clock.now));
  assert.ok(await stage.until(() => answered(bot), Math.ceil(WEAR_WAIT_MS / 50) + 100), 'answered once the wait is out');
  assert.deepEqual([answered(bot).ok, answered(bot).why], [false, 'unheld']);
  assert.equal(handOf(bot.entity), blade, 'the page lays the server’s blade back in the hand');
  assert.equal(forged.equipSlot ?? null, null, 'and the made-up one comes off');
  assert.equal(weaponOf(stage.seat(bot).sheet)?.uid, blade.uid, 'the server’s hand never held it');
  // an amulet in the right hand, as a page bent to the wire would say it
  const neck = pieceOf(bot.entity, 'Jewellery', AMULET);
  bot.wornSent = null;
  bot.wearQ++;
  bot.send({ t: 'wear', q: bot.wearQ, worn: [[neck.uid, EQUIP_SLOTS.RightHand]] });
  assert.ok(await stage.until(() => answered(bot), 100));
  assert.deepEqual([answered(bot).ok, answered(bot).why], [false, 'slot']);
  assert.equal(weaponOf(stage.seat(bot).sheet)?.uid, blade.uid, 'the server’s hand is as it was');
  assert.equal(handOf(bot.entity), blade, 'and so is the page’s');
  assert.equal(stage.linesOf(bot).filter((l) => /refused a worn set/.test(l)).length, 2, 'the log says each');
  assert.deepEqual(stage.audit({ allow: [/refused a worn set/] }), [], stage.report());
});
