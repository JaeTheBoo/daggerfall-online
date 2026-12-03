// @ts-check
// The imprint's law (lootCodex.js): a Rare, known, not worn and not imprinted yet, takes the power of a found
// Legendary of its own group, for 20 Welkynd Shards and 5,000 gold. Which Legendaries are found is asked of `found`:
// the page asks its codex, and the judge asks the codex in the save the home holds (codexFoundIn), so the law has one
// copy and no codex of its own. Pure of the page's hooks, so the game server's judge may load it.
import { lootRarityOn, allLegendaries, legendaryById, powerOf, powerFits, recordFitsGroup } from './lootRarity.js';
import { isEquipped } from '../equip.js';
import { itemIsIdentified } from '../tradeModes.js';
import { totalGoldAmount, deductGold } from '../court.js';
import { shardsHeld, spendShards } from '../reforge.js';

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
 * The found Legendaries a Rare may take the power of: its own group's, with a power it can use (lootRarity.js
 * powerFits). @param {any} item @param {(id: string) => boolean} found
 */
export const imprintChoicesOf = (item, found) =>
  item?.rarity === 'rare'
    ? allLegendaries().filter((r) => recordFitsGroup(r, item) && found(r.id) && powerFits(item, powerOf(r.id)))
    : [];

/**
 * Why a Rare may not take that record's power now, or null: 'off', 'not' (not a Rare), 'unknown', 'worn', 'imprinted',
 * 'unfound' (a record the codex has not, of another group, or with no power), 'shards', 'gold'.
 * @param {any} item @param {string} recordId @param {any} player @param {(id: string) => boolean} found
 */
export function imprintRefusalOf(item, recordId, player, found) {
  if (!lootRarityOn()) return 'off';
  if (item?.rarity !== 'rare') return 'not';
  if (!itemIsIdentified(item)) return 'unknown';
  if (isEquipped(item)) return 'worn';
  if (typeof item.imprint === 'string') return 'imprinted';
  if (!imprintChoicesOf(item, found).some((r) => r.id === recordId)) return 'unfound';
  if (shardsHeld(player?.items) < IMPRINT_PRICE.shards) return 'shards';
  if (totalGoldAmount(player) < IMPRINT_PRICE.gold) return 'gold';
  return null;
}

/**
 * The imprint, made: paid, the power taken. Answers `{ ok: true }` or `{ ok: false, reason }` with nothing taken.
 * @param {any} item @param {string} recordId @param {any} player @param {(id: string) => boolean} found
 */
export function imprintPieceOf(item, recordId, player, found) {
  if (!player || !Array.isArray(player.items) || !player.items.includes(item)) return { ok: false, reason: 'gone' };
  const why = imprintRefusalOf(item, recordId, player, found);
  if (why) return { ok: false, reason: why };
  spendShards(player.items, IMPRINT_PRICE.shards);
  deductGold(player, IMPRINT_PRICE.gold);
  item.imprint = recordId;
  return { ok: true };
}
