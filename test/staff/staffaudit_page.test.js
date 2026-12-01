// The staff page's Audit log tab: its view models (staff/app/auditModel.js), its made-up answers
// (staff/app/reportsMock.js), and that the route it reads is the service's (server-account/src/staff.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  AUDIT_PAGE, DETAIL_WORDS_MAX, FILTER_MAX, actWords, roleWords, outcomeOf, detailWords, auditRowView, auditQuery, nextBefore,
  auditRefusalWords,
} from '../../staff/app/auditModel.js';
import { reportsMockData } from '../../staff/app/reportsMock.js';
import { refusalWords } from '../../staff/app/actionsModel.js';

const NOW_SECONDS = 1_800_000_000;

test('an act is said plainly where the page knows it, a read as a read, and the rest as written', () => {
  assert.equal(actWords('ban'), 'Ban');
  assert.equal(actWords('board-remove'), 'Removed a board note');
  assert.equal(actWords('chat-line'), 'Direct chat line');
  assert.equal(actWords('cases-read'), 'Read cases');
  assert.equal(actWords('contested-piece-read'), 'Read contested piece');
  assert.equal(actWords('some-new-act'), 'some-new-act');
  assert.equal(actWords(undefined), '?');
});

test('a role and an outcome have words, an outcome the page does not know reads as done', () => {
  assert.equal(roleWords('admin'), 'Admin');
  assert.equal(roleWords('moderator'), 'Moderator');
  assert.equal(outcomeOf('denied'), 'denied');
  assert.equal(outcomeOf('failed'), 'failed');
  assert.equal(outcomeOf('ok'), 'ok');
  assert.equal(outcomeOf(undefined), 'ok');
});

test("a row's detail is one short line, the telling keys first, and its whole JSON for the hover", () => {
  const { line, whole } = detailWords({ extra: 'x', reason: 'spam', name: 'Sela', minutes: 60, nested: { deep: 1 }, list: [1, 2] });
  assert.equal(line, 'name=Sela minutes=60 reason=spam extra=x list=2 items', 'an object inside is left to the hover');
  assert.deepEqual(JSON.parse(whole).nested, { deep: 1 });
  const long = detailWords({ note: 'a'.repeat(400) });
  assert.equal(long.line.length, DETAIL_WORDS_MAX);
  assert.ok(long.line.endsWith('...'));
  assert.deepEqual(detailWords(null), { line: '', whole: '' });
  assert.deepEqual(detailWords([1]), { line: '', whole: '' });
});

test('a row names who acted, what, to whom and how it ended', () => {
  const view = auditRowView({ id: 7, at: NOW_SECONDS, actor: 's1', actorName: 'Mock Admin', role: 'admin', act: 'mute', target: 'a1', detail: { name: 'Sela', minutes: 60 }, outcome: 'ok' });
  assert.equal(view.who, 'Mock Admin');
  assert.equal(view.role, 'Admin');
  assert.equal(view.act, 'Mute');
  assert.equal(view.rawAct, 'mute');
  assert.equal(view.target, 'Sela', "the detail's name before the id");
  assert.equal(view.targetId, 'a1');
  assert.equal(view.outcomeWords, 'done');
  assert.equal(auditRowView({ act: 'refused', target: 'a2', outcome: 'denied' }).target, 'a2', 'with no name, the id');
  assert.equal(auditRowView({ act: 'cases-read', target: null }).target, '');
});

test('a search sends only the filters given, trimmed and cut to what the service reads, and a page size', () => {
  assert.deepEqual(auditQuery({ act: ' ban ', target: '', actor: undefined }), { limit: AUDIT_PAGE, act: 'ban' });
  assert.deepEqual(auditQuery({}, 120), { limit: AUDIT_PAGE, before: 120 });
  assert.deepEqual(auditQuery({}, 0), { limit: AUDIT_PAGE });
  assert.equal(auditQuery({ target: 'x'.repeat(100) }).target.length, FILTER_MAX);
});

test('More reads before the last row, only after a full page', () => {
  const full = Array.from({ length: AUDIT_PAGE }, (_, index) => ({ id: 1000 - index }));
  assert.equal(nextBefore(full, AUDIT_PAGE), 1000 - AUDIT_PAGE + 1);
  assert.equal(nextBefore(full.slice(1), AUDIT_PAGE), null);
  assert.equal(nextBefore([], AUDIT_PAGE), null);
});

test("the audit route's refusals have words, and the rest fall back", () => {
  assert.notEqual(auditRefusalWords('staff-owner'), refusalWords('staff-owner'));
  assert.equal(auditRefusalWords('discord-wait'), 'Discord did not answer. Try again in a minute.', "the Discord check's words are the page's own");
  assert.equal(auditRefusalWords('rate'), refusalWords('rate'));
});

test('the tab reads the service\'s audit route', () => {
  const tab = readFileSync(new URL('../../staff/app/auditTab.js', import.meta.url), 'utf8');
  const service = readFileSync(new URL('../../server-account/src/service.js', import.meta.url), 'utf8');
  assert.match(tab, /'\/v1\/staff\/audit'/);
  assert.match(service, /'\/v1\/staff\/audit'/, "the service's route list holds it");
});

test('the made-up rows are newest first, page by `before` and filter as the service does', () => {
  const rows = reportsMockData('/v1/staff/audit', {}, NOW_SECONDS).rows;
  assert.ok(rows.length >= 3);
  assert.deepEqual(rows.map((row) => row.id), [...rows.map((row) => row.id)].sort((a, b) => b - a));
  assert.ok(reportsMockData('/v1/staff/audit', { before: rows[1].id }, NOW_SECONDS).rows.every((row) => row.id < rows[1].id));
  assert.ok(reportsMockData('/v1/staff/audit', { act: 'mute' }, NOW_SECONDS).rows.every((row) => row.act === 'mute'));
  assert.ok(rows.some((row) => row.outcome === 'denied') && rows.some((row) => row.outcome === 'failed'), 'every outcome is drawn');
});
