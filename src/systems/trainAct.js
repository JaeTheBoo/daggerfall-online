// @ts-check
// A hall's training session and a quest's lesson through the character's home (skillActs.js). The judge rolls the
// session on the home's seed and the uses come back in its answer, so the page shows "Asking the realm..." until it
// comes. The session is a money act: the judge prices it and the home's change pays it. On a yes the page drains the
// fatigue and spends the three hours as DFU's session does, and an intensive session its four days on the page's own
// clock. A lesson the shared gate holds back is kept, in the save, and asked again once the gate opens, so no lesson
// is lost.
import { doAct, actThroughHome, actAskingText } from './realmActs.js';
import { trainWhy } from './skillActs.js';
import { heldWaitMs } from './heldWaits.js';
import { hudTextWhenShown } from './notify.js';
import { lessonsSaved, LESSONS_MAX } from './practiceDoor.js';
import { RR_INTENSIVE_DAYS } from './roleplayRealism/rrRealism.js';
import {
  TRAIN_SKILL_ID,
  TRAINING_TOO_SOON_ID,
  TRAINING_TOO_SKILLED_ID,
  TRAINING_HOURS,
  TRAINING_FATIGUE_LOSS,
} from './guild/guildServiceActions.js';

/** A box of one centred line. @param {string} text */
const lineBox = (text) => ({ rows: [{ text, center: true }] });
/** Whether training's held wait is shut through a home: the hall answers "too soon" before it names a price. */
export const trainHeldShut = () => actThroughHome() && heldWaitMs('train') > 0;

/**
 * Hall `g`'s session of skill `k` asked of the home: the boxes the window shows now, and `answer(boxes)` with the
 * realm's own once it comes (false when the window has gone). `rows(id)` reads a record's rows, `apply(result, cost)`
 * is the host's session: the fatigue and the clock, with no tally and no gold, since the uses come in the answer and
 * the home's change paid. `f` is the hall's band, `x` true for an intensive session, whose own lines (`intense`)
 * stand before the record's.
 * @param {any} entity
 * @param {{ g: string, k: number, minutes: number, f?: number, x?: boolean, intense?: any[] | null, rows: (id: number) => any[],
 *   apply: ((result: any, cost: number) => void) | null | undefined, answer: (boxes: any[]) => boolean }} o
 */
export function trainThroughHome(entity, { g, k, minutes, f = 1, x = false, intense = null, rows, apply, answer }) {
  const why = trainWhy(entity, g, k, Math.floor(minutes)) ?? (heldWaitMs('train') > 0 ? 'soon' : null);
  if (why === 'soon') return [{ rows: rows(TRAINING_TOO_SOON_ID) }];
  if (why === 'skilled') return [{ rows: rows(TRAINING_TOO_SKILLED_ID) }];
  /** @type {any} */
  const asking = { ...lineBox(actAskingText()), waiting: true };
  asking.onClick = () => [asking];
  const said = (/** @type {import('./realmActs.js').ActAnswer} */ out, /** @type {boolean} */ late) => {
    if (out.ok) {
      const days = x ? RR_INTENSIVE_DAYS * 24 * 60 : 0;
      const session = { skill: k, tally: 0, advanceMinutes: TRAINING_HOURS * 60 + days, fatigueLoss: TRAINING_FATIGUE_LOSS, textId: TRAIN_SKILL_ID };
      apply?.(session, 0);
    }
    const soon = !out.ok && heldWaitMs('train') > 0;
    const done = [...(x && intense ? intense : []), { rows: rows(TRAIN_SKILL_ID) }];
    const boxes = out.ok ? done : soon ? [{ rows: rows(TRAINING_TOO_SOON_ID) }] : [lineBox(out.text)];
    if (!answer(boxes) && late) hudTextWhenShown(boxes[0].rows.map((/** @type {any} */ r) => r.text).join(' '));
  };
  doAct(entity, 'train', { g, k, f, ...(x ? { x: 1 } : {}) }, {
    shown: () => true,
    onLate: (out) => { said(out, true); return true; },
  }).then((out) => said(out, false), () => said({ ok: false, text: '' }, false));
  return [asking];
}

/** How long a lesson the realm did not keep waits before it is asked again. */
const LESSON_AGAIN_MS = 30_000;
/** @type {any} the character whose owed lessons are being asked */
let asking = null;
/** A judge's own refusal is words, and final; a short code says the realm did not keep the ask. @param {unknown} why */
const final = (why) => typeof why === 'string' && /\S\s+\S/.test(why);

/**
 * Asks the home for the first lesson owed, then the next: one at a time, each once the shared gate opens. A lesson
 * the realm did not keep is asked again later. @param {any} entity @param {boolean} [fresh] a new session: an ask
 * the last one left unanswered is over
 */
export function askLessons(entity, fresh = false) {
  if (fresh) asking = null;
  if (asking || !actThroughHome()) return;
  const owed = lessonsSaved(entity.lessons);
  if (!owed.length) return;
  const wait = heldWaitMs('train');
  const later = (/** @type {number} */ ms) => {
    asking = null;
    /** @type {any} */ (setTimeout(() => askLessons(entity), ms))?.unref?.();
  };
  if (wait > 0) { later(wait + 1_000); return; }
  asking = entity;
  const settle = (/** @type {import('./realmActs.js').ActAnswer} */ out) => {
    if (out.why === 'timeout') return true;
    if (out.ok || final(out.why)) {
      entity.lessons = lessonsSaved(entity.lessons).slice(1);
      asking = null;
      askLessons(entity);
    } else later(heldWaitMs('train') > 0 ? heldWaitMs('train') + 1_000 : LESSON_AGAIN_MS);
    return true;
  };
  doAct(entity, 'lesson', { k: owed[0] }, { shown: () => true, onLate: settle }).then(settle, () => later(LESSON_AGAIN_MS));
}

/**
 * A quest's lesson of skill `k` through the home: owed in the save, then asked. False when no home plays the
 * character, and the quest tallies it itself. @param {any} entity @param {number} k
 */
export function lessonThroughHome(entity, k) {
  if (!actThroughHome()) return false;
  const owed = lessonsSaved(entity.lessons);
  if (owed.length < LESSONS_MAX) entity.lessons = [...owed, k];
  askLessons(entity);
  return true;
}
