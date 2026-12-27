// The watch's Combat dashboard (infra/ops/dashboards/combat.json) reads the balance log's `harm` and `death` lines from
// Loki. These tests write both lines with the log itself, and fail when a query asks for a field, a place or a kind of
// line that the log does not write.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { BALANCE_LINE, HARM_PLACES, noteSeatStruck, noteSeatDied, noteVisitEnded } from '../../game-server/src/balanceLog.js';
import { standInRoom, standInFoe, standInSeat } from '../balanceStandIns.mjs';

const dashboardOf = (/** @type {string} */ file) => JSON.parse(readFileSync(new URL(`../../infra/ops/dashboards/${file}`, import.meta.url), 'utf8'));
const dashboard = dashboardOf('combat.json');
/** Every query of the page, with its panel's title. */
const queries = dashboard.panels.flatMap((/** @type {any} */ panel) => (panel.targets ?? []).filter((/** @type {any} */ target) => target.expr).map((/** @type {any} */ target) => ({ title: panel.title, expr: target.expr })));

/** The lines a death and the visit it ended write, by their kind: the text as Loki keeps it, and the fields. */
function writtenLines() {
  const { room, lines } = standInRoom();
  const seat = standInSeat();
  noteSeatStruck(room, seat, standInFoe(), { dmg: 60, raw: 60, counted: 60, attack: 'melee', spell: false, countedBlow: null }, 1000);
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 60 }, 1100);
  noteVisitEnded(room, seat, 2000);
  return new Map(lines.map((text) => [JSON.parse(text.slice(BALANCE_LINE.length)).kind, { text, fields: JSON.parse(text.slice(BALANCE_LINE.length)) }]));
}

test('combat dashboard: every query reads a line the balance log writes, and fields that line has', () => {
  const written = writtenLines();
  const read = new Set();
  for (const { title, expr } of queries) {
    const searches = [...expr.matchAll(/\|= `([^`]*"kind":"(\w+)")`[^[]*?\| json ([^|]*)/g)];
    assert.ok(searches.length > 0, `${title} searches the log`);
    for (const [, start, kind, asked] of searches) {
      const line = written.get(kind);
      assert.ok(line?.text.startsWith(start), `${title}: a ${kind} line starts with ${start}`);
      for (const [, name, path] of asked.matchAll(/(\w+)="(\w+)"/g)) {
        assert.equal(name, path, `${title}: a field keeps its name`);
        assert.ok(path in line.fields, `${title}: a ${kind} line has ${path}`);
        assert.ok(line.fields[path] === null || typeof line.fields[path] !== 'object', `${title}: ${path} is one value`);
      }
      read.add(kind);
    }
  }
  assert.deepEqual([...read].sort(), ['death', 'harm']);
});

test('combat dashboard: the Place menu lists each place a line can name', () => {
  const menu = dashboard.templating.list.find((/** @type {any} */ variable) => variable.name === 'where');
  assert.deepEqual(menu.query.split(',').sort(), Object.values(HARM_PLACES).sort());
  assert.equal(menu.allValue, '.+', 'a line from before the places were named is left out, not shown with no name');
});

test('combat dashboard: no query passes the 500 rows Loki answers with, and a panel that shares reads one that fetches', () => {
  // An enemy by its attack and its rank passes them on a week of live's log.
  const groupings = new Set(queries.flatMap(({ expr }) => [...expr.matchAll(/ by \(([^)]*)\)/g)].map((match) => match[1])));
  assert.deepEqual([...groupings].sort(), ['attack, rank', 'source', 'where']);
  const fetchers = new Set(dashboard.panels.filter((/** @type {any} */ panel) => panel.targets?.some((/** @type {any} */ target) => target.expr)).map((/** @type {any} */ panel) => panel.id));
  const shared = dashboard.panels.flatMap((/** @type {any} */ panel) => (panel.targets ?? []).filter((/** @type {any} */ target) => target.panelId != null).map((/** @type {any} */ target) => target.panelId));
  assert.ok(shared.length > 0);
  assert.deepEqual(shared.filter((/** @type {number} */ id) => !fetchers.has(id)), []);
  const ids = dashboard.panels.map((/** @type {any} */ panel) => panel.id);
  assert.equal(new Set(ids).size, ids.length, 'each panel has its own id');
});

test('combat dashboard: the page has its own address and does not load itself again', () => {
  assert.equal(dashboard.uid, 'dfo-combat');
  for (const file of ['boxes.json', 'database.json']) assert.notEqual(dashboardOf(file).uid, dashboard.uid);
  assert.equal(dashboard.refresh, '', 'each load searches the whole log for the time picked');
});
