// The five gathering slots as both pack windows show them: what each slot offers (src/systems/gatheringPanel.js), the
// enhanced pack's Tools socket and its window (gatheringWindow.js), and the classic pack's door and lists
// (src/ui/native/gatheringPickers.js), each pressed as a player presses it.
import { keydown as dispatchKeydown } from '../../chargenDom.mjs';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { GATHERING_SLOT_BY_NAME, GATHERING_TOOL } from '../../../src/characters/gatheringSlots.js';
import { gatheringSlotViews, carriesTools, shelfTool } from '../../../src/systems/gatheringPanel.js';
import { equipItem } from '../../../src/systems/equip.js';
import { createForagingItem } from '../../../src/systems/foraging/foragingInstall.js';
import { itemLongName } from '../../../src/systems/item/itemInfo.js';
import { installSmithing, mintFieldRepairKit } from '../../../src/systems/smithItems.js';
import { mountEnhancedInventory } from '../../../src/ui/enhanced/enhancedInventory.js';
import { ListPickerWindow, _setListPickerArtForTests } from '../../../src/ui/listPicker.js';
import { onGatheringDoor } from '../../../src/ui/native/gatheringPickers.js';
import { NativeInventoryWindow } from '../../../src/ui/native/nativeInventory.js';
import { element } from '../../../src/ui/domElement.js';
import { SETTLE_MS, stationWindowOpen } from '../../../src/ui/professions/stationWindow.js';

installSmithing();

const body = globalThis.document.body;
const { GatheringAxe, GatheringPick, GatheringHerbs } = GATHERING_SLOT_BY_NAME;
/** A Magic tool with `uses` of its uses left. */
const affixed = (template, uses) => {
  const tool = createForagingItem(template);
  return { ...tool, rarity: 'magic', affixes: [{ id: 'longWear', value: 25 }], currentCondition: uses };
};
/** A character with a worn Magic Pick-Axe equipped, and a Wood-Axe and a Repair Kit in the pack. */
function gatherer({ uses = 0 } = {}) {
  const pick = affixed(GATHERING_TOOL.PickAxe, 20);
  const axe = affixed(GATHERING_TOOL.WoodAxe, 30);
  const kit = mintFieldRepairKit();
  const entity = { name: 'Aelwyn', career: { name: 'Ranger' }, stats: { strength: 50, endurance: 48 }, goldPieces: 0 };
  entity.items = [pick, axe, kit];
  equipItem(entity, pick);
  pick.currentCondition = uses;
  return { entity, pick, axe, kit };
}
const slotsOf = (entity) => entity.equip.slots;

afterEach(() => _setListPickerArtForTests(null));

test("each slot shows its tool, the pack's tools for it and the kit that would repair it", () => {
  const { entity, pick, axe, kit } = gatherer();
  const sickle = createForagingItem(GATHERING_TOOL.Sickle);
  const basket = createForagingItem(GATHERING_TOOL.Basket);
  entity.items.push(sickle, basket);
  const views = gatheringSlotViews(entity, entity.items);
  assert.equal(views.length, 5);
  const at = (slot) => views.find((view) => view.slot === slot);
  assert.deepEqual([at(GatheringPick).tool, at(GatheringPick).needsRepair, at(GatheringPick).kit], [pick, true, kit]);
  assert.deepEqual(at(GatheringPick).choices, [pick]);
  assert.deepEqual([at(GatheringAxe).tool, at(GatheringAxe).choices], [null, [axe]]);
  assert.deepEqual(at(GatheringHerbs).choices, [sickle, basket], 'a sickle and a basket share the herb slot');
  assert.equal(at(GatheringHerbs).needsRepair, false);
  assert.equal(shelfTool(views), pick);
  assert.equal(shelfTool(gatheringSlotViews({}, [])), null);
  assert.deepEqual([carriesTools(entity.items), carriesTools([kit])], [true, false]);
});

test('a whole tool, and a plain one, ask for no kit', () => {
  const { entity, pick } = gatherer({ uses: 0 });
  pick.currentCondition = pick.maxCondition;
  const whole = gatheringSlotViews(entity, entity.items).find((view) => view.slot === GatheringPick);
  assert.deepEqual([whole.needsRepair, whole.kit], [false, null]);
  const plain = createForagingItem(GATHERING_TOOL.PickAxe);
  equipItem(entity, plain);
  plain.currentCondition = 1;
  assert.equal(gatheringSlotViews(entity, entity.items).find((view) => view.slot === GatheringPick).needsRepair, false);
});

/** The enhanced pack in the body, and presses on it. */
function standPack(entity, run) {
  globalThis.location = { search: '?skin=enhanced' };
  const host = element('div');
  body.append(host);
  let exits = 0;
  const view = mountEnhancedInventory(host, { entity, items: () => entity.items, onExit: () => (exits += 1) });
  let time = 900_000;
  const press = (node) =>
    node.onclick({ timeStamp: (time += 1000), detail: 1, stopPropagation() {}, preventDefault() {} });
  const socket = () => host.querySelectorAll('.wornsock').find((node) => node.dataset.gathering === '');
  const box = () => body.children.find((node) => node.classList?.contains('gathering')) ?? null;
  try {
    run({ host, press, socket, box, exits: () => exits });
  } finally {
    for (const button of box()?.querySelectorAll('.act') ?? []) if (button.textContent === 'Close') press(button);
    view.unmount();
    host.remove();
    delete globalThis.location;
  }
}
const allText = (node) => `${node.textContent ?? ''}${(node.children ?? []).map(allText).join(' ')}`;

test('the enhanced pack: the Tools socket opens the window, whose presses equip, repair and take off', () => {
  const { entity, pick, axe, kit } = gatherer();
  standPack(entity, ({ press, socket, box }) => {
    assert.equal(socket().title, 'Gathering tools: 1 of 5 slots filled');
    press(socket());
    assert.ok(stationWindowOpen(), 'the window stands');
    const cards = () => box().querySelectorAll('.gather-slot');
    assert.equal(cards().length, 5);
    const cardOf = (name) => cards().find((card) => allText(card).includes(name));
    assert.ok(allText(cardOf('Pick')).includes('Worn out'), allText(cardOf('Pick')));

    press(
      cardOf('Pick')
        .querySelectorAll('.act')
        .find((button) => button.textContent === 'Repair'),
    );
    assert.equal(pick.currentCondition, pick.maxCondition, 'the kit made it whole');
    assert.ok(!entity.items.includes(kit), 'the kit is spent');
    assert.equal(cardOf('Pick').querySelectorAll('.act').length, 0, 'nothing left to repair');

    press(cardOf('Axe').querySelector('.gather-well'));
    const rows = box().querySelectorAll('.gather-row');
    assert.equal(rows.length, 1);
    press(rows[0]);
    assert.equal(slotsOf(entity)[GatheringAxe], axe, 'the Wood-Axe is in its slot');
    assert.equal(cards().length, 5, 'and the five cards are back');

    press(cardOf('Pick').querySelector('.gather-well'));
    press(
      box()
        .querySelectorAll('.act')
        .find((button) => button.textContent === 'Take it off'),
    );
    assert.equal(slotsOf(entity)[GatheringPick], null);
    assert.ok(entity.items.includes(pick), "it is the pack's still");
  });
});

test("the pack's keys wait while the window stands over it", (t) => {
  let now = 1000;
  t.mock.method(globalThis.performance, 'now', () => now);
  const { entity } = gatherer();
  standPack(entity, ({ press, socket, exits }) => {
    press(socket());
    now += SETTLE_MS;
    dispatchKeydown('Escape', undefined, { stopImmediatePropagation() {} });
    assert.equal(stationWindowOpen(), false, 'Escape shuts the window');
    assert.equal(exits(), 0, 'and not the pack under it');
  });
});

test("the classic pack: the door opens the five slots, and a slot its tool and the pack's tools", () => {
  const { entity, pick, axe, kit } = gatherer();
  const icons = { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() };
  const window = new NativeInventoryWindow({ entity, items: () => entity.items, icons });
  assert.equal(onGatheringDoor(entity.items, 60, 18), false, "no door without the list's art");
  _setListPickerArtForTests({ base: { w: 200, h: 128 } });
  assert.equal(onGatheringDoor([kit], 60, 18), false, 'nor for a character with no tool');
  const openSlot = (index) => {
    window.click(60, 18);
    assert.ok(window.inputBox instanceof ListPickerWindow);
    window.inputBox.selectedIndex = index;
    window.input('Enter');
    return window.inputBox;
  };
  const choose = (index) => {
    window.inputBox.selectedIndex = index;
    window.input('Enter');
  };
  window.click(60, 18);
  assert.deepEqual(window.inputBox.items.slice(0, 3), ['Axe: Empty', 'Pick: Magic Pick-Axe 0%', 'Herbs: Empty']);
  window.input('Escape');
  assert.equal(window.inputBox, null);

  const pickRows = openSlot(1).items;
  assert.deepEqual(pickRows, ['Look at it', 'Take it off', `Repair: ${itemLongName(kit)}`]);
  choose(2);
  assert.equal(pick.currentCondition, pick.maxCondition);
  window.boxes = [];
  assert.equal(openSlot(0).items[0], `Magic Wood-Axe ${Math.round((30 / axe.maxCondition) * 100)}%`);
  choose(0);
  assert.equal(slotsOf(entity)[GatheringAxe], axe);
  openSlot(1);
  choose(1);
  assert.equal(
    slotsOf(entity)[GatheringPick],
    null,
    'taken off: the doll and the accessory buttons reach no such slot',
  );
  assert.deepEqual(openSlot(3).items, ['You carry no tool for this slot.']);
});
