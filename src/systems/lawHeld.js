// @ts-check
// The law outside the court where the server holds the legal standing (`law:server`; lawActs.js): the watch's fine on
// the spot, a temple's penance and its pardon, and the watch's warning of a first minor offence are asked of the home,
// which prices each on its own book and purse. The page takes no coin and moves no standing, as the answer's fields
// land through realmActs.js. It gives back the People's half, its own store, by the points the answer mended, and
// keeps its counts and banishment as the home's, so its next price and the priest's words are the home's too.
import { groupHeld } from '../net/realm/heldGroups.js';
import { actThroughHome, actAskingText, doAct } from './realmActs.js';
import { raisePeopleForAnswer } from './court.js';
import { standingOf, liftBanishment, grantGrace, noteWarning } from './standing.js';
import { lineBox } from './serviceAsk.js';
import { wherePixelArgs } from './practiceDoor.js';

/** Whether the law's acts are the home's now. */
export const lawAskHeld = () => groupHeld('law') && actThroughHome();

/** The page's half of a law act: none, as the home's answer is all of it. */
const none = () => ({ ok: true, text: '' });
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
/** The answer's record when it is outcome `o` with a price, or null. @param {any} r @param {string} o */
const recordOf = (r, o) => (r?.ok && r.cr?.o === o && whole(r.cr.f) ? r.cr : null);
/** The People's half of the points an answer mended, given back on the page's store. @param {any} entity @param {number} region @param {any} cr */
const peopleBack = (entity, region, cr) => raisePeopleForAnswer(entity, region, whole(cr.x) ? cr.x : 0);

/**
 * The watch's fine asked of the home (standingHost.js): on its answer the People's half, the grace an answered law
 * gives and `paid(fine)`; on a refusal `said(words)`. @param {any} entity @param {number} region
 * @param {{ ownNow: () => number, paid: (fine: number) => void, said: (text: string) => void }} o
 */
export function heldFine(entity, region, { ownNow, paid, said }) {
  return doAct(entity, 'lawFine', wherePixelArgs(), { half: none }).then((r) => {
    const cr = recordOf(r, 'fined');
    if (!cr) return said(r?.text ?? '');
    peopleBack(entity, region, cr);
    grantGrace(entity, region, ownNow());
    paid(cr.f);
  });
}

/**
 * A temple's penance or pardon (`k`) asked of the home, for the service window's chain (guildServiceWindows.js): a box
 * while it asks, then `told(cr)`'s boxes through `answer`, or the refusal's words. A pardon lifts the page's banishment
 * and gives the grace a pardon gives. @param {any} entity @param {'penance' | 'pardon'} k @param {number} region
 * @param {{ answer: (boxes: any[]) => boolean, ownNow: () => number, told: (cr: any) => any[] }} o
 */
export function heldTemple(entity, k, region, { answer, ownNow, told }) {
  /** @type {any} */
  const asking = { ...lineBox(actAskingText()), waiting: true };
  asking.onClick = () => [asking];
  const done = (/** @type {any} */ r) => {
    const cr = recordOf(r, k === 'pardon' ? 'pardoned' : 'penance');
    if (!cr) return answer([lineBox(r?.text ?? '')]);
    const s = standingOf(entity);
    if (k === 'pardon') {
      liftBanishment(entity, region);
      grantGrace(entity, region, ownNow());
    } else peopleBack(entity, region, cr);
    if (whole(cr.n)) (k === 'pardon' ? s.pardons : s.penance)[region] = cr.n;
    return answer(told(cr));
  };
  doAct(entity, k, {}, { half: none, shown: () => true, onLate: (out) => done(out) }).then(done, () => answer([lineBox('')]));
  return [asking];
}

/**
 * The watch's first word for a first minor offence asked of the home (arrestFlow.js): `warned()` when the home warns,
 * with the page's note of it; `tried()` when it does not, so the watch's own box comes. @param {any} entity
 * @param {number} region @param {{ ownNow: () => number, warned: () => void, tried: () => void }} o
 */
export function heldWarning(entity, region, { ownNow, warned, tried }) {
  return doAct(entity, 'arrest', { wa: 1, ...wherePixelArgs() }, { half: none }).then((r) => {
    if (!(r?.ok && r.cr?.o === 'warned')) return tried();
    noteWarning(entity, region, ownNow());
    warned();
  });
}
