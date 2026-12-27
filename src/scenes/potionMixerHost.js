// @ts-check
// The Potion Maker's door. Online, where the professions are this account's, every potion maker is Morrowind's mix
// (ui/professions/potionMixer.js), in the slot the mode's windows stand in: an alchemy station's, a guild's Make
// Potions, and the Crafting page's own button. It mixes as the page provider does, at the station stood at or with the
// pack's Mortar and Pestle. Elsewhere Daggerfall's own maker opens (scenes/potionMakerHost.js).
import { PotionMixerWindow, POTION_MIXER_PORT } from '../ui/professions/potionMixer.js';
import { portWindow } from '../ui/enhanced/enhancedPort.js';
import { professionsProvider, craftPayOf, potionMakerDoor } from '../ui/professions/profPages.js';

/** @type {(() => any) | null} the world's door, while one stands */
let opener = null;

/**
 * The world's door: `mount` puts a window in the mode's slot and answers it (worldModes.js mountServiceWindow), `close`
 * takes one out (closeSpellWindow), `entity` reads the player.
 * @param {{ mount: (win: any) => any, close: (win: any) => void, entity: () => any }} deps
 */
export function createPotionMixerHost({ mount, close, entity }) {
  /** Whether a potion maker opened here is the mix. */
  const online = () => potionMakerDoor() && typeof professionsProvider()?.mix === 'function';
  /** Opens the Potion Maker, or null where it is not the mix. */
  const open = () => {
    const p = professionsProvider();
    if (!online() || !p) return null;
    /** @type {any} */
    let win = null;
    const model = new PotionMixerWindow({
      p,
      pay: () => craftPayOf(p.book, 'alchemy'),
      entity: entity(),
      onClose: () => close(win),
    });
    win = portWindow(model, POTION_MIXER_PORT);
    return mount(win);
  };
  opener = open;
  return { online, open };
}

/** Opens the Potion Maker where the world stands, or null where none can (no world, offline). */
export const openPotionMixer = () => (opener ? opener() : null);
