// @ts-check
// A crafting station's fee while a home holds the character and the account service checks vouchers (its state says
// `stations`). The home takes the fee (actKinds.js stationFee) and answers a voucher, and the work carries it. A work
// the service did not make comes back with its signed refusal, and the home gives the fee back once. A free station's
// work names its room, where the service's records hold it. In a room only the save keeps, the home takes no fee where
// the save holds that station there. In another player's caravan the page names the caravan, whose room the home asks.
// Elsewhere, and offline, the page pays the fee itself on the work's answer.
import { accountRefusalText } from '../net/accountClient.js';
import { caravanKeyOf } from '../net/privateInterior.js';
import { actEntity, actThroughHome, actWaiting, doAct } from '../systems/realmActs.js';
import { t } from '../systems/textManager.js';
import { stationOk } from '../net/stationLaw.js';
import { BUILDING_TYPES } from '../world/buildingNames.js';

/** A work's refusal in words: a fee the home would not take says its own, every other the service's. @param {any} r */
export const workRefusalText = (r) =>
  r?.error === 'station-fee' && typeof r.text === 'string' && r.text ? r.text : accountRefusalText(r?.error);

/** The page's reader of each station where the player stands (worldModes.js): its fee there, 0 at a free one. */
const STATION_HERE = Object.freeze({
  alchemy: 'alchemyHere',
  enchant: 'enchantHere',
  forge: 'forgeHere',
  jewel: 'jewellerHere',
  loom: 'loomHere',
  mason: 'masonHere',
  workbench: 'workbenchHere',
});

/**
 * The room station `f` stands free in, as the account service finds it in its records: the house the player stands in
 * when it is an online home or a hall (worldModes portalBookHere), or the palace the player stands in. A cabin, a
 * caravan, a private visit and a house held by deed name none: their pieces stand in no record of the service. Nor
 * does a room that holds no station `f`, which a chain's work at another station asks of.
 * @param {any} modes @param {string} f @returns {[number, number] | null}
 */
export function stationRoomOf(modes, f) {
  const b = modes?.interiorBuilding;
  if (!b || !Object.hasOwn(STATION_HERE, f)) return null;
  if (modes[STATION_HERE[/** @type {keyof typeof STATION_HERE} */ (f)]]?.()?.fee !== 0) return null;
  const h = modes.portalBookHere?.() ?? null;
  if (h && h.home) return [h.mapId, h.buildingKey];
  return b.buildingType === BUILDING_TYPES.Palace && b.townMapId > 0 ? [b.townMapId, b.buildingKey] : null;
}

/**
 * The park key of the other player's caravan the player visits (worldModes caravanVisit), or null anywhere else, the
 * player's own caravan included. The home asks that caravan's room whether its station stands there.
 * @param {any} modes @returns {string | null}
 */
export const visitedCaravanOf = (modes) => caravanKeyOf(modes?.caravanVisit?.privateRoom) ?? null;

/** The home's code for an act it has no room for: too many this minute, or one still being answered. */
const HOME_FULL = 'busy';
/** How often a fee the home has no room for is asked again, in milliseconds. */
const FEE_ASK_AGAIN_MS = 1_000;
/** The longest a work waits for its fee: the minute the home counts a character's acts over (actKinds.js
 *  ACTS_PER_MINUTE), and a little more. */
const FEE_WAIT_MOST_MS = 65_000;

/** A work's id: 16 hex digits from the platform's random source. */
const workId = () =>
  Array.from(globalThis.crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');

/**
 * The stations' fees for the professions host. `book` is the professions book (net/profBook.js): it asks `pay` once a
 * work and hands back a refusal's signature. `say` puts a line on the HUD. `freeRoom(f)` is the room whose station `f`
 * the player works free and the service can find, `[mapId, buildingKey]`, or null. `visitedCaravan()` is the park key
 * of the other player's caravan the player stands in, or null. `now` and `sleep` are the clock a full home is waited on.
 * @param {{ book: any, say?: (text: string) => void, freeRoom?: (f: string) => [number, number] | null,
 *   visitedCaravan?: () => string | null, now?: () => number, sleep?: (ms: number) => Promise<unknown> }} host
 */
export function createStationFees({
  book,
  say = () => {},
  freeRoom = () => null,
  visitedCaravan = () => null,
  now = () => Date.now(),
  sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
}) {
  /** Whether a fee goes through the home now: a home holds the character, and the service checks vouchers. */
  const viaHome = () => actThroughHome() && book?.state?.stations === true;
  /** A free station's words to the home: the character's own, in the other player's caravan it visits (`cv`) if any. */
  const ownStationAsk = () => {
    const caravan = visitedCaravan();
    return { own: 1, ...(caravan ? { cv: caravan } : {}) };
  };
  /**
   * The home's answer to a fee. A home that takes no more acts this minute, or still answers another, is asked again
   * until it takes the fee: a run of crafts asks a fee a work, and it goes on at the home's pace. `told` hears that
   * once. The fee is asked of the character that pressed, never of one that came after.
   * @param {() => any} askOf the act's arguments @param {(text: string) => void} told
   */
  const feeAnswer = async (askOf, told) => {
    const payer = actEntity();
    const until = now() + FEE_WAIT_MOST_MS;
    let isTold = false;
    for (;;) {
      const isLast = now() >= until;
      if (isLast || !actWaiting()) {
        const answer = await doAct(payer, 'stationFee', askOf());
        if (isLast || answer.why !== HOME_FULL) return answer;
      }
      if (!isTold) told(t('station.fee.wait', 'The realm takes a few station fees at a time. Your work goes on within a minute.'));
      isTold = true;
      await sleep(FEE_ASK_AGAIN_MS);
      if (!viaHome() || actEntity() !== payer) return { ok: false, text: t('realm.act.away', 'The realm did not answer. Try again in a moment.') };
    }
  };
  /** The fee of the work voucher `v` paid for, given back on the service's refusal `rs`. @param {string} v @param {string} rs */
  const refund = async (v, rs) => {
    const r = await doAct(actEntity(), 'stationRefund', { w: v.split('.')[0], sig: rs });
    if (r.ok) say(t('station.fee.back', 'The work was not made, so the station fee was given back.'));
  };
  book?.setStationRefund?.((/** @type {string} */ v, /** @type {string} */ rs) => {
    refund(v, rs).catch((e) => console.warn('[station] the fee could not be given back', e));
  });
  return {
    /** Whether the home takes the fees, so that each work of a craft's refining asks one too. */
    takesEach: viaHome,
    /**
     * A press at station `f` whose fee is `fee` (0 at a free one): `home` whether the home takes the fee, and `pay`,
     * which the book asks once for the work's word. Through the home it answers the free room, the voucher, or the
     * refusal's words. A free station in a room the service cannot find is asked of the home as the character's own: a
     * caravan, a cabin or a deed's house, whose pieces the save keeps, or another player's caravan the player visits.
     * `told` hears that the work waits for its fee; `fees` is how many it pays at once, a disenchant's one a piece.
     * @param {string} f @param {number} fee @param {(text: string) => void} [told] @param {number} [fees]
     */
    press(f, fee, told = say, fees = 1) {
      const home = viaHome();
      const pay = async () => {
        if (!home || !stationOk(f)) return { ok: true, st: null };
        const room = fee > 0 ? null : freeRoom(f);
        if (room) return { ok: true, st: { free: room } };
        const many = fees > 1 ? { n: fees } : {};
        const r = await feeAnswer(() => ({ w: workId(), f, ...many, ...(fee > 0 ? {} : ownStationAsk()) }), told);
        if (r.ok && typeof r.v === 'string') return { ok: true, st: { v: r.v } };
        return { ok: false, text: r.text || t('realm.act.refused', 'The realm refused this change. Try again later.') };
      };
      return { home, pay };
    },
  };
}
