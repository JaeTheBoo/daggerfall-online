// The Hour's scene rules (crates/dfo-scenerules/src/scenes/super_dungeon.rs).
import { sdCopyChoice, sdCopyLine } from '../../../src/scenes/superDungeon/sdCopy.js';
import { sdCastBackSeen } from '../../../src/scenes/superDungeon/sdFx.js';
import { sdHallNamed, sdSnapLine } from '../../../src/scenes/superDungeon/sdHall.js';
import { sdCollapseDue, sdCollapseLine, sdFadeDue } from '../../../src/scenes/superDungeon/sdHost.js';
import { sdWayOut, handSweepOf } from '../../../src/scenes/superDungeon/sdArenaRead.js';
import { SD_COURSE } from '../../../src/world/superDungeon/sdSteps.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const D = 'a'.repeat(16), E = '0123456789abcdef';
const kepts = [null, undefined, { s: 3, a: 'me', o: D }, { s: 3, a: 'me', o: D, p: 'P1' }, { s: 3, a: 'me', o: 'xyz' },
  { s: 4, a: 'me', o: D }, { s: 3, a: 'you', o: D }, { s: 3, a: 'me', o: E, p: null }, { s: '3', a: 'me', o: D }];
for (const k of kepts) for (const leader of [null, 'lead']) for (const party of [null, 'P1'])
  for (const members of [[D], [E], []]) c.add('sdCopyChoice', [3, 'me', leader, k ?? null, members, party], sdCopyChoice(3, 'me', leader, k, members, party));
for (const o of [null, '', 'p0', 'p7', D, 'p99999', 'q1']) for (const n of [-3, 0, 1, 5, 40, 41, 7.9, NaN, 1e10]) c.add('sdCopyLine', [o, n], sdCopyLine(o, n));
const C = SD_COURSE.checkpoints;
for (const wasY of [-40, -28.6, -28.4, 0, NaN]) for (const cp of [...C, { x: 5, y: 0, z: 0 }]) for (const d of [0, 0.3, 0.59, 0.6, -0.59])
  c.add('sdCastBackSeen', [wasY, cp.x + d, cp.y - d, cp.z + d], sdCastBackSeen(wasY, cp.x + d, cp.y - d, cp.z + d));
const names = { p1: 'Ann', p2: 'Bo', p3: '', p4: 'Cy', p5: 'Di', p6: 'Ed', p7: 'Fa' };
const nameOf = (id) => names[id];
const ws = [null, 5, 'x', [1, 2], {}, { id: 'me' }, { id: 'p1', ls: ['p2', 'p3', 'me', 'zz', 7, ''] }, { id: 'zz', ls: [] },
  { id: 'p2', ls: ['p1', 'p2', 'p4', 'p5', 'p6', 'p7', 'me'], by: 'old' }, { ls: 'p1' }];
for (const w of ws) for (const me of [null, 'me']) c.add('sdHallNamed', [w, me], sdHallNamed(w, nameOf, me));
for (const w of [null, {}, { lsn: [] }, { lsn: ['A'] }, { lsn: ['A', 'B', 'C', 'D', 'E'] }, { lsn: ['A', 'B', 'C', 'D', 'E', 'F'] },
  { lsn: ['A', 'B', 'C', 'D', 'E', 'F', 'G', null, 3] }, { lsn: 'AB' }]) c.add('sdSnapLine', [w], sdSnapLine(w));
const lefts = [-1, 0, 1, 9_999, 10_000, 10_001, 29_999, 30_000, 59_000, 60_000, 60_001, 179_000, 200_000, 299_999, 300_000, 300_001, 1e7, NaN, Infinity];
for (const left of lefts) for (const said of [Infinity, 60_000, 30_000, 10_000, 5]) {
  c.add('sdCollapseDue', [left, said], sdCollapseDue(left, said));
  c.add('sdFadeDue', [left, said], sdFadeDue(left, said));
}
for (const left of lefts) for (const hour of [false, true]) for (const first of [false, true]) c.add('sdCollapseLine', [left, hour, first], sdCollapseLine(left, { hour, first }));
// a peril the fixture and the test both know: a disc of radius r about (cx, cz)
const disc = ([cx, cz, r]) => (x, z) => (x - cx) ** 2 + (z - cz) ** 2 < r * r;
for (const d of [[0, 0, 3], [2, -1, 6.3], [10, 10, 30], [0, 0, 0]]) for (const [fx, fz] of [[0, 0], [1.3, -0.7], [20, 3], [24.5, 0], [-5, 5]])
  c.add('sdWayOut', [d, fx, fz], sdWayOut(disc(d), fx, fz));
for (const atk of [{ at: 1000, x: 1, z: 2, yw: 0.5 }, { at: 1000, x: -3, z: 4, yw: -1, sw: -1 }]) for (const S of [{ active: 800, len: 20, width: 3, arc: 2 }, { active: 0, len: 5, width: 1, arc: 1 }])
  for (const t of [0, 1000, 1400, 1800, 5000]) for (const over of [false, true]) c.add('handSweepOf', [atk, S, t, over], { ...handSweepOf(atk, S, t, over) });
console.log(`scenerules scenes_superDungeon: ${c.write('scenes_superDungeon.json')} cases`);
