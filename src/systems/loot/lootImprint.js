// @ts-check
// The imprint's law (lootCodex.js). A known Legendary in the pack is destroyed for one use of its power, an imprint the
// character keeps as a count (`imprintCharges`, a field only the server's acts move online). A Rare, known, not worn
// and not imprinted yet, takes the power of a Legendary of its own group for one of those imprints, 20 Welkynd Shards
// and 5,000 gold. Pure of the page's hooks, so the game server's judge may load it.
import { lootRarityOn, allLegendaries, legendaryById, powerOf, powerFits, recordFitsGroup, socketGems } from './lootRarity.js';
import { isEquipped } from '../equip.js';
import { itemIsIdentified } from '../tradeModes.js';
import { totalGoldAmount, deductGold } from '../court.js';
import { shardsHeld, spendShards } from '../reforge.js';
import { isLocked } from '../item/itemLock.js';
import { isRealmLocked } from '../item/itemBound.js';

export const IMPRINT_PRICE = Object.freeze({ shards: 20, gold: 5000 });
/** The vendor the codex's record rides a save's `modData` under (modSaveData.js). */
export const CODEX_SAVE_VENDOR = 'LootCodex';
/** A codex's record id, as a save keeps it (lootCodex.js validCodexRecord). */
export const CODEX_ID_RE = /^[a-z0-9][a-z0-9-]{0,63}$/;

/**
 * Whether a codex as a save holds it (its mod record) has found Legendary `id`: a known record, on a whole day.
 * @param {unknown} r @returns {(id: string) => boolean}
 */
export function codexFoundIn(r) {
  const m = r && typeof r === 'object' ? /** @type {any} */ (r).legendary : null;
  return (id) =>
    typeof id === 'string' &&
    CODEX_ID_RE.test(id) &&
    !!m &&
    typeof m === 'object' &&
    Object.hasOwn(m, id) &&
    Number.isSafeInteger(m[id]) &&
    m[id] >= 0 &&
    !!legendaryById(id);
}

/**
 * A character's imprints as a fresh record: each Legendary record's id to the uses of its power held. An id that names
 * no record, or a count that is not a whole number above 0, is dropped.
 * @param {unknown} charges what a save or an entity holds as `imprintCharges`
 * @returns {Record<string, number>}
 */
export function imprintChargesRead(charges) {
  /** @type {Record<string, number>} */
  const held = {};
  if (!charges || typeof charges !== 'object' || Array.isArray(charges)) return held;
  for (const [recordId, count] of Object.entries(charges)) {
    if (CODEX_ID_RE.test(recordId) && legendaryById(recordId) && Number.isSafeInteger(count) && count > 0)
      held[recordId] = count;
  }
  return held;
}

/**
 * The imprints a save starts with when it has no count yet: one use of each Legendary its codex had found, since each
 * of those could be imprinted any number of times before imprints were counted.
 * @param {unknown} codexRecord the codex as the save holds it (its mod record under CODEX_SAVE_VENDOR)
 * @returns {Record<string, number>}
 */
export function imprintChargesFromCodex(codexRecord) {
  const found = codexFoundIn(codexRecord);
  /** @type {Record<string, number>} */
  const held = {};
  for (const record of allLegendaries()) if (found(record.id) && powerOf(record.id)) held[record.id] = 1;
  return held;
}

/**
 * How many imprints of Legendary `recordId`'s power `entity` holds.
 * @param {any} entity @param {string} recordId @returns {number}
 */
export const imprintsHeld = (entity, recordId) => imprintChargesRead(entity?.imprintCharges)[recordId] ?? 0;

/**
 * Set how many imprints of `recordId`'s power `entity` holds; a count of 0 drops the record's entry.
 * @param {any} entity @param {string} recordId @param {number} count
 */
function setImprintsHeld(entity, recordId, count) {
  const held = imprintChargesRead(entity.imprintCharges);
  if (count > 0) held[recordId] = count;
  else delete held[recordId];
  entity.imprintCharges = held;
}

/**
 * The Legendaries whose power a Rare may take now: its own group's, with a power it can use (lootRarity.js powerFits),
 * of which `player` holds an imprint.
 * @param {any} item @param {any} player
 */
export const imprintChoicesOf = (item, player) =>
  item?.rarity === 'rare'
    ? allLegendaries().filter((r) => recordFitsGroup(r, item) && imprintsHeld(player, r.id) > 0 && powerFits(item, powerOf(r.id)))
    : [];

/**
 * Why a Rare may not take that record's power now, or null: 'off', 'not' (not a Rare), 'unknown', 'worn', 'imprinted',
 * 'unheld' (no imprint held of that record, or a record of another group or with a power the piece cannot use),
 * 'shards', 'gold'.
 * @param {any} item @param {string} recordId @param {any} player
 */
export function imprintRefusalOf(item, recordId, player) {
  if (!lootRarityOn()) return 'off';
  if (item?.rarity !== 'rare') return 'not';
  if (!itemIsIdentified(item)) return 'unknown';
  if (isEquipped(item)) return 'worn';
  if (typeof item.imprint === 'string') return 'imprinted';
  if (!imprintChoicesOf(item, player).some((r) => r.id === recordId)) return 'unheld';
  if (shardsHeld(player?.items) < IMPRINT_PRICE.shards) return 'shards';
  if (totalGoldAmount(player) < IMPRINT_PRICE.gold) return 'gold';
  return null;
}

/**
 * The imprint, made: paid, one imprint spent, the power taken. Answers `{ ok: true }` or `{ ok: false, reason }` with
 * nothing taken.
 * @param {any} item @param {string} recordId @param {any} player
 */
export function imprintPieceOf(item, recordId, player) {
  if (!player || !Array.isArray(player.items) || !player.items.includes(item)) return { ok: false, reason: 'gone' };
  const why = imprintRefusalOf(item, recordId, player);
  if (why) return { ok: false, reason: why };
  spendShards(player.items, IMPRINT_PRICE.shards);
  deductGold(player, IMPRINT_PRICE.gold);
  setImprintsHeld(player, recordId, imprintsHeld(player, recordId) - 1);
  item.imprint = recordId;
  return { ok: true };
}

/**
 * Why a Legendary may not be destroyed for an imprint now, or null: 'off', 'not' (no Legendary record with a power),
 * 'unknown', 'quest', 'held' (a copy the realm locked), 'gems' (a gem set in it), 'worn', 'locked'. A piece bound by
 * its nature may be destroyed: its imprint stays with the character, as the piece would.
 * @param {any} item
 */
export function imprintGainRefusalOf(item) {
  if (!lootRarityOn()) return 'off';
  if (item?.rarity !== 'legendary' || typeof item.legendary !== 'string') return 'not';
  if (!legendaryById(item.legendary) || !powerOf(item.legendary)) return 'not';
  if (!itemIsIdentified(item)) return 'unknown';
  if (item.questItem) return 'quest';
  if (isRealmLocked(item)) return 'held';
  // a set gem is never destroyed with its piece, as salvage keeps it (reforge.js salvageRefusal)
  if (socketGems(item).length) return 'gems';
  if (isEquipped(item)) return 'worn';
  if (isLocked(item)) return 'locked';
  return null;
}

/**
 * The imprint gained: the Legendary taken out of the pack for good, one imprint of its power held. Answers
 * `{ ok: true, recordId }` or `{ ok: false, reason }` with nothing taken.
 * @param {any} item @param {any} player
 * @returns {{ ok: true, recordId: string } | { ok: false, reason: string }}
 */
export function imprintGainOf(item, player) {
  if (!player || !Array.isArray(player.items) || !player.items.includes(item)) return { ok: false, reason: 'gone' };
  const why = imprintGainRefusalOf(item);
  if (why) return { ok: false, reason: why };
  const recordId = item.legendary;
  player.items.splice(player.items.indexOf(item), 1);
  setImprintsHeld(player, recordId, imprintsHeld(player, recordId) + 1);
  return { ok: true, recordId };
}
