// The King's Gambit panel's rules (crates/dfo-scenerules ui/top/gambit_table_hud): cards, tier steps, the grid's
// order, a piece's range, the stake picks, the information box and the board's keys.
import { unitCardId, tierStep, gridOrder, rangeCells, stakePicks, infoBox, gambitBoardKey, boardCursorStep } from '../../../src/ui/gambitTableHud.js';
import { newGambit, KG_ROSTER } from '../../../src/net/kingsGambit.js';
import { GAMBIT_TIERS } from '../../../src/systems/gambit/gambitPatrons.js';
import { unitName, stakePurse } from '../../../src/ui/gambitTableWords.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const id of [...KG_ROSTER.map((u) => u.id).slice(0, 6), 145, 143, 9999]) c.add('unitCardId', [id], unitCardId(id));
for (const k of ['amateur', 'seasoned', 'veteran', 'grandmaster', 'x', '']) c.add('tierStep', [k], tierStep(k));
c.add('gridOrder', [Object.fromEntries(KG_ROSTER.map((u) => [u.id, unitName(u.id)]))], gridOrder().map((u) => u.id));
for (const [ti, night, purse, chosen] of [[0, 1000, 1000, 1], [1, 120, 1000, 2], [2, 5000, 300, 1], [3, 0, 0, null], [1, 250, 250, 5], [3, 99999, 99999, 5], [0, 20, 100, 2]]) {
  const tier = GAMBIT_TIERS[ti];
  const r = { tier, nightLeft: night, name: 'Ulric' };
  c.add('stakePicks', [ti, night, purse, chosen], stakePicks(r, purse, chosen).map((p) => ({ m: p.m, gold: p.gold, chosen: p.chosen, enabled: p.enabled, why: p.why === null ? null : p.why === stakePurse(purse, p.gold) ? 'purse' : 'night' })));
}
const ids = KG_ROSTER.map((u) => u.id);
for (const seed of [1, 42, 977]) {
  let s = seed >>> 0;
  const rand32 = () => (s = (Math.imul(s, 1664525) + 1013904223) >>> 0);
  const armies = [ids.filter((_, i) => i % 5 === 0).slice(0, 6), ids.filter((_, i) => i % 4 === 1).slice(0, 6)];
  const st = newGambit({ armies, rand32 });
  if (!st) throw new Error('no game');
  // move a few pieces next to foes so the box names foes in reach
  st.pieces[1].col = st.pieces[st.pieces.length - 1].col;
  st.pieces[1].row = st.pieces[st.pieces.length - 1].row - 1;
  if (st.hazards[0]) {
    st.pieces[2].col = st.hazards[0].col;
    st.pieces[2].row = st.hazards[0].row;
  }
  st.round = seed % 5;
  const plain = JSON.parse(JSON.stringify(st));
  for (const p of st.pieces) c.add('rangeCells', [plain, p.id], rangeCells(st, p));
  const crowns = ['wayrest', 'sentinel'];
  const box = (b) => b && (b.kind === 'piece' ? { kind: 'piece', id: b.id, card: b.card, crown: b.crown } : { kind: 'cell', col: b.col, row: b.row });
  for (const p of st.pieces) c.add('infoPiece', [plain, p.id, crowns], box(infoBox(st, { piece: p.id }, crowns, 'Ulric')));
  c.add('infoPiece', [plain, 9999, crowns], box(infoBox(st, { piece: 9999 }, crowns, 'Ulric')));
  for (const cell of [[0, 0], [7, 6], [-1, 3], [15, 0], [st.pieces[0].col, st.pieces[0].row], ...(st.hazards[1] ? [[st.hazards[1].col, st.hazards[1].row]] : [])])
    c.add('infoCell', [plain, cell, crowns], box(infoBox(st, { cell }, crowns, 'Ulric')));
}
for (const k of ['ArrowLeft', 'JoystickAxis7Button0', 'JoystickAxis6Button0', 'Enter', 'Space', 'JoystickButton1', 'Escape', 'KeyW', 'toString', '']) c.add('boardKey', [k], gambitBoardKey(k));
for (const [at, k] of [[[0, 0], 'ArrowLeft'], [[0, 0], 'ArrowUp'], [[14, 12], 'ArrowRight'], [[14, 12], 'ArrowDown'], [[5, 5], 'ArrowUp'], [[5, 5], 'press']]) c.add('cursorStep', [at, k], boardCursorStep(at, k));
console.log(`scenerules ui_gambit: ${c.write('ui_gambit.json')} cases`);
