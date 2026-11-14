// @ts-check
// The minute of the owner's clock a pet last grew each horse's bond, by the horse's seed (systems/steedCare.js petHorse:
// one counted pet in PET_EVERY). Kept in the character's save, in the per-mod slot (systems/modSaveData.js), so a reload
// does not grant another bond-growing pet at once; a new character starts with none. A horse item's own fields are the
// online law's (systems/item/itemFields.js), so the minute is kept beside the horse rather than on it. Read defensively:
// a row out of its law is dropped.
import { registerModSaveData } from '../modSaveData.js';

/** The save's slot. */
export const HORSE_PETS_VENDOR = 'horsePets';
/** The seeds a horse may carry (systems/item/itemFields.js `horseSeed`; 0 a horse not yet born). */
const SEED_MAX = 65535;

/** A save's record read: `{ <seed>: <minute> }`, each seed a whole number 0..SEED_MAX and each minute finite. */
export function readHorsePets(/** @type {any} */ rec) {
  const out = /** @type {Map<number, number>} */ (new Map());
  if (!rec || typeof rec !== 'object' || Array.isArray(rec)) return out;
  for (const [key, minute] of Object.entries(rec)) {
    const seed = Number(key);
    if (/^\d{1,5}$/.test(key) && seed <= SEED_MAX && typeof minute === 'number' && Number.isFinite(minute))
      out.set(seed, minute);
  }
  return out;
}

let _pets = readHorsePets(null);
/** The minute horse `seed`'s last counted pet was, or null. */
export const lastPet = (/** @type {number} */ seed) => _pets.get(seed) ?? null;
/** A counted pet of horse `seed` at `minute`. */
export function notePet(/** @type {number} */ seed, /** @type {number} */ minute) {
  if (Number.isInteger(seed) && seed >= 0 && seed <= SEED_MAX && Number.isFinite(minute)) _pets.set(seed, minute);
}
/** The record a save writes. */
export const horsePetsRecord = () => Object.fromEntries(_pets);
/** Tests: the pets as a save's record would restore them. */
export function _resetHorsePets(/** @type {any} */ rec = null) {
  _pets = readHorsePets(rec);
}

registerModSaveData(HORSE_PETS_VENDOR, {
  newSaveData: () => ({}),
  getSaveData: horsePetsRecord,
  restoreSaveData: (rec) => {
    _pets = readHorsePets(rec);
  },
});
