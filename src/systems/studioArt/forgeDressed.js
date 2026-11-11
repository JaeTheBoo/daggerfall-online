// @ts-check
// A PERSON DRAWN IN WHAT THEY WEAR. A class archive's look draws Daggerfall's class outfit; a dressed look draws the
// same body in the same records, in the armour, clothes and weapon a character has (forgeWardrobe.js wornLook), each
// piece in its own metal. Each distinct look gets an archive pair when first asked: its records at an even number past
// DRESSED_ARCHIVE, the forge's own moves at the odd one beside it. Its frames are composed when first drawn, as the
// class looks' are. A look is used only once every layer it needs is drawn in every animation it plays.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { EQUIP_SLOTS } from '../equip.js';
import { MATERIAL_NAMES } from '../item/itemInfo.js';
import { wornLook, SHEATH_OF_TEMPLATE } from './forgeWardrobe.js';
import { forgeBowLayerOf, forgeBowDye } from './forgeBows.js';
import { forgeCrossbowLayerOf, forgeCrossbowDye } from './forgeCrossbows.js';
import { forgeStaffLayerOf, forgeStaffDye } from './forgeStaffs.js';
import { composeFrame, composeRecord, layerPath, lookCell, heldLayerOf, forgeLookAnims, buildKeptHeld, beastBodyOf, LAYER_DIR } from './forgeLayers.js';
import { DRESSED_ARCHIVE, DRESSED_KEPT, FORGE_MOVES_SCALE } from './forgeMoves.js';
import { forgeGunLayerOf, gunHoldOf, gunLook, offAnims } from './forgeGuns.js';
import { addForgeArchive } from './forgePoints.js';

/** The kinds held as a blade: drawn as the sword is, swung as the sword swings. */
const BLADES = new Set(['dagger', 'sword', 'greatsword']);
/** A layer worn on the body that is drawn by design in a few frames only (sheaths.py `anims_of`). */
const wornWeapon = (/** @type {string} */ layer) => /^(sheath_|scabbard_)/.test(layer) || layer === 'quiver';

/**
 * The layer a weapon is held as: its metal's own (`sword_iron`, `axe_steel`, `dagger_mithril`) where the body has it,
 * else the class layer of its kind (`sword`, `axe`), else null (a mace, a flail, a hammer: no layer of their own yet).
 * A gun is held as its own (forgeGuns.js) where the body has it, and never as a class weapon.
 * @param {any} item @param {Record<string, string[]>} drawn the body's layers
 */
export function heldWeaponLayer(item, drawn) {
  const gun = forgeGunLayerOf(item);
  if (gun) return drawn[gun] ? gun : null;
  const kind = SHEATH_OF_TEMPLATE[/** @type {number} */ (item?.templateIndex)];
  const metal = (MATERIAL_NAMES[item?.material ?? -1] ?? '').toLowerCase();
  const own = !metal ? null : kind === 'axe' ? `axe_${metal}` : kind === 'dagger' ? `dagger_${metal}` : BLADES.has(kind) ? `sword_${metal}` : null;
  if (own && drawn[own]) return own;
  return kind === 'axe' ? 'axe' : BLADES.has(kind) ? 'sword' : null;
}

/**
 * The look of what a character wears and holds, on class archive `base`'s body and records: the armour and clothes
 * (wornLook, the weapon in hand drawn out of its sheath; the left hand's sheathed unless a brace holds it), each dyed
 * as its piece is; the right hand's gun, bow, crossbow, staff or blade. A gun plays its own moves (forgeGuns.js). A
 * blade in an archive whose class swings an axe is swung as the sword swings, in the axe's records (their canvases
 * hold the swing). `race` the forge's race (forgeRaces.js). Null for an archive with no class look.
 * @param {number} base @param {any} slots an equip table's slots @param {{ race?: string | null, looks?: any }} [o]
 */
export function dressedLook(base, slots, { race = null, looks = LOOKS } = {}) {
  const look = looks.looks?.[base];
  if (!look) return null;
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const right = slots?.[EQUIP_SLOTS.RightHand] ?? null, left = slots?.[EQUIP_SLOTS.LeftHand] ?? null;
  const hold = gunHoldOf(right, left);
  const worn = wornLook(slots, drawn, true, hold === 'brace');
  /** @type {any} */
  const out = { base, body: look.body, gear: worn.gear, dyes: { ...worn.dyes }, weapon: look.weapon, records: look.records, own: look.own };
  if (race) out.race = race;
  if (hold) return gunLook(out, hold, right, left, looks, lookCell);
  const bow = forgeBowLayerOf(right) ?? forgeCrossbowLayerOf(right);
  if (bow && drawn[bow]) {
    out.bow = bow;
    const dye = forgeBowDye(bow) ?? forgeCrossbowDye();
    if (dye != null) out.dyes[bow] = dye;
    return out;
  }
  if (look.weapon === 'staff') {
    const staff = forgeStaffLayerOf(right);
    if (staff && drawn[staff]) {
      out.staff = staff;
      const dye = forgeStaffDye(staff);
      if (dye != null) out.dyes[staff] = dye;
    }
    return out;
  }
  const held = heldWeaponLayer(right, drawn);
  if (!held) return out;
  out.weapon = held;   // a class sword or axe in its own grey, as the class looks draw it
  if (BLADES.has(SHEATH_OF_TEMPLATE[right.templateIndex]) && look.weapon === 'axe') {
    out.records = look.records.map((/** @type {any} */ rec) => (rec.anim === 'attack_axe' ? { ...rec, anim: 'attack_sword' } : rec));
  }
  return out;
}

/**
 * Whether every layer a dressed look draws is drawn in every animation it plays, both strips listed - its body (a
 * beast race's own), each piece worn and the weapon in hand; a worn weapon only where it is drawn by design.
 * @param {any} look @param {Set<string>} listed the studio's listed strips (forgeLayers.js forgeStripsOf)
 */
export function dressedWhole(look, listed, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const has = (/** @type {string} */ layer, /** @type {string} */ anim) =>
    !!drawn[layer]?.includes(anim) && listed.has(layerPath(look.body, layer, anim)) && listed.has(layerPath(look.body, layer, anim, true));
  const own = beastBodyOf(look, drawn);
  if (own !== 'body' && !forgeLookAnims(look).every((anim) => has(own, anim))) return false;
  return forgeLookAnims(look).every((anim) =>
    look.gear.every((/** @type {string} */ layer) => wornWeapon(layer) || has(layer, anim)) &&
    has(own, anim) &&
    has(heldLayerOf(look, anim, looks), anim)) && offAnims(look).every((anim) => has(look.off, anim));
}

/** @type {Map<string, number>} each dressed look's archive, by its key */
const dressed = new Map();
/** @type {Map<number, any>} each dressed archive's look */
const dressedLooks = new Map();
/** The look a dressed archive draws, or null. @param {number} archive */
export const dressedLookOf = (archive) => dressedLooks.get(archive) ?? null;

/** A dressed look's key: everything its pictures are drawn from. @param {any} look */
export const dressedKey = (look) => JSON.stringify([look.base, look.race ?? '', look.weapon, look.off ?? '', look.bow ?? '', look.staff ?? '',
  look.gear, Object.entries(look.dyes ?? {}).sort(), look.records.map((/** @type {any} */ rec) => rec.anim).join()]);

/**
 * A dressed look's archive: registered with the texture door the first time the look is asked (its records' frames
 * and its own moves', composed when first drawn), the same archive after. Null where the studio's strips are not
 * installed, the look is not whole, or every archive is taken.
 * @param {any} look @param {{ strips: { listed: Set<string>, strip: (path: string) => Promise<any> } | null,
 *   register: (entries: any[]) => number, looks?: any }} io
 */
export function dressedArchive(look, { strips, register, looks = LOOKS }) {
  const key = dressedKey(look);
  const known = dressed.get(key);
  if (known != null) return known;
  if (!strips || dressed.size >= DRESSED_KEPT || !dressedWhole(look, strips.listed, looks)) return null;
  const archive = DRESSED_ARCHIVE + 2 * dressed.size, own = archive + 1, strip = strips.strip;
  const fileName = `studio:${LAYER_DIR}/${look.body}#dressed-${archive}`;
  /** @type {any[]} */
  const entries = [];
  look.records.forEach((/** @type {any} */ rec, /** @type {number} */ record) => {
    for (let frame = 0; frame < rec.frames; frame++) {
      const key = rec.keys?.[frame] ?? frame;   // the class record's keyed frame, as the class archive plays it
      entries.push({ archive, record, frame, studio: true, standIn: true, fileName,
        build: async () => ({ ...(await buildKeptHeld(archive, record, frame, composeRecord(look, look.base, record, rec, key, strip, looks))), scale: FORGE_MOVES_SCALE }) });
    }
  });
  look.own.forEach((/** @type {any} */ rec, /** @type {number} */ record) => {
    const { cell, root } = lookCell(look, rec.anim, looks);
    for (let frame = 0; frame < rec.frames; frame++) {
      entries.push({ archive: own, record, frame, studio: true, standIn: true, fileName,
        build: async () => ({ ...(await buildKeptHeld(own, record, frame, composeFrame(look, rec.anim, rec.view, frame, cell, root, strip, looks))), scale: FORGE_MOVES_SCALE }) });
    }
  });
  register(entries);
  addForgeArchive(archive, look, false);
  addForgeArchive(own, look, true);
  dressed.set(key, archive);
  dressedLooks.set(archive, look);
  return archive;
}

/** Forget every dressed look (tests). */
export function _resetDressed() { dressed.clear(); dressedLooks.clear(); }
