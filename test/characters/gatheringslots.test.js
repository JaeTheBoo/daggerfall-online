// The Gathering group of the equip table: five slots past the body's 27. A tool goes in its own slot, takes no hand,
// counts as no armour, and is not drawn on the character or sent to other players.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  GATHERING_SLOTS,
  GATHERING_TOOL,
  gatheringSlotOf,
  isGatheringSlot,
  isGatheringTool,
} from '../../src/characters/gatheringSlots.js';
import { EQUIP_SLOTS, EQUIP_SLOT_COUNT } from '../../src/characters/paperdoll/paperdoll.js';
import { ITEM_EQUIP_SLOTS } from '../../src/systems/item/itemFields.js';
import { composeLook } from '../../src/net/remotePlayers.js';
import { hotbarKindOf } from '../../src/systems/quickslots.js';
import { equipItem, isEquipped, rebuildEquipState, unequipSlot } from '../../src/systems/equip.js';

const tool = (templateIndex, extra = {}) => ({ group: 'UselessItems2', templateIndex, name: 'Tool', ...extra });

test('the five slots follow the body, and the table, the saved mark and the slot list agree on the count', () => {
  assert.deepEqual(
    GATHERING_SLOTS.map((entry) => entry.slot),
    [27, 28, 29, 30, 31],
  );
  assert.equal(EQUIP_SLOT_COUNT, 32);
  assert.equal(ITEM_EQUIP_SLOTS, EQUIP_SLOT_COUNT);
  for (const { name, slot } of GATHERING_SLOTS) assert.equal(EQUIP_SLOTS[name], slot);
  assert.ok(isGatheringSlot(EQUIP_SLOTS.GatheringPick));
  assert.equal(isGatheringSlot(EQUIP_SLOTS.Feet), false);
});

test('each tool has one slot: the Sickle and the Basket share theirs, and a Spade has none', () => {
  assert.equal(gatheringSlotOf(GATHERING_TOOL.WoodAxe), EQUIP_SLOTS.GatheringAxe);
  assert.equal(gatheringSlotOf(GATHERING_TOOL.PickAxe), EQUIP_SLOTS.GatheringPick);
  assert.equal(gatheringSlotOf(GATHERING_TOOL.Sickle), EQUIP_SLOTS.GatheringHerbs);
  assert.equal(gatheringSlotOf(GATHERING_TOOL.Basket), EQUIP_SLOTS.GatheringHerbs);
  assert.equal(gatheringSlotOf(GATHERING_TOOL.FishingNet), EQUIP_SLOTS.GatheringNet);
  assert.equal(gatheringSlotOf(GATHERING_TOOL.SkinningKnife), EQUIP_SLOTS.GatheringKnife);
  assert.equal(gatheringSlotOf(1606), null);
  assert.equal(isGatheringTool(tool(1606)), false);
  assert.equal(isGatheringTool({ group: 'Weapons', templateIndex: GATHERING_TOOL.PickAxe }), false);
});

test('a tool is equipped in its slot, the last one of its kind comes off, and the hands and armour do not change', () => {
  const pick = tool(GATHERING_TOOL.PickAxe);
  const otherPick = tool(GATHERING_TOOL.PickAxe);
  const basket = tool(GATHERING_TOOL.Basket);
  const sword = { group: 'Weapons', templateIndex: 119, material: 0, name: 'Longsword' };
  const entity = { items: [pick, otherPick, basket, sword], stats: {} };
  rebuildEquipState(entity);
  equipItem(entity, sword);
  const armorBefore = JSON.stringify(entity.armorValues ?? null);
  equipItem(entity, pick);
  equipItem(entity, basket);
  assert.equal(entity.equip.slots[EQUIP_SLOTS.GatheringPick], pick);
  assert.equal(entity.equip.slots[EQUIP_SLOTS.GatheringHerbs], basket);
  assert.equal(entity.equip.slots[EQUIP_SLOTS.RightHand], sword, 'the weapon stays in hand');
  assert.equal(JSON.stringify(entity.armorValues ?? null), armorBefore, 'a tool is no armour');
  equipItem(entity, otherPick);
  assert.equal(entity.equip.slots[EQUIP_SLOTS.GatheringPick], otherPick);
  assert.equal(isEquipped(pick), false);
  unequipSlot(entity, EQUIP_SLOTS.GatheringPick);
  assert.equal(entity.equip.slots[EQUIP_SLOTS.GatheringPick], null);
});

test('an equipped tool stays equipped through a load of the table', () => {
  const net = tool(GATHERING_TOOL.FishingNet, { equipSlot: EQUIP_SLOTS.GatheringNet });
  const slots = rebuildEquipState({ items: [net] });
  assert.equal(slots[EQUIP_SLOTS.GatheringNet], net);
});

test('other players are sent no tool, and a tool on the hotbar is used, never worn', () => {
  const pick = tool(GATHERING_TOOL.PickAxe);
  const entity = { items: [pick], stats: {}, gender: 'male', race: 'Breton' };
  rebuildEquipState(entity);
  equipItem(entity, pick);
  const look = composeLook(entity, { eotbSet: null, layered: false });
  assert.equal(JSON.stringify(look).includes(String(GATHERING_TOOL.PickAxe)), false);
  assert.equal(hotbarKindOf(pick), 'use');
});
