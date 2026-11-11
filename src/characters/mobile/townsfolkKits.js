// What each of Daggerfall's townsfolk archives (mobilePerson.js PERSON_TEXTURES: a race, a sex, four outfits) wears as
// the forge draws it: the wardrobe's own garments, never Daggerfall's outfit. Redguards dress light for the desert,
// Nords warm and dark, Bretons in the Bay's colours. Each garment is one the forge draws in every move a person makes.
import { DYE_COLORS } from '../dyes.js';
import { EQUIP_SLOTS } from '../paperdoll/paperdoll.js';
import { PERSON_TEXTURES } from './mobilePerson.js';

const { Blue, Grey, Red, DarkBrown, Purple, LightBrown, White, Yellow, Green } = DYE_COLORS;
const SLOT = {
  chest: EQUIP_SLOTS.ChestClothes,
  legs: EQUIP_SLOTS.LegsClothes,
  feet: EQUIP_SLOTS.Feet,
  cloak: EQUIP_SLOTS.Cloak1,
};

/** By archive: its body, its race (forgeRaces.js) and its clothes by slot, each [template, variant, dye]. */
export const TOWNSFOLK = Object.freeze({
  // Redguard men: a hooded robe; a tunic; a belted long shirt; a shirt and vest
  381: { body: 'male', race: 'redguard', kit: { chest: [163, 0, White], feet: [147, 0, LightBrown] } },
  382: {
    body: 'male',
    race: 'redguard',
    kit: { chest: [158, 0, Yellow], legs: [151, 0, White], feet: [147, 0, DarkBrown] },
  },
  383: {
    body: 'male',
    race: 'redguard',
    kit: { chest: [172, 0, Red], legs: [152, 0, LightBrown], feet: [149, 0, DarkBrown] },
  },
  384: {
    body: 'male',
    race: 'redguard',
    kit: { chest: [166, 2, White], legs: [151, 0, Blue], feet: [148, 0, DarkBrown] },
  },
  // Redguard women: a blouse and skirt; a long shirt and slit skirt; a short shirt and trousers; a hooded cloak
  395: {
    body: 'female',
    race: 'redguard',
    kit: { chest: [184, 0, White], legs: [212, 0, Red], feet: [186, 0, DarkBrown] },
  },
  396: {
    body: 'female',
    race: 'redguard',
    kit: { chest: [208, 0, Yellow], legs: [212, 1, Blue], feet: [186, 0, LightBrown] },
  },
  397: {
    body: 'female',
    race: 'redguard',
    kit: { chest: [202, 0, White], legs: [190, 0, Red], feet: [188, 0, DarkBrown] },
  },
  398: {
    body: 'female',
    race: 'redguard',
    kit: { chest: [204, 0, White], legs: [212, 0, Yellow], feet: [186, 0, LightBrown], cloak: [191, 2, LightBrown] },
  },
  // Nord men: a belted long shirt; a tunic; a shirt and vest; a hooded robe
  387: {
    body: 'male',
    race: 'nord',
    kit: { chest: [172, 0, Grey], legs: [152, 0, DarkBrown], feet: [148, 0, DarkBrown] },
  },
  388: { body: 'male', race: 'nord', kit: { chest: [158, 0, Green], legs: [151, 0, Grey], feet: [149, 0, DarkBrown] } },
  389: {
    body: 'male',
    race: 'nord',
    kit: { chest: [167, 2, Blue], legs: [152, 0, DarkBrown], feet: [148, 0, DarkBrown] },
  },
  390: { body: 'male', race: 'nord', kit: { chest: [163, 0, Grey], feet: [149, 0, DarkBrown] } },
  // Nord women: a belted long shirt and skirt; a blouse and skirt; a hooded cloak; a shirt and vest over trousers
  392: {
    body: 'female',
    race: 'nord',
    kit: { chest: [209, 0, Grey], legs: [212, 0, DarkBrown], feet: [188, 0, DarkBrown] },
  },
  393: {
    body: 'female',
    race: 'nord',
    kit: { chest: [184, 0, White], legs: [212, 0, Green], feet: [187, 0, DarkBrown] },
  },
  451: {
    body: 'female',
    race: 'nord',
    kit: { chest: [204, 0, Blue], legs: [212, 0, DarkBrown], feet: [188, 0, DarkBrown], cloak: [191, 2, Grey] },
  },
  452: {
    body: 'female',
    race: 'nord',
    kit: { chest: [204, 2, Red], legs: [190, 0, DarkBrown], feet: [187, 0, DarkBrown] },
  },
  // Breton men: a tunic; a belted short shirt; a belted long shirt; a shirt and vest
  385: {
    body: 'male',
    race: 'breton',
    kit: { chest: [158, 0, Blue], legs: [152, 0, Grey], feet: [147, 0, DarkBrown] },
  },
  386: {
    body: 'male',
    race: 'breton',
    kit: { chest: [170, 0, Red], legs: [151, 0, DarkBrown], feet: [149, 0, DarkBrown] },
  },
  391: {
    body: 'male',
    race: 'breton',
    kit: { chest: [168, 0, Purple], legs: [152, 0, DarkBrown], feet: [148, 0, DarkBrown] },
  },
  394: {
    body: 'male',
    race: 'breton',
    kit: { chest: [165, 2, White], legs: [151, 0, Green], feet: [147, 0, DarkBrown] },
  },
  // Breton women: a blouse and skirt; a belted long shirt and slit skirt; a short shirt and trousers; a hooded cloak
  453: {
    body: 'female',
    race: 'breton',
    kit: { chest: [184, 0, White], legs: [212, 0, Blue], feet: [186, 0, DarkBrown] },
  },
  454: {
    body: 'female',
    race: 'breton',
    kit: { chest: [205, 0, Purple], legs: [212, 1, Grey], feet: [186, 0, DarkBrown] },
  },
  455: {
    body: 'female',
    race: 'breton',
    kit: { chest: [206, 0, Yellow], legs: [190, 0, Green], feet: [188, 0, DarkBrown] },
  },
  456: {
    body: 'female',
    race: 'breton',
    kit: { chest: [204, 0, White], legs: [212, 0, Red], feet: [186, 0, DarkBrown], cloak: [191, 2, Red] },
  },
});

/** Every townsfolk archive, by race and sex, as Daggerfall Unity picks them (mobilePerson.js). */
export const TOWNSFOLK_ARCHIVES = Object.freeze(
  Object.values(PERSON_TEXTURES).flatMap((raceTextures) => [...raceTextures.male, ...raceTextures.female]),
);

/** A townsfolk archive's clothes as equip-table slots, or null for an archive with none. @param {number} archive */
export function townsfolkSlots(archive) {
  const own = TOWNSFOLK[archive];
  if (!own) return null;
  /** @type {any[]} */
  const slots = [];
  for (const [slot, [templateIndex, variant, dye]] of Object.entries(own.kit))
    slots[SLOT[slot]] = { templateIndex, variant, dye, equipSlot: SLOT[slot] };
  return slots;
}
