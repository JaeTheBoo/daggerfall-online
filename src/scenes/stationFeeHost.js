// @ts-check
// A crafting station's fee while a home holds the character and the account service checks vouchers (its state says
// `stations`). The home takes the fee (actKinds.js stationFee) and answers a voucher, and the work carries it. A work
// the service did not make comes back with its signed refusal, and the home gives the fee back once. A free station's
// work says it is free. Elsewhere, and offline, the page pays the fee itself on the work's answer, as before.
import { accountRefusalText } from '../net/accountClient.js';
import { actEntity, actThroughHome, doAct } from '../systems/realmActs.js';
import { t } from '../systems/textManager.js';

/** A work's refusal in words: a fee the home would not take says its own, every other the service's. @param {any} r */
export const workRefusalText = (r) =>
  r?.error === 'station-fee' && typeof r.text === 'string' && r.text ? r.text : accountRefusalText(r?.error);

/** A work's id: 16 hex digits from the platform's random source. */
const workId = () =>
  Array.from(globalThis.crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');

/**
 * The stations' fees for the professions host. `book` is the professions book (net/profBook.js): it asks `pay` once a
 * work and hands back a refusal's signature. `say` puts a line on the HUD.
 * @param {{ book: any, say?: (text: string) => void }} host
 */
export function createStationFees({ book, say = () => {} }) {
  /** Whether a fee goes through the home now: a home holds the character, and the service checks vouchers. */
  const viaHome = () => actThroughHome() && book?.state?.stations === true;
  /** The fee of the work voucher `v` paid for, given back on the service's refusal `rs`. @param {string} v @param {string} rs */
  const refund = async (v, rs) => {
    const r = await doAct(actEntity(), 'stationRefund', { w: v.split('.')[0], sig: rs });
    if (r.ok) say(t('station.fee.back', 'The work was not made, so the station fee was given back.'));
  };
  book?.setStationRefund?.((/** @type {string} */ v, /** @type {string} */ rs) => {
    refund(v, rs).catch((e) => console.warn('[station] the fee could not be given back', e));
  });
  return {
    /**
     * A press at station `f` whose fee is `fee` (0 at a free one): `home` whether the home takes the fee, and `pay`,
     * which the book asks once for the work's word. Through the home it answers the voucher, or the refusal's words.
     * @param {string} f @param {number} fee
     */
    press(f, fee) {
      const home = viaHome();
      const pay = async () => {
        if (!home) return { ok: true, st: null };
        if (!(fee > 0)) return { ok: true, st: { free: 1 } };
        const r = await doAct(actEntity(), 'stationFee', { w: workId(), f });
        if (r.ok && typeof r.v === 'string') return { ok: true, st: { v: r.v } };
        return { ok: false, text: r.text || t('realm.act.refused', 'The realm refused this change. Try again later.') };
      };
      return { home, pay };
    },
  };
}
