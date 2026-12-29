// @ts-check
// Where the Stores' works are done (net/professionLaw.js smeltRecipe), and what the page says of them: the forge's smelts
// and burns, the workbench's saws, the loom's cures, leathers and weaves, the mason's cuts and mixes, the Transmuter's
// transmutations and the jeweler's combining.
import { t } from '../systems/textManager.js';

/** A work's station: the reader of the one the player stands at, on the mode machine (worldModes.js), and who keeps it.
 *  @typedef {{ here: string, who: string }} WorkStation */
/** @type {Readonly<Record<string, Readonly<WorkStation>>>} */
const WORK_STATIONS = Object.freeze({
  forge: Object.freeze({ here: 'forgeHere', who: 'smith' }),
  workbench: Object.freeze({ here: 'workbenchHere', who: 'furnisher' }),
  loom: Object.freeze({ here: 'loomHere', who: 'tailor' }),
  mason: Object.freeze({ here: 'masonHere', who: 'mason' }),
  alchemy: Object.freeze({ here: 'alchemyHere', who: 'alchemist' }),
  jewel: Object.freeze({ here: 'jewellerHere', who: 'jeweler' }),
});
/** The station a work is done at. A work that names none is the forge's. @param {{ station?: string } | null | undefined} work */
export const workStationOf = (work) => WORK_STATIONS[work?.station ?? 'forge'] ?? WORK_STATIONS.forge;

/** Why no work is done: the player walked off, or cannot pay the station's fee. @param {number | null} [fee] the fee the purse is short of */
export const workHeldText = (fee = null) =>
  fee === null
    ? t('prof.station.away', 'You are not at the station for this work any more.')
    : t('prof.station.fee', 'You need {fee} gold to use this station.', { fee });

/** @typedef {{ what: string }} Made what a work made, counted and named: "2 Pine Planks" */
/** What each work says it did, by the word its id starts with. A smelt's id starts with what it makes.
 *  @type {Readonly<Record<string, (made: Made) => string>>} */
const DONE = Object.freeze({
  saw: (made) => t('prof.work.did.saw', 'Sawed {what}', made),
  burn: (made) => t('prof.work.did.burn', 'Burnt {what}', made),
  cure: (made) => t('prof.work.did.cure', 'Cured {what}', made),
  sew: (made) => t('prof.work.did.sew', 'Sewed {what}', made),
  weave: (made) => t('prof.work.did.weave', 'Wove {what}', made),
  spin: (made) => t('prof.work.did.spin', 'Spun {what}', made),
  cut: (made) => t('prof.work.did.cut', 'Cut {what}', made),
  mix: (made) => t('prof.work.did.mix', 'Mixed {what}', made),
  transmute: (made) => t('prof.work.did.transmute', 'Transmuted metal into {what}', made),
  combine: (made) => t('prof.work.did.combine', 'Combined gems into {what}', made),
});
/** The words a work's answer opens with. @param {string} id the work's id @param {string} what what it made, counted and named */
export const workDoneText = (id, what) => {
  const say = DONE[id.split(':')[0]];
  return say ? say({ what }) : t('prof.work.did.smelt', 'Smelted {what}', { what });
};
