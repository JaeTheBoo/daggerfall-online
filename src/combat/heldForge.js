// @ts-check
// What the left hand holds in first person, in the forge's own art (tools/sprite-forge/fptorch.py, fplantern.py,
// fpshield.py): the torch and the lantern Handheld Torches draws (TEXTURE.112359 records 0 and 1) and the shields Shield
// Widget draws (TEXTURE.112360-3). A frame is two layers, as the bow's are (combat/bowLook.js): the torch and its flame
// (`_Torch`), the lantern and its candle (`_Lantern`) or a shield in its wear (`_Shield`, dyed by its metal), and over it
// the hands in the gauntlets worn (`_Hands`, `_HandsDaedric`), dyed as the fists' are. Each layer is snapped to palette
// indices (forgeFrames.js), so the dye takes it as a classic frame. A layer the forge has not made, or one not the
// record's own size, leaves the door's own picture standing (the forge's flat render, systems/handheldTorchesArt.js).

import { snapForgeFrame } from './forgeFrames.js';
import { frameToColor32, layFrame } from './fpsWeapon.js';
import { fistArmourOf, fistRecordLook } from './fistArmour.js';
import { forgeHeldPicture } from '../systems/studioArt/studioArt.js';
import { isChain, isLeather, plateMetal } from '../systems/armorMaterials.js';
import { armorDyeColor } from '../systems/item/itemDye.js';
import { MATERIAL_NAMES } from '../systems/item/itemInfo.js';
import { shieldTextureName } from './shieldWidget.js';
import { SHIELD_ARCHIVE_SIZES } from './shieldWidgetAssets.js';
import { SPRITE_ARCHIVE } from '../systems/handheldTorches.js';
import { HANDS_LAYER } from './bowLook.js';

/** The torch's and the lantern's records in Handheld Torches' sprite archive (systems/handheldTorches.js SPRITE_ARCHIVE). */
export const TORCH_RECORD = 0;
export const LANTERN_RECORD = 1;
/** The held thing's own layers, and the hands' (alone the leather glove; a set's name after it, that set's). */
export const TORCH_LAYER = 'Torch';
export const LANTERN_LAYER = 'Lantern';
export { HANDS_LAYER };
/** Each record's frame size: a forged frame of any other size is not worn. */
export const TORCH_SIZE = Object.freeze({ width: 90, height: 205 });
export const LANTERN_SIZE = Object.freeze({ width: 110, height: 138 });
/** The records the forge draws, each its own layer and size. */
export const HELD_RECORDS = Object.freeze({
  [TORCH_RECORD]: Object.freeze({ layer: TORCH_LAYER, size: TORCH_SIZE }),
  [LANTERN_RECORD]: Object.freeze({ layer: LANTERN_LAYER, size: LANTERN_SIZE }),
});

/**
 * The hands' layer and its dye in the gauntlets of `armour` (fistArmour.js fistArmourOf): a punch's look, the leather
 * glove's with none worn.
 * @param {ReturnType<typeof fistArmourOf> | null} armour
 * @returns {{ layer: string, dye: number | null }}
 */
export function heldHandsLook(armour) {
  const hand = armour ? fistRecordLook(armour, 0) : null;
  return { layer: `${HANDS_LAYER}${hand?.set ?? ''}`, dye: hand?.dye ?? null };
}

/** What a held sprite is cached by: the hands' layer and dye. @param {{ layer: string, dye: number | null }} hands */
export const heldHandsKey = (hands) => `${hands.layer}:${hands.dye ?? ''}`;

/**
 * One forged frame: the held thing's layer (`own`, its own `dye`) with the hands' laid over it, both snapped to
 * `palette` and dyed, in color32 with the PNGs' rows (a screen quad's). Null when either is missing or not `size`.
 * @param {{ width: number, height: number, data: Uint8Array } | null} own
 * @param {{ width: number, height: number, data: Uint8Array } | null} hands
 * @param {any} palette @param {{ width: number, height: number }} size
 * @param {{ own?: number | null, hands?: number | null }} [dyes]
 */
export function layHeld(own, hands, palette, size, dyes = {}) {
  const fits = (/** @type {any} */ pic) => pic && pic.width === size.width && pic.height === size.height;
  if (!palette || !fits(own) || !fits(hands)) return null;
  const base = frameToColor32(snapForgeFrame(/** @type {any} */ (own), palette), palette, dyes.own ?? null);
  return layFrame(base, frameToColor32(snapForgeFrame(/** @type {any} */ (hands), palette), palette, dyes.hands ?? null));
}

/**
 * Handheld Torches' sprite door with the forge's torch and lantern in it (systems/handheldTorches.js `loadSprite`,
 * `spriteKey`): each record's frames are the forge's layers in the gauntlets `slots()` wears, else `fallback`'s (the
 * door's own, the forge's flat render in the bare glove). A frame carries its `key` (the hands' look), so a change of
 * gauntlets uploads its own texture.
 * @param {{ palette: any, slots: () => any, fallback: (record: number, frame: number) => Promise<any>,
 *   ask?: (archive: number, record: number, frame: number, layer: string) => Promise<any> }} deps
 */
export function torchSprites({ palette, slots, fallback, ask = forgeHeldPicture }) {
  const hands = () => heldHandsLook(fistArmourOf(slots?.() ?? null));
  return {
    spriteKey: () => heldHandsKey(hands()),
    /** @param {number} record @param {number} frame */
    async loadSprite(record, frame) {
      const held = Object.hasOwn(HELD_RECORDS, record) ? HELD_RECORDS[record] : null;
      if (!held) return fallback(record, frame);
      const look = hands();
      const [own, over] = await Promise.all([
        Promise.resolve(ask(SPRITE_ARCHIVE, record, frame, held.layer)).catch(() => null),
        Promise.resolve(ask(SPRITE_ARCHIVE, record, 0, look.layer)).catch(() => null),   // the hand holds still
      ]);
      const laid = layHeld(own, over, palette, held.size, { hands: look.dye });
      return laid ? { ...laid, key: `forge:${heldHandsKey(look)}` } : fallback(record, frame);
    },
  };
}

/** A shield's own layer, and Shield Widget's condition tiers: ten records apart, the forge's one a tier. */
export const SHIELD_LAYER = 'Shield';
export const SHIELD_TIER_RECORDS = Object.freeze([0, 10, 20]);
/** The metals the forge makes a shield of their own for (fpshield.py DESIGNS): its layer is `Shield<Metal>`. */
export const SHIELD_MAKES = Object.freeze(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony',
  'Orcish', 'Daedric']);

/**
 * The make a shield is drawn in: its metal's, or '' for leather and chain (the plain wooden shield).
 * @param {any} item
 * @returns {string}
 */
export function shieldMake(item) {
  const material = item?.material ?? 0;
  if (isLeather(material) || isChain(material)) return '';
  const metal = plateMetal(material);
  const name = metal == null ? '' : MATERIAL_NAMES[metal];
  return SHIELD_MAKES.includes(name) ? name : '';
}

/**
 * The dye a shield's metal takes, as the paper doll dyes the piece: none for leather, chain and steel (the band is
 * steel's already), else its plate metal's.
 * @param {any} item
 * @returns {number | null}
 */
export function shieldDye(item) {
  const material = item?.material ?? 0;
  if (isLeather(material) || isChain(material)) return null;
  const metal = plateMetal(material);
  return metal == null || MATERIAL_NAMES[metal] === 'Steel' ? null : armorDyeColor(material);
}

/**
 * The forge's layers for Shield Widget's sprite `index` (shieldWidget.js shieldTextureName): the shield in that
 * record's condition tier and frame, in `make` (shieldMake), the hands at that frame. The mod's records are a material
 * group and a tier; the forge draws a shield a tier in each make, its colour the dye's.
 * @param {number} index @param {string} [make]
 */
export function shieldLayers(index, make = '') {
  const { archive, record, frame } = shieldTextureName(index);
  const tier = SHIELD_TIER_RECORDS[Math.min(2, Math.floor(record / 10))];
  return { archive, frame, own: { record: tier, layer: `${SHIELD_LAYER}${make}` }, hands: { record: 0 } };
}

/**
 * Shield Widget's sprite door, the forge's shields: the shield `item()` holds (its metal's make and dye; the plain
 * shield where its make is not drawn) in the gauntlets `slots()` wears, or null while a layer is not to be had (the
 * studio's listing late, a picture that would not load). `key(index)` names the look a sprite is drawn in, so a new
 * shield metal or new gauntlets upload their own texture.
 * @param {{ palette: any, slots: () => any, item: () => any,
 *   ask?: (archive: number, record: number, frame: number, layer: string) => Promise<any> }} deps
 */
export function shieldSprites({ palette, slots, item, ask = forgeHeldPicture }) {
  const look = () => ({ hands: heldHandsLook(fistArmourOf(slots?.() ?? null)), dye: shieldDye(item?.()), make: shieldMake(item?.()) });
  const named = (/** @type {ReturnType<typeof look>} */ seen) => `${heldHandsKey(seen.hands)}:${seen.dye ?? ''}:${seen.make}`;
  return {
    /** @param {number} index */
    key: (index) => `${index}:${named(look())}`,
    /** @param {number} index */
    async image(index) {
      const seen = look();
      const { archive, frame, own, hands } = shieldLayers(index, seen.make);
      const size = SHIELD_ARCHIVE_SIZES[/** @type {keyof typeof SHIELD_ARCHIVE_SIZES} */ (archive)];
      const layer = (/** @type {string} */ name) => Promise.resolve(ask(archive, own.record, frame, name)).catch(() => null);
      const [made, over] = await Promise.all([
        layer(own.layer),
        Promise.resolve(ask(archive, hands.record, frame, seen.hands.layer)).catch(() => null),
      ]);
      const body = made ?? (seen.make ? await layer(SHIELD_LAYER) : null);   // a make not drawn: the plain shield
      const laid = size ? layHeld(body, over, palette, size, { own: seen.dye, hands: seen.hands.dye }) : null;
      return laid ? { ...laid, key: `forge:${named(seen)}` } : null;
    },
  };
}
