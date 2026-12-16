// The Trade holds card's view models: a standing hold's facts in words - why, since when, what ends it, who laid it and
// what the server found - the law's count, and each line of the holds' history. Pure: nothing here touches the document,
// the network or the clock. The answer is server-account/src/staffCharacterHolds.js's.
import { holdWords, whenWords, wholeWords } from './actionsModel.js';

/** The most findings one line names; the rest are counted. */
export const FOUND_SHOWN = 5;

/** What a finding on the character itself is about, by its code (server-account/src/judge.js characterFindings). */
const CHARACTER_FINDINGS = Object.freeze({
  save: 'the whole save',
  level: 'its level',
  'level-claim': 'a level its summary does not agree with',
  gold: 'the gold in its purse',
  bank: 'a bank account',
  stat: 'an attribute',
  skill: 'a skill',
  'skill-start': 'its starting skills',
  'skill-sum': 'its skill sum',
  skills: 'its skill list',
});

/** The title of each line of the history, by its act. An act not here is shown as the service wrote it. */
const HISTORY_TITLES = Object.freeze({
  law: 'The server found something',
  budget: 'Gained past its allowance',
  hold: 'Held by staff',
  clear: 'Hold lifted',
  timed: 'Held for a time',
  rollback: 'Rolled back to a clean save',
  mend: 'Hold lifted with a purse mend',
});

const wordOf = (/** @type {Record<string, string>} */ words, /** @type {unknown} */ key) =>
  (typeof key === 'string' && Object.hasOwn(words, key) ? words[key] : String(key ?? '?'));

/**
 * What the server found, in one line: a piece by its name and the rule it broke, the character's own by what it is
 * about. @param {{ code: string, piece: string | null, count: number }[] | null | undefined} found
 */
export function foundWords(found) {
  const all = found ?? [];
  const shown = all.slice(0, FOUND_SHOWN).map(({ code, piece, count }) => {
    const what = piece ? `${piece} (${code})` : wordOf(CHARACTER_FINDINGS, code);
    return count > 1 ? `${what} x${wholeWords(count)}` : what;
  });
  if (all.length > FOUND_SHOWN) shown.push(`${all.length - FOUND_SHOWN} more`);
  return shown.join(', ');
}

/** What ends a standing hold, in words. @param {any} hold @param {number} nowSeconds @param {string} [locale] */
export function holdEndWords(hold, nowSeconds, locale = undefined) {
  if (hold?.why === 'staff') return 'when staff lift it';
  if (hold?.why === 'budget') return 'when play refills its allowance';
  if (hold?.until > nowSeconds) return `at its first clean save after ${whenWords(hold.until, locale)}`;
  return 'at its next clean save';
}

/** The law's count in words: the strikes toward a timed hold, and when they are forgotten. */
function strikeWords(law, nowSeconds, locale) {
  const count = `${law.strikes} of ${law.strikesForTimed}`;
  if (!law.forgottenAt) return count;
  return law.forgottenAt > nowSeconds ? `${count}, forgotten ${whenWords(law.forgottenAt, locale)}` : `${count}, forgotten at its next save`;
}

/**
 * The card's facts, as `[term, words]` pairs: the standing hold's, or that there is none, then the law's count and the
 * copies found. Only what the answer has. @param {any} data @param {number} nowSeconds @param {string} [locale]
 * @returns {[string, string][]}
 */
export function holdFacts(data, nowSeconds, locale = undefined) {
  const { hold, law, copies } = data;
  /** @type {[string, string][]} */
  const facts = [['Trade', hold ? holdWords(hold.why) : 'free to trade']];
  if (hold) {
    facts.push(['Since', whenWords(hold.since, locale) || '-'], ['Ends', holdEndWords(hold, nowSeconds, locale)]);
    if (hold.by) facts.push(['Held by', hold.by]);
    if (hold.note) facts.push(['Note', hold.note]);
    if (hold.found?.length) facts.push(['Found', foundWords(hold.found)]);
    if (hold.why === 'budget' && hold.allowance < 0) facts.push(['Short by', `${wholeWords(-hold.allowance)} gold`]);
  }
  facts.push(['Law strikes', strikeWords(law, nowSeconds, locale)]);
  if (law.timedHolds) facts.push(['Timed holds', wholeWords(law.timedHolds)]);
  if (copies) facts.push(['Copies found', wholeWords(copies)]);
  return facts;
}

/** One line of the history: its title, then when, who and why. @param {any} line @param {string} [locale] */
export function holdHistoryLine(line, locale = undefined) {
  const about = line.act === 'law' ? foundWords(line.found) : line.act === 'budget' && Number.isFinite(line.over) ? `${wholeWords(line.over)} gold past` : null;
  const facts = [whenWords(line.at, locale) || '-', line.by ? `by ${line.by}` : null, about, line.note].filter(Boolean);
  return { title: wordOf(HISTORY_TITLES, line.act), facts: facts.join(' · ') };
}
