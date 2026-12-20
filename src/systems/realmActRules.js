// @ts-check
// The rule of each realm act (net/realm/actKinds.js), the one the page runs offline and the judge runs on the
// server's copy of the character. Each takes the character and the act's arguments and answers { ok, text }: the
// rule's own function, so the page and the judge cannot disagree on what an act does.
import { masterSkill } from './masterSkills.js';
import { choosePath } from './arcanePaths.js';
import { chooseMartialPath } from './martialPaths.js';
import { resetSpec } from './specReset.js';
import { swapSkill } from './skillSwap.js';
import { levelUpAct, oghmaAct } from './levelUpAct.js';
import { SKILL_NAMES } from './skills.js';
import { t } from './textManager.js';
import { buySpell, makeSpell, editSpell, curseSpells } from './spell/spellActs.js';
import { raiseRule, trainRule, lessonRule } from './skillActs.js';
import { BANK_RULES } from './bankActs.js';
import { DECOR_RULES } from './decor/decorActs.js';
import { journeyRule } from './travel/journeyAct.js';
import { SERVICE_RULES } from './serviceActs.js';
import { STATION_RULES } from './stationFeeActs.js';
import { TRADE_RULES } from './tradeActs.js';
import { YARD_RULES } from './yardActs.js';
import { GUILD_RULES } from './guildActs.js';
import { WAGON_MEND_RULES } from './wagon/wagonMendAct.js';
import { CRAFT_RULES } from './item/itemActs.js';
import { COURT_RULES } from './courtActs.js';
import { LAW_RULES } from './lawActs.js';
import { CARD_PACK_RULES } from './card/cardPackActs.js';
import { PORTAL_RULES } from './portalActs.js';
import { SCROLL_RULES } from './scrolls/scrollActs.js';
import { SEA_RULES } from './naval/seaActs.js';

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const ACT_RULES = Object.freeze({
  master: (entity, a) => masterSkill(entity, a.id, SKILL_NAMES),
  arcanePath: (entity, a) => choosePath(entity, a.id),
  martialPath: (entity, a) => chooseMartialPath(entity, a.id),
  specReset: (entity, a) => resetSpec(entity, a.family),
  skillSwap: (entity, a) => swapSkill(entity, a.out, a.inn),
  levelUp: (entity, a) => levelUpAct(entity, a),
  oghma: (entity, a) => oghmaAct(entity, a),
  spellBuy: (entity, a) => buySpell(entity, a),
  spellMake: (entity, a) => makeSpell(entity, a),
  spellEdit: (entity, a) => editSpell(entity, a),
  curseSpells: (entity) => curseSpells(entity),
  raise: (entity, a) => raiseRule(entity, a),
  train: (entity, a) => trainRule(entity, a),
  lesson: (entity, a) => lessonRule(entity, a),
  ...BANK_RULES,
  ...DECOR_RULES,
  journey: (entity, a) => journeyRule(entity, a),
  // the home gives the fare back as its own change; the page's half moves nothing
  journeyBack: () => ({ ok: true, text: '' }),
  ...SERVICE_RULES,
  ...STATION_RULES,
  ...TRADE_RULES,
  ...YARD_RULES,
  ...GUILD_RULES,
  ...WAGON_MEND_RULES,
  ...CRAFT_RULES,
  ...COURT_RULES,
  ...LAW_RULES,
  ...CARD_PACK_RULES,
  ...PORTAL_RULES,
  ...SEA_RULES,
  ...SCROLL_RULES,
});

/** Runs act `k` on `entity`; an act with no rule is refused. @param {any} entity @param {string} k @param {any} a */
export function runActRule(entity, k, a) {
  const rule = Object.hasOwn(ACT_RULES, k) ? ACT_RULES[k] : null;
  return rule ? rule(entity, a ?? {}) : { ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') };
}
