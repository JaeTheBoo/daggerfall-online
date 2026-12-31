// @ts-check
// Which picture each gem, Socket Kit, imprint gem and special gem draws: one archive of the port's own, a record a picture.
// systems/gemArt.js registers the pictures.
// Kept apart from them so the item law and the account service, which draw nothing, load none of the texture code.
import { ALL_GEM_IDS } from './gemGrades.js';
import { UNKNOWN_GEM_TYPES } from '../../net/gemVeins.js';

/** The gems' archive (world/eliteGates/pseudoArchives.js registers it). */
export const GEM_PICTURE_ARCHIVE = 38391;

/** An ordinary gem's record in the archive, by its id ('ruby', 'flawless-ruby'): their order in ALL_GEM_IDS.
 *  @param {string} id */
export const gemPictureRecord = (id) => ALL_GEM_IDS.indexOf(id);

/** An Unknown Gem's record, by its type: after every ordinary gem's. @param {string} type */
export const unknownGemPictureRecord = (type) => ALL_GEM_IDS.length + UNKNOWN_GEM_TYPES.indexOf(type);

/** A Socket Kit's record, by the socket it is for (from 1): after the Unknown Gems'. @param {number} nth */
export const socketKitPictureRecord = (nth) => ALL_GEM_IDS.length + UNKNOWN_GEM_TYPES.length + nth - 1;

/** How many Socket Kits have a picture. */
const SOCKET_KIT_PICTURES = 3;
/** The Legendaries whose imprint gems have a colour of their own, each the stone's tint. A picture's record is its
 *  place here, so a new Legendary goes last. @type {Readonly<Record<string, readonly [number, number, number]>>} */
export const IMPRINT_GEM_TINTS = Object.freeze({
  wyrmbane: [214, 84, 30],
  nightwhisper: [74, 58, 120],
  graveward: [236, 214, 120],
  stormcaller: [96, 150, 255],
  'the-warden': [120, 140, 160],
  titanheart: [196, 60, 60],
  'aegis-of-dawn': [255, 196, 84],
  foxglove: [206, 90, 190],
  'kings-mark': [222, 176, 40],
  'archmages-loop': [90, 90, 230],
  'anseis-edge': [230, 150, 70],
  'tsaesci-fang': [110, 190, 50],
  'orsiniums-anvil': [150, 106, 70],
  'glenmoril-bow': [180, 196, 230],
  'direnni-staff': [70, 200, 220],
  'gortwogs-cleaver': [190, 30, 30],
  'worms-tooth': [60, 170, 120],
  'warp-edge': [230, 70, 160],
  'lysandus-visor': [170, 225, 215],
  'wayrest-treads': [120, 220, 170],
  'gauntlets-of-the-rose': [235, 110, 130],
  'mountains-root': [128, 120, 96],
  'ravens-wings': [66, 72, 92],
  'night-mothers-embrace': [120, 20, 60],
  'wall-of-daggerfall': [84, 120, 190],
  'amulet-of-the-nine': [255, 240, 190],
  'witch-sisters-ring': [140, 70, 200],
  'duelists-vambrace': [225, 40, 80],
  'mark-of-the-hist': [150, 170, 40],
  'reachmans-torc': [80, 110, 60],
  'alikr-robes': [240, 200, 130],
  'wrothgar-mantle': [150, 210, 250],
  'stendarr-vestments': [245, 220, 220],
  'pilgrims-sandals': [170, 130, 80],
  'barenziah-silks': [150, 60, 150],
  'shades-cowl': [60, 90, 110],
  'eye-of-magnus': [130, 240, 255],
  'ring-of-artaeum': [50, 120, 200],
  'shalidors-brand': [255, 120, 40],
  'the-last-lock': [200, 150, 60],
  'resonant-maul': [205, 135, 85],
});
const TINTED_IMPRINTS = Object.freeze(Object.keys(IMPRINT_GEM_TINTS));

/** An imprint gem's record, by its Legendary: after the Socket Kits', the plain stone first, which also stands for a
 *  Legendary with no colour here. @param {string | null | undefined} recordId */
export const imprintGemPictureRecord = (recordId) =>
  ALL_GEM_IDS.length + UNKNOWN_GEM_TYPES.length + SOCKET_KIT_PICTURES + TINTED_IMPRINTS.indexOf(recordId ?? '') + 1;

/** A special gem's record, by its place among them (net/specialGemLaw.js): after every imprint gem's. @param {number} at */
export const specialGemPictureRecord = (at) =>
  ALL_GEM_IDS.length + UNKNOWN_GEM_TYPES.length + SOCKET_KIT_PICTURES + TINTED_IMPRINTS.length + 1 + at;
