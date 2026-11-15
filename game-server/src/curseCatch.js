// @ts-check
// A curse on the server's side. A werewolf's, a wereboar's or a vampire's blow that hit rolls its infection here, as
// the page's OnMonsterHit arm rolls it (diseases.js SPECIAL_INFECTION_CHANCE): the `harm` frame says it (`cu`), and
// the character's home lays it on the save it holds while it holds the curses (net/realm/curseBook.js). A curse's turn
// and a lifted curse fill the pools their page fills: the judge's gift says which (judgedGifts.js), named by the
// curse it ended, so a page that asks again after a lost answer is filled once.
import { createHash } from 'node:crypto';
import { CLASSIC_HIT_ARM, SPECIAL_INFECTION_CHANCE } from '../../src/systems/diseases.js';
import { INFECTION, liveInfections, isLycanthropyInfection } from '../../src/systems/infection.js';
import { liveLycanthropy } from '../../src/systems/lycanthropy.js';

/** The infection each arm of OnMonsterHit gives (diseases.js runMonsterHitArm): the werewolf's, the wereboar's, the vampire's. */
const ARM_INFECTION = Object.freeze({ 4: INFECTION.Werewolf, 6: INFECTION.Wereboar, 9: INFECTION.Vampirism });

/**
 * The infection foe `f`'s hit gave, rolled on `rolls` as the arm rolls it (`Random.Range(0f, 100f) <= 0.6`), or null.
 * A foe of no curse's arm rolls nothing. @param {any} f @param {() => number} rolls
 */
export function curseCaught(f, rolls) {
  const arm = CLASSIC_HIT_ARM[f?.entity?.careerIndex ?? f?.t];
  const key = /** @type {Record<number, string>} */ (ARM_INFECTION)[arm];
  return key && rolls() * 100 <= SPECIAL_INFECTION_CHANCE ? key : null;
}

/**
 * What a curse's act stands on before it runs: the lycanthropy infection a turn deploys (its key and held minute),
 * and whether a lift finds a werebeast's curse, whose cure fills health (lycanthropy.js cureLycanthropy). The turn
 * cures every disease, the infection among them, so neither is read after it. @param {string} k @param {any} entity
 */
export function curseBefore(k, entity) {
  const inf = k === 'curseTurn' ? liveInfections(entity).find((e) => isLycanthropyInfection(e.infection) && Number.isSafeInteger(e.hm)) : null;
  return { inf: inf ? { key: inf.infection, hm: inf.hm } : null, beast: k === 'curseLift' && !!liveLycanthropy(entity) };
}

/**
 * The pools act `k` filled, and the gift's name, once it ran: a turn fills all three (lycanthropy.js
 * endOldLifeEffects), named by the infection it deployed; a werebeast's lifted curse fills health, named by the act.
 * Only an act the home says it holds the curses for (`hc`) fills. Answers `{ fill, id }`, or null for none.
 * @param {string} k @param {any} a @param {{ inf: { key: string, hm: number } | null, beast: boolean }} before curseBefore
 */
export function curseFillOf(k, a, before) {
  // a page's own curse, where the home holds none, fills nothing
  if (a?.hc !== 1) return null;
  const name = (/** @type {string} */ s) => createHash('sha256').update(`fill:${s}`).digest('hex').slice(0, 24);
  if (k === 'curseTurn') return before.inf ? { fill: 'hmf', id: name(`turn:${before.inf.key}:${before.inf.hm}`) } : null;
  return k === 'curseLift' && before.beast && typeof a?.i === 'string' ? { fill: 'h', id: name(`lift:${a.i}`) } : null;
}
