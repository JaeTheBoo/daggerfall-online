// @ts-check
// What the running game hands the stations' pages for a craft with gems (ui/professions/profPages.js): whether gems, and
// mail and Brigandine, are open to this player, a piece's picture before it is made, and the player's hand and ears at the
// grinding wheel and the rest of the bench.
import { grindBand } from '../net/recipeLaw.js';
import { createGrindEar, installGrindSounds } from '../systems/grindSounds.js';
import { createGemBenchEar, installGemBenchSounds } from '../systems/gemBenchSounds.js';
import { liveStat, lootLuck } from '../systems/statMods.js';
import { itemPicture } from '../ui/menu/menuPicture.js';

/**
 * @param {{ book: any, player: any, audio: any }} host the professions' book, the player's entity and the sound bus
 */
export const createGemBench = ({ book, player, audio }) => ({
  /** Whether gems can be set and combined. `wake` is told once if the answer is still to come. @param {() => void} [wake] */
  gemsOpen(wake) {
    // a page that shows sockets may soon show the wheel, or a stone to chip
    installGrindSounds(audio);
    installGemBenchSounds(audio);
    return book.regional.gemCraftingOpen(wake);
  },
  /** Whether the stations make mail, Brigandine and their leathers; `wake` as gemsOpen's. @param {() => void} [wake] */
  chainArmourOpen: (wake) => book.regional.chainArmourOpen(wake),
  /** @param {any} item @param {() => void} wake told when a late picture lands @param {number} box the side of its square */
  itemPicture: (item, wake, box) => itemPicture(item, { box, onReady: wake }),
  grindBand: () => grindBand({ willpower: liveStat(player, 'willpower'), luck: lootLuck(player) }),
  grindEar: createGrindEar(audio),
  benchEar: createGemBenchEar(audio),
});
