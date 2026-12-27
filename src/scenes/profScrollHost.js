// @ts-check
// A Profession Scroll read from the Professions page, while a home holds the character and the account service reads
// scroll vouchers (its state says `scrolls`). The home takes one scroll and signs a voucher for the read, and the
// service takes the craft back to rank 50 on it. A read the service refused comes back with a signed refusal, on which
// the home gives the scroll back. The read is kept on the device until it ends and is asked again under its own ids, so
// a lost answer or a reload never costs a scroll.
import { accountRefusalText } from '../net/accountClient.js';
import { professionName } from '../net/professionLaw.js';
import { scrollsHeld } from '../net/scrollLaw.js';
import { mintScrollReadId, SCROLL_READ_ID_RE, SCROLL_SIG_RE } from '../net/scrollVoucher.js';
import { appStorage } from '../systems/appStorage.js';
import { characterIdOf } from '../systems/characterId.js';
import { askCraft } from '../systems/item/craftAsk.js';
import { actEntity, actThroughHome, actWaiting } from '../systems/realmActs.js';
import { profScrollRefusal } from '../systems/scrolls/scrollActs.js';
import { t } from '../systems/textManager.js';

/** How many times a read whose answers keep failing is asked again before the device lets it go. */
export const KEPT_TRIES_MOST = 8;
/** The service's refusals no second ask can change: the voucher is not the home's, or it paid for another read. */
const FINAL_REFUSALS = Object.freeze(['prof-scroll-voucher', 'prof-scroll-used']);

/** The device's key for a character's kept read. @param {string} characterId */
export const keptReadKey = (characterId) => `dfo.profScrollRead.${characterId}`;

/**
 * A read the device keeps until it ends: the read's act id `i` and read id `w`, the craft it is for, the home's
 * voucher `v`, the service's signed refusal `rs`, the give-back's act id `bi`, and `n`, the times it was asked again.
 * @typedef {{ i: string, w: string, profession: string, v?: string, rs?: string, bi?: string, n: number }} KeptRead
 */

/** Whether `o` is a kept read as the device writes one. @param {any} o @returns {o is KeptRead} */
const keptReadOk = (o) =>
  !!o &&
  SCROLL_READ_ID_RE.test(o.i) &&
  SCROLL_READ_ID_RE.test(o.w) &&
  typeof o.profession === 'string' &&
  (o.v === undefined || typeof o.v === 'string') &&
  (o.rs === undefined || SCROLL_SIG_RE.test(o.rs)) &&
  (o.bi === undefined || SCROLL_READ_ID_RE.test(o.bi)) &&
  Number.isSafeInteger(o.n) &&
  o.n >= 0;

const unservedText = () => t('scrolls.read.unserved', 'A Profession Scroll can be read only while you play online.');
const keptText = () => t('scrolls.read.kept', 'Your read is kept. Press again to finish it.');
const backText = () => t('scrolls.read.back', 'Your Profession Scroll was given back.');
const backKeptText = () => t('scrolls.read.backKept', 'The realm could not give your Profession Scroll back yet. Press again to ask once more.');
const unconfirmedText = () => t('scrolls.read.unconfirmed', 'The realm could not confirm the read. Your Profession Scroll was not used.');
const firmamentClearedText = () =>
  t('scrolls.read.firmament', 'Your stars needed more Craft points than you now have, so all your stars and your birthsign were removed at no cost.');

/** A made read's words: the craft back at rank 50, and the Firmament if it was cleared. @param {string} profession @param {any} data */
const readText = (profession, data) => {
  const done = t('scrolls.read.done', '{profession} is back to rank 50. Another craft can now pass rank 50.', { profession: professionName(profession) });
  return data?.firmament === 'cleared' ? `${done} ${firmamentClearedText()}` : done;
};

/**
 * The Profession Scroll's presses for the Professions page (ui/professions/profScrollPress.js). `book` is the professions
 * book (net/profBook.js), `entity` the character the home holds, `storage` where a read is kept, and `say` puts a line
 * on the HUD for an answer that came after its press.
 * @param {{ book: any, entity?: () => any, storage?: Storage | null, say?: (text: string) => void }} host
 */
export function createProfScrolls({ book, entity = actEntity, storage = appStorage(), say = () => {} }) {
  /** Whether a read goes through now: a home holds the character, and the service reads vouchers. */
  const served = () => actThroughHome() && book?.state?.scrolls === true;
  const heldNow = () => scrollsHeld(entity()?.items, 'profession');
  const storeKey = () => {
    const characterId = characterIdOf(entity());
    return characterId ? keptReadKey(characterId) : null;
  };
  /** @returns {KeptRead | null} */
  const load = () => {
    const key = storeKey();
    try {
      const read = key ? JSON.parse(storage?.getItem(key) ?? 'null') : null;
      return keptReadOk(read) ? read : null;
    } catch {
      return null;
    }
  };
  const keep = (/** @type {KeptRead} */ read) => {
    const key = storeKey();
    try {
      if (key) storage?.setItem(key, JSON.stringify(read));
    } catch (e) {
      console.warn('[scrolls] a Profession Scroll read could not be kept', e);
    }
  };
  const forget = () => {
    const key = storeKey();
    try {
      if (key) storage?.removeItem(key);
    } catch {
      // nothing kept to let go
    }
  };

  /** A read asked once more, or let go after KEPT_TRIES_MOST. @param {KeptRead} read @param {string} words */
  const askedAgainLater = (read, words) => {
    const tries = read.n + 1;
    if (tries >= KEPT_TRIES_MOST) {
      forget();
      console.warn(`[scrolls] a Profession Scroll read was let go after ${tries} tries`, read.w);
    } else keep({ ...read, n: tries });
    return { ok: false, text: words };
  };

  /** The scroll of a read the service refused, given back on its signed refusal. @param {KeptRead} read @param {string} refusal */
  async function giveBack(read, refusal = '') {
    const back = { ...read, bi: read.bi ?? mintScrollReadId() };
    keep(back);
    const lateBack = (/** @type {any} */ late) => {
      if (!late.ok) return false;
      forget();
      say(backText());
      return true;
    };
    const out = await askCraft(entity(), 'profScrollBack', { w: back.w, sig: back.rs }, { id: back.bi, onLate: lateBack });
    const said = refusal ? `${refusal} ` : '';
    if (!out.ok) return askedAgainLater(back, `${said}${backKeptText()}`);
    forget();
    return { ok: false, text: `${said}${backText()}` };
  }

  /** The service asked to take the craft back on the read's voucher. @param {KeptRead} read */
  async function finish(read) {
    const r = await book.readScroll(read.profession, read.v);
    if (r?.ok) {
      forget();
      return { ok: true, text: readText(read.profession, r.data) };
    }
    const refusal = accountRefusalText(r?.error);
    const rs = r?.rs ?? r?.data?.rs;
    if (typeof rs === 'string' && SCROLL_SIG_RE.test(rs)) return giveBack({ ...read, rs }, refusal);
    if (FINAL_REFUSALS.includes(r?.error)) {
      forget();
      console.warn(`[scrolls] the service refused a Profession Scroll read for good: ${r?.error}`, read.w);
      return { ok: false, text: refusal };
    }
    return askedAgainLater(read, `${refusal} ${keptText()}`);
  }

  /** The read's voucher in hand: kept with the read, then the service asked. @param {KeptRead} read @param {unknown} v */
  const voucherIn = (read, v) => {
    if (typeof v !== 'string') {
      forget();
      return Promise.resolve({ ok: false, text: unconfirmedText() });
    }
    const signed = { ...read, v };
    keep(signed);
    return finish(signed);
  };

  /** One scroll taken by the home for the read, under the read's kept act id. @param {KeptRead} read */
  async function take(read) {
    const lateTaken = (/** @type {any} */ late) => {
      if (late.ok) voucherIn(read, late.v).then((r) => say(r.text), (e) => console.warn('[scrolls] a late read failed', e));
      else if (heldNow() < 1) forget();
      return true;
    };
    const out = await askCraft(entity(), 'profScroll', { w: read.w }, { id: read.i, onLate: lateTaken });
    if (out.ok) return voucherIn(read, out.v);
    // a home that took the scroll answers its kept read; one that answered nothing and left no scroll to take kept none
    if (!actWaiting() && heldNow() < 1) forget();
    return { ok: false, text: out.text };
  }

  /**
   * A read for craft `profession`, or the kept read finished first: answers `{ ok, text }`, the words for the press.
   * @param {string} profession
   */
  async function readScroll(profession) {
    if (!served()) return { ok: false, text: unservedText() };
    const kept = load();
    if (kept?.rs) return giveBack(kept);
    if (kept?.v) return finish(kept);
    if (!kept) {
      const why = profScrollRefusal(entity());
      if (why) return { ok: false, text: why };
    }
    // a read with no voucher has not reached the service, so it may turn to the craft pressed now
    const read = { ...(kept ?? { i: mintScrollReadId(), w: mintScrollReadId(), n: 0 }), profession };
    keep(read);
    return take(read);
  }

  return {
    /** The Profession Scrolls in the pack while the realm can read one, else 0. */
    scrollsHeld: () => (served() ? heldNow() : 0),
    /** The craft a kept read is bound to while it waits, else null: one the service has seen, or one with no scroll left to read. */
    scrollKept: () => {
      const kept = served() ? load() : null;
      return kept && (kept.v || kept.rs || heldNow() < 1) ? kept.profession : null;
    },
    readScroll,
  };
}
