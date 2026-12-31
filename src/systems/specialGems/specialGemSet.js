// @ts-check
// Setting a special gem: free, for good, in the first empty socket of a piece it fits (gemFit.js). The gem's record goes
// with it into the socket (setGems.js). Pure of the page's hooks, so the game server's judge may load it.
import { SOCKET_EMPTY, emptySockets, lootRarityOn, socketsOf, writeSockets } from '../loot/lootRarity.js';
import { specialGemOf } from '../../net/specialGemLaw.js';
import { PROVENANCE_RE } from '../../net/recipeLaw.js';
import { isEquipped, notifyEquipChange } from '../equip.js';
import { itemIsIdentified } from '../tradeModes.js';
import { isLocked } from '../item/itemLock.js';
import { isRealmLocked } from '../item/itemBound.js';
import { isOnlinePage } from '../online/onlineLane.js';
import { socketGearOf } from '../loot/socketGear.js';
import { gemFitProblem } from './gemFit.js';
import { setGemValue } from './setGems.js';

/**
 * Why a special gem may not be set in a piece now, or null: 'off' (loot rarity is), 'gem' (no special gem, or one with
 * no record), the piece's own reason of gemFit.js ('fit', 'same', 'technique', 'brand', 'mind'), 'unknown' (the piece is
 * not identified), 'held' (the realm locked one of them), 'locked' (the player locked the gem), 'socket' (no empty one).
 * @param {any} item @param {any} loose the gem as an item of the pack
 */
export function specialGemSetRefusal(item, loose) {
  if (!lootRarityOn()) return 'off';
  const gem = specialGemOf(loose);
  if (!gem || !PROVENANCE_RE.test(String(loose.provenance ?? ''))) return 'gem';
  const problem = gemFitProblem(item, gem);
  if (problem) return problem;
  if (!itemIsIdentified(item)) return 'unknown';
  if (isRealmLocked(item) || isRealmLocked(loose)) return 'held';
  if (isLocked(loose)) return 'locked';
  return emptySockets(item) > 0 ? null : 'socket';
}

/**
 * A special gem set in a piece for good: the gem gone from the pack, the piece's first empty socket holding it.
 * Answers `{ ok: true, id }` with the gem's id, or `{ ok: false, reason }` with nothing changed.
 * @param {any} item @param {any} loose @param {any} player
 * @returns {{ ok: true, id: string } | { ok: false, reason: string }}
 */
export function setSpecialGem(item, loose, player) {
  if (!Array.isArray(player?.items) || !player.items.includes(item) || !player.items.includes(loose))
    return { ok: false, reason: 'gone' };
  const why = specialGemSetRefusal(item, loose);
  if (why) return { ok: false, reason: why };
  const { id } = /** @type {import('../../net/specialGemLaw.js').SpecialGem} */ (specialGemOf(loose));
  const sockets = socketsOf(item);
  const at = sockets.indexOf(SOCKET_EMPTY);
  writeSockets(
    item,
    sockets.map((/** @type {string} */ held, /** @type {number} */ index) =>
      index === at ? setGemValue(id, loose.provenance) : held,
    ),
  );
  player.items.splice(player.items.indexOf(loose), 1);
  if (isEquipped(item)) notifyEquipChange(player);
  return { ok: true, id };
}

/** Whether a piece has an open socket for a special gem now, whichever gem it is. Only online: play offline has no
 *  Jeweler, so its sockets keep taking ordinary gems. @param {any} item */
export const takesSpecialGem = (item) =>
  isOnlinePage() &&
  lootRarityOn() &&
  socketGearOf(item) !== null &&
  emptySockets(item) > 0 &&
  itemIsIdentified(item) &&
  !isRealmLocked(item);

/** The special gems of `items` that can be set in a piece now. @param {any} item @param {any[]} items */
export const specialGemsFor = (item, items) => items.filter((held) => specialGemSetRefusal(item, held) === null);
/** The pieces of `items` a special gem can be set in now. @param {any} loose @param {any[]} items */
export const specialGemHomes = (loose, items) => items.filter((held) => specialGemSetRefusal(held, loose) === null);
