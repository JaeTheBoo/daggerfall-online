// @ts-check
// A station's fee as a realm act (net/realm/actKinds.js stationFee, stationRefund). The home works both out itself
// (server/src/stationActs.js), and the page runs the same rule as its half of the answer: the home's change is the gold
// that stands. The fee comes off the coin first, then the pack's letters. A refund moves only what the home gives back.
import { OWN_STATION_FEE, feeSplit, stationFeeOf, stationOk } from '../net/stationLaw.js';
import { placeChange } from '../net/realm/homeChange.js';
import { t } from './textManager.js';

/** The words for a fee the coin and the pack's letters cannot meet. */
export const feeShortText = () => t('station.fee.short', 'You do not have enough gold for the fee.');

/**
 * The fee station act `act` asks of the page's purse. A station the page reads as the character's own (`own`) asks
 * none: the home takes none where its save holds that station in one of the character's own rooms, so the page must
 * not refuse the act before the home is asked. Any other station asks its own fee, `n` times for `n` pieces.
 * @param {{ f: string, own?: number, n?: number }} act
 */
const feeAskedOf = (act) => (act.own === 1 ? OWN_STATION_FEE : stationFeeOf(act.f, act.n));

/** Why a fee at station `act.f` would be refused now, or null. @param {any} entity @param {any} act */
export const stationFeeRefusal = (entity, act) =>
  !stationOk(act?.f) || feeSplit(entity, feeAskedOf(act)) ? null : feeShortText();

/** @type {Readonly<Record<string, (entity: any, act: any) => { ok: boolean, text: string }>>} */
export const STATION_RULES = Object.freeze({
  stationFee: (entity, act) => {
    const split = stationOk(act.f) ? feeSplit(entity, feeAskedOf(act)) : null;
    if (!split) return { ok: false, text: feeShortText() };
    placeChange(entity, { ...(split.c ? { c: -split.c } : {}), ...(split.p ? { p: -split.p } : {}) });
    return { ok: true, text: '' };
  },
  stationRefund: () => ({ ok: true, text: '' }),
});
