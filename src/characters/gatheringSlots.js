// @ts-check
// The Gathering group of the equip table: five slots after the body's 27, one for each kind of gathering tool. A tool
// gives its affixes from its slot alone. It is no armour, takes no hand and is not drawn on the character. A leaf with no
// imports: the equip table, the node laws and the account service all read it.

/** The template of each gathering tool. The Spade is not one: it gathers nothing. */
export const GATHERING_TOOL = Object.freeze({
  WoodAxe: 1600,
  PickAxe: 1601,
  Sickle: 1602,
  FishingNet: 1603,
  Basket: 1607,
  SkinningKnife: 603,
});

/** The five slots, in the group's order: each one's place in the equip table and the tools it takes. */
export const GATHERING_SLOTS = Object.freeze([
  Object.freeze({ name: 'GatheringAxe', slot: 27, takes: Object.freeze([GATHERING_TOOL.WoodAxe]) }),
  Object.freeze({ name: 'GatheringPick', slot: 28, takes: Object.freeze([GATHERING_TOOL.PickAxe]) }),
  Object.freeze({
    name: 'GatheringHerbs',
    slot: 29,
    takes: Object.freeze([GATHERING_TOOL.Sickle, GATHERING_TOOL.Basket]),
  }),
  Object.freeze({ name: 'GatheringNet', slot: 30, takes: Object.freeze([GATHERING_TOOL.FishingNet]) }),
  Object.freeze({ name: 'GatheringKnife', slot: 31, takes: Object.freeze([GATHERING_TOOL.SkinningKnife]) }),
]);

/** The slots by name, as the equip table's own list spells them. */
export const GATHERING_SLOT_BY_NAME = Object.freeze(
  Object.fromEntries(GATHERING_SLOTS.map(({ name, slot }) => [name, slot])),
);

const SLOT_OF_TOOL = new Map(
  GATHERING_SLOTS.flatMap(({ slot, takes }) =>
    takes.map((template) => /** @type {[number, number]} */ ([template, slot])),
  ),
);

/** The group every gathering tool is of. */
const TOOL_GROUP = 'UselessItems2';

/**
 * The equip slot a tool of template `templateIndex` goes in, or null where it is no gathering tool.
 * @param {unknown} templateIndex @returns {number | null}
 */
export const gatheringSlotOf = (templateIndex) => SLOT_OF_TOOL.get(/** @type {number} */ (templateIndex)) ?? null;

/** Whether `slot` is one of the five. @param {unknown} slot @returns {boolean} */
export const isGatheringSlot = (slot) => GATHERING_SLOTS.some((entry) => entry.slot === slot);

/** Whether `item` is a gathering tool. @param {any} item @returns {boolean} */
export const isGatheringTool = (item) => item?.group === TOOL_GROUP && gatheringSlotOf(item.templateIndex) !== null;
