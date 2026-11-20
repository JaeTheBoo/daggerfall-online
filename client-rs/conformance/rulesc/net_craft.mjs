// A craft's pieces (net/realm/craftBook.js) against crates/dfo-rulesc/src/net/realm/craft_book.rs:
// fixtures/rulesc/net_craft.json. Each seed makes a character, crafts on a copy, reads the answer with craftMoved,
// then lays it (and broken answers) on the first.
import * as CB from '../../../src/net/realm/craftBook.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [CB.CRAFT_PIECES_MOST, CB.CRAFT_COUNT_MOST, CB.CRAFT_LISTS]);
const clone = (v) => JSON.parse(JSON.stringify(v));
const uid = (n) => n.toString(16).padStart(16, '0');
for (let seed = 1; seed <= 70; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  let next = 100;
  const single = () => ({ group: pick([2, 3, 4]), templateIndex: pick([131, 132]), uid: uid(next++), condition: Math.floor(rnd() * 100), ...(rnd() < 0.2 ? { equipSlot: pick([0, 3, null]) } : {}) });
  const stack = () => ({ group: pick([2, 3]), templateIndex: pick([0, 1, 2]), stackCount: 1 + Math.floor(rnd() * 9), ...(rnd() < 0.2 ? { locked: true } : {}), ...(rnd() < 0.15 ? { equipSlot: 5 } : {}), ...(rnd() < 0.1 ? { questItem: true } : {}) });
  const target = {
    items: Array.from({ length: 2 + Math.floor(rnd() * 5) }, () => (rnd() < 0.5 ? single() : stack())),
    ...(rnd() < 0.5 ? { wagonItems: Array.from({ length: Math.floor(rnd() * 3) }, () => (rnd() < 0.5 ? single() : stack())) } : {}),
    ...(rnd() < 0.2 ? { bagItems: [stack()] } : {}),
  };
  const before = CB.craftRead(target);
  const after = clone(target);
  // the craft: a piece spent, one changed, one or two made, stacks spent or made
  if (rnd() < 0.5) {
    const i = after.items.findIndex((x) => x.uid);
    if (i >= 0) after.items.splice(i, 1);
  }
  for (const x of after.items) if (x.uid && rnd() < 0.3) x.condition = 100;
  for (let k = Math.floor(rnd() * 3); k > 0; k--) after.items.push({ ...single(), uid: undefined });
  for (const x of after.items) if (x.stackCount && rnd() < 0.4) x.stackCount = Math.max(1, x.stackCount - 1 - Math.floor(rnd() * 3));
  if (rnd() < 0.4) after.items.push(stack());
  const pc = CB.craftMoved(before, JSON.parse(JSON.stringify(after)));
  for (const strict of [false, true]) {
    const t = clone(target);
    let n = 0;
    const mint = seed % 3 === 0 ? null : () => uid(9000 + n++);
    add('craftLaid', [clone(target), pc, seed % 3 === 0 ? null : 9000, strict], { laid: CB.craftLaid(t, pc, { mint, strict }), target: t });
  }
  if (pc && seed % 7 === 0) for (const m of mutants(pc, undefined, 2).filter((_, i) => i % 3 === 0)) add('craftAnswerOk', [m], CB.craftAnswerOk(m));
  // an answer that spends more than the target holds, and one that spends a piece it does not hold
  const over = { s: [[pick(Object.keys(Object.fromEntries((pc?.s ?? []).map((e) => [e[0], 1])))) ?? 'abc', -50, 'i']] };
  for (const bad of [over, { x: [uid(1)] }, { b: [{ group: 2, templateIndex: 131, uid: uid(2) }] }]) {
    const t = clone(target);
    add('craftLaid', [clone(target), bad, null, true], { laid: CB.craftLaid(t, bad, { strict: true }), target: t });
    const t2 = clone(target);
    add('craftLaid', [clone(target), bad, null, false], { laid: CB.craftLaid(t2, bad, {}), target: t2 });
  }
}
for (const pc of [null, {}, { y: [] }, { x: [] }, { x: ['a'] }, { s: [['abc', 0, 'i']] }, { s: [['abc', -1, 'z']] }, { s: [['ABC', -1, 'i']] }, { s: [['abc', -1, 'i', {}]] }, { n: [{ group: 2, templateIndex: 0 }] }, { n: Array.from({ length: 33 }, () => ({ group: 2, templateIndex: 131 })) }])
  add('craftAnswerOk', [pc], CB.craftAnswerOk(pc));
console.log(`net_craft: ${write('net_craft.json')} cases`);
