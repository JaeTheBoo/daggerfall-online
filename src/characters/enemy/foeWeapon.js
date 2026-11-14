// @ts-check
// A forged class foe is drawn in what it wears and holds (systems/studioArt/forgeDressed.js): its rolled armour, each
// piece in its own metal, the clothes under it, its weapon. Where its look is not whole yet it draws the bow, crossbow
// or staff it carries (forgeBows.js, forgeCrossbows.js, forgeStaffs.js) in its class outfit, and where the player's own
// art or a mod draws its class archive, that archive (forgeYields.js). Its billboard keeps the class archive until the
// new archive has loaded. Its name in a revenant's tale stays the class archive's; a dressed foe falls in its own dress.
// A peer's copy of a street foe is dressed in its owner's kit, as each record brings it (puppetGear). A dressed look
// no living billboard draws lets its pictures go (forgetDressed).

import { forgeBowArchive, forgeBowLayerOf } from '../../systems/studioArt/forgeBows.js';
import { forgeStaffArchive, forgeStaffLayerOf } from '../../systems/studioArt/forgeStaffs.js';
import { forgeCrossbowArchive, forgeCrossbowLayerOf } from '../../systems/studioArt/forgeCrossbows.js';
import { studioComposes, studioForgeStrips } from '../../systems/studioArt/studioArt.js';
import { ownArtCovers } from '../../systems/studioArt/forgeYields.js';
import { dressedLook, dressedArchive, foeRunLook, forgetDressed, setFoeHolds, wornByPeople } from '../../systems/studioArt/forgeDressed.js';
import { forgeMovesArchive, isDressedArchive, dressedLookArchive, FORGE_MOVES_ARCHIVE } from '../../systems/studioArt/forgeMoves.js';
import { forgeRaceOf } from '../../systems/studioArt/forgeRaces.js';
import { addVendorTextures, releaseVendorArchive } from '../../systems/textureReplacement.js';
import { createWeapon } from '../../combat/enemyEquipment.js';
import { RACES } from '../../systems/races.js';
import { foeSpriteDress } from '../foeBodies.js';
import LOOKS from '../../systems/studioArt/forgeLooks.json' with { type: 'json' };

/** Class archive `archive` drawn with the forged weapon `item` is, or null where the forge made none. @param {any} item */
export function forgedWeaponArchive(archive, item) {
  const bow = forgeBowLayerOf(item);
  if (bow) return forgeBowArchive(archive, bow);
  const crossbow = forgeCrossbowLayerOf(item);
  if (crossbow) return forgeCrossbowArchive(archive, crossbow);
  const staff = forgeStaffLayerOf(item);
  return staff ? forgeStaffArchive(archive, staff) : null;
}

/** Class foe `entity`'s dressed archive on class archive `base` (forgeDressed.js), or null where its look is not whole
 *  or the studio has not installed the forge's strips. Its class's own clothes where every strip of them is drawn,
 *  else the plain clothes every foe wears, so a kit not yet drawn in every move never sends it back to the class
 *  outfit. `worn` what it wears, where not its own equip table (a peer's copy: its owner's kit).
 *  @param {number} base @param {any} entity @param {any[]} [worn] */
export function dressedFoeArchive(base, entity, worn) {
  const body = LOOKS.looks[/** @type {keyof typeof LOOKS.looks} */ (String(base))]?.body;
  if (!body) return null;
  for (const kit of [true, false]) {
    const dress = foeSpriteDress(entity, body, worn, { kit });
    if (!dress) return null;
    const raceId = RACES[/** @type {keyof typeof RACES} */ (dress.race)];
    const strips = studioForgeStrips();
    const look = foeRunLook(dressedLook(base, dress.slots, { race: forgeRaceOf(raceId), face: dress.faceIndex }), strips?.listed);
    const at = look ? dressedArchive(look, { strips, register: addVendorTextures }) : null;
    if (at != null) return at;
  }
  return null;
}

/** The foes whose kit is their owner's, still to come on the wire: none is dressed at its stand. @type {WeakSet<object>} */
const KIT_OWED = new WeakSet();
/** A peer's copy of a street foe: no loot of this player's (its body is its owner's), and its sprite waits for its
 *  owner's kit (puppetGear). @param {any} entity */
export function puppetEntity(entity) {
  entity.items = [];
  KIT_OWED.add(entity);
}

/** Each foe's dressed archive its host loads before standing it (standingTexture), and the foes it has loaded for. */
const LOADED = new WeakMap(), READY = new WeakSet();
/** Each billboard's class archive, and the archive it was last told to draw. */
const BASE = new WeakMap(), DRESSING = new WeakMap();
/** Who draws each dressed archive: billboards, and foes loading it to stand, with when they asked. */
const BATCHES = new Map(), STANDING = new Map();
/** A stand that has not put up its billboard this long after loading its look never will. */
const STAND_MS = 30_000;
const clock = () => globalThis.performance?.now?.() ?? Date.now();
const holders = (/** @type {Map<number, Map<any, number>>} */ of, /** @type {number} */ archive) => {
  if (!of.has(archive)) of.set(archive, new Map());
  return /** @type {Map<any, number>} */ (of.get(archive));
};
setFoeHolds((archive) => !!BATCHES.get(archive)?.size || !!STANDING.get(archive)?.size);

/**
 * Let go of the pictures of every dressed look no living billboard draws, no foe is loading to stand and no person
 * wears (forgeDressed.js holdDressed). A street's foes are nearly all dressed apart, so a look kept for good was 13 MB
 * a foe that ever stood.
 * @param {(archive: number) => any} [forget]
 */
export function sweepDressed(forget = (archive) => forgetDressed(archive, releaseVendorArchive)) {
  const now = clock();
  for (const archive of new Set([...BATCHES.keys(), ...STANDING.keys()])) {
    const batches = BATCHES.get(archive), standing = STANDING.get(archive);
    for (const batch of batches?.keys() ?? []) if (batch._dead || DRESSING.get(batch) !== archive) batches?.delete(batch);
    for (const [entity, since] of standing ?? []) if (now - since > STAND_MS || LOADED.get(entity) !== archive) standing?.delete(entity);
    if (batches?.size || standing?.size || wornByPeople(archive)) continue;
    BATCHES.delete(archive);
    STANDING.delete(archive);
    forget(archive);
  }
}

/**
 * The texture a class foe stands on: its class archive's file. A foe dressed in a look of its own draws none of the
 * class archive's pictures, so the file is read alone (dataPipeline.js getTexture `pictures: false`) while its look is
 * composed, and its billboard draws its look at once (wieldForgedWeapon). Any other foe: its class archive as ever.
 * @param {number} archive @param {any} entity @param {(archive: number, how?: { pictures?: boolean }) => Promise<any>} getTexture
 * @param {(archive: number) => boolean} [composes] @param {(base: number, entity: any) => number | null} [dress]
 */
export async function standingTexture(archive, entity, getTexture, composes = studioComposes, dress = dressedFoeArchive) {
  sweepDressed();
  const dressed = !KIT_OWED.has(entity) && composes(archive) && !ownArtCovers(archive) ? dress(archive, entity) : null;
  if (dressed == null) return getTexture(archive);
  holders(STANDING, dressed).set(entity, clock());
  LOADED.set(entity, dressed);
  const [own, file] = await Promise.all([
    Promise.resolve().then(() => getTexture(dressed)).catch(() => null),
    getTexture(archive, { pictures: false }),
  ]);
  if (!own) {   // its look would not load: the class look stands
    LOADED.delete(entity);
    return getTexture(archive);
  }
  READY.add(entity);
  return file;
}

/**
 * Point `batch` (a foe's billboard, drawn from class archive `batch.archive`) at the foe dressed in what `entity` wears,
 * else at that archive composed with the bow or staff it holds, once `getTexture` has it - where the studio composes
 * the class archive's look. A dressed foe's own moves (its fall) are asked for with it. Answers the batch, so a host
 * wraps its billboard in it and grows nothing. A peer's copy waits for its owner's kit (puppetGear).
 * @param {any} batch @param {any} entity @param {(archive: number) => Promise<any>} getTexture
 * @param {(archive: number) => boolean} [composes] @param {(base: number, entity: any) => number | null} [dress]
 */
export function wieldForgedWeapon(batch, entity, getTexture, composes = studioComposes, dress = dressedFoeArchive) {
  if (!batch || typeof getTexture !== 'function') return batch;
  if (!BASE.has(batch)) BASE.set(batch, batch.archive);
  if (KIT_OWED.has(entity)) return batch;
  return dressBatch(batch, entity, getTexture, composes, dress);
}

/** The look a billboard's `archive` draws: a class archive's or a dressed look's, its own moves' archive with it.
 *  @param {number} archive */
const lookArchive = (archive) => dressedLookArchive(archive) ??
  (archive > FORGE_MOVES_ARCHIVE && archive <= FORGE_MOVES_ARCHIVE + 511 ? archive - FORGE_MOVES_ARCHIVE : archive);

/** The archive a billboard draws for `entity` (wieldForgedWeapon), moved to once loaded: at once where its stand
 *  loaded it. Its class archive, where the player's own art or a mod draws it (forgeYields.js). */
function dressBatch(/** @type {any} */ batch, /** @type {any} */ entity, /** @type {any} */ getTexture, /** @type {any} */ composes, /** @type {any} */ dress) {
  const from = BASE.get(batch) ?? batch.archive;
  const kept = ownArtCovers(from);
  const dressed = !kept && composes(from) ? dress(from, entity) : null;
  const weapon = kept ? null : forgedWeaponArchive(from, entity?.weapon);
  const at = dressed ?? (weapon != null && composes(weapon) ? weapon : null);
  if (at == null && !DRESSING.has(batch)) return batch;
  const target = at ?? from;
  DRESSING.set(batch, target);
  if (dressed != null) holders(BATCHES, dressed).set(batch, clock());
  if (target === batch.archive) return batch;
  const moves = dressed != null ? forgeMovesArchive(dressed) : null;
  if (dressed != null && LOADED.get(entity) === dressed && READY.has(entity)) batch.archive = target;
  const was = lookArchive(batch.archive);
  Promise.resolve()
    .then(() => getTexture(target))
    .then((texture) => {
      // a breath, a run or a war cry moves the batch onto its own moves' archive and back meanwhile: the same look
      if (!texture || lookArchive(batch.archive) !== was || DRESSING.get(batch) !== target) return;
      batch.archive = target;
      if (moves != null) Promise.resolve(getTexture(moves)).catch(() => {});
    })
    .catch(() => {});
  return batch;
}

/**
 * A peer's copy's record onto its gear: its owner's weapon (`w`, rebuilt from the descriptor, no dice: the stack roll
 * is fixed), and its sprite dressed in its owner's kit (`lw`, read by foeBodies.js applyWireLook) - so it wears the
 * pieces, clothes and race its owner's sprite does - dressed again when the kit or the weapon changes. It carries no
 * loot: the kit is drawn, never held.
 * @param {any} foe the copy, its `batch` its billboard @param {any} record its owner's record @param {(archive: number) => Promise<any>} getTexture
 * @param {{ composes?: (archive: number) => boolean, dress?: (base: number, entity: any, worn?: any[]) => number | null }} [o]
 */
export function puppetGear(foe, record, getTexture, { composes = studioComposes, dress = dressedFoeArchive } = {}) {
  if (record.w !== undefined) {
    const cur = foe.entity.weapon;
    if (record.w === null) { if (cur) foe.entity.weapon = null; }
    else if (!cur || cur.templateIndex !== record.w[0] || (cur.material | 0) !== record.w[1]) foe.entity.weapon = createWeapon(record.w[0], record.w[1], () => 0.5);
  }
  if (!foe.batch || foe.batch._dead || foe._mwWornWire == null || typeof getTexture !== 'function') return;
  const held = foe.entity.weapon;
  const key = `${foe._mwWornWireKey}|${held ? `${held.templateIndex}:${held.material | 0}` : ''}`;
  if (foe._spriteKit === key) return;
  foe._spriteKit = key;
  sweepDressed();
  dressBatch(foe.batch, foe.entity, getTexture, composes, (/** @type {number} */ base, /** @type {any} */ e) => dress(base, e, foe._mwWornWire));
}

/** Whether `archive` is a dressed look's that some billboard, stand or person still holds (tests). @param {number} archive */
export const dressedHeld = (archive) => isDressedArchive(archive) && (!!BATCHES.get(archive)?.size || !!STANDING.get(archive)?.size || wornByPeople(archive));
