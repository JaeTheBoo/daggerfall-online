// @ts-check
// The scrolls as realm acts (net/realm/actKinds.js profScroll, profScrollBack, masteryScroll). The judge runs each rule
// on the home's copy of the character and reads what it moved in the pack (net/realm/craftBook.js), and the home lays
// it on its save. A Profession Scroll read takes one scroll, and the home signs its voucher (server/src/scrollActs.js);
// one the account service refused gives the scroll back, once, on the service's signed refusal. A Mastery Scroll read
// is the judge's alone (masteryScroll.js).
import { giveScroll, takeScroll } from './scrolls.js';
import { readMasteryScroll } from './masteryScroll.js';
import { scrollsHeld } from '../../net/scrollLaw.js';
import { t } from '../textManager.js';

const DONE = Object.freeze({ ok: true, text: '' });

/** The words for a read with no Profession Scroll in the pack. */
export const noProfessionScrollText = () => t('scrolls.read.none', 'You do not carry a Profession Scroll.');

/**
 * Why a read would be refused now, or null: the pack holds no Profession Scroll.
 * @param {any} entity
 */
export const profScrollRefusal = (entity) =>
  scrollsHeld(entity?.items, 'profession') > 0 ? null : noProfessionScrollText();

/** A read: one Profession Scroll out of the pack. @param {any} entity */
function takeRule(entity) {
  return takeScroll(entity?.items, 'profession') ? DONE : { ok: false, text: noProfessionScrollText() };
}

/** A refused read's scroll, back into the pack. @param {any} entity */
function giveRule(entity) {
  if (!Array.isArray(entity.items)) entity.items = [];
  giveScroll(entity.items, 'profession');
  return DONE;
}

/** The scrolls' rules (realmActRules.js ACT_RULES). */
export const SCROLL_RULES = Object.freeze({ profScroll: takeRule, profScrollBack: giveRule, masteryScroll: readMasteryScroll });
