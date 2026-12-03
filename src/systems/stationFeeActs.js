// @ts-check
// A station's fee as a realm act (net/realm/actKinds.js stationFee, stationRefund). The home works both out itself
// (server/src/stationActs.js), and the page runs the same rule as its half of the answer: the home's change is the gold
// that stands. The fee comes off the coin first, then the pack's letters. A refund moves only what the home gives back.
import { STATION_FEES, feeSplit, stationOk } from '../net/stationLaw.js';
import { placeChange } from '../net/realm/homeChange.js';
import { t } from './textManager.js';

/** The words for a fee the coin and the pack's letters cannot meet. */
export const feeShortText = () => t('station.fee.short', 'You do not have enough gold for the fee.');

/** Why a fee at station `f` would be refused now, or null. @param {any} entity @param {any} a */
export const stationFeeRefusal = (entity, a) =>
  !stationOk(a?.f) || feeSplit(entity, STATION_FEES[/** @type {keyof typeof STATION_FEES} */ (a.f)]) ? null : feeShortText();

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const STATION_RULES = Object.freeze({
  stationFee: (entity, a) => {
    const split = stationOk(a.f) ? feeSplit(entity, STATION_FEES[/** @type {keyof typeof STATION_FEES} */ (a.f)]) : null;
    if (!split) return { ok: false, text: feeShortText() };
    placeChange(entity, { ...(split.c ? { c: -split.c } : {}), ...(split.p ? { p: -split.p } : {}) });
    return { ok: true, text: '' };
  },
  stationRefund: () => ({ ok: true, text: '' }),
});
