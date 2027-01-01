// @ts-check
// The imprint gem's law (its item is imprintGem.js's). A known Legendary is destroyed, with 20 Welkynd Shards, 5,000
// gold and one Flawless or Perfect gem, for a gem that holds its power. The gem goes in a socket of a Rare or a
// Master's work of the power's own kind, for nothing and for good, and the piece has that power from then on (`imprint`,
// the record's id). Imprints a character held as a count from before they were gems turn into bound gems. Pure of the
// page's hooks, so the game server's judge may load it.
import {
  ALL_GEM_IDS,
  SOCKET_EMPTY,
  allLegendaries,
  emptySockets,
  gemGrade,
  hasOpenClothSocket,
  legendaryById,
  lootRarityOn,
  powerFits,
  powerOf,
  recordFitsGroup,
  socketGems,
  socketsOf,
  writeSockets,
} from './lootRarity.js';
import { imprintGemsOpen } from '../../net/imprintGemSwitch.js';
import { hasBag } from '../../net/bagLaw.js';
import { isEquipped, notifyEquipChange } from '../equip.js';
import { itemIsIdentified } from '../tradeModes.js';
import { totalGoldAmount, deductGold } from '../court.js';
import { gemsHeld, shardsHeld, spendShards, takeGem } from '../reforge.js';
import { mintImprintGem } from '../gems.js';
import { isLocked } from '../item/itemLock.js';
import { isBoundByNature, isRealmLocked } from '../item/itemBound.js';
import { isOnlinePage } from '../online/onlineLane.js';
import { isImprintGem } from './imprintGem.js';
import { takesImprint } from './imprintHome.js';

/** What an imprint gem costs besides its Legendary and the gem its power goes in. */
export const IMPRINT_PRICE = Object.freeze({ shards: 20, gold: 5000 });
/** The grades of gem fine enough to hold a power. */
const IMPRINT_STONE_GRADES = Object.freeze(['flawless', 'perfect']);
/** The most old imprints turned into gems at once: what one act's answer may name (net/realm/craftBook.js). */
export const IMPRINTS_TURNED_MOST = 32;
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

/** Whether the character still holds imprints as a count. @param {any} entity */
export const hasOldImprints = (entity) => Object.keys(imprintChargesRead(entity?.imprintCharges)).length > 0;

/**
 * The gems a power may be put in that a character has loose, in the pack and the Materials Bag, each with its count.
 * @param {any} player @returns {{ id: string, count: number }[]}
 */
export function imprintStonesHeld(player) {
  const inPack = gemsHeld(player?.items);
  const inBag = hasBag(player?.items) ? gemsHeld(player?.bagItems) : {};
  return ALL_GEM_IDS.filter((id) => IMPRINT_STONE_GRADES.includes(gemGrade(id) ?? ''))
    .map((id) => ({ id, count: (inPack[id] ?? 0) + (inBag[id] ?? 0) }))
    .filter(({ count }) => count > 0);
}

/**
 * Why a Legendary may not be made into an imprint gem now, or null: 'off', 'shut' (an Admin closed it), 'not' (no
 * Legendary with a power), 'unknown', 'quest', 'held' (a copy the realm locked), 'gems' (a gem set in it), 'worn',
 * 'locked', 'stone' (no gem of `stoneId` loose), 'shards', 'gold'. A bound Legendary may be: its gem is bound too.
 * @param {any} item @param {string | null | undefined} stoneId the Flawless or Perfect gem to use @param {any} player
 */
export function imprintMakeRefusal(item, stoneId, player) {
  if (!lootRarityOn()) return 'off';
  if (!imprintGemsOpen()) return 'shut';
  if (item?.rarity !== 'legendary' || typeof item.legendary !== 'string') return 'not';
  if (!legendaryById(item.legendary) || !powerOf(item.legendary)) return 'not';
  if (!itemIsIdentified(item)) return 'unknown';
  if (item.questItem) return 'quest';
  if (isRealmLocked(item)) return 'held';
  if (socketGems(item).length) return 'gems';
  if (isEquipped(item)) return 'worn';
  if (isLocked(item)) return 'locked';
  if (!imprintStonesHeld(player).some(({ id }) => id === stoneId)) return 'stone';
  if (shardsHeld(player?.items) < IMPRINT_PRICE.shards) return 'shards';
  if (totalGoldAmount(player) < IMPRINT_PRICE.gold) return 'gold';
  return null;
}

/**
 * A Legendary made into an imprint gem: the piece gone for good, the price paid, the gem in the pack. Answers
 * `{ ok: true, gem }` or `{ ok: false, reason }` with nothing taken.
 * @param {any} item @param {string} stoneId @param {any} player
 * @returns {{ ok: true, gem: any } | { ok: false, reason: string }}
 */
export function makeImprintGem(item, stoneId, player) {
  if (!Array.isArray(player?.items) || !player.items.includes(item)) return { ok: false, reason: 'gone' };
  const why = imprintMakeRefusal(item, stoneId, player);
  if (why) return { ok: false, reason: why };
  const gem = mintImprintGem(item.legendary, { bound: isBoundByNature(item) });
  if (!gem) return { ok: false, reason: 'not' };
  if (!takeGem(player.items, stoneId)) takeGem(player.bagItems, stoneId);
  spendShards(player.items, IMPRINT_PRICE.shards);
  deductGold(player, IMPRINT_PRICE.gold);
  player.items.splice(player.items.indexOf(item), 1);
  player.items.push(gem);
  return { ok: true, gem };
}

/** Whether a piece has a socket an imprint gem can take: clothing its own, any other piece an empty one. In play
 *  offline nobody makes sockets, so there the gem brings its own. @param {any} item */
export const hasRoomForImprint = (item) => hasOpenClothSocket(item) || emptySockets(item) > 0 || !isOnlinePage();

/**
 * Why a piece takes no imprint gem now, whatever its power, or null: 'off', 'shut', 'not' (no kind that takes one),
 * 'unknown', 'held' (the realm locked it), 'imprinted' (it has a power already), 'socket' (no empty socket). A worn
 * piece takes one.
 * @param {any} item
 */
export function imprintPieceRefusal(item) {
  if (!lootRarityOn()) return 'off';
  if (!imprintGemsOpen()) return 'shut';
  if (!takesImprint(item)) return 'not';
  if (!itemIsIdentified(item)) return 'unknown';
  if (isRealmLocked(item)) return 'held';
  if (typeof item.imprint === 'string') return 'imprinted';
  return hasRoomForImprint(item) ? null : 'socket';
}

/**
 * Why an imprint gem may not be set in a piece now, or null: the piece's own reason, or 'gem' (no imprint gem), 'fit'
 * (a power for another kind of piece), 'held' (the realm locked the gem), 'locked' (the player did). A power that fits
 * another kind of piece is said before a socket the piece lacks.
 * @param {any} item @param {any} gem
 */
export function imprintSetRefusal(item, gem) {
  const why = imprintPieceRefusal(item);
  if (why && why !== 'socket') return why;
  if (!isImprintGem(gem)) return 'gem';
  if (!recordFitsGroup(legendaryById(gem.imprint), item) || !powerFits(item, powerOf(gem.imprint))) return 'fit';
  if (isRealmLocked(gem)) return 'held';
  return isLocked(gem) ? 'locked' : why;
}

/** The last empty socket of a piece filled by its imprint gem. The marks of its other gems (`socketBought`, by their
 *  socket) move with them. @param {any} item */
function fillSocket(item) {
  const sockets = socketsOf(item);
  const filled = sockets.lastIndexOf(SOCKET_EMPTY);
  if (filled < 0) return;
  writeSockets(
    item,
    sockets.filter((/** @type {string} */ _held, /** @type {number} */ at) => at !== filled),
  );
  if (Array.isArray(item.socketBought))
    item.socketBought = item.socketBought.map((/** @type {[number, number | null]} */ [socket, paid]) => [
      socket > filled ? socket - 1 : socket,
      paid,
    ]);
}

/**
 * An imprint gem set in a piece for good: the gem gone, the piece with its power. A bound gem binds the piece, or its
 * power could be traded after all. Answers `{ ok: true, recordId }` or `{ ok: false, reason }` with nothing changed.
 * @param {any} item @param {any} gem @param {any} player
 * @returns {{ ok: true, recordId: string } | { ok: false, reason: string }}
 */
export function setImprintGem(item, gem, player) {
  if (!Array.isArray(player?.items) || !player.items.includes(item) || !player.items.includes(gem))
    return { ok: false, reason: 'gone' };
  const why = imprintSetRefusal(item, gem);
  if (why) return { ok: false, reason: why };
  fillSocket(item);
  item.imprint = gem.imprint;
  if (isBoundByNature(gem)) item.bound = true;
  player.items.splice(player.items.indexOf(gem), 1);
  if (isEquipped(item)) notifyEquipChange(player);
  return { ok: true, recordId: item.imprint };
}

/** The imprint gems of `items` that can be set in a piece now. @param {any} item @param {any[]} items */
export const imprintGemsFor = (item, items) => items.filter((held) => imprintSetRefusal(item, held) === null);
/** The pieces of `items` an imprint gem can be set in now. @param {any} gem @param {any[]} items */
export const imprintHomesFor = (gem, items) => items.filter((held) => imprintSetRefusal(held, gem) === null);

/**
 * The imprints a character holds as a count turned into bound gems in the pack, IMPRINTS_TURNED_MOST at a time, in the
 * Legendaries' order. Answers `{ ok: true, count }` or `{ ok: false, reason }` with nothing changed.
 * @param {any} player @returns {{ ok: true, count: number } | { ok: false, reason: string }}
 */
export function turnOldImprints(player) {
  if (!lootRarityOn()) return { ok: false, reason: 'off' };
  if (!imprintGemsOpen()) return { ok: false, reason: 'shut' };
  if (!Array.isArray(player?.items)) return { ok: false, reason: 'gone' };
  const held = imprintChargesRead(player.imprintCharges);
  let count = 0;
  for (const { id } of allLegendaries()) {
    while (held[id] > 0 && count < IMPRINTS_TURNED_MOST) {
      const gem = mintImprintGem(id, { bound: true });
      held[id] -= 1;
      if (!gem) continue;
      player.items.push(gem);
      count++;
    }
  }
  if (!count) return { ok: false, reason: 'none' };
  player.imprintCharges = imprintChargesRead(held);
  return { ok: true, count };
}
