// @ts-check
// The page's one door to a realm act (net/realm/actKinds.js). With no home the act's rule runs here at once. Through
// a home the server judges first, and the page asks only what its own rule allows. On the server's yes the rule runs
// here too, for the page's own fields (the gold a reset costs), and then the server's fields are written as it
// answered them. One act waits at a time. The host hands the home's session in (setActHome).
import { ACT_RULES, runActRule } from './realmActRules.js';
import { applyServerFields } from './serverFields.js';
import { computeEntityMods } from './entityMods.js';
import { masteryRefusal } from './masterSkills.js';
import { pathRefusal } from './arcanePaths.js';
import { martialRefusal } from './martialPaths.js';
import { specResetRefusal } from './specReset.js';
import { skillSwapRefusal } from './skillSwap.js';
import { levelUpRefusal, oghmaRefusal } from './levelUpAct.js';
import { hudTextWhenShown } from './notify.js';
import { ACT_NOT_KEPT } from '../net/realm/actKinds.js';
import { t } from './textManager.js';

/** @typedef {{ ok: boolean, text: string }} ActAnswer */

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
  })
);

/** The words for an act the realm did not keep, has not answered yet, or refused with no words of its own. */
const awayText = () => t('realm.act.away', 'The realm did not answer. Try again in a moment.');
const waitingText = () => t('realm.act.waiting', 'The realm has not answered yet.');
const refusedText = () => t('realm.act.refused', 'The realm refused this change. Try again later.');
/** The server made the change, and the page's own half of it could not run. */
const partlyText = () => t('realm.act.partly', 'The realm made this change, but part of it could not be applied.');
/** A second act pressed while one waits. */
const oneText = () => t('realm.act.one', 'Wait for the realm to answer your last change.');
/** The pressed act's own line while it waits. */
export const actAskingText = () => t('realm.act.asking', 'Asking the realm...');

/** @type {any} the home's session while a realm character plays through one */
let home = null;
/** @type {Map<string, Promise<ActAnswer>>} acts asked of the home and not yet answered */
const asked = new Map();

/** The host's door: the home's session, or null with none. @param {any} session */
export function setActHome(session) {
  home = session && typeof session.act === 'function' ? session : null;
  asked.clear();
}

/** Whether an act waits on the home's answer: every act button stands down until it comes. */
export const actWaiting = () => asked.size > 0;

/** @param {any} entity @param {string} k @param {any} a */
const refusalOf = (entity, k, a) => (Object.hasOwn(ACT_REFUSALS, k) ? ACT_REFUSALS[k](entity, a) : null);

/** The server's why when it is words a player can read (a rule's refusal); a short code is not. @param {unknown} why */
const wordsOf = (why) => (typeof why === 'string' && why.length <= 200 && /\S\s+\S/.test(why) ? why : null);

/** The page's line for a short code: the act was not kept, has not been answered yet, or was refused. @param {unknown} why */
const codeText = (why) =>
  why === 'timeout' ? waitingText() : why === 'offline' || ACT_NOT_KEPT.includes(/** @type {string} */ (why)) ? awayText() : refusedText();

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
function answered(entity, k, a, r) {
  if (!r?.ok) return { ok: false, text: tried(`${k}'s refusal`, () => refusalOf(entity, k, a)) ?? wordsOf(r?.why) ?? codeText(r?.why) };
  const mine = tried(`${k}'s rule`, () => runActRule(entity, k, a));
  const landed = tried(`${k}'s answer`, () => {
    applyServerFields(entity, r.set);
    computeEntityMods(entity);
    return true;
  });
  if (mine?.ok && landed) return { ok: true, text: mine.text };
  if (mine && !mine.ok) console.warn(`[realm] the realm kept ${k}, and the page's rule refused it: ${mine.text}`);
  return { ok: true, text: partlyText() };
}

/**
 * The page's half of an act, as the home's session runs it (realmHome.js act): the answer made the page's, said on the
 * HUD's line when it came late or the window that asked has closed (`shown` false).
 * @param {any} entity @param {string} k @param {any} a @param {(() => boolean) | null} [shown]
 * @returns {(r: any, late: boolean) => ActAnswer}
 */
export function actSettle(entity, k, a, shown = null) {
  return (r, late) => {
    const out = answered(entity, k, a, r);
    if (late || (shown && !shown())) hudTextWhenShown(out.text);
    return out;
  };
}

/**
 * Act `k` with arguments `a` on `entity`: `{ ok, text }`, in the rule's words or the realm's. With no home it runs at
 * once. The same act asked again before the home answers gets the first ask's answer and is not sent twice; another
 * act is refused until it comes. `shown` says whether the window that asked still stands.
 * @param {any} entity @param {string} k @param {any} [a] @param {{ shown?: (() => boolean) | null }} [o]
 * @returns {Promise<ActAnswer>}
 */
export function doAct(entity, k, a = {}, { shown = null } = {}) {
  const args = a ?? {};
  const session = home && !home.lost ? home : null;
  if (!session || !Object.hasOwn(ACT_RULES, k)) return Promise.resolve(runHere(entity, k, args));
  const why = refusalOf(entity, k, args);
  if (why) return Promise.resolve({ ok: false, text: why });
  const key = `${k}:${JSON.stringify(args)}`;
  const was = asked.get(key);
  if (was) return was;
  if (asked.size) return Promise.resolve({ ok: false, text: oneText() });
  /** @type {Promise<ActAnswer>} */
  let p;
  try {
    p = Promise.resolve(session.act(k, args, actSettle(entity, k, args, shown))).catch(() => ({ ok: false, text: awayText() }));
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
