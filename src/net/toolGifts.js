// @ts-check
// What an equipped gathering tool gives to the work: its affixes by their ids, each in per cent. A tool in the pack gives
// nothing, and nor does one worn out. The page reads its own equip table for the acts, the character's home reads its save
// (server/src/homeTools.js) and signs what it finds (realm/toolWord.js), and the account service counts that word alone.
import { GATHERING_SLOT_BY_NAME, gatheringSlotOf, isGatheringTool } from '../characters/gatheringSlots.js';

/** What a tool gives: a kind's id to its value, a find of one gem type as `gemTypeFind:weapon`.
 *  @typedef {Readonly<Record<string, number>>} ToolGifts */
/** @type {ToolGifts} */
export const NO_GIFTS = Object.freeze({});

const TYPE_FIND = 'gemTypeFind:';
const giftId = (/** @type {{ id: string, param?: string | number }} */ affix) =>
  affix.param === undefined ? affix.id : `${affix.id}:${affix.param}`;

/** Whether a tool still works: one worn to nothing gives nothing until it is repaired. @param {any} tool */
export const toolWorks = (tool) => isGatheringTool(tool) && Number(tool.currentCondition) > 0;

/** Whether a gathering tool lasts: one with affixes stops at nothing and waits for its repair, where a plain one breaks
 *  for good. @param {any} tool */
export const toolLasts = (tool) => isGatheringTool(tool) && Array.isArray(tool.affixes) && tool.affixes.length > 0;

/** What `tool`, an equipped item or none, gives. @param {any} tool @returns {ToolGifts} */
export function toolGiftsOf(tool) {
  if (!toolWorks(tool) || !toolLasts(tool)) return NO_GIFTS;
  /** @type {Record<string, number>} */
  const gifts = {};
  for (const affix of tool.affixes) gifts[giftId(affix)] = (gifts[giftId(affix)] ?? 0) + Number(affix.value);
  return Object.freeze(gifts);
}

/** What a kind gives as a share: 0.2 for 20%. @param {ToolGifts} gifts @param {string} id */
export const giftShare = (gifts, id) => (gifts[id] ?? 0) / 100;

/** The part of Rare Finds that is a chance by itself where a find has no odds to raise: a second herb, or a pelt that was
 *  neither torn nor clean cut clean. At a quarter it is worth what it adds to a tree's Resin or a body's part. */
export const FIND_WITHOUT_ODDS = 0.25;

/** The Unknown Gem type a tool favours and by what share, or null. @param {ToolGifts} gifts */
export function favouredGem(gifts) {
  const id = Object.keys(gifts).find((key) => key.startsWith(TYPE_FIND));
  return id === undefined ? null : { type: id.slice(TYPE_FIND.length), share: giftShare(gifts, id) };
}

/** The equip slot of the tool each kind of node is worked with. @type {Readonly<Record<string, number>>} */
const SLOT_OF_NODE = Object.freeze({
  tree: GATHERING_SLOT_BY_NAME.GatheringAxe,
  ambertree: GATHERING_SLOT_BY_NAME.GatheringAxe,
  vein: GATHERING_SLOT_BY_NAME.GatheringPick,
  boulder: GATHERING_SLOT_BY_NAME.GatheringPick,
  dvein: GATHERING_SLOT_BY_NAME.GatheringPick,
  gemvein: GATHERING_SLOT_BY_NAME.GatheringPick,
  dgemvein: GATHERING_SLOT_BY_NAME.GatheringPick,
  herb: GATHERING_SLOT_BY_NAME.GatheringHerbs,
  haul: GATHERING_SLOT_BY_NAME.GatheringNet,
  body: GATHERING_SLOT_BY_NAME.GatheringKnife,
});
/** The slot of the tool that works a node of `kind` (nodeLaw.js parseNodeKey), or null. @param {string} kind */
export const slotOfNode = (kind) => (Object.hasOwn(SLOT_OF_NODE, kind) ? SLOT_OF_NODE[kind] : null);

/** The equipped tool of a slot, or null: an item of another kind there is none. @param {any} item @param {number} slot */
export const toolInSlot = (item, slot) =>
  isGatheringTool(item) && gatheringSlotOf(item.templateIndex) === slot ? item : null;

// ─── Rare spawns, kept on a roll ─────────────────────────────────────

/** The slots whose tools change what a pixel's roll stands, in the order a roll keeps their shares.
 *  @type {readonly number[]} */
export const SPAWN_SLOTS = Object.freeze([
  GATHERING_SLOT_BY_NAME.GatheringAxe,
  GATHERING_SLOT_BY_NAME.GatheringPick,
  GATHERING_SLOT_BY_NAME.GatheringHerbs,
]);
/** The most Rare spawns a roll can hold, in per cent: far past the affix's own top, only to keep the text short. */
const SPAWN_SHARE_MOST = 99;

/** The Rare spawns of three equipped tools as a roll keeps them, or null where none has any.
 *  @param {(slot: number) => ToolGifts} giftsIn what the tool of a slot gives @returns {number[] | null} */
export function spawnSharesOf(giftsIn) {
  const shares = SPAWN_SLOTS.map((slot) => Math.min(SPAWN_SHARE_MOST, giftsIn(slot).toolSpawns ?? 0));
  return shares.some((share) => share > 0) ? shares : null;
}
/** Whether `shares` are a roll's: one whole per cent for each of SPAWN_SLOTS, one at least above nothing. @param {unknown} shares */
export const spawnSharesOk = (shares) =>
  Array.isArray(shares) &&
  shares.length === SPAWN_SLOTS.length &&
  shares.every((share) => Number.isSafeInteger(share) && share >= 0 && share <= SPAWN_SHARE_MOST) &&
  shares.some((share) => share > 0);
/** The share Rare spawns gave a roll's nodes of `kind`: 0.2 for 20%.
 *  @param {readonly number[] | null | undefined} shares @param {string} kind */
export const spawnShareFor = (shares, kind) => (shares?.[SPAWN_SLOTS.indexOf(Number(slotOfNode(kind)))] ?? 0) / 100;
