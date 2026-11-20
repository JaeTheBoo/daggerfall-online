// quest/questPatches.js against crates/dfo-rulesc/src/systems/quest/patches.rs: fixtures/rulesc/a_quest_patches.json.
// The texts are made up around each patch's own words (no quest file read).
import * as P from '../../../src/systems/quest/questPatches.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
add('consts', [], [P.SHAM_TRAIL_MESSAGE, P.SHAM_TRAIL_STEP, P.ENTRY_WIDTH]);
const texts = [
  '', 'one', 'a b  c\td\ne', 'x'.repeat(40) + ' tail', 'word '.repeat(30), '  lead and trail  ', 'é😀 ' .repeat(12),
  'No daedra came out of _child_ when I brought the _item_. _child_ just thanked me and ran off with it.',
  'thirty-four-characters-exactly-xx thirty-four-characters-exactly-yy z', 'nbsp split em',
];
for (const s of texts) for (const w of [34, 10, 1]) add('entryLines', [s, w], P.entryLines(s, w));

const run = (name, text) => { try { return { ok: P.applyQuestPatches(name, text) }; } catch (e) { return { err: e.message }; } };
for (const [name, f] of Object.entries(P.QUEST_PATCHES)) {
  const patches = f();
  const whole = 'head\r\n' + patches.map((p) => `before ${p.old} after`).join('\n') + '\rend';
  add('apply', [name, whole], run(name, whole));
  add('apply', [name, 'nothing here'], run(name, 'nothing here'));
  if (patches.length) add('apply', [name, whole + patches[0].old], run(name, whole + patches[0].old));
}
add('apply', ['OTHER', 'any\r\ntext'], run('OTHER', 'any\r\ntext'));
console.log(`a_quest_patches: ${write('a_quest_patches.json')} cases`);
