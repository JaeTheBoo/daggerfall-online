// @ts-check
// The page's one door to a realm act (net/realm/actKinds.js). With no home the act's rule runs here at once. Through
// a home the server judges first, and the page asks only what its own rule allows. On the server's yes the rule runs
// here too, for the page's own fields (the gold a reset costs), and then the server's fields are written as it
// answered them. The host hands the home's session in (setActHome).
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
    spellBuy: (entity, a) => spellBuyRefusal(entity, a),
    spellMake: (entity, a) => spellMakeRefusal(entity, a),
    spellEdit: (entity, a) => spellEditRefusal(entity, a),
    curseSpells: () => null,
  })
);

/** The words for an act the realm did not answer, or refused with no words of its own. */
const awayText = () => t('realm.act.away', 'The realm did not answer. Try again in a moment.');
const refusedText = () => t('realm.act.refused', 'The realm refused this change. Try again later.');
const doneText = () => t('realm.act.done', 'Done.');

/** @type {any} the home's session while a realm character plays through one */
let home = null;
/** @type {Map<string, Promise<ActAnswer>>} acts asked of the home and not yet answered */
const asked = new Map();

/** The host's door: the home's session, or null with none. @param {any} session */
export function setActHome(session) {
  home = session && typeof session.act === 'function' ? session : null;
  asked.clear();
}

/** @param {any} entity @param {string} k @param {any} a */
const refusalOf = (entity, k, a) => (Object.hasOwn(ACT_REFUSALS, k) ? ACT_REFUSALS[k](entity, a) : null);

/** The server's why when it is words a player can read (a rule's refusal); a short code is not. @param {unknown} why */
const wordsOf = (why) => (typeof why === 'string' && why.length <= 200 && /\S\s+\S/.test(why) ? why : null);

/** The rule run here, and the mods folded at once when it went through. @param {any} entity @param {string} k @param {any} a */
function runHere(entity, k, a) {
  const r = runActRule(entity, k, a);
  if (r.ok) computeEntityMods(entity);
  return r;
}

/** The home's answer to an act, made the page's. @param {any} entity @param {string} k @param {any} a @param {any} r */
function answered(entity, k, a, r) {
  if (!r?.ok) {
    const away = r?.why === 'timeout' || r?.why === 'offline';
    return { ok: false, text: refusalOf(entity, k, a) ?? wordsOf(r?.why) ?? (away ? awayText() : refusedText()) };
  }
  const mine = runActRule(entity, k, a);
  applyServerFields(entity, r.set);
  computeEntityMods(entity);
  return { ok: true, text: mine.ok ? mine.text : doneText() };
}

/**
 * Act `k` with arguments `a` on `entity`: `{ ok, text }`, in the rule's words or the realm's. With no home it runs at
 * once. The same act asked again before the home answers gets the first ask's answer and is not sent twice.
 * @param {any} entity @param {string} k @param {any} [a] @returns {Promise<ActAnswer>}
 */
export function doAct(entity, k, a = {}) {
  const args = a ?? {};
  const session = home && !home.lost ? home : null;
  if (!session || !Object.hasOwn(ACT_RULES, k)) return Promise.resolve(runHere(entity, k, args));
  const why = refusalOf(entity, k, args);
  if (why) return Promise.resolve({ ok: false, text: why });
  const key = `${k}:${JSON.stringify(args)}`;
  const was = asked.get(key);
  if (was) return was;
  /** @type {Promise<ActAnswer>} */
  const p = new Promise((resolve) => resolve(session.act(k, args))).then(
    (r) => answered(entity, k, args, r),
    () => ({ ok: false, text: awayText() }),
  );
  asked.set(key, p);
  const done = () => {
    if (asked.get(key) === p) asked.delete(key);
  };
  p.then(done, done);
  return p;
}
