// @ts-check
// The rules of the level-up and Oghma Infinium acts (net/realm/actKinds.js). The page runs a rule's check before it
// asks and the whole rule again on the server's yes; the server's judge runs it on its own copy of the character. A
// rule reads only the sheet and the spread, never a latch the page set and never Math.random, so both sides answer
// the same level, health and stats.
//
// Departures from DFU, online only: the health roll draws from dice seeded by the character and the level, so the
// page can show it before the player confirms (DFU draws from Unity's random, over the same range); and a character
// reads the Oghma Infinium once (`oghmaRead`), because the page still holds the items and a copied book would give
// thirty points at every read.
import { applyLevelUp, checkForLevelUp, earnedLevel, heldSum } from './advancement.js';
import { hitPointsPerLevelUp } from './chargen.js';
import { ONLINE_BONUS_POOL } from './levelEven.js';
import { atLevelCap } from './levelCap.js';
import { usesVirtueLeveling } from './oblivionLeveling.js';
import { refreshOnlineLayer } from './renownLayer.js';
import { seededRolls } from './seededRolls.js';
import { addSpread, spreadRefusal } from './statSpread.js';
import { ARTIFACTS, OGHMA_BONUS_POOL, hasArtifactSubtype, oghmaReadText } from './artifactEffects.js';
import { t } from './textManager.js';

/** @typedef {{ ok: boolean, text: string }} ActAnswer */

/** The dice of the next level's health roll: one stream for each character and level. @param {any} entity */
export const levelRolls = (entity) => seededRolls(`lvl:${entity?.characterId}:${(entity?.level ?? 1) + 1}`);

/** The maximum health the next level adds, read before its points as the level-up reads it. @param {any} entity */
export const levelHealthGain = (entity) =>
  hitPointsPerLevelUp(entity.career, entity.stats?.endurance ?? 0, levelRolls(entity));

/** Whether the sums owe a level now, below the cap. @param {any} entity */
export const levelOwed = (entity) => !atLevelCap(entity) && (entity?.level ?? 1) < earnedLevel(entity);

/** Each latch let go: the act works out what is owed from the sums. @param {any} entity */
function letGoLatches(entity) {
  entity.readyToLevelUp = false;
  entity.pendingLevel = null;
  entity.pendingBonusPool = null;
  entity.oghmaLevelUp = false;
}

/** Why the level-up act would refuse the spread `a.s` now, or null. Changes nothing. @param {any} entity @param {any} a */
export function levelUpRefusal(entity, a) {
  if (usesVirtueLeveling(entity)) return t('realm.act.levelUp.virtue', 'This character levels up another way.');
  if (!levelOwed(entity)) return t('realm.act.levelUp.none', 'No level is owed yet.');
  return spreadRefusal(entity.stats, a?.s, ONLINE_BONUS_POOL);
}

/**
 * The level-up act: one level, the seeded health roll on the raw maximum, and `a.s` spread from the online pool of 5.
 * The held sum is stored, as each raise would have stored it, and the next level owed is offered.
 * @param {any} entity @param {any} a @returns {ActAnswer}
 */
export function levelUpAct(entity, a) {
  const why = levelUpRefusal(entity, a);
  if (why) return { ok: false, text: why };
  letGoLatches(entity);
  checkForLevelUp(entity);
  const s = a.s;
  applyLevelUp(entity, (stats) => addSpread(stats, s), levelRolls(entity), ONLINE_BONUS_POOL);
  entity.currentLevelUpSkillSum = heldSum(entity);
  return { ok: true, text: t('realm.act.levelUp.done', 'You are now level {level, number}.', { level: entity.level }) };
}

/** Whether the pack holds the Oghma Infinium. @param {any} entity */
export const holdsOghma = (entity) =>
  (Array.isArray(entity?.items) ? entity.items : []).some((it) => hasArtifactSubtype(it, ARTIFACTS.OghmaInfinium));

/** Why the Oghma act would refuse the spread `a.s` now, or null. Changes nothing. @param {any} entity @param {any} a */
export function oghmaRefusal(entity, a) {
  if (!holdsOghma(entity)) return t('realm.act.oghma.none', 'You do not carry the Oghma Infinium.');
  if (entity.oghmaRead >= 1) return oghmaReadText();
  return spreadRefusal(entity.stats, a?.s, OGHMA_BONUS_POOL);
}

/**
 * The Oghma act: the book's 30 points spread as `a.s`, with no level and no health (DFU's Oghma arm), the read marked
 * and the book used up. A level owed under it is offered again.
 * @param {any} entity @param {any} a @returns {ActAnswer}
 */
export function oghmaAct(entity, a) {
  const why = oghmaRefusal(entity, a);
  if (why) return { ok: false, text: why };
  letGoLatches(entity);
  addSpread(entity.stats, a.s);
  refreshOnlineLayer(entity, { keepHealth: true });
  entity.oghmaRead = 1;
  entity.items.splice(
    entity.items.findIndex((it) => hasArtifactSubtype(it, ARTIFACTS.OghmaInfinium)),
    1,
  );
  if (entity._online === true) checkForLevelUp(entity);
  return { ok: true, text: t('realm.act.oghma.done', 'You have read the Oghma Infinium.') };
}

/**
 * After a refused act: whether what it asked for is still owed. When it is not (the book gone or read, no level due),
 * its latch is let go, and a level owed under the book is offered, so no screen opens again for nothing.
 * @param {any} entity @param {boolean} [oghma]
 */
export function settleRefusal(entity, oghma = false) {
  const owed = oghma ? holdsOghma(entity) && !(entity.oghmaRead >= 1) : !usesVirtueLeveling(entity) && levelOwed(entity);
  if (owed) return true;
  letGoLatches(entity);
  checkForLevelUp(entity);
  return false;
}

/**
 * A realm character's level at its load. The saved latch is worked out again from the sums, as the act works it out,
 * and the sheet reads the online rules from the restore on (the host sets the flag each frame too). A character on
 * the Oblivion rules keeps its own latch. Answers whether a level is owed. @param {any} snap @param {any} entity
 */
export function realmLevelAtLoad(snap, entity) {
  if (entity) entity._online = true;
  if (!snap || typeof snap !== 'object' || usesVirtueLeveling(snap)) return false;
  const view = { ...snap, _online: true, isPlayer: true };
  letGoLatches(view);
  const owed = checkForLevelUp(view);
  snap.readyToLevelUp = view.readyToLevelUp;
  snap.pendingLevel = view.pendingLevel;
  snap.pendingBonusPool = null;
  return owed;
}
