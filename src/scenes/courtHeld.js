// @ts-check
// The court where the server holds the legal standing (`law:server`; systems/courtActs.js). The arrest flow's
// courtroom asks the home's `arrest` and `plea` and shows what they answer: the page rolls nothing and takes no coin,
// as the answer's fields and gold land through realmActs.js. Its exits still give the People's half back on the page,
// whose store it is, and then lay the home's legal standing back over the page's own. An act refused ends the trial
// with nothing done, and the page's crime with it: the server tried no crime it did not see.
import { ChoiceWindow } from '../ui/talkWindow.js';
import { groupHeld } from '../net/realm/heldGroups.js';
import { actThroughHome, actAskingText, doAct } from '../systems/realmActs.js';
import { wherePixelArgs } from '../systems/practiceDoor.js';
import { PLEAS } from '../systems/courtActs.js';
import { TEXT_COURT_START, TEXT_HOW_CONVINCE, TEXT_FREE_TO_GO, TEXT_FOUND_GUILTY, raiseRepForSentence } from '../systems/court.js';
import { tallySkill, SKILLS } from '../systems/skills.js';
import { tellDeed } from '../systems/deedDoor.js';
import { fillVitalSigns } from '../systems/statMods.js';
import { banish, grantGrace, sentenceMends } from '../systems/standing.js';
import { ownMinutes, trustedWorldMinutes } from '../systems/worldTick.js';
import { popupMessage } from '../systems/notify.js';
import { t } from '../systems/textManager.js';

/** Whether the court is the home's now. */
export const courtHeld = () => groupHeld('law') && actThroughHome();

/** The page's half of a court act: none, as the home's answer is all of it. */
const none = () => ({ ok: true, text: '' });
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
/** The outcomes a plea may answer. */
const OUTCOMES = Object.freeze(['free', 'prison', 'released', 'banished', 'executed']);

/** A court record the home answered (`cr`), in the shape the page's court reads (court.js startCourt), or null.
 *  @param {any} cr @param {number} regionIndex */
export function heldCourtOf(cr, regionIndex) {
  if (!cr || (cr.y !== 0 && cr.y !== 2) || !whole(cr.f) || !whole(cr.d) || !whole(cr.c)) return null;
  const from = Number.isSafeInteger(cr.fr) ? cr.fr : null;
  return { punishmentType: cr.y, fine: cr.f, daysInPrison: cr.d, crime: cr.c, regionIndex, factor: 1, from, held: true, law: null };
}

/** The home's legal standing laid back over the page's, after a court exit wrote its own: a held court's alone.
 *  @param {any} entity @param {any} court */
export function heldStandingBack(entity, court) {
  if (court?.held && court.law) entity.legalRep = { ...court.law };
}

/** The arrest flow's courtroom: its trial's steps, boxes, words, exits, and the trial ended unanswered (`drop`).
 * @typedef {{ entity: any, region: () => number, voluntary: boolean, step: (fn: (...args: any[]) => any) => (...args: any[]) => any,
 *   box: (win: any, onClosed?: any) => void, lines: (id: number, fallback: string, court: any) => string[],
 *   text: (id: number, fallback: string) => string[], macros: (line: string, court: any) => string,
 *   finish: (result: any, court: any) => void, release: (o?: { reposition?: boolean }) => void,
 *   say: (line: string) => void, drop: () => void }} CourtDoors */

/** The trial ended with nothing done, in the realm's words. @param {CourtDoors} d @param {any} r */
function dropped(d, r) {
  if (typeof r?.text === 'string' && r.text) d.say(r.text);
  d.drop();
}

/** The trial on the home's answers: the arrest first, then the plea box. @param {CourtDoors} d */
export function runHeldCourt(d) {
  d.say(actAskingText());
  // on a town's street the page names its pixel, as the street is the road's cell (actKinds.js SEAT_OF `street`)
  doAct(d.entity, 'arrest', { ...(d.voluntary ? { v: 1 } : {}), ...wherePixelArgs() }, { half: none }).then(d.step((/** @type {any} */ r) => {
    const cr = r?.ok ? r.cr : null;
    const court = heldCourtOf(cr, d.region());
    if (!court) return dropped(d, r);
    d.entity.crimeCommitted = court.crime;
    court.law = { ...d.entity.legalRep };
    if (cr.o === 'rescued' && whole(cr.x)) {
      // the guild's rescue: refilled and released where the character stands, as the page's rescue arm does
      fillVitalSigns(d.entity);
      raiseRepForSentence(d.entity, court);
      heldStandingBack(d.entity, court);
      d.release({ reposition: false });
      d.box(new ChoiceWindow({ lines: d.lines(cr.x, t('court.held.released', 'Your guild has arranged your release.'), court) }));
      return;
    }
    const plea = (/** @type {number} */ p) => d.step(() => plead(d, court, p));
    d.box(new ChoiceWindow({
      lines: [d.macros(d.text(TEXT_COURT_START, t('court.held.accused', 'You stand accused. How do you plead?'))[0] ?? '', court)],
      options: [
        { code: 'KeyG', label: t('court.held.pleaGuilty', 'G - guilty'), action: plea(PLEAS.guilty) },
        { code: 'KeyN', label: t('court.held.notGuilty', 'N - not guilty'), action: d.step(() => d.box(new ChoiceWindow({
          lines: d.text(TEXT_HOW_CONVINCE, t('court.held.convince', 'How will you convince the court?')),
          options: [
            { code: 'KeyD', label: t('court.held.pleaDebate', 'D - debate (Etiquette)'), action: plea(PLEAS.debate) },
            { code: 'KeyL', label: t('court.held.pleaLie', 'L - lie (Streetwise)'), action: plea(PLEAS.lie) },
          ],
        }))) },
      ],
    }));
  }));
}

/** A banishment the home passed: the arrest flow's exit, and the term the home keeps (lawBook.js `bn`) on the page's
 *  region, so the watch and the priest read the home's end. @param {CourtDoors} d @param {any} result @param {any} court @param {unknown} bu */
function banishedHeld(d, result, court, bu) {
  d.finish(result, court);
  const r = d.entity.regionConditions?.[d.region()];
  if (r && Number.isSafeInteger(bu)) r.banishedUntil = bu;
}

/**
 * A sentence the home passed while the character was away from its trial (server/src/homeSentence.js): the court's
 * exit as a plea of guilty gives it on the page's own stores (the People's half, the grace, a banishment's term, the
 * refill), and its words. The fine and the legal standing land as the home tells them, not here. Answers whether it
 * was a record the page reads. @param {any} entity @param {any} f @param {(line: string) => unknown} [say]
 */
export function heldSentenceTold(entity, f, say = popupMessage) {
  const cr = f?.cr;
  if (!cr || !OUTCOMES.includes(cr.o) || !whole(cr.f) || !whole(cr.d) || !whole(cr.rg) || !whole(cr.c)) return false;
  const court = { crime: cr.c, regionIndex: cr.rg, factor: 1, fine: cr.f, daysInPrison: cr.d };
  if (cr.o === 'prison') raiseRepForSentence(entity, court);
  if (cr.o === 'prison' || cr.o === 'released') sentenceMends(entity, cr.rg, { from: Number.isSafeInteger(cr.fr) ? cr.fr : null, ownNow: ownMinutes() });
  const r = entity.regionConditions?.[cr.rg];
  if (cr.o === 'banished' && banish(entity, cr.rg, trustedWorldMinutes()) && r && Number.isSafeInteger(cr.bu)) r.banishedUntil = cr.bu;
  if (cr.o !== 'executed') {
    grantGrace(entity, cr.rg, ownMinutes());
    fillVitalSigns(entity);
  }
  say(cr.o === 'banished'
    ? t('law.sentence.banishedAway', 'You left before your plea. The court found you guilty and banished you from the region.')
    : t('law.sentence.away', 'You left before your plea. The court found you guilty: a fine of {fine, number} gold and {days, number} days.', { fine: cr.f, days: cr.d }));
  return true;
}

/** Plea `p` asked once, and its verdict shown on the arrest flow's exits. @param {CourtDoors} d @param {any} court @param {number} p */
function plead(d, court, p) {
  if (court.asked) return;
  court.asked = true;
  if (p !== PLEAS.guilty) {
    // the defence's skill is used as the page's own plea uses it, and told to a game server that counts it
    tallySkill(d.entity, p === PLEAS.debate ? SKILLS.Etiquette : SKILLS.Streetwise, 1);
    tellDeed({ k: 'pl', o: p === PLEAS.debate ? 0 : 2 });
  }
  d.say(actAskingText());
  doAct(d.entity, 'plea', { p, ...wherePixelArgs() }, { half: none }).then(d.step((/** @type {any} */ r) => {
    const v = r?.ok ? r.cr : null;
    if (!v || !OUTCOMES.includes(v.o) || !whole(v.f) || !whole(v.d)) return dropped(d, r);
    Object.assign(court, { fine: v.f, daysInPrison: v.d, law: { ...d.entity.legalRep } });
    if (v.o === 'free') {
      fillVitalSigns(d.entity);
      raiseRepForSentence(d.entity, court, { acquitted: true });
      heldStandingBack(d.entity, court);
      d.release();
      d.box(new ChoiceWindow({ lines: d.lines(TEXT_FREE_TO_GO, t('court.held.free', 'The court finds you not guilty. You are free to go.'), court) }));
      return;
    }
    const result = v.o === 'prison' ? { outcome: 'prison', days: v.d } : { outcome: v.o };
    if (v.o === 'banished') return banishedHeld(d, result, court, v.bu);
    if (p === PLEAS.guilty) return d.finish(result, court);
    d.box(new ChoiceWindow({ lines: d.lines(TEXT_FOUND_GUILTY, t('court.held.guilty', 'The court finds you guilty.'), court) }), d.step(() => d.finish(result, court)));
  }));
}
