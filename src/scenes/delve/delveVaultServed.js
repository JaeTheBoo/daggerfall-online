// @ts-check
// A delve's vault share as the server rolls it: the relay hands the share's receipt as it lets the page open it
// (net/delve/delveReceipt.js), the page's home has the game server roll the vault at the level it holds, and the page
// lays that list (systems/spoilHome.js). The gold is paid as the roll's own slot is claimed; the pieces are the
// vault's to take, each proved by the roll as it arrives. Under a home a share with no receipt shows nothing; with no
// home at all (a page with no account) the page's own roll, its gold a piece in the vault as before.
import { servedSpoils, spoilsNow, spoilsServed, spoilGold } from '../../systems/spoilHome.js';
import { addGoldPieces, isGoldPieces } from '../../systems/inventory.js';

/** The page's own vault (delveVault.js rollVault) as a spoils list. @param {any[]} items */
export const vaultAsSpoils = (items) =>
  items.map((it) => (isGoldPieces(it) ? { kind: 'gold', gold: it.stackCount ?? 0 } : { kind: 'item', item: it }));

/** A roll's gold paid to `entity` as the slots are told; the pieces left to lay. @param {() => any[]} roll @param {any} entity */
function laid(roll, entity) {
  const items = [];
  for (const p of roll()) {
    if (p?.kind === 'gold' && p.gold > 0) addGoldPieces(entity, p.gold, spoilGold(p));
    else if (p?.kind === 'item' && p.item) items.push(p.item);
  }
  return items;
}

/**
 * The share's pieces handed to `show`: at once where the answer is in hand, else once the home answers. `show` gets
 * null where the home refused the share or never answered.
 * @param {string} receipt @param {() => any[]} own the page's roll @param {any} entity @param {(items: any[] | null) => void} show
 */
export function openVaultShare(receipt, own, entity, show) {
  if (!spoilsServed()) return void show(own());
  if (!receipt) return void show([]);
  const local = () => vaultAsSpoils(own());
  const now = spoilsNow('delve', receipt, local);
  if (now !== undefined) return void show(now ? laid(now, entity) : null);
  void servedSpoils('delve', receipt, local).then((roll) => show(roll ? laid(roll, entity) : null));
}

/** The same as a promise. @param {string} receipt @param {() => any[]} own @param {any} entity @returns {Promise<any[] | null>} */
export const vaultServed = (receipt, own, entity) => new Promise((done) => openVaultShare(receipt, own, entity, done));
