// @ts-check
// The page's one door to a realm act (net/realm/actKinds.js). With no home the act's rule runs here at once. Through
// a home the server judges first, and the page asks only what its own rule allows. On the server's yes the rule runs
// here too, for the page's own fields, and then the server's fields are written as it answered them. A money act's
// gold is the home's numbered change: the page's own run moves no gold that stands. An act that moves a skill writes them alone, and its caller shows what they moved. One act waits at
// a time, and an act whose answer timed out holds the next one until the home says whether it kept it. The host hands
// the home's session in (setActHome).
import { ACT_RULES, runActRule } from './realmActRules.js';
import { applyServerFields } from './serverFields.js';
import { computeEntityMods } from './entityMods.js';
import { masteryRefusal } from './masterSkills.js';
import { pathRefusal } from './arcanePaths.js';
import { martialRefusal } from './martialPaths.js';
import { specResetRefusal } from './specReset.js';
import { skillSwapRefusal } from './skillSwap.js';
import { levelUpRefusal, oghmaRefusal } from './levelUpAct.js';
import { spellBuyRefusal, spellMakeRefusal, spellEditRefusal } from './spell/spellActs.js';
import { hudTextWhenShown } from './notify.js';
import { ACT_NOT_KEPT, SET_FIRST, goldKind, homeKind } from '../net/realm/actKinds.js';
import { countGold, placeChange, goldIn } from '../net/realm/homeChange.js';
import { setLoansServed } from './banking.js';
import { t } from './textManager.js';
import { trainWhy } from './skillActs.js';
import { heldWaitMs } from './heldWaits.js';
import { ownMinutes } from './worldTick.js';
import { stationFeeRefusal } from './stationFeeActs.js';
import { toldWhile } from './gainGate.js';
import { CRAFT_REFUSALS } from './item/itemActs.js';

/** @typedef {{ ok: boolean, text: string, why?: string | null, half?: any, v?: string, cr?: any }} ActAnswer */
/** A money act's page half, handed the home's gold change (null for none) and the home's whole answer (a craft's
 *  pieces, `pc`). @typedef {((gold: { c?: number, p?: number } | null, r?: any) => any) | null} ActHalf */

/** Why a raise would be refused now: no character yet. Online a raise has no wait. */
const raiseRefusal = (/** @type {any} */ entity) => (!entity.chargenDone ? refusedText() : null);

/** Why each act's rule would refuse now, or null: the rule's own check, which changes nothing. */
export const ACT_REFUSALS = /** @type {Readonly<Record<string, (entity: any, a: any) => string | null>>} */ (
  Object.freeze({
    master: (entity, a) => masteryRefusal(entity, a.id),
    arcanePath: (entity, a) => pathRefusal(entity, a.id),
    martialPath: (entity, a) => martialRefusal(entity, a.id),
    specReset: (entity, a) => specResetRefusal(entity, a.family),
    skillSwap: (entity, a) => skillSwapRefusal(entity, a.out, a.inn),
    levelUp: (entity, a) => levelUpRefusal(entity, a),
    oghma: (entity, a) => oghmaRefusal(entity, a),
    spellBuy: (entity, a) => spellBuyRefusal(entity, a),
    spellMake: (entity, a) => spellMakeRefusal(entity, a),
    spellEdit: (entity, a) => spellEditRefusal(entity, a),
    curseSpells: () => null,
    raise: (entity) => raiseRefusal(entity),
    train: (entity, a) => (trainWhy(entity, a.g, a.k, Math.floor(ownMinutes())) || heldWaitMs('train') > 0 ? refusedText() : null),
    lesson: () => (heldWaitMs('train') > 0 ? refusedText() : null),
    // the bank's and the ship's: the page's accounts are the server's last word, so the server's own refusal, in the
    // bank's words, comes back with its answer
    deposit: () => null,
    withdraw: () => null,
    depositLetters: () => null,
    letter: () => null,
    repay: () => null,
    borrow: () => null,
    shipBuy: () => null,
    shipSell: () => null,
    decorPay: () => null,
    decorBack: () => null,
    // the fare is the judge's, from the seat the home read: the page's window checked its own purse already
    journey: () => null,
    journeyBack: () => null,
    // the services' windows say their own refusals before they ask (serviceAsk.js)
    summon: () => null,
    donate: () => null,
    rentRoom: () => null,
    stationFee: (entity, a) => stationFeeRefusal(entity, a),
    stationRefund: () => null,
    // a counter's service: the window checked its purse and its lot already
    repair: () => null,
    identify: () => null,
    // the yard's and the exchange's: their windows checked the purse and the hold already
    shipyardBuy: () => null,
    shipRefit: () => null,
    shipyardSell: () => null,
    admiraltyCarrack: () => null,
    cargoBuy: () => null,
    cargoSell: () => null,
    crewBuy: () => null,
    crewSell: () => null,
    // a delivery's: the harbour office asks them as the board and the berth say
    jobTake: () => null,
    jobDone: () => null,
    jobDrop: () => null,
    // a sea fight's: the naval host asks them as its balls strike
    seaMeet: () => null,
    seaClaim: () => null,
    // a harbour contract's: the office and the naval host ask them as the board and the sea say
    taskTake: () => null,
    taskStudy: () => null,
    taskHaul: () => null,
    taskDrop: () => null,
    // the hall's Join asked its own test already, and its review ran its own
    guildJoin: () => null,
    guildReview: () => null,
    // the yard asked its own price and checked the purse already
    wagonMend: () => null,
    // a craft's door asked the craft's own refusal before it asked the realm (item/craftAsk.js)
    ...CRAFT_REFUSALS,
    // the court's: the home says whether there is a crime or a trial to answer (courtHeld.js shows its refusal)
    arrest: () => null,
    plea: () => null,
    // the fine, the penance and the pardon: priced on the home's book, which the page does not hold (lawHeld.js)
    lawFine: () => null,
    penance: () => null,
    pardon: () => null,
  })
);

/** The words for an act the realm did not keep, has not answered yet, or refused with no words of its own. */
const awayText = () => t('realm.act.away', 'The realm did not answer. Try again in a moment.');
/** A money act not answered yet: asking again now could pay twice before the first answer lands. */
const moneyWaitText = () => t('realm.act.moneyWait', 'The realm has not answered yet. Wait before you try again.');
/** An act with a place, asked away from it. */
const seatText = () => t('realm.act.seat', 'You must be there to do that.');
const waitingText = () => t('realm.act.waiting', 'The realm has not answered yet.');
const refusedText = () => t('realm.act.refused', 'The realm refused this change. Try again later.');
/** A judge that still holds no chapter sheet (chapterAct.js SHEET_WAIT) after the page's asks again: with no grant key
 *  it never will, so the page says why instead of the away words. */
const noSheetText = () => t('realm.act.noSheet', "The realm has not read this hall's prices yet. Try again in a few minutes.");
/** The server made the change, and the page's own half of it could not run. */
const partlyText = () => t('realm.act.partly', 'The realm made this change, but part of it could not be applied.');
/** A second act pressed while one waits. */
const oneText = () => t('realm.act.one', 'Wait for the realm to answer your last change.');
/** The pressed act's own line while it waits. */
export const actAskingText = () => t('realm.act.asking', 'Asking the realm...');

/** @type {any} the home's session while a realm character plays through one */
let home = null;
/** @type {any} the character the session plays */
let homeEntity = null;
/** @type {Map<string, Promise<ActAnswer>>} acts asked of the home and not yet answered */
const asked = new Map();
/** @type {Set<object>} acts that timed out, until their late answer: the home may have kept them */
const unanswered = new Set();

/** Whether acts go through a home now. */
export const actThroughHome = () => !!home && !home.lost;

/** The host's door: the home's session and the character it plays, or null with none. @param {any} session @param {any} [entity] */
export function setActHome(session, entity = null) {
  home = session && typeof session.act === 'function' ? session : null;
  homeEntity = home ? entity : null;
  setLoansServed(!!home);
  asked.clear();
  unanswered.clear();
}

/** The character acts go through a home for now, or null. */
export const actEntity = () => (home && !home.lost ? homeEntity : null);

/** Whether an act waits on the home's answer, or on its late answer after a timeout: every act button stands down
 *  until it comes. A session that ended answers nothing more. */
export const actWaiting = () => asked.size > 0 || (unanswered.size > 0 && !home?.lost);

/** A money act's id: 16 hex digits the home keeps its answer under (heldClock.js `ma`). */
const actIdOf = () => Array.from(globalThis.crypto.getRandomValues(new Uint8Array(8)), (b) => b.toString(16).padStart(2, '0')).join('');
/** A money act's id as a caller may keep one. */
const ACT_ID_RE = /^[0-9a-f]{16}$/;

/** @param {any} entity @param {string} k @param {any} a */
const refusalOf = (entity, k, a) => (Object.hasOwn(ACT_REFUSALS, k) ? ACT_REFUSALS[k](entity, a) : null);

/** The server's why when it is words a player can read (a rule's refusal); a short code is not. @param {unknown} why */
const wordsOf = (why) => (typeof why === 'string' && why.length <= 200 && /\S\s+\S/.test(why) ? why : null);

/** The page's line for a short code: the act was not kept, has not been answered yet, waits behind one that has not,
 *  or was refused. @param {unknown} why */
const codeText = (why, money = false) =>
  why === 'timeout' ? (money ? moneyWaitText() : waitingText())
    : why === 'unanswered' ? oneText()
      : why === 'seat' ? seatText()
        : why === 'sheet' ? noSheetText()
          : why === 'offline' || ACT_NOT_KEPT.includes(/** @type {string} */ (why)) ? awayText() : refusedText();

/** The rule run here, and the mods folded at once when it went through. @param {any} entity @param {string} k @param {any} a */
function runHere(entity, k, a) {
  const r = runActRule(entity, k, a);
  if (r.ok) computeEntityMods(entity);
  return r;
}

/** One step of the page's half of an answer. A throw is logged and reads as "could not run", so the answer still lands
 *  and the window that asked is still told. @template T @param {string} what @param {() => T} step @returns {T | null} */
function tried(what, step) {
  try {
    return step();
  } catch (err) {
    console.warn(`[realm] ${what} threw`, err);
    return null;
  }
}

/** The home's answer to an act, made the page's. On a yes the server's fields land even when the page's rule cannot
 *  run or throws, and the line says only part of it applied. @param {any} entity @param {string} k @param {any} a @param {any} r */
function answered(entity, k, a, r, half = null) {
  if (!r?.ok) {
    const why = typeof r?.why === 'string' ? r.why : null;
    const text = tried(`${k}'s refusal`, () => refusalOf(entity, k, a)) ?? wordsOf(why) ?? codeText(why, goldKind(k));
    // an act that moves a skill is shown by its caller, and a station's fee is asked again: both read the realm's own code
    return SET_FIRST.includes(k) || homeKind(k) ? { ok: false, text, why } : { ok: false, text };
  }
  if (SET_FIRST.includes(k)) {
    const landed = tried(`${k}'s answer`, () => { applyServerFields(entity, r.set, { all: true }); computeEntityMods(entity); return true; });
    return { ok: true, text: landed ? '' : partlyText() };
  }
  if (goldKind(k)) return lined(entity, k, a, r, half);
  const mine = tried(`${k}'s rule`, () => runActRule(entity, k, a));
  const landed = tried(`${k}'s answer`, () => {
    applyServerFields(entity, r.set, { all: true });
    computeEntityMods(entity);
    return true;
  });
  if (mine?.ok && landed) return { ok: true, text: mine.text };
  if (mine && !mine.ok) console.warn(`[realm] the realm kept ${k}, and the page's rule refused it: ${mine.text}`);
  return { ok: true, text: partlyText() };
}

/** A gold move turned about. @param {{ c?: number, p?: number }} g */
const against = (g) => ({ ...(g.c ? { c: -g.c } : {}), ...(g.p ? { p: -g.p } : {}) });

/**
 * A money act's yes made the page's. Its gold is the home's numbered change (`own`), which the session places as it
 * comes. The page's half (its own rule, or the window's `half`, handed that change) runs on the wallet the judge saw,
 * with that change taken back off while it runs; then what the half moved is put back, so only the home's change
 * stands. Then the server's fields land. @param {any} entity @param {string} k @param {any} a @param {any} r @param {ActHalf} half
 */
function lined(entity, k, a, r, half) {
  const g = r.own && goldIn(r.own) ? r.own : null;
  const placed = !!g && Number.isSafeInteger(g.n) && Number.isSafeInteger(home?.ca) && home.ca >= g.n;
  if (placed) tried(`${k}'s gold`, () => placeChange(entity, against(g)));
  const before = countGold(entity);
  // the home's change is the act's gold: what the page's half writes is put back below, and is never claimed
  const mine = tried(`${k}'s rule`, () => toldWhile(() => (half ? half(g, r) : runActRule(entity, k, a))));
  const moved = countGold(entity);
  const fix = { c: (placed ? (g.c ?? 0) : 0) - (moved.c - before.c), p: (placed ? (g.p ?? 0) : 0) - (moved.p - before.p) };
  if (fix.c || fix.p) tried(`${k}'s gold`, () => placeChange(entity, { ...(fix.c ? { c: fix.c } : {}), ...(fix.p ? { p: fix.p } : {}) }));
  const landed = tried(`${k}'s answer`, () => {
    applyServerFields(entity, r.set, { all: true });
    computeEntityMods(entity);
    return true;
  });
  const text = half ? '' : mine?.ok ? mine.text : null;
  const v = typeof r.v === 'string' ? { v: r.v } : {};   // a station's voucher, which its work carries
  const cr = r.cr && typeof r.cr === 'object' ? { cr: r.cr } : {};   // a court's record, which its courtroom shows
  return { ok: true, text: landed && text != null ? text : partlyText(), ...(half ? { half: mine } : {}), ...v, ...cr };
}

/**
 * The page's half of an act, as the home's session runs it (realmHome.js act): the answer made the page's. One on time
 * is said on the HUD's line when the window that asked has closed (`shown` false). A late one goes to `onLate`,
 * which answers true when the window that asked still stands and shows it; else it is said on the HUD's line.
 * @param {any} entity @param {string} k @param {any} a @param {(() => boolean) | null} [shown]
 * @param {((out: ActAnswer) => boolean) | null} [onLate] @param {ActHalf} [half] a money act's page half
 * @returns {(r: any, late: boolean) => ActAnswer}
 */
export function actSettle(entity, k, a, shown = null, onLate = null, half = null) {
  return (r, late) => {
    const out = answered(entity, k, a, r, half);
    const told = late && !!onLate && tried(`${k}'s window`, () => onLate(out)) === true;
    if (late ? !told : !!shown && !shown()) hudTextWhenShown(out.text);
    return out;
  };
}

/**
 * Act `k` with arguments `a` on `entity`: `{ ok, text }`, in the rule's words or the realm's. With no home it runs at
 * once. The same act asked again before its answer gets that answer and is not sent twice. Another act is refused
 * while one waits, a timed-out one too. A money act has its own id, never taken for another with the same arguments.
 * `half` is the page's half its window runs on a yes. `shown` and `onLate` let the asking window say it (actSettle).
 * @param {any} entity @param {string} k @param {any} [a] @returns {Promise<ActAnswer>}
 * @param {{ shown?: (() => boolean) | null, onLate?: ((out: ActAnswer) => boolean) | null, half?: ActHalf, id?: string | null }} [o] `id`: a money act's id its caller keeps, to ask the same act again after a lost answer
 */
export function doAct(entity, k, a = {}, { shown = null, onLate = null, half = null, id = null } = {}) {
  const session = home && !home.lost ? home : null;
  if (!session || !Object.hasOwn(ACT_RULES, k)) return Promise.resolve(runHere(entity, k, a ?? {}));
  const args = goldKind(k) ? { ...(a ?? {}), i: typeof id === 'string' && ACT_ID_RE.test(id) ? id : actIdOf() } : (a ?? {});
  const why = refusalOf(entity, k, args);
  if (why) return Promise.resolve({ ok: false, text: why });
  const key = `${k}:${JSON.stringify(args)}`;
  const was = asked.get(key);
  if (was) return was;
  if (asked.size || unanswered.size) return Promise.resolve({ ok: false, text: oneText() });
  const settle = actSettle(entity, k, args, shown, onLate, half);
  const mine = {};
  /** @type {(r: any, late: boolean) => ActAnswer} a timeout holds every act until the late answer */
  const tracked = (r, late) => {
    if (late) unanswered.delete(mine);
    else if (r?.why === 'timeout') unanswered.add(mine);
    return settle(r, late);
  };
  /** @type {Promise<ActAnswer>} */
  let p;
  try {
    p = Promise.resolve(session.act(k, args, tracked)).catch(() => ({ ok: false, text: awayText() }));
  } catch {
    p = Promise.resolve({ ok: false, text: awayText() });
  }
  asked.set(key, p);
  const done = () => {
    if (asked.get(key) === p) asked.delete(key);
  };
  p.then(done, done);
  return p;
}
