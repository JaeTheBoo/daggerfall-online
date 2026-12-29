// @ts-check
// Which picture each gem and each Socket Kit draws: one archive of the port's own, a record a picture. systems/gemArt.js registers the pictures.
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
