// Classic first-person weapons - the TRUE Daggerfall method, 1:1
// (design pivot 2026-08-17, Mac-directed: the voxel FP viewmodel is
// ON ICE; see characters/characterSprite + anims ATTACKS_FP for the
// iced surface and Combat.md for the record).
//
// Sources, verbatim: FPSWeapon.cs (frame/record selection, the
// 320x200 screen-space alignment math), WeaponBasics.cs (the seven
// per-type animation tables, filenames incl. the WEAPO1xx enchanted
// variants), ItemHelper.ConvertItemToAPIWeaponType (template-index ->
// animation set, enchanted promotion), ImageProcessing.ChangeDye
// (metal dye over palette band 0x70-0x7F - dyes.js owns the tables).
//
// The swing STATE MACHINE is untouched: weaponStates.js already runs
// WeaponManager verbatim (frames 0..4 on the classic tick, bow
// draw/hold/loose). This module only maps (state, frame) to the CIF
// art and draws it the way DaggerfallUI does.
//
// Departures (documented):
//   - weaponOffsetHeight is 0: the large HUD does not exist here yet.
// FlipHorizontal (Controls/Handedness == 1, StartGameBehaviour :269 -
// "only supporting left-hand rendering for now") landed with AUDIT 28
// W13: the mirror and the AlignRight -> AlignLeft swap on the three
// symmetric states, as FPSWeapon :378-388 and :459-464 have them.

import { CifRciFile } from '../formats/cifRciFile.js';
import { getInt } from '../systems/settings/settings.js'; // AUDIT 28 W13: Controls/Handedness
import { getPref } from '../systems/uiPrefs.js'; // MAC-I: the first-person lighting switch
import { isEnchanted } from '../systems/inventory.js'; // AUDIT 17e C2
import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';
import { atlasFileName } from './diverseWeapons/diverseWeapons.js'; // DW1: FPSWeapon.cs:637-644 - the per-template name under Diverse Weapons' flag
import { weaponFrameImage, playerWeaponFrame, attachedWeaponFrame } from '../systems/replacements/weaponFrames.js'; // TryImportCifRci's answer: the player's own frames (the Replacements pane), then the mods' bundles
import { playerCifCopy, playerFileStamp } from '../systems/replacements/playerPictures.js'; // the player's own copy of a weapon's CIF
import { forgeArtOn } from '../systems/studioArt/studioArt.js'; // the forge's frames over the mod set the port ships
import { MATERIAL_NAMES } from '../systems/item/itemInfo.js'; // MetalTypes' names, for GetNameCifRci's suffix
import { customItemClass } from '../systems/roleplayRealismItems/rriItems.js'; // RRI1: GetWeaponType is a virtual a custom class answers
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../characters/thunderlockIds.js'; // the port's own weapon (a leaf - see the file)
import { CROSSBOW_TEMPLATE } from '../characters/crossbowIds.js'; // the crossbow's numbers (a leaf)
import { CROSSBOW_FEEL } from './crossbowFeel.js'; // its frame count
import { isHandWraps } from '../characters/handWrapsIds.js'; // HAND-WRAPS: the fists' weapon (a leaf)
import { THUNDERLOCK_STRIP } from './gun/thunderlockStrip.js'; // THUNDERLOCK-ART2: each gun's cycle its strip's own frame count - leaves both
import { PISTOL_STRIP } from './gun/pistolStrip.js';
import { applyDyeToIndex, DYE_TARGETS } from '../characters/dyes.js';
import { forgeBitmaps, LEFT_HAND, oneCanvas, rowPlace, forgeDropOf, forgeShiftOf } from './forgeFrames.js'; // the game's own frames, the forge's, under any a mod answers
import { forgeLayerFrames, BARE_HAND_DYE } from './handLayers.js';
import { forgeSwayFrames } from './forgeSway.js'; // a flail's idle swung, for the walk
import { weaponWearer, wearMark } from './weaponWear.js'; // the forge frames worn as the weapon's condition falls
import { swordMake } from '../systems/studioArt/forgeShortSwords.js'; // a short blade's own make of the sword's layers

// WeaponTypes (DaggerfallUnityEnums), the animation-set ids.
export const WEAPON_TYPES = Object.freeze({
  None: -1,
  LongBlade: 0,
  LongBlade_Magic: 1,
  Staff: 2,
  Staff_Magic: 3,
  Dagger: 4,
  Dagger_Magic: 5,
  Mace: 6,
  Mace_Magic: 7,
  Flail: 8,
  Flail_Magic: 9,
  Warhammer: 10,
  Warhammer_Magic: 11,
  Battleaxe: 12,
  Battleaxe_Magic: 13,
  Bow: 14,
  Melee: 15,
  Werecreature: 16,
  // THE PORT'S OWN, past the end of DFU's enum so nothing classic
  // shifts: the Dwarven Thunderlock (systems/thunderlock.js). It has
  // no WEAPON*.CIF - its frames come off one sheet, which is why
  // WEAPON_FILE below has no row for it and combat/thunderlockArt.js
  // loads it instead.
  Thunderlock: 17,
  Thunderlock_Magic: 18,
  // PISTOLET (2026-10-21): the Dwarven Pistolet, the second gun, on the same terms - its frames off one strip
  // (combat/gun/pistoletArt.js), no WEAPON*.CIF.
  Pistolet: 19,
  Pistolet_Magic: 20,
  // the crossbow: one-handed and paired as the Pistolet is, its frames its own (combat/crossbowArt.js), no WEAPON*.CIF
  Crossbow: 21,
  Crossbow_Magic: 22,
});

/** PISTOLET: is this weapon type one of the port's own guns - the Thunderlock or the Pistolet, plain or enchanted? The one
 *  question the machine, the rig and the arm ask of a gun that is not about which gun. */
export const isGunType = (t) =>
  t === WEAPON_TYPES.Thunderlock ||
  t === WEAPON_TYPES.Thunderlock_Magic ||
  t === WEAPON_TYPES.Pistolet ||
  t === WEAPON_TYPES.Pistolet_Magic;
/** PISTOLET: the Pistolet's types, plain or enchanted. */
export const isPistoletType = (t) => t === WEAPON_TYPES.Pistolet || t === WEAPON_TYPES.Pistolet_Magic;
/** The crossbow's types, plain or enchanted. */
export const isCrossbowType = (type) => type === WEAPON_TYPES.Crossbow || type === WEAPON_TYPES.Crossbow_Magic;
/** Any of the port's own ranged weapons with frames of their own - a gun or a crossbow: what the rig loads, draws and
 *  holds out of ammunition as its own, never through a WEAPON*.CIF. */
export const isShooterType = (type) => isGunType(type) || isCrossbowType(type);
/** The one-handed ones a pair may hold, fired on the pistol lane's machines: the Pistolet and the crossbow. */
export const isHandShooterType = (type) => isPistoletType(type) || isCrossbowType(type);

// GetWeaponFilename, verbatim.
export const WEAPON_FILE = Object.freeze({
  [WEAPON_TYPES.LongBlade]: 'WEAPON04.CIF',
  [WEAPON_TYPES.LongBlade_Magic]: 'WEAPO104.CIF',
  [WEAPON_TYPES.Staff]: 'WEAPON01.CIF',
  [WEAPON_TYPES.Staff_Magic]: 'WEAPO101.CIF',
  [WEAPON_TYPES.Dagger]: 'WEAPON02.CIF',
  [WEAPON_TYPES.Dagger_Magic]: 'WEAPO102.CIF',
  [WEAPON_TYPES.Mace]: 'WEAPON05.CIF',
  [WEAPON_TYPES.Mace_Magic]: 'WEAPO105.CIF',
  [WEAPON_TYPES.Flail]: 'WEAPON06.CIF',
  [WEAPON_TYPES.Flail_Magic]: 'WEAPO106.CIF',
  [WEAPON_TYPES.Warhammer]: 'WEAPON07.CIF',
  [WEAPON_TYPES.Warhammer_Magic]: 'WEAPO107.CIF',
  [WEAPON_TYPES.Battleaxe]: 'WEAPON08.CIF',
  [WEAPON_TYPES.Battleaxe_Magic]: 'WEAPO108.CIF',
  [WEAPON_TYPES.Bow]: 'WEAPON09.CIF',
  [WEAPON_TYPES.Melee]: 'WEAPON10.CIF',
  [WEAPON_TYPES.Werecreature]: 'WEAPON11.CIF',
});

// WeaponBasics' Alignment - a leaf now (combat/weapon/weaponAlign.js), so a
// reader that wants only the enum does not take this module's world
// with it. Re-exported here: this is still the enum's front door.
export { ALIGN } from './weapon/weaponAlign.js';
import { ALIGN } from './weapon/weaponAlign.js';

// The classic 320x200 design surface every weapon image overlays.
// AUDIT 24 (wave 24): the classic 320x200 panel has one home in
// ui/native/nativePanel.js.
import { NATIVE_W, NATIVE_H } from '../ui/native/nativePanel.js';
import { weaponOffsetHeight } from '../ui/hud/hudLarge.js'; // ROAD-D D10: LargeHUDUndockedOffsetWeapon / the docked force
import { pageParam } from '../systems/pageQuery.js'; // PERF-URL: the page's query, parsed once a search
import { ghostAlpha } from '../systems/toybox/toyboxGhost.js'; // the toybox's ghost: my own weapon drawn see-through

export { NATIVE_W, NATIVE_H };

// WeaponStates order = the array index into every anim table (the
// enum's comment IS the record mapping for most sets; MagicBattleAxe
// shuffles records, which is why the tables carry Record explicitly).
export const STATE_INDEX = Object.freeze({
  Idle: 0,
  StrikeDown: 1,
  StrikeDownLeft: 2,
  StrikeLeft: 3,
  StrikeRight: 4,
  StrikeDownRight: 5,
  StrikeUp: 6,
});

// WeaponBasics animation speeds (frames per second).
const IDLE_FPS = 10,
  STRIKE_FPS = 10,
  WERE_FPS = 20,
  BOW_FPS = 10;

const A = (Record, NumFrames, FramePerSecond, Alignment, Offset) =>
  Object.freeze({ Record, NumFrames, FramePerSecond, Alignment, Offset });

// The seven tables, verbatim WeaponBasics (row order = STATE_INDEX).
export const MELEE_ANIMS = Object.freeze([
  A(0, 1, IDLE_FPS, ALIGN.Right, 0.15),
  A(1, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(2, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(3, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(4, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(5, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(6, 5, STRIKE_FPS, ALIGN.Center, 0),
]);
export const GENERAL_ANIMS = Object.freeze([
  A(0, 1, IDLE_FPS, ALIGN.Right, 0),
  A(1, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(2, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(3, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(4, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(5, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(6, 5, STRIKE_FPS, ALIGN.Right, 0),
]);
export const DAGGER_ANIMS = Object.freeze([
  A(0, 1, IDLE_FPS, ALIGN.Right, 0.04),
  A(1, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(2, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(3, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(4, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(5, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(6, 5, STRIKE_FPS, ALIGN.Right, 0),
]);
export const STAFF_ANIMS = Object.freeze([
  A(0, 1, IDLE_FPS, ALIGN.Right, 0.02),
  A(1, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(2, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(3, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(4, 5, STRIKE_FPS, ALIGN.Center, 0),
  A(5, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(6, 5, STRIKE_FPS, ALIGN.Right, 0),
]);
export const MAGIC_BATTLEAXE_ANIMS = Object.freeze([
  A(0, 1, IDLE_FPS, ALIGN.Right, 0),
  A(1, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(2, 5, STRIKE_FPS, ALIGN.Right, 0),
  A(4, 5, STRIKE_FPS, ALIGN.Right, 0), // records shuffled, verbatim
  A(5, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(3, 5, STRIKE_FPS, ALIGN.Left, 0),
  A(6, 5, STRIKE_FPS, ALIGN.Right, 0),
]);
export const BOW_ANIMS = Object.freeze([
  A(0, 1, BOW_FPS, ALIGN.Right, 0),
  A(0, 7, BOW_FPS, ALIGN.Right, 0),
  A(0, 7, BOW_FPS, ALIGN.Right, 0),
  A(0, 7, BOW_FPS, ALIGN.Right, 0),
  A(0, 7, BOW_FPS, ALIGN.Right, 0),
  A(0, 7, BOW_FPS, ALIGN.Right, 0),
  A(0, 4, BOW_FPS, ALIGN.Right, 0),
]);
export const WERECREATURE_ANIMS = Object.freeze([
  A(0, 1, IDLE_FPS, ALIGN.Center, 0.02),
  A(1, 5, WERE_FPS, ALIGN.Right, 0.2),
  A(2, 5, WERE_FPS, ALIGN.Right, 0),
  A(3, 5, WERE_FPS, ALIGN.Right, 0),
  A(4, 5, WERE_FPS, ALIGN.Right, 0),
  A(5, 5, WERE_FPS, ALIGN.Left, 0),
  A(6, 5, WERE_FPS, ALIGN.Left, 0.2),
]);

/** A gun's table, `n` fire frames. Not a WeaponBasics row - there is no
 *  such row - but the same five columns, so everything that reads an anim
 *  reads this one too. Record 0 is the idle pose, record 1 the fire
 *  frames, and every strike direction plays the same: a gun does not care
 *  which way you dragged. AlignRight, because that is where the lab
 *  settled it and where the classic weapons sit. */
const gunAnims = (n) =>
  Object.freeze([
    A(0, 1, IDLE_FPS, ALIGN.Right, 0),
    ...Array.from({ length: 6 }, () => A(1, n, STRIKE_FPS, ALIGN.Right, 0)),
  ]);
/** The Thunderlock's: THUNDERLOCK-ART2 - the owner's seven frames (combat/thunderlockArt.js THUNDERLOCK_STRIP), the rest
 *  frame first and the flash on the second, as the six-frame sheet had them. */
export const THUNDERLOCK_ANIMS = gunAnims(THUNDERLOCK_STRIP.frames);
/** The Pistolet's: its six (combat/gun/pistolStrip.js PISTOL_STRIP) - the table the Thunderlock's was. */
export const PISTOLET_ANIMS = gunAnims(PISTOL_STRIP.frames);
/** The crossbow's: its rest frame, and its cycle from the raise through the reload (combat/crossbowFeel.js). */
export const CROSSBOW_ANIMS = gunAnims(CROSSBOW_FEEL.frames);

/** GetWeaponAnims, verbatim routing. */
export function getWeaponAnims(weaponType) {
  const T = WEAPON_TYPES;
  if (weaponType === T.Thunderlock || weaponType === T.Thunderlock_Magic) return THUNDERLOCK_ANIMS; // the port's own, ahead of the verbatim routing
  if (weaponType === T.Crossbow || weaponType === T.Crossbow_Magic) return CROSSBOW_ANIMS; // its own frames' table
  if (weaponType === T.Pistolet || weaponType === T.Pistolet_Magic) return PISTOLET_ANIMS; // PISTOLET: an idle and six fire frames, AlignRight, every direction alike (THUNDERLOCK-ART2: its own table now - the Thunderlock plays seven)
  if (weaponType === T.Melee) return MELEE_ANIMS;
  if (weaponType === T.Dagger || weaponType === T.Dagger_Magic) return DAGGER_ANIMS;
  if (weaponType === T.Staff || weaponType === T.Staff_Magic) return STAFF_ANIMS;
  if (weaponType === T.Battleaxe_Magic) return MAGIC_BATTLEAXE_ANIMS;
  if (weaponType === T.Bow) return BOW_ANIMS;
  if (weaponType === T.Werecreature) return WERECREATURE_ANIMS;
  return GENERAL_ANIMS;
}

/** An enchanted type Daggerfall draws on a sheet of its own (WEAPO1xx), its painted shimmer the classic art's. The forge
 *  draws no such sheet, so the rig swings the plain one under the arcane outline instead (weaponRig.js `forgeEnchanted`).
 *  @param {number} type */
export const isEnchantedSheet = (type) => /^WEAPO1/.test(WEAPON_FILE[type] ?? '');

/** WEAPON-GLOW1 (bible/05-Combat/Weapon-Glow.md): the enchanted promotion UNDONE - the plain set a *_Magic type swings
 *  while its weapon's element shows (systems/weaponGlow.js spriteGlow): the element's outline is drawn over the plain
 *  frames, never over the WEAPO1xx sheet's painted glow. Every other type is itself. A departure from
 *  ConvertItemToAPIWeaponType, named: DFU has no element to show. */
export function plainWeaponType(type) {
  const T = WEAPON_TYPES;
  switch (type) {
    case T.LongBlade_Magic:
      return T.LongBlade;
    case T.Staff_Magic:
      return T.Staff;
    case T.Dagger_Magic:
      return T.Dagger;
    case T.Mace_Magic:
      return T.Mace;
    case T.Flail_Magic:
      return T.Flail;
    case T.Warhammer_Magic:
      return T.Warhammer;
    case T.Battleaxe_Magic:
      return T.Battleaxe;
    case T.Thunderlock_Magic:
      return T.Thunderlock;
    case T.Pistolet_Magic:
      return T.Pistolet;
    case T.Crossbow_Magic:
      return T.Crossbow;
    default:
      return type;
  }
}

/** ConvertItemToAPIWeaponType, verbatim: template index -> animation
 *  set, then the enchanted promotion. Bare hands (no item) = Melee. */
export function weaponTypeForItem(item) {
  const W = WEAPONS,
    T = WEAPON_TYPES;
  if (!item) return T.Melee;
  // V4: SetFPSWeapon's claws (LycanthropyEffect.cs:332-345) - the
  // transformed rig binds the WERECLAWS_ITEM marker, which is not a
  // template at all
  if (item.werecreatureClaws) return T.Werecreature;
  if (isHandWraps(item)) return T.Melee; // HAND-WRAPS: the bare hands' art and swing, never a magic sheet (Melee has none)
  // THE PORT'S OWN WEAPON, ahead of the verbatim switch so the switch
  // stays exactly ConvertItemToAPIWeaponType. It takes the enchanted
  // promotion the classic weapons take - there is no WEAPO1xx sheet
  // for it, so the magic art is the same sheet through a shimmer
  // (combat/thunderlockArt.js) rather than a second set of frames.
  if (item.templateIndex === THUNDERLOCK_TEMPLATE) {
    return isEnchanted(item) ? T.Thunderlock_Magic : T.Thunderlock;
  }
  if (item.templateIndex === PISTOLET_TEMPLATE) return isEnchanted(item) ? T.Pistolet_Magic : T.Pistolet; // PISTOLET: the same arm
  if (item.templateIndex === CROSSBOW_TEMPLATE) return isEnchanted(item) ? T.Crossbow_Magic : T.Crossbow;
  const cls = customItemClass(item.templateIndex); // RRI1: an Archer's Axe swings the battleaxe sheet, a Light Flail the flail's
  if (cls?.weaponType) return T[cls.weaponType(isEnchanted(item))];
  let result;
  switch (item.templateIndex) {
    case W.Dagger:
      result = T.Dagger;
      break;
    case W.Staff:
      result = T.Staff;
      break;
    case W.Tanto:
    case W.Shortsword:
    case W.Wakazashi:
    case W.Broadsword:
    case W.Saber:
    case W.Longsword:
    case W.Katana:
    case W.Claymore:
    case W.Dai_Katana:
      result = T.LongBlade;
      break;
    case W.Mace:
      result = T.Mace;
      break;
    case W.Flail:
      result = T.Flail;
      break;
    case W.Warhammer:
      result = T.Warhammer;
      break;
    case W.Battle_Axe:
    case W.War_Axe:
      result = T.Battleaxe;
      break;
    case W.Short_Bow:
    case W.Long_Bow:
      result = T.Bow;
      break;
    default:
      return T.None;
  }
  if (isEnchanted(item)) {
    // AUDIT 17e C2: the enchanted WEAPO1xx set was unreachable
    switch (result) {
      case T.Dagger:
        result = T.Dagger_Magic;
        break;
      case T.Staff:
        result = T.Staff_Magic;
        break;
      case T.LongBlade:
        result = T.LongBlade_Magic;
        break;
      case T.Mace:
        result = T.Mace_Magic;
        break;
      case T.Flail:
        result = T.Flail_Magic;
        break;
      case T.Warhammer:
        result = T.Warhammer_Magic;
        break;
      case T.Battleaxe:
        result = T.Battleaxe_Magic;
        break;
      default:
        break;
    }
  }
  return result;
}

/** ChangeDye(WeaponsAndArmor) + palette expansion for one frame:
 *  indexed bitmap -> RGBA color32 with the metal dye applied over the
 *  0x70-0x7F band. Index 0 is transparent (the CIF convention). */
export function frameToColor32(bmp, palette, dye) {
  const colors = new Uint32Array(bmp.width * bmp.height);
  const u8 = new Uint8Array(colors.buffer);
  for (let i = 0; i < bmp.data.length; i++) {
    let idx = bmp.data[i];
    if (idx === 0) continue; // classic CIF index 0 = transparent
    // No Unchanged short-circuit here (parity audit 2026-08-17): DFU's
    // DyeColors aliases Silver = SilverOrElven = Chain = Unchanged =
    // 18, and ChangeDye's switch routes 18 into the SILVER metal
    // table - the guard this bake used to carry skipped the dye for
    // every silver weapon. The CALLER guards Steel/None the way
    // FPSWeapon.GetWeaponTexture2D does; anything that reaches here
    // dyes.
    if (dye != null) idx = applyDyeToIndex(idx, dye, DYE_TARGETS.WeaponsAndArmor);
    const c = palette.get(idx);
    const o = i * 4;
    u8[o] = c.r;
    u8[o + 1] = c.g;
    u8[o + 2] = c.b;
    u8[o + 3] = 255;
  }
  return { width: bmp.width, height: bmp.height, colors };
}

/** A frame with another laid over it where that one is drawn (a layer's clear texels leave the frame under them).
 *  Pure: answers `base`, changed in place, or as it was with nothing over it. @param {any} base @param {any} [top] */
export function layFrame(base, top) {
  if (!top) return base;
  const b = new Uint8Array(base.colors.buffer),
    topBytes = new Uint8Array(top.colors.buffer);
  for (let offset = 0; offset < topBytes.length; offset += 4) {
    if (topBytes[offset + 3]) b.set(topBytes.subarray(offset, offset + 4), offset);
  }
  return base;
}

/** The forge's door shut: no frame of the forge's, where the player's own copy of the file outranks it. */
const NO_FORGE_FRAME = async () => null;

/**
 * Load one weapon's full FP art: every record's frames baked with the material's metal dye and uploaded. Returns
 *   { weaponType, anims, records: [{ width, height, frames: [tex] }], own }
 * `own` with the forge first: the player's own frames or an attached mod's are in it, so the forge's art laid on it
 * afterward (the running arms) steps aside. Cache by `${weaponType}:${material}` at the call site, and by `wear`: the
 * tier of wear its forge frames show (combat/weaponWear.js weaponWearTier).
 */
export async function loadFpsWeaponArt(
  getBytes,
  palette,
  renderer,
  weaponType,
  material = WEAPON_MATERIALS.Iron,
  item = null,
  {
    customImage = weaponFrameImage,
    attachedImage = attachedWeaponFrame,
    forgeFirst = forgeArtOn(),
    plain = false,
    forgeImage = undefined,
    look = null,
    hand = undefined,
    handDye = null,
    forgeLayer = undefined,
    wear = 0,
    wearImage = undefined,
  } = {},
) {
  // WEAPON-GLOW1: `plain` - the item's element shows, and Diverse Weapons is asked its plain set too
  const fileName = WEAPON_FILE[weaponType];
  if (!fileName) return null;
  const cif = new CifRciFile();
  cif.load(await getBytes(fileName), fileName, palette);
  // the player's own copy of the file (the Replacements pane) outranks the mods' frames; the boxes stay the game's
  const ownCif = await playerCifCopy(fileName, palette, cif);
  // FPSWeapon.GetWeaponTexture2D verbatim: "not for steel as that is
  // default colour in files" (None has no material here). Everything
  // else dyes - including Silver through the aliased 18 (see
  // frameToColor32).
  const dye = material === WEAPON_MATERIALS.Steel ? null : weaponDyeColor(material);
  // DW1: GetWeaponTextureAtlas's custom arm (FPSWeapon.cs:635-653). The
  // name every frame is ASKED by is the per-template one when Diverse
  // Weapons' flag is on and a weapon is in hand, else this file's own -
  // and the ask is TryImportCifRci's spelling, `<FILE>_<record>-<frame>
  // _<Metal>` (TextureReplacement.cs:795-801; None has no suffix).
  const askName = atlasFileName(item, fileName, undefined, plain ? false : undefined);
  const metal = material != null && material !== WEAPON_MATERIALS.None ? MATERIAL_NAMES[material] : null;
  // the forge's frames worn by their wear maps, the weapon's metal only: never a mod's frame, a hand or a classic frame
  const wearer = weaponWearer(fileName, palette, { tier: wear, metal, ...(wearImage ? { ask: wearImage } : {}) });
  // AUDIT-DW F2: every frame's ask leaves TOGETHER. Asked one after the
  // other, a longsword's 26 frames were 26 round trips in a row before
  // the rig had any art to draw - the weapon invisible for the whole
  // run. DFU's files are local and cost nothing; the port's are a fetch
  // each, so they go out as one batch.
  const customs = await customFrames(askName, metal, cif, ownCif ? playerWeaponFrame : customImage);
  const ownKey = ownCif ? `#${playerFileStamp(fileName)}` : '';
  // the player's own copy of the file outranks the forge's frames, as it does the mods'
  const forgeAsk = ownCif ? NO_FORGE_FRAME : forgeImage;
  // the forge's frames stand in for the classic file's own (forgeFrames.js): read back to palette indices, so the
  // metal dye and everything after it take them as they take the classic frame; a metal the forge shaped has its own
  // `look(record)`: a record's own set of the forge's and the dye it takes (combat/fistArmour.js: the armour the fists
  // wear). With a look, a record that has none is the plain frame: bare fists carry material 0, which names Iron.
  const lookOf = (/** @type {number} */ record) => (look ? look(record) : null);
  const forged = await forgeBitmaps(fileName, cif, palette, forgeAsk, (record) =>
    look ? (lookOf(record)?.set ?? null) : metal,
  );
  // a look in two layers (combat/bowLook.js: a bow under the hands in the gauntlets worn): the one over it is asked as
  // its own alone, and laid on with its own dye
  const overs = look
    ? await forgeBitmaps(fileName, cif, palette, forgeAsk, (record) => lookOf(record)?.over?.set ?? null, true)
    : null;
  // a weapon the forge draws in two layers (combat/handLayers.js): the hand in the worn gauntlets' set (`hand`; null
  // bare), dyed as the fists' gauntlets are (`handDye`) or as the bare fists, under the weapon in its metal's make and dye
  // and the left hand's twins of those layers, lit for it (fplayers.py --left), where the forge made them
  // a short blade of a metal with a short sword draws its own make (`OrcishShort`), keyed apart from the long one
  const make = swordMake(item, metal);
  const layers = (/** @type {boolean} */ left) =>
    forgeLayerFrames(fileName, cif, palette, {
      hand,
      metal: make,
      handDye: hand ? handDye : BARE_HAND_DYE,
      weaponDye: dye,
      toColor32: frameToColor32,
      left,
      ...(ownCif ? { ask: NO_FORGE_FRAME } : forgeLayer ? { ask: forgeLayer } : {}),
      ...(wearer
        ? {
            wear: (bmp, record, frame) =>
              wearer.worn(bmp, record, frame, left ? `${make ?? ''}${LEFT_HAND}` : make, { layer: true }),
          }
        : {}),
    });
  const [layered, layeredLefts] =
    hand !== undefined && !look ? await Promise.all([layers(false), layers(true)]) : [null, null];
  // the forge's frames first while the forge-art row is on: a record the forge draws keeps a mod's frame only where the player
  // attached the mod; the Diverse Weapons set the port ships yields to it
  const attached = forgeFirst ? await customFrames(askName, metal, cif, attachedImage) : null;
  if (attached) {
    for (let record = 0; record < cif.recordCount; record++)
      if (forged[record].some(Boolean) || layered?.[record]?.some(Boolean)) customs[record] = attached[record];
  }
  // the player's own frames or an attached mod's answer here: the forge's art laid on afterward steps aside for them
  const ownArt = !!ownCif || !!attached?.some((row) => row.some(Boolean));
  // the left hand's (tools/sprite-forge/fpleft.py): the forge's frame rendered again under the light mirrored across the
  // eye, so a frame drawn mirrored is lit from the same side as the main hand's; a set's own, else the shared one. A
  // look in two layers (a bow's) has none
  const setOf = (/** @type {number} */ record) => (look ? (lookOf(record)?.set ?? null) : metal);
  const leftFor = (/** @type {number} */ record) => !lookOf(record)?.over && forged[record].some(Boolean); // asked only where the forge drew it
  const leftSet = (/** @type {number} */ record) => (leftFor(record) ? `${setOf(record) ?? ''}${LEFT_HAND}` : null);
  const sharedLeftSet = (/** @type {number} */ record) => (leftFor(record) && setOf(record) ? LEFT_HAND : null);
  const lefts = await forgeBitmaps(fileName, cif, palette, forgeAsk, leftSet, true);
  const sharedLefts = await forgeBitmaps(fileName, cif, palette, forgeAsk, sharedLeftSet, true);
  if (wearer) {
    await Promise.all([
      wearer.wornRows(forged, setOf),
      wearer.wornRows(lefts, leftSet, true),
      wearer.wornRows(sharedLefts, sharedLeftSet, true),
    ]);
  }
  const records = [];
  for (let r = 0; r < cif.recordCount; r++) {
    const size = cif.getSize(r);
    const frames = [];
    /** @type {any[]} */
    const mirrored = [];
    // a record the forge drew on a canvas of its own (forgeFrames.js placedRow) is drawn at that size and place, but only
    // whole: every frame the forge's, none a mod's. Otherwise a placed frame gives way to the classic one
    const place = recordPlace(r, customs[r], layered?.[r], forged[r]);
    const drawn = (/** @type {any} */ pic) => (pic && (!pic.place || place) ? pic : null);
    for (let f = 0; f < cif.getFrameCount(r); f++) {
      const name = frameName(askName, r, f, metal);
      // a hit replaces THIS FRAME in the atlas and nothing else: the
      // record keeps the classic width and height (FPSWeapon.cs:398-399
      // read them off the atlas's own index), so an imported frame is
      // drawn into the classic frame's box. Weapon Widget's
      // TrueTextureSize is the module that draws it at its own size,
      // and that is the other lane.
      const custom = customs[r][f];
      const laid = custom ? null : drawn(layered?.[r]?.[f]);
      const own = laid ? null : drawn(forged[r][f]);
      const seen = own ? lookOf(r) : null;
      const top = seen?.over ? overs?.[r]?.[f] : null;
      const over = top && oneCanvas(own, top) ? top : null; // laid texel on texel: only on the frame's own canvas
      const c32 =
        custom ??
        laid ??
        layFrame(
          frameToColor32(own ?? (ownCif ?? cif).getDFBitmap(r, f), palette, seen ? seen.dye : dye),
          over && frameToColor32(over, palette, seen?.over?.dye ?? null),
        );
      const set = seen ? `${seen.set}${over ? `+${seen.over.set}` : ''}:` : '';
      // a player's picture keys apart by when it was kept: a mod's frame of the same name, or their earlier one, is not it
      const key = custom
        ? custom.ownStamp
          ? `fpw:${name}#${custom.ownStamp}`
          : `fpw:${name}`
        : laid
          ? `fpw:layers:${fileName}:${material}${make === metal ? '' : `:${make}`}:${hand ?? ''}:${r}:${f}${wearMark(laid.worn)}`
          : `fpw:${own ? 'forge:' : ''}${fileName}${ownKey}:${material}:${set}${r}:${f}${wearMark(own?.worn)}`;
      frames.push(renderer.uploadTexture('img', key, c32));
      const left = !custom && own && !over ? sameCanvas(own, lefts[r][f] ?? sharedLefts[r][f]) : null;
      const laidLeft = laid ? sameCanvas(laid, layeredLefts?.[r]?.[f]) : null; // laid already, dyed layer by layer
      mirrored.push(
        left
          ? renderer.uploadTexture(
              'img',
              `${key}:left${left.worn === own?.worn ? '' : wearMark(left.worn)}`, // keyed apart only where the hands wear apart
              frameToColor32(left, palette, seen ? seen.dye : dye),
            )
          : laidLeft
            ? renderer.uploadTexture(
                'img',
                `${key}:left${laidLeft.worn === laid?.worn ? '' : wearMark(laidLeft.worn)}`,
                laidLeft,
              )
            : null,
      );
    }
    records.push({
      ...(place
        ? {
            width: place.width,
            height: place.height,
            place: r === 0 ? [place.at[0] + forgeShiftOf(fileName), place.at[1] + forgeDropOf(fileName)] : place.at,
            ...(place.box ? { box: place.box } : {}),
          }
        : { width: size.width, height: size.height }),
      frames,
      ...(mirrored.some(Boolean) ? { mirrored } : {}),
    });
  }
  // a flail's chain swings as its bearer walks (combat/forgeSway.js): the forge's swing, where the idle worn is its own
  const sway =
    forged[0]?.[0] && !customs[0]?.[0] && !look
      ? await forgeSwayFrames(
          fileName,
          palette,
          (bmp, k) =>
            renderer.uploadTexture(
              'img',
              `fpw:forge:${fileName}:${material}:sway:${k}${wearMark(bmp.worn)}`,
              frameToColor32(bmp, palette, dye),
            ),
          metal,
          forgeAsk,
          wearer && ((bmp, record, frame) => wearer.worn(bmp, record, frame, metal)),
        )
      : null;
  return { weaponType, anims: getWeaponAnims(weaponType), records, own: ownArt, ...(sway ? { sway } : {}) };
}

/** TryImportCifRci's spelling for one frame - GetNameCifRci
 *  (TextureReplacement.cs:795-801): `<FILE>_<record>-<frame>[_<Metal>]`,
 *  nothing for MetalTypes.None. One home for the loader and the batch. */
export const frameName = (askName, record, frame, metal) => `${askName}_${record}-${frame}${metal ? `_${metal}` : ''}`;

/**
 * Where a record is drawn when the forge drew it on a canvas of its own or grew it past the classic box: `{ width,
 * height, at, box? }` (`at` its place on the 320 x 200 screen; `box` where the classic box lies in it, laid out as the
 * classic frame is), or null - the classic frame's box. Only a record whose every frame is the forge's (its layers, or
 * else its frame), none a mod's, and all on one canvas.
 * @param {number} record @param {any[]} customs @param {any[] | null | undefined} layered @param {any[]} forged
 * @returns {{ width: number, height: number, at: number[], box?: number[] } | null}
 */
export function recordPlace(record, customs, layered, forged) {
  if (customs.some(Boolean)) return null;
  const chosen = forged.map((own, frame) => layered?.[frame] ?? own);
  const at = rowPlace(chosen);
  if (!at) return null;
  const [first] = chosen;
  if (!chosen.every((pic) => oneCanvas(pic, first))) return null;
  return { width: first.width, height: first.height, at, ...(first.box ? { box: first.box } : {}) };
}

/** `left` where it lies on `own`'s canvas (the left hand's frame of a placed record is placed alike), else null. */
const sameCanvas = (/** @type {any} */ own, /** @type {any} */ left) => (oneCanvas(own, left) ? left : null);

/** AUDIT-DW F2: the atlas's custom frames by TryImportCifRci's spelling,
 *  `<FILE>_<record>-<frame>[_<Metal>]`, asked all at once - answers
 *  `customs[record][frame]` (an image, or null). `shape` is the CIF's
 *  `recordCount` and `getFrameCount(record)`; `ask` the door
 *  (weaponFrameImage). Pure, for the pin. */
export async function customFrames(askName, metal, shape, ask = weaponFrameImage) {
  const asks = [];
  const customs = [];
  for (let r = 0; r < shape.recordCount; r++) {
    const row = [];
    for (let f = 0; f < shape.getFrameCount(r); f++) {
      const name = frameName(askName, r, f, metal);
      row.push(null);
      asks.push(
        Promise.resolve(ask(name)).then(
          (img) => {
            row[f] = img ?? null;
          },
          () => {
            row[f] = null;
          },
        ),
      );
    }
    customs.push(row);
  }
  await Promise.all(asks);
  return customs;
}

/**
 * FPSWeapon.UpdateWeapon + OnGUI placement, verbatim (right-hand,
 * point filtering): the weapon image overlays a 320x200 design
 * surface stretched to the canvas, bottom-anchored above the large
 * HUD's offset, aligned per the state's table row.
 */
/** FPSWeapon :378, :459: FlipHorizontal mirrors only the states whose
 *  art is hand-symmetric - Idle, StrikeDown, StrikeUp. A left or right
 *  strike keeps its side. */
export const FLIP_STATES = Object.freeze(['Idle', 'StrikeDown', 'StrikeUp']);

/**
 * MAC-I: the first-person sprites' tint switch - the `firstPersonLighting`
 * pref (Features -> First-person lighting) with `?fplight=off` as the kill
 * door, which is the shape every other port switch here has (wispsOn,
 * floraSwayOn). It is NOT gated on the enhanced skin: the classic sprite is
 * what takes the tint, and the classic skin is where it is always drawn.
 */
export function fpLightingOn(search = globalThis.location?.search ?? '') {
  return !!getPref('firstPersonLighting') && pageParam('fplight', search) !== 'off'; // PERF-URL
}

export function drawFpsWeapon(
  renderer,
  canvas,
  art,
  state,
  frame,
  {
    flipHorizontal = getInt('Controls', 'Handedness', 0, 3) === 1,
    // ROAD-D D10: weaponOffsetHeight (FPSWeapon.cs:146-155). Read
    // through the ONE home for the large HUD's laws rather than
    // recomputed - and DEFAULTED here, so the single caller
    // (combat/weapon/weaponRig.js) does not have to know the bar exists.
    offsetHeight = weaponOffsetHeight(),
    // MAC-I: FPSWeapon.Tint (FPSWeapon.cs:108), which DFU passes to its
    // own draw (:182) and never writes - the port writes it from the
    // light the room's flats take (render/renderer.js flatLightAt). null
    // is Color.white, byte for byte, which is every caller before this.
    tint = null,
    // WEAPON-GLOW1: the element's outline over the frame (systems/weaponGlow.js spriteGlow; render/renderer.js
    // drawScreenQuadGlow) - null draws none, which is every weapon without one.
    glow = null,
  } = {},
) {
  const q = fpsWeaponQuad(canvas, art, state, frame, { flipHorizontal, offsetHeight });
  if (!q) return;
  const {
    tex,
    rect: { x, y, w, h },
    uv: src,
    rec,
  } = q;
  const seeThrough = ghostAlpha(); // the toybox's ghost: my own weapon see-through
  if (seeThrough < 1)
    renderer.drawScreenQuad(tex, { x, y, w, h }, src, [...(tint ?? [1, 1, 1]).slice(0, 3), seeThrough], {
      blend: true,
    });
  else renderer.drawScreenQuad(tex, { x, y, w, h }, src, tint ?? undefined); // MAC-I: Tint
  if (glow)
    renderer.drawScreenQuadGlow?.(tex, { x, y, w, h }, src, glow, {
      art: [rec.width, rec.height],
      view: [canvas.width, canvas.height],
    }); // WEAPON-GLOW1: emissive - the room's light never dims it; measured in the record's own pixels (an HD frame's texels are finer)
}

/**
 * TWO-HANDS: drawFpsWeapon's placement without the draw - the frame's texture, its rect on the canvas, its source
 * rect (undefined unflipped) and its record (WEAPON-GLOW1's outline is measured in the record's own pixels) - so the
 * second hand of a pair (combat/twoHands/twoHands.js) is placed by the very arithmetic the first is, and then mirrored whole.
 * Null when the art has no such record.
 */
export function fpsWeaponQuad(
  canvas,
  art,
  state,
  frame,
  { flipHorizontal = getInt('Controls', 'Handedness', 0, 3) === 1, offsetHeight = weaponOffsetHeight() } = {},
) {
  if (!art) return null;
  const flip = flipHorizontal && FLIP_STATES.includes(state);
  const stateIdx = STATE_INDEX[state] ?? 0;
  const anim = art.anims[stateIdx];
  const recordIdx = art.weaponType === WEAPON_TYPES.Bow ? 0 : anim.Record;
  const rec = art.records[recordIdx];
  if (!rec) return null;
  const f = Math.min(frame, rec.frames.length - 1);
  const tex = flip ? mirroredTex(rec, f) : rec.frames[f]; // flipped, the frame lit for the left hand
  const scaleX = canvas.width / NATIVE_W;
  const scaleY = canvas.height / NATIVE_H;
  const w = rec.width * scaleX;
  const h = rec.height * scaleY;
  if (rec.place && !rec.box) {
    // a record the forge drew on a canvas of its own: at its own place, mirrored with it
    const x = (flip ? NATIVE_W - rec.place[0] - rec.width : rec.place[0]) * scaleX;
    const src = flip ? { u0: 1, v0: 0, u1: 0, v1: 1 } : undefined;
    return { tex, rect: { x, y: rec.place[1] * scaleY - offsetHeight, w, h }, uv: src, rec, frame: f };
  }
  // a record grown past the classic box: the box is laid out as the classic frame, the picture drawn round it
  const [boxLeft, boxTop, boxWidth, boxHeight] = rec.box ?? [0, 0, rec.width, rec.height];
  const boxW = boxWidth * scaleX;
  let x;
  // AlignRight's flip arm (:459-464) is AlignLeft; AlignLeft itself is
  // not swapped (:439-446).
  const alignment = flip && anim.Alignment === ALIGN.Right ? ALIGN.Left : anim.Alignment;
  if (alignment === ALIGN.Left) x = canvas.width * anim.Offset;
  else if (alignment === ALIGN.Center) x = canvas.width / 2 - boxW / 2;
  else x = canvas.width * (1 - anim.Offset) - boxW;
  // OnGUI's rect (:388): `screenRect.height - height - weaponOffsetHeight`.
  const y = canvas.height - boxHeight * scaleY - offsetHeight;
  // The mirror: rect.xMax .. -width (:388), i.e. u from 1 to 0.
  const src = flip ? { u0: 1, v0: 0, u1: 0, v1: 1 } : undefined;
  const grownX = x - (flip ? rec.width - boxLeft - boxWidth : boxLeft) * scaleX;
  return { tex, rect: { x: grownX, y: y - boxTop * scaleY, w, h }, uv: src, rec, frame: f };
}

/** A record's frame `f` as it is drawn mirrored: the forge's left-hand frame where it has one (loadFpsWeaponArt), else
 *  the frame itself. @param {any} rec @param {number} frame */
export const mirroredTex = (rec, frame) => rec?.mirrored?.[frame] ?? rec?.frames?.[frame];
