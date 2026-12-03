// The homes' measure digest over a relay journal's lines: a key's last line is its state, a group's overflow counts
// apart, the leave lines add up, and a line that only ends in "own" is not read. The lines the home really writes
// are read in test/server/charhome_events.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { ownDigestOf, ownDigestText } from '../../tools/ownDigest.mjs';

const LINES = [
  'own: c1 gold purse: the server holds 100, the page 350',
  'own: c1 items t12:3: the server holds 0, the page 1',
  'own: c1 skills u21: the server holds 40, the page 12',
  'own: c1 skills u21: the server holds 44, the page 12',
  '2026-11-08T10:00:00+0000 workerd[812]: own: c2 gold purse: the server holds 0, the page 20',
  'own: c2 gold purse: agrees again',
  'own: c2 items: 70 more differences',
  'own: c3 items: 3 more differences',
  'own: c3 items +: agrees again',
  'items shown: 4, nobody measured',
  'own: c1 left after 31 events from the game server (loot 2, use 28, kill 1, death 0), 3 differences open',
  'own: c9 a line no pattern knows',
];

test('ownDigest: each key in its last state, the overflow apart, the leaves summed', () => {
  const d = ownDigestOf(LINES);
  assert.equal(d.lines, 10);
  assert.deepEqual(d.unread, ['own: c9 a line no pattern knows']);
  const c1 = d.characters.find((t) => t.id === 'c1');
  assert.deepEqual(
    c1.open.map((x) => `${x.g} ${x.k} ${x.own} ${x.page}`),
    ['gold purse 100 350', 'items t12:3 0 1', 'skills u21 44 12'],
  );
  assert.deepEqual(c1.events, { events: 31, loot: 2, use: 28, kill: 1, death: 0 });
  const c2 = d.characters.find((t) => t.id === 'c2');
  assert.deepEqual(c2.open, []);
  assert.deepEqual(c2.more, { items: 70 });
  assert.deepEqual(d.characters.find((t) => t.id === 'c3').more, {}, 'an overflow that agrees again is gone');
  assert.deepEqual(d.groups.gold, {
    characters: 1,
    open: 1,
    agreed: 1,
    more: 0,
    keys: { purse: { open: 1, above: 1, below: 0, most: 250, agreed: 1 } },
  });
  assert.equal(d.groups.items.characters, 2);
  assert.equal(d.groups.items.more, 70);
  assert.deepEqual(d.groups.skills.keys.u21, { open: 1, above: 0, below: 1, most: 32, agreed: 0 });
  assert.deepEqual(d.leaves, { leaves: 1, events: 31, loot: 2, use: 28, kill: 1, death: 0, open: 3 });
});

test('ownDigest: the page, its caps, and the CLI', () => {
  const text = ownDigestText(ownDigestOf(LINES));
  assert.match(text, /^own: 3 characters, 10 lines, 1 lines no pattern reads$/m);
  assert.match(text, /^gold: 1 characters open, 1 keys open, 1 agreed again$/m);
  assert.match(text, /^ {2}purse: 1 open \(1 the page above the server, 0 below\), the most 250$/m);
  assert.match(text, /^items: 2 characters open, 1 keys open, 0 agreed again, 70 more past the listed$/m);
  assert.match(text, /^level: none$/m);
  assert.match(
    text,
    /^Leaves: 1, after 31 events from the game server \(loot 2, use 28, kill 1, death 0\), 3 differences open$/m,
  );
  assert.match(text, /^ {2}c1: 3 open: gold purse \+250, items t12:3 \+1, skills u21 -32; 1 leaves$/m);
  assert.match(text, /^ {2}c2: 0 open: 70 more; 0 leaves$/m);
  const many = Array.from({ length: 25 }, (_, i) => `own: m${i} items k${i}: the server holds 0, the page 1`);
  const capped = ownDigestText(ownDigestOf(many));
  assert.match(capped, /^ {2}and 17 more keys \(--all lists them\)$/m);
  assert.match(capped, /^ {2}and 5 more characters \(--all lists them\)$/m);
  assert.doesNotMatch(ownDigestText(ownDigestOf(many), { all: true }), /--all lists them/);
  const tool = fileURLToPath(new URL('../../tools/ownDigest.mjs', import.meta.url));
  const run = spawnSync(process.execPath, [tool, '--json'], { input: LINES.join('\n') });
  assert.equal(run.status, 0, String(run.stderr));
  assert.equal(JSON.parse(String(run.stdout)).leaves.events, 31);
});

test("ownDigest: the homes' door - joins and saves by a tab and their refusals from the account service, device copies from the relay", () => {
  const d = ownDigestOf([
    'homes: r1 joined by a tab',
    "Nov 08 10:00:00 vps workerd[9]: homes: r1 joined by a tab, its home's lease taken after 40 s",
    'homes: r2 saved by a tab at 7',
    'own: r3 device copy played: gold, skills',
    'own: r4 device copy set aside: items',
    'own: r5 device copy played: no values',
    'homes: r6 a line no pattern knows',
    'homes: r7 join by a tab refused',
    'Nov 08 10:00:01 vps workerd[9]: homes: r7 save by a tab refused at 3',
    'homes: r8 join by a tab refused',
  ]);
  assert.deepEqual(d.door, {
    joins: 2,
    took: 1,
    saves: 1,
    joinsRefused: 2,
    savesRefused: 1,
    played: 2,
    aside: 1,
    changed: 2,
    groups: { gold: 1, skills: 1, items: 1 },
    characters: 2,
    refusedCharacters: 2,
  });
  assert.deepEqual(d.unread, ['homes: r6 a line no pattern knows']);
  assert.match(
    ownDigestText(d),
    /The door: 2 joins by a tab \(1 took a home's lease\) and 1 saves by a tab, 2 characters; device copies 2 played, 1 set aside, 2 changing values \(gold 1, items 1, skills 1\)/,
  );
  assert.match(ownDigestText(d), /^The door refused: 2 joins and 1 saves by a tab, 2 characters$/m);
});
