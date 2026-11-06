// @ts-check
// What the left hand holds in first person, in the forge's own art (tools/sprite-forge/fpheld.py, fpheldforge.py):
// the torch Handheld Torches draws (systems/handheldTorches.js, TEXTURE.112359 record 0). A frame is two layers, as
// the bow's are (combat/bowLook.js): the torch with its flame (`_Torch`), and over it the hands in the gauntlets worn
// (`_Hands`, `_HandsDaedric`), dyed as the fists' gauntlets are (combat/fistArmour.js). Each layer is read back into
// palette indices (combat/forgeFrames.js snapForgeFrame), so the dye takes it as it takes a classic frame. A layer the
// forge has not made, or one not the mod's own size, leaves the mod's picture standing.

import { snapForgeFrame } from './forgeFrames.js';
import { frameToColor32, layFrame } from './fpsWeapon.js';
import { fistArmourOf, fistRecordLook } from './fistArmour.js';
import { forgeHeldPicture } from '../systems/studioArt/studioArt.js';

/** Handheld Torches' sprite archive and its torch record (systems/handheldTorches.js SPRITE_ARCHIVE). */
export const TORCH_ARCHIVE = 112359;
export const TORCH_RECORD = 0;
/** The held thing's own layers, and the hands' (alone the leather glove; a set's name after it, that set's). */
export const TORCH_LAYER = 'Torch';
export const HANDS = 'Hands';
/** The mod's torch frame's size: a forged frame of any other size is not worn. */
export const TORCH_SIZE = Object.freeze({ width: 90, height: 205 });

/**
 * The hands' layer and its dye in the gauntlets of `armour` (fistArmour.js fistArmourOf): a punch's look, the leather
 * glove's with none worn.
 * @param {ReturnType<typeof fistArmourOf> | null} armour
 * @returns {{ layer: string, dye: number | null }}
 */
export function heldHandsLook(armour) {
  const hand = armour ? fistRecordLook(armour, 0) : null;
  return { layer: `${HANDS}${hand?.set ?? ''}`, dye: hand?.dye ?? null };
}

/** What a held sprite is cached by: the hands' layer and dye. @param {{ layer: string, dye: number | null }} hands */
export const heldHandsKey = (hands) => `${hands.layer}:${hands.dye ?? ''}`;

/**
 * One forged frame: the held thing's layer (`own`, its own `dye`) with the hands' layer laid over it, both snapped to
 * `palette` and dyed, in the port's color32 shape with the rows as the PNGs have them (a screen quad's). Null when
 * either layer is missing or not `size`.
 * @param {{ width: number, height: number, data: Uint8Array } | null} own
 * @param {{ width: number, height: number, data: Uint8Array } | null} hands
 * @param {any} palette @param {{ width: number, height: number }} size
 * @param {{ own?: number | null, hands?: number | null }} [dyes]
 */
export function layHeld(own, hands, palette, size, dyes = {}) {
  const fits = (/** @type {any} */ p) => p && p.width === size.width && p.height === size.height;
  if (!palette || !fits(own) || !fits(hands)) return null;
  const base = frameToColor32(snapForgeFrame(/** @type {any} */ (own), palette), palette, dyes.own ?? null);
  return layFrame(base, frameToColor32(snapForgeFrame(/** @type {any} */ (hands), palette), palette, dyes.hands ?? null));
}

/**
 * Handheld Torches' sprite door with the forge's torch in it (systems/handheldTorches.js `loadSprite`, `spriteKey`):
 * the torch record's frames are the forge's in the gauntlets `slots()` wears, else `fallback`'s (the mod's own); the
 * lantern's are always the mod's (a lit lantern hangs at the waist). A frame carries its `key` (the hands' look), so a
 * change of gauntlets uploads its own texture.
 * @param {{ palette: any, slots: () => any, fallback: (record: number, frame: number) => Promise<any>,
 *   ask?: (archive: number, record: number, frame: number, layer: string) => Promise<any> }} deps
 */
export function torchSprites({ palette, slots, fallback, ask = forgeHeldPicture }) {
  const hands = () => heldHandsLook(fistArmourOf(slots?.() ?? null));
  return {
    spriteKey: () => heldHandsKey(hands()),
    /** @param {number} record @param {number} frame */
    async loadSprite(record, frame) {
      if (record !== TORCH_RECORD) return fallback(record, frame);
      const look = hands();
      const [own, over] = await Promise.all([
        Promise.resolve(ask(TORCH_ARCHIVE, record, frame, TORCH_LAYER)).catch(() => null),
        Promise.resolve(ask(TORCH_ARCHIVE, record, 0, look.layer)).catch(() => null),   // the hand holds still
      ]);
      const laid = layHeld(own, over, palette, TORCH_SIZE, { hands: look.dye });
      return laid ? { ...laid, key: `forge:${heldHandsKey(look)}` } : fallback(record, frame);
    },
  };
}
