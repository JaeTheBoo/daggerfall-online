// The staff page's Trade holds card: its view models (staff/app/tradeHoldsModel.js) and its made-up answer
// (staff/app/actionsMock.js). The service's side is test/server/staffcharacters.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FOUND_SHOWN, foundWords, holdEndWords, holdFacts, holdHistoryLine } from '../../staff/app/tradeHoldsModel.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { whenWords } from '../../staff/app/actionsModel.js';
import { characterFindings } from '../../server-account/src/judge.js';

const NOW_SECONDS = 1_800_000_000;
const DAY = 86_400;
const LOCALE = 'en-US';
const NO_STRIKES = { strikes: 0, strikesForTimed: 3, timedHolds: 0, forgottenAt: null };
const holdOf = (more) => ({ why: 'law', since: NOW_SECONDS - DAY, until: null, by: null, note: null, found: [], allowance: null, ...more });

test('a character free to trade says so, with its strikes and nothing it does not have', () => {
  assert.deepEqual(holdFacts({ hold: null, law: NO_STRIKES, copies: 0 }, NOW_SECONDS, LOCALE), [['Trade', 'free to trade'], ['Law strikes', '0 of 3']]);
});

test("a hold's facts: why, since when, what ends it, who laid it, what was found and how far past its allowance", () => {
  const staff = Object.fromEntries(holdFacts({ hold: holdOf({ why: 'staff', by: 'Chief', note: 'asked about it' }), law: NO_STRIKES, copies: 0 }, NOW_SECONDS, LOCALE));
  assert.deepEqual([staff.Trade, staff.Since, staff.Ends, staff['Held by'], staff.Note], ['held by staff', whenWords(NOW_SECONDS - DAY, LOCALE), 'when staff lift it', 'Chief', 'asked about it']);
  const budget = Object.fromEntries(holdFacts({ hold: holdOf({ why: 'budget', allowance: -1250 }), law: NO_STRIKES, copies: 0 }, NOW_SECONDS, LOCALE));
  assert.deepEqual([budget.Ends, budget['Short by']], ['when play refills its allowance', '1,250 gold']);
  const law = { strikes: 2, strikesForTimed: 3, timedHolds: 1, forgottenAt: NOW_SECONDS + DAY };
  const found = [{ code: 'affixes', piece: 'Dagger', count: 2 }];
  const byLaw = Object.fromEntries(holdFacts({ hold: holdOf({ found }), law, copies: 3 }, NOW_SECONDS, LOCALE));
  assert.deepEqual([byLaw.Found, byLaw['Law strikes'], byLaw['Timed holds'], byLaw['Copies found']],
    ['Dagger (affixes) x2', `2 of 3, forgotten ${whenWords(NOW_SECONDS + DAY, LOCALE)}`, '1', '3']);
  const past = holdFacts({ hold: null, law: { ...law, forgottenAt: NOW_SECONDS - 1 }, copies: 0 }, NOW_SECONDS, LOCALE);
  assert.deepEqual(past[1], ['Law strikes', '2 of 3, forgotten at its next save']);
});

test("a law hold ends at a clean save: the first one after its timed hold, while that runs", () => {
  assert.equal(holdEndWords(holdOf(), NOW_SECONDS, LOCALE), 'at its next clean save');
  assert.equal(holdEndWords(holdOf({ until: NOW_SECONDS - 1 }), NOW_SECONDS, LOCALE), 'at its next clean save');
  assert.equal(holdEndWords(holdOf({ until: NOW_SECONDS + DAY }), NOW_SECONDS, LOCALE), `at its first clean save after ${whenWords(NOW_SECONDS + DAY, LOCALE)}`);
});

test("what was found: every finding on the character in words, a piece by its name, and a long list cut and counted", () => {
  const broken = { level: 5, goldPieces: -1, bankAccounts: [{ accountGold: -1 }], stats: { strength: -1 }, skills: [-1], startingLevelUpSkillSum: -1, currentLevelUpSkillSum: -1 };
  const codes = [...new Set([...characterFindings(broken, { level: 4 }), ...characterFindings({ level: 0 }, null), { code: 'save' }].map((finding) => finding.code))];
  assert.ok(codes.includes('gold') && codes.includes('level') && codes.includes('level-claim'), codes.join());
  for (const code of codes) assert.notEqual(foundWords([{ code, piece: null, count: 1 }]), code, `${code} has words`);
  assert.equal(foundWords([{ code: 'made-up', piece: null, count: 1 }]), 'made-up', 'an unknown code as the service wrote it');
  const many = Array.from({ length: FOUND_SHOWN + 2 }, (_, index) => ({ code: 'stack', piece: `Piece ${index}`, count: 1 }));
  assert.match(foundWords(many), /Piece 4 \(stack\), 2 more$/);
  assert.equal(foundWords(null), '');
});

test("the history's lines: what happened, when, who and why", () => {
  const when = whenWords(NOW_SECONDS, LOCALE);
  assert.deepEqual(holdHistoryLine({ at: NOW_SECONDS, act: 'clear', by: 'Chief', note: 'a bug of ours', was: 'law' }, LOCALE), { title: 'Hold lifted', facts: `${when} · by Chief · a bug of ours` });
  assert.deepEqual(holdHistoryLine({ at: NOW_SECONDS, act: 'law', found: [{ code: 'gold', piece: null, count: 1 }] }, LOCALE), { title: 'The server found something', facts: `${when} · the gold in its purse` });
  assert.deepEqual(holdHistoryLine({ at: NOW_SECONDS, act: 'budget', over: 2500 }, LOCALE), { title: 'Gained past its allowance', facts: `${when} · 2,500 gold past` });
  assert.equal(holdHistoryLine({ at: NOW_SECONDS, act: 'budget', over: null }, LOCALE).facts, when);
});

test('the made-up answer draws a held character and a free one', () => {
  const answerOf = (id) => actionsMockAnswer('/v1/staff/character/holds', { id }, NOW_SECONDS * 1000).data;
  const held = answerOf('r00000000000000000001');
  assert.equal(held.hold.why, 'law');
  assert.ok(holdFacts(held, NOW_SECONDS).length > 5 && held.history.every((line) => holdHistoryLine(line).facts));
  assert.equal(answerOf('r00000000000000000002').hold, null);
});
