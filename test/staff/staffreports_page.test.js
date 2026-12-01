// The staff page's Reports tab: its view models (staff/app/reportsModel.js), its made-up answers
// (staff/app/reportsMock.js), and that it asks only the cases routes the service has (server-account/src/staffCases.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  REPORTS_POLL_MS, CASE_LEVELS, reportsRefusalWords, casesHeadWords, caseRowView, claimWords, lostLines, lineTimeWords,
  caseLineViews, aiWords, recordWords, historyLine, muteChoices, muteLengthWords, caseActedWords, levelWords, kindWords,
} from '../../staff/app/reportsModel.js';
import { reportsMockData } from '../../staff/app/reportsMock.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { MUTE_MINUTES, refusalWords } from '../../staff/app/actionsModel.js';
// the service's staff doors first: the cases module is one link of their import ring, entered as the service enters it
import '../../server-account/src/staff.js';
import { CASE_ROUTES } from '../../server-account/src/staffCases.js';
import { LADDER_MIN, ladderMinutes } from '../../src/net/safety/safetyLaw.js';

const NOW_SECONDS = 1_800_000_000;

test('the list heading says how many are high of how many are open, or that none is', () => {
  assert.equal(casesHeadWords({ total: 9, high: 2 }), '2 high of 9 open');
  assert.equal(casesHeadWords({ total: 0, high: 0 }), 'No report is open.');
  assert.equal(casesHeadWords(null), 'No report is open.');
});

test("a case's row names it, ranks it and says who holds it", () => {
  const row = caseRowView({
    id: 'c1', target: 'a1', kind: 'chat', name: 'Copyhand', reports: 3, reasons: ['threat', 'harassment'], level: 'high',
    why: ['3 reporters', '', 'AI check: threat, high'], openedAt: NOW_SECONDS, claim: { mine: true },
  });
  assert.equal(row.title, 'Copyhand');
  assert.equal(row.level, 'high');
  assert.equal(row.levelWords, 'High');
  assert.match(row.facts, /^Chat report · threat, harassment · 3 reporters · opened /);
  assert.equal(row.why, '3 reporters · AI check: threat, high', 'an empty reason is left out');
  assert.equal(row.claim, 'yours');
  assert.equal(caseRowView({ target: 'a2', level: 'odd' }).level, 'low', 'a level the page does not know is drawn low');
  assert.equal(caseRowView({ target: 'a2' }).title, 'a2', 'an account with no name shows its id');
});

test('a claim is said as yours, as held by a name, and as left idle', () => {
  assert.equal(claimWords(null), '');
  assert.equal(claimWords({ mine: true }), 'yours');
  assert.equal(claimWords({ mine: false, name: 'Grimbold' }), 'held by Grimbold');
  assert.equal(claimWords({ mine: false, name: null, idle: true }), 'held by staff, left idle');
});

test('the levels and kinds have words, most urgent first', () => {
  assert.deepEqual(CASE_LEVELS, ['high', 'medium', 'low']);
  assert.equal(levelWords('medium'), 'Medium');
  assert.equal(kindWords('spawn'), 'Spawn check');
  assert.equal(kindWords('chat'), 'Chat report');
});

test('a case another Admin took is told once, a line each', () => {
  assert.deepEqual(lostLines([{ name: 'Talis', by: 'Grimbold' }]), ['Grimbold took the case on Talis.']);
  assert.deepEqual(lostLines(undefined), []);
});

test("a case's lines mark the reported player's own and the one the AI check flagged", () => {
  const lines = caseLineViews({
    target: 'a1',
    ai: { line: { at: 2000, sub: 'a1' } },
    lines: [
      { at: 1000, sub: 'b2', name: 'Grimbold', tab: 'world', text: 'hi' },
      { at: 2000, sub: 'a1', name: 'Copyhand', tab: 'world', text: 'threat' },
      { at: 2000, sub: 'b2', name: 'Grimbold', tab: 'world', text: 'same time, other speaker' },
    ],
  });
  assert.deepEqual(lines.map((line) => [line.own, line.flagged]), [[false, false], [true, true], [false, false]]);
  assert.equal(caseLineViews({ lines: [] }).length, 0);
});

test("a line's time reads the relay's ms and a row's seconds alike", () => {
  assert.equal(lineTimeWords(NOW_SECONDS * 1000, 'en-US'), lineTimeWords(NOW_SECONDS, 'en-US'));
  assert.equal(lineTimeWords(undefined), '');
});

test("the AI check's verdict is said with how sure it was, and whether it only advises", () => {
  assert.equal(aiWords(null), 'The AI check has not read this case.');
  assert.equal(aiWords({ category: 'threat', severity: 3, confidence: 0.92, mode: 'shadow' }), 'AI check: threat, high, 92% sure. It only advises.');
  assert.equal(aiWords({ category: 'spam', severity: 1, mode: 'on' }), 'AI check: spam, low.');
});

test('the strike record says the strikes, the next answer and what stands now', () => {
  assert.equal(recordWords({ strikes: 0, next: 30 }, NOW_SECONDS), '0 strikes · next mute 30 min');
  assert.equal(recordWords({ strikes: 3, next: 'ban' }, NOW_SECONDS), '3 strikes · next is a ban');
  assert.match(recordWords({ strikes: 1, next: 1440, mutedUntil: NOW_SECONDS + 60 }, NOW_SECONDS), /^1 strike · next mute 1 day · muted until /);
  assert.match(historyLine({ kind: 'mute', at: NOW_SECONDS, until: NOW_SECONDS + 60, by: 'Mock', reason: 'spam', voided: true }), / mute until .* by Mock: spam \(voided\)$/);
});

test("Mute offers the usual lengths and picks the ladder's next one, added where the list lacks it", () => {
  for (const strikes of [0, 1, 2]) {
    const next = ladderMinutes(strikes);
    const { minutes, picked } = muteChoices({ next });
    assert.equal(picked, next);
    assert.ok(minutes.includes(next), `the ladder's ${next} minutes are offered`);
    assert.deepEqual([...minutes].sort((a, b) => a - b), minutes, 'shortest first');
    for (const usual of MUTE_MINUTES) assert.ok(minutes.includes(usual));
  }
  assert.ok(!MUTE_MINUTES.includes(LADDER_MIN[0]), "the first strike's mute is one the usual list lacks");
  assert.deepEqual(muteChoices({ next: 'ban' }), { minutes: [...MUTE_MINUTES], picked: 60 }, 'a ban next picks an hour');
  assert.equal(muteLengthWords(30), '30 min');
  assert.equal(muteLengthWords(240), '4 h');
  assert.equal(muteLengthWords(10080), '7 days');
});

test("the cases routes' refusals have words, the Discord check's too, and the rest fall back", () => {
  assert.equal(reportsRefusalWords('discord-again'), 'Discord did not confirm your role. Sign in again.');
  for (const error of ['no-case', 'staff-claimed', 'staff-one-case', 'case-closed', 'case-acted']) {
    assert.notEqual(reportsRefusalWords(error), refusalWords(error), `${error} has words of its own`);
  }
  assert.equal(reportsRefusalWords('rate'), refusalWords('rate'));
  assert.equal(reportsRefusalWords(undefined), refusalWords(undefined));
  assert.equal(caseActedWords('mute', 'Sela'), 'Muted Sela. The case is closed.');
});

test('the tab polls no faster than every 30 seconds', () => {
  assert.ok(REPORTS_POLL_MS >= 30_000);
});

test('the tab asks only the cases routes the service has, and polls as a poll', () => {
  const source = readFileSync(new URL('../../staff/app/reportsTab.js', import.meta.url), 'utf8');
  const asked = [...source.matchAll(/'(\/v1\/staff\/[a-z/-]+)'/g)].map((match) => match[1]);
  assert.ok(asked.length >= 7);
  for (const path of asked) assert.ok(CASE_ROUTES.includes(path), `${path} is a cases route`);
  assert.match(source, /poll: true/);
});

test('the made-up answers have the shapes the tab reads', () => {
  const list = reportsMockData('/v1/staff/cases', {}, NOW_SECONDS);
  assert.equal(list.total, list.cases.length);
  assert.equal(list.high, list.cases.filter((item) => item.level === 'high').length);
  assert.equal(list.lost.length, 1);
  assert.equal(reportsMockData('/v1/staff/cases', { from: 25 }, NOW_SECONDS).lost.length, 0, 'the taken cases are told on the first page alone');
  const opened = reportsMockData('/v1/staff/case', { target: list.cases[0].target }, NOW_SECONDS);
  assert.equal(opened.case.target, list.cases[0].target);
  assert.ok(caseLineViews(opened.case).some((line) => line.flagged), 'the made-up case has a flagged line');
  assert.ok(Number.isSafeInteger(opened.record.next) || opened.record.next === 'ban');
  assert.equal(reportsMockData('/v1/staff/characters', {}, NOW_SECONDS), null, "another tab's route is not this file's");
  const viaPage = actionsMockAnswer('/v1/staff/cases', {}, NOW_SECONDS * 1000);
  assert.equal(viaPage.ok, true);
  assert.equal(viaPage.data.total, list.total, "the page's made-up service answers with this file's cases");
});
