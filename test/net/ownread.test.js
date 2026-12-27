// What a character's home keeps of the record its seats read (src/net/realm/ownRead.js): each skill's value and mastery
// and the pack, a moved skill's value before until the seat reads the move, and which of a seat's uses go into the
// owned copy by the value they were weighed at (ownedFields.js applyOwn).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ownReadOf, ownReadMoved, ownReadSeen, ownReadTakes, OWN_READ_SLACK_MS } from '../../src/net/realm/ownRead.js';
import { ownOf, applyOwn } from '../../src/net/realm/ownedFields.js';
import { SKILLS, SKILL_COUNT } from '../../src/systems/skills.js';

const L = SKILLS.LongBlade;
const A = '00000000000000aa';
const ARROW = { group: 'Weapons', templateIndex: 131, material: 0, stackCount: 20 };

/** A save whose Long Blade stands at `long`, mastered with `ma`, and a pack of `arrows`. */
function save({ long = 40, ma = [], arrows = 20 } = {}) {
  const skills = new Array(SKILL_COUNT).fill(30);
  skills[L] = long;
  return { skills, skillUses: new Array(SKILL_COUNT).fill(0), masteredSkills: ma, items: arrows ? [{ ...ARROW, stackCount: arrows }] : [] };
}
const readOf = (s) => ownReadOf(ownOf(s));
const use = (w, m, n = 1) => ({ ci: 'r1', k: 'use', u: { [L]: n }, w: { [L]: w }, n: A, m });

test('own read: a save reads each skill at its value and mastery, and its pack by its pieces, whatever their order', () => {
  const r = readOf(save({ long: 41, ma: [L] }));
  assert.equal(r.val[L], 41);
  assert.deepEqual(r.ma, [L]);
  assert.deepEqual([r.ch, r.rr], [{}, false]);
  const two = { ...save(), items: [{ ...ARROW, stackCount: 5 }, { group: 'Weapons', templateIndex: 113, material: 1 }] };
  const turned = { ...two, items: [...two.items].reverse() };
  assert.equal(readOf(two).pack, readOf(turned).pack, 'a pack sorted otherwise is the same pack');
  assert.notEqual(readOf(two).pack, readOf({ ...two, items: [{ ...ARROW, stackCount: 4 }, two.items[1]] }).pack, 'one round fewer is another');
});

test('own read: a move of a value, a mastery or the pack asks a read, and keeps the value before until the seat reads it', () => {
  const r = readOf(save());
  assert.equal(ownReadMoved(r, readOf(save())), false, 'the same save moves nothing');
  assert.equal(r.rr, false);
  assert.equal(ownReadMoved(r, readOf(save({ arrows: 19 }))), true, 'a round spent moves the pack');
  assert.deepEqual([r.rr, r.ch], [true, {}], 'and asks a read, with no skill moved');
  assert.equal(ownReadSeen(r, 1000), true);
  assert.equal(r.rr, false);
  assert.equal(ownReadSeen(r, 2000), false, 'a read asked of nothing settles nothing');
  ownReadMoved(r, readOf(save({ long: 41, arrows: 19 })));
  ownReadMoved(r, readOf(save({ long: 42, ma: [L], arrows: 19 })));
  assert.deepEqual(r.ch[L], { was: [40, 0], at: null }, 'two moves before the read keep the value the seat still holds');
  assert.equal(r.val[L], 42);
  ownReadSeen(r, 5000);
  assert.deepEqual(r.ch[L], { was: [40, 0], at: 5000 });
  ownReadMoved(r, readOf(save({ long: 43, ma: [L], arrows: 19 })));
  assert.deepEqual(r.ch[L], { was: [42, 1], at: null }, 'a move after the read keeps the value that read gave');
  assert.equal(ownReadSeen(r, 'soon'), false, 'a read with no time settles nothing');
});

test("own read: a seat's use lands at the value its skill held when it was sent, either value while its seat has not read the move", () => {
  const r = readOf(save());
  assert.equal(ownReadTakes(r, L, [40, 0], 10), true);
  assert.equal(ownReadTakes(r, L, [41, 0], 10), false, 'a value the record never held');
  assert.equal(r.rr, true, 'asks its seat to read again');
  ownReadSeen(r, 20);
  assert.equal(ownReadTakes(r, L, [40, 1], 10), false, 'a mastery the record does not hold');
  assert.equal(ownReadTakes(r, L, undefined, 10), true, 'a use that names no weight');
  ownReadSeen(r, 30);
  ownReadMoved(r, readOf(save({ long: 41 })));
  assert.equal(ownReadTakes(r, L, [40, 0], 100_000), true, 'not read yet: the value before');
  assert.equal(ownReadTakes(r, L, [41, 0], 100_000), true, 'not read yet: the value now');
  assert.equal(ownReadTakes(r, L, [39, 0], 100_000), false);
  ownReadSeen(r, 50_000);
  const at = 50_000;
  assert.equal(ownReadTakes(r, L, [40, 0], at - OWN_READ_SLACK_MS - 1), true, 'sent before the read: the value before');
  assert.equal(ownReadTakes(r, L, [41, 0], at - OWN_READ_SLACK_MS - 1), false);
  assert.equal(ownReadTakes(r, L, [40, 0], at + OWN_READ_SLACK_MS), true, 'within the slack of the read: either');
  assert.equal(ownReadTakes(r, L, [41, 0], at - OWN_READ_SLACK_MS), true);
  r.rr = false;
  assert.equal(ownReadTakes(r, L, [40, 0], at + OWN_READ_SLACK_MS + 1), false, 'after it: the value before is a sheet left behind');
  assert.equal(r.rr, true, 'which asks the read again');
  assert.equal(ownReadTakes(r, L, [41, 0], at + OWN_READ_SLACK_MS + 1), true);
  assert.equal(ownReadTakes(r, L, [41, 0], undefined), true, 'a use with no time is weighed at the value now');
  assert.equal(ownReadTakes(r, SKILLS.Dodging, [30, 0], 1), true, 'a skill that never moved, at its value');
  assert.equal(ownReadTakes({ ...readOf(save()), loose: true }, L, [77, 1], 1), true, 'a loose read takes any');
  assert.equal(ownReadTakes(null, L, [77, 1], 1), true, 'and no read weighs nothing');
});

test("own read: applyOwn drops only a use's skills weighed off the record, and with no read adds them all", () => {
  const s = save();
  const own = ownOf(s);
  const r = readOf(s);
  const both = { ci: 'r1', k: 'use', u: { [L]: 2, [SKILLS.Dodging]: 3 }, w: { [L]: [41, 0], [SKILLS.Dodging]: [30, 0] }, n: A, m: 5 };
  applyOwn(own, both, 10, r);
  assert.deepEqual([own.skills.uses[L], own.skills.uses[SKILLS.Dodging]], [0, 3], 'Long Blade weighed at 41 is dropped');
  applyOwn(own, use([40, 0], 6, 4), 10, r);
  assert.equal(own.skills.uses[L], 4);
  applyOwn(own, both, 10);
  assert.equal(own.skills.uses[L], 6, 'no read: every use goes in');
  applyOwn(own, { ci: 'r1', k: 'use', u: { [L]: 1 }, r: 1, m: 5, c: [[L, 3]] }, 10, r);
  assert.equal(own.skills.uses[L], 7, "the relay's credits name no weight and go in");
});

test('own read: a spell bought or made and a level, health or attribute gained ask a read; the same book and level in another order do not', () => {
  const book = (spells) => ({ ...save(), spells, level: 5, maxHealth: 60, stats: { strength: 50 } });
  const r = readOf(book([82, 3]));
  assert.equal(ownReadMoved(r, readOf(book([3, 82]))), false, 'the same book sorted otherwise');
  assert.equal(ownReadMoved(r, readOf(book([3, 82, 14]))), true, 'a spell bought');
  assert.deepEqual([r.rr, r.ch], [true, {}], 'asks a read, with no skill moved');
  ownReadSeen(r, 1000);
  assert.equal(ownReadMoved(r, readOf(book([3, 82, 14]))), false, 'the book read since moves nothing');
  assert.equal(ownReadMoved(r, readOf(book([3, 82, 14, { name: 'Made', effects: [] }]))), true, 'a spell made');
  ownReadSeen(r, 2000);
  const now = book([3, 82, 14, { name: 'Made', effects: [] }]);
  assert.equal(ownReadMoved(r, readOf({ ...now, level: 6 })), true, 'a level gained');
  ownReadSeen(r, 3000);
  assert.equal(ownReadMoved(r, readOf({ ...now, level: 6, stats: { strength: 51 } })), true, 'an attribute gained');
});

test('own read: a star taken or given back asks a read under the same save; the same sky does not', () => {
  const under = (firm) => ownReadOf(ownOf(save()), firm);
  const read = under(null);
  assert.equal(ownReadMoved(read, under(null)), false, 'no sky before and none now');
  assert.equal(ownReadMoved(read, under('a:b')), true, 'a star taken');
  assert.deepEqual([read.rr, read.ch], [true, {}], 'asks a read, with no skill moved');
  ownReadSeen(read, 1000);
  assert.equal(ownReadMoved(read, under('a:b')), false, 'the sky read since moves nothing');
  assert.equal(read.rr, false);
  assert.equal(ownReadMoved(read, under('a:c')), true, 'another star in its place');
  ownReadSeen(read, 2000);
  assert.equal(ownReadMoved(read, readOf(save())), true, 'every star given back');
  assert.equal(read.rr, true);
});
