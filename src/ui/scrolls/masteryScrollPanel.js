// @ts-check
// The Mastery Scroll on the Master Skills page (ui/enhanced/enhancedMenu.js statsMaster). A mastered skill shows a press
// while the pack holds a scroll and a home holds the character. The press opens the read under the skill's row: what it
// undoes and, where levels go back, the attribute points to give back: one attribute a row, its value lowered with a
// minus and raised back with a plus. The read asks first, then goes to the realm as a craft act the judge runs
// (systems/scrolls/masteryScroll.js).
import { askCraft, craftServed } from '../../systems/item/craftAsk.js';
import { actAskingText, actWaiting } from '../../systems/realmActs.js';
import { careerGroupOf, forgetMasteryPractice } from '../../systems/masterSkills.js';
import {
  giveBackRefusal,
  masteryReadPlan,
  masteryReadText,
  masteryScrollRefusal,
  pointsAbove,
} from '../../systems/scrolls/masteryScroll.js';
import { SKILL_NAMES } from '../../systems/skills.js';
import { STAT_KEYS_ORDER } from '../../systems/statMods.js';
import { localizedText, t } from '../../systems/textManager.js';
import { attributeLabel } from '../levelUp/levelUpView.js';

/**
 * What the page hands the scroll: its element maker, its Yes/No card, its redraw, the character, and the line it says
 * an answer on.
 * @typedef {{ el: (tag: string, className?: string | null, text?: string) => any, askCard: (rows: string[], onYes: () => void) => void,
 *   render: () => void, entity: any, say: (text: string) => void }} MasteryScrollKit
 */

const STYLE_ID = 'mastery-scroll-style';
/** No point given back yet, one for each attribute. */
const noneGiven = () => STAT_KEYS_ORDER.map(() => 0);

/** The skill the read is open for, the points chosen for it, the plan they were chosen against, and whether the realm
 *  is answering a read now. */
let openFor = /** @type {number | null} */ (null);
let given = noneGiven();
let chosenFor = '';
let reading = false;

/** A new visit to the page: nothing open. */
export function resetMasteryScroll() {
  openFor = null;
  given = noneGiven();
  chosenFor = '';
}

/** Whether a Mastery Scroll can be read on skill `id` here: a home holds the character, and the rule allows it.
 *  @param {any} entity @param {number} id */
export const masteryScrollReadable = (entity, id) => craftServed() && masteryScrollRefusal(entity, id) == null;

/** A career group's word in a sentence, the Growth page's own. @param {string | null} group */
const groupWord = (group) =>
  group === 'primary'
    ? t('growth.spec.group.primary', 'primary')
    : group === 'major'
      ? t('growth.spec.group.major', 'major')
      : t('growth.spec.group.minor', 'minor');

/**
 * The press on mastered skill `id`'s row, appended to `side` where a scroll can be read on it. It opens the read below
 * the row, and closes it again.
 * @param {any} side @param {number} id @param {MasteryScrollKit} kit
 */
export function drawMasteryScrollPress(side, id, kit) {
  if (!masteryScrollReadable(kit.entity, id)) return;
  const press = kit.el('button', 'act px-mbtn mscroll-press', t('scrolls.mastery.press', 'Read scroll'));
  press.type = 'button';
  press.disabled = reading;
  press.setAttribute?.('aria-expanded', openFor === id ? 'true' : 'false');
  press.onclick = () => {
    openFor = openFor === id ? null : id;
    kit.render();
  };
  side.append(press);
}

/** The lines that say what the read does. @param {any} entity @param {import('../../systems/scrolls/masteryScroll.js').MasteryReadPlan} plan */
function readLines(entity, plan) {
  const skill = SKILL_NAMES[plan.id];
  const lines = [
    t('scrolls.mastery.what', '{skill} goes back to 100 and is no longer mastered. You can then master another {group} skill.', {
      skill,
      group: groupWord(careerGroupOf(entity, plan.id)),
    }),
  ];
  for (const path of plan.paths) lines.push(t('scrolls.mastery.path', 'This clears your specialization {name}.', { name: path.name }));
  if (plan.lost === 0) lines.push(t('scrolls.mastery.keepLevel', 'Your level does not change.'));
  else
    lines.push(
      t('scrolls.mastery.loseLevels', 'You go back to level {level, number}, and your maximum health falls by {health, number}.', {
        level: plan.level,
        health: plan.health,
      }),
    );
  if (plan.pool > 0)
    lines.push(
      t('scrolls.mastery.choose', 'Choose {pool, plural, one {# attribute point} other {# attribute points}} to give back. No attribute can go below the starting value of your class.', {
        pool: plan.pool,
      }),
    );
  return lines;
}

/** The points chosen so far. */
const givenTotal = () => given.reduce((total, n) => total + n, 0);

/** A small press that moves one point, with its spoken name. @param {MasteryScrollKit['el']} el @param {string} sign @param {string} label */
function stepPress(el, sign, label) {
  const press = el('button', 'act mscroll-step', sign);
  press.type = 'button';
  press.setAttribute?.('aria-label', label);
  return press;
}

/**
 * One attribute's row: its name, a minus that gives one point of it back, its value as the read would leave it, and a
 * plus that takes that point off the give-back again.
 * @param {MasteryScrollKit} kit @param {any} plan @param {number} index
 */
function attributeRow(kit, plan, index) {
  const { el, entity, render } = kit;
  const key = STAT_KEYS_ORDER[index];
  const attribute = attributeLabel(key);
  const lower = stepPress(el, '−', t('scrolls.mastery.more', 'One point more from {attribute}', { attribute }));
  lower.disabled = reading || given[index] >= pointsAbove(entity.stats, plan.floors, index) || givenTotal() >= plan.pool;
  lower.onclick = () => {
    if (!lower.disabled) given[index] += 1;
    render();
  };
  const raise = stepPress(el, '+', t('scrolls.mastery.less', 'One point less from {attribute}', { attribute }));
  raise.disabled = reading || given[index] === 0;
  raise.onclick = () => {
    if (given[index] > 0) given[index] -= 1;
    render();
  };
  const value = el('span', 'mscroll-value', String((entity.stats?.[key] ?? 0) - given[index]));
  const row = el('div', 'mscroll-attr');
  row.append(el('span', 'k', attribute), lower, value, raise);
  return row;
}

/**
 * The read asked of the realm: one scroll and the points chosen. Its yes says what it did and closes the read; a
 * refusal is said, and the read stays open on the plan as it stands now.
 * @param {MasteryScrollKit} kit @param {any} plan
 */
async function readNow(kit, plan) {
  const { entity, render, say } = kit;
  reading = true;
  render();
  try {
    const answer = await askCraft(entity, 'masteryScroll', { id: plan.id, n: plan.lost, s: [...given] });
    if (answer.ok) {
      forgetMasteryPractice(entity, plan.id);
      resetMasteryScroll();
      say(masteryReadText(plan));
    } else say(answer.text);
  } finally {
    reading = false;
    render();
  }
}

/**
 * The read for skill `id`, appended to `card` under the skill's row while it is open: what it undoes, the points to
 * give back, and the presses that read the scroll or close it. It closes itself once no scroll can be read on the skill.
 * @param {any} card @param {number} id @param {MasteryScrollKit} kit
 */
export function drawMasteryScrollRead(card, id, kit) {
  if (openFor !== id) return;
  const { el, entity, askCard, render } = kit;
  const plan = masteryScrollReadable(entity, id) ? masteryReadPlan(entity, id) : null;
  if (!plan) {
    if (!reading) resetMasteryScroll();
    return;
  }
  ensureMasteryScrollStyle();
  const planKey = `${plan.id}:${plan.lost}:${plan.pool}`;
  if (chosenFor !== planKey) {
    chosenFor = planKey;
    given = noneGiven();
  }
  const box = el('div', 'mscroll-read');
  box.append(el('div', 'mscroll-head', t('scrolls.mastery.title', 'Mastery Scroll: {skill}', { skill: SKILL_NAMES[id] })));
  for (const line of readLines(entity, plan)) box.append(el('p', 'mscroll-line', line));
  if (plan.pool > 0) {
    const grid = el('div', 'mscroll-attrs');
    for (let index = 0; index < STAT_KEYS_ORDER.length; index++) grid.append(attributeRow(kit, plan, index));
    box.append(grid);
    box.append(
      el('p', 'mscroll-count', t('scrolls.mastery.chosen', '{n, number} of {pool, number} chosen', { n: givenTotal(), pool: plan.pool })),
    );
  }
  const acts = el('div', 'acts');
  const read = el('button', 'act primary', reading ? actAskingText() : t('scrolls.mastery.read', 'Read the scroll'));
  read.type = 'button';
  read.disabled = reading || actWaiting() || giveBackRefusal(entity, plan, given) != null;
  read.onclick = () => {
    if (read.disabled) return;
    askCard(
      [t('scrolls.mastery.ask', 'Read a Mastery Scroll on {skill}?', { skill: SKILL_NAMES[id] }), '', t('scrolls.mastery.askFinal', 'This cannot be undone.')],
      () => void readNow(kit, plan),
    );
  };
  const close = el('button', 'act', localizedText('cancel', 'Cancel'));
  close.type = 'button';
  close.disabled = reading;
  close.onclick = () => {
    resetMasteryScroll();
    render();
  };
  acts.append(read, close);
  box.append(acts);
  card.append(box);
}

/** The read's own dress, beside the Master Skills page's rows. */
export const MASTERY_SCROLL_CSS = `
.mscroll-read { margin: 4px 0 10px; padding: 10px 12px; border: 1px solid rgba(201,164,90,0.55); background: rgba(60,20,16,0.35); }
.mscroll-head { font-size: 15px; color: #f3cf86; margin-bottom: 6px; }
.mscroll-line { font-size: 14px; line-height: 1.45; color: #e9e4d9; margin: 0 0 6px; }
.mscroll-attrs { display: flex; flex-direction: column; gap: 3px; margin: 8px 0; max-width: 240px; }
.mscroll-attr { display: grid; grid-template-columns: minmax(0, 1fr) auto auto auto; align-items: center; gap: 4px; font-size: 14px; }
.mscroll-attr .k { color: #e9e4d9; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.mscroll-attr .act.mscroll-step { width: 22px; height: 22px; min-width: 0; min-height: 0; padding: 0; font-size: 14px;
  line-height: 1; letter-spacing: 0; text-indent: 0; border-width: 1px; }
.mscroll-value { width: 34px; padding: 1px 0; text-align: center; font-size: 13px; color: #f3cf86;
  font-variant-numeric: tabular-nums; border: 1px solid rgba(201,164,90,0.45); background: rgba(0,0,0,0.35); }
.mscroll-count { font-size: 13px; color: #a9a08b; margin: 0 0 6px; }
`;

/** The read's dress, once a document. @param {any} [doc] */
export function ensureMasteryScrollStyle(doc = typeof document === 'undefined' ? null : document) {
  if (!doc?.getElementById || doc.getElementById(STYLE_ID)) return;
  const style = doc.createElement('style');
  style.id = STYLE_ID;
  style.textContent = MASTERY_SCROLL_CSS;
  (doc.head ?? doc.body)?.append(style);
}
