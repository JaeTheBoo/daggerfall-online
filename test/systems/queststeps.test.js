// A quest's steps as the judge reads them off its script (systems/quest/questSteps.js): what the server must hold
// before each reward is paid. The giant's quest asks the giant slain and the questor in sight; a quest that asks a
// foe hurt, a clock or a `not` asks no more of it than the server can see.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { questMinted } from '../../game-server/src/questRolls.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { questSteps, questEndingSteps } from '../../src/systems/quest/questSteps.js';

const minted = (/** @type {string} */ s) => asOnlinePage(() => questMinted({ s, sd: '0123456789abcdef', n: 0, lv: 5, f: 0, rp: 1000 }));

test('quest steps: the giant\'s gold asks the giant slain and the questor, its piece the giant slain', () => {
  assert.deepEqual(minted('M0B00Y16')?.steps, { _gold_: [['k16', 'q']], _magic_: [['k16']] });
});

test('quest steps: a tiger only hurt is no kill, so the gold asks the house it is told at and no more', () => {
  assert.deepEqual(minted('M0B00Y17')?.steps?._gold_, [['b']]);
});

test('quest steps: `and`, `or`, `not`, a task set by another, a piece carried by a foe or laid at a place', () => {
  const lines = [
    'QBN:',
    'Item _gold_ gold',
    'Item _ring_ ring',
    'Item _note_ letter',
    'Person _questgiver_ group Questor',
    'Person _priest_ group Temple remote',
    'Place _cave_ remote dungeon',
    'Clock _qtime_ 00:00 0 flag 17 range 0 2',
    'Foe _rat_ is Rat',
    '	place item _note_ at _cave_',
    '	give item _ring_ to _rat_',
    '_slain_ task:',
    '	killed 1 _rat_',
    '_told_ task:',
    '	clicked npc _priest_',
    '_back_ task:',
    '	clicked npc _questgiver_',
    '_either_ task:',
    '	when _slain_ or _told_',
    '_paid_ task:',
    '	when _back_ and _either_ and not _qtime_',
    '	give pc _gold_',
  ];
  const steps = questSteps(lines, { foes: { _rat_: 0 }, places: { _cave_: 'd' }, questor: '_questgiver_', rewards: ['_gold_', '_ring_', '_note_'] });
  assert.deepEqual(steps, { _gold_: [['k0', 'q'], ['b', 'q']], _ring_: [['k0']], _note_: [['d']] });
  // a reward no task gives asks nothing, and a script with no tasks is none to read
  assert.deepEqual(questSteps(['QBN:', 'Item _gold_ gold'], { foes: {}, places: {}, questor: null, rewards: ['_gold_'] }), { _gold_: [[]] });
  assert.equal(questSteps(['Item _gold_ gold'], { foes: {}, places: {}, questor: null, rewards: ['_gold_'] }), null);
});

test('quest steps: an ending asks the script\'s pay, the fallback the pay alone, a choice no more than the pay', () => {
  const lines = [
    'QBN:',
    'Item _gold_ gold',
    'Person _questgiver_ group Questor',
    'Foe _rat_ is Rat',
    '_slain_ task:',
    '	killed 1 _rat_',
    '_back_ task:',
    '	clicked npc _questgiver_',
    '_paid_ task:',
    '	when _back_ and _slain_',
    '	give pc _gold_',
  ];
  const facts = { foes: { _rat_: 0 }, places: {}, questor: '_questgiver_' };
  assert.deepEqual(questEndingSteps(lines, facts, { id: 'done' }, true), [['k0', 'q']]);
  assert.deepEqual(questEndingSteps(lines, facts, { id: 'spared', on: { choice: 'spare' } }, false), [['k0', 'q']]);
  // a script that pays nothing a server sees: its plain ending has no seen step, so no way, never an empty one
  const unpaid = lines.slice(0, -1);
  assert.deepEqual(questEndingSteps(unpaid, facts, { id: 'done' }, true), []);
  assert.deepEqual(questEndingSteps(unpaid, facts, { id: 'slain', on: { foeDead: '_rat_' } }, false), [['k0']]);
});
