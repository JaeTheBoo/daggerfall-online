// @ts-check
// Imprints were a count a character kept, and are gems now. This watches for a character that still holds the count and
// has it turned into bound imprint gems in the pack, part after part until none is left. The player is told once.
import { characterIdOf } from '../systems/characterId.js';
import { imprintTurnAsk } from '../systems/item/craftAsk.js';
import { hasOldImprints } from '../systems/loot/lootImprint.js';
import { lootRarityOn } from '../systems/loot/lootRarity.js';
import { imprintGemsOpen } from '../net/imprintGemSwitch.js';
import { t } from '../systems/textManager.js';

/** How often the character is looked at. */
export const IMPRINT_TURN_MS = 5_000;
/** How many looks pass before the realm is asked again after it turned none. */
const REFUSED_LOOKS = 12;

/** The line for the imprints turned. @param {number} count */
const turnedText = (count) =>
  t(
    'imprint.turned',
    '{count, plural, one {Your unused imprint is now an Imprint Gem} other {Your # unused imprints are now Imprint Gems}} in your pack, bound to you. Set each one in a socket of a Rare piece.',
    { count },
  );

/**
 * The watch that turns old imprints into gems.
 * @param {{ player: any, say: (text: string) => void, changed?: () => void, ask?: typeof imprintTurnAsk }} host the
 *  player's entity, the HUD's line, the save's word that the pack changed, and the turning itself
 */
export function createImprintTurn({ player, say, changed = () => {}, ask = imprintTurnAsk }) {
  let looks = 0;
  let askAgainAt = 0;
  let isBusy = false;

  /** One look: every imprint the character holds as a count is turned, and the player told. */
  async function look() {
    if (isBusy || !lootRarityOn() || !imprintGemsOpen() || !hasOldImprints(player)) return;
    if (++looks < askAgainAt) return;
    isBusy = true;
    const owner = characterIdOf(player);
    let count = 0;
    try {
      while (owner === characterIdOf(player) && hasOldImprints(player)) {
        const turned = await ask(player);
        if (!turned) {
          askAgainAt = looks + REFUSED_LOOKS;
          break;
        }
        count += turned;
      }
    } finally {
      isBusy = false;
      if (count && owner === characterIdOf(player)) {
        changed();
        say(turnedText(count));
      }
    }
  }

  return {
    look,
    /** Watch for as long as the page lives. */
    start() {
      const timer = setInterval(() => void look(), IMPRINT_TURN_MS);
      /** @type {any} */ (timer).unref?.(); // a test's process ends with its tests
    },
  };
}
