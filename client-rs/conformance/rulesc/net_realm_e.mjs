// The realm's page laws, fifth part (leapLaw, ownSeats, proofBook, boardLaw page halves) against
// crates/dfo-rulesc/src/net: fixtures/rulesc/net_realm_e.json. Leap pixels include ones past the Bay.
import * as LL from '../../../src/net/realm/leapLaw.js';
import * as OS from '../../../src/net/realm/ownSeats.js';
import * as PB from '../../../src/net/realm/proofBook.js';
import * as BL from '../../../src/net/boardLaw.js';
import { rulescCases } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], { seats: [OS.SEAT_EVENT_KINDS, OS.SKILL_WEIGHED_MAX], proof: [PB.PROOF_CHARS_MAX, PB.PROOF_SPENT_MAX, PB.PROOF_BOOK_CHARS_MAX, PB.PROOF_KINDS_MAX], board: [BL.NOTES_LIVE_MAX, BL.BOARD_CACHE_MS, BL.GUILD_NOTES_LIVE_MAX] });

// leap pixels: the Bay's, past it (Cyrodiil, Black Marsh), and out of the world
const px = [[100, 200], [0, 0], [-1500, 2000], [2999, -2999], [5000, 3], [1.5, 2], ['3', 4], [3], [1, 2, 3], null];
for (const p of px) add('leapPixelOk', [p], LL.leapPixelOk(p));
for (const b of mutants({ s: [-1500, 2000], a: [100, 200], k: 1, j: [3000, -40, 5], p: [10, 10, 0], d: [7, 8, 9e15] }, undefined, 2)) add('leapBookOf', [b], LL.leapBookOf(b));

// seats
const n16 = '0123456789abcdef';
for (const n of [n16, n16.toUpperCase(), n16.slice(1), `${n16}0`, 5, null]) add('seatNonceOk', [n], OS.seatNonceOk(n));
const uses = [
  { n: n16, m: 5, sw: 3, u: { 28: 2 }, w: { 28: [50, 1] } },
  { r: 1, m: 5, c: [[28, 10], [-1, 3]], x: [[19, 4]], u: {} },
  { r: 1, m: 5, c: [[34, 10]] },
  { r: 1, c: [[28, 10]] },
  { r: 1, m: 5, x: [[28, 4]] },
  { n: n16, r: 1 },
  { m: 5 },
  { n: n16, sw: 0 },
  { n: n16, w: { 28: [201, 0] }, u: { 28: 1 } },
  { n: n16, w: { 29: [20, 0] }, u: { 28: 1 } },
];
for (const len of [64, 65]) add('useMarksValid', [{ r: 1, m: 5, c: Array.from({ length: len }, () => [28, 1]) }], OS.useMarksValid({ r: 1, m: 5, c: Array.from({ length: len }, () => [28, 1]) }));
for (const ev of uses) for (const e of mutants(ev, undefined, 1)) add('useMarksValid', [e], OS.useMarksValid(e));
for (const e of mutants({ k: 'pupil', pl: 5, ml: 0 }, undefined, 1)) add('seatEventValid', [e], OS.seatEventValid(e));
for (const e of mutants({ k: 'join', n: n16 }, undefined, 1)) add('seatEventValid', [e], OS.seatEventValid(e));

// proofs
for (const pf of [undefined, '', 'x', 'x'.repeat(2048), 'x'.repeat(2049), { a: 'x'.repeat(2030) }, { a: 'x'.repeat(2040) }, [1], 5, null, { é: 'é'.repeat(10) }]) add('proofValid', [pf], PB.proofValid(pf));
const proofs = { item: { s: ['abc', 'ABC', 'x'.repeat(12), 'zz9'], b: { k: [1, 2] } }, log: { b: null }, Bad: { s: ['a'] }, 'log-x': { s: ['a'] }, empty: {} };
for (const big of [{ big: { b: 'x'.repeat(4094) } }, { big: { b: 'x'.repeat(4095) } }]) add('proofBookOf', [big], PB.proofBookOf(big));
for (const b of mutants(proofs, undefined, 2)) add('proofBookOf', [b], PB.proofBookOf(b));
add('proofBookOf', [Object.fromEntries(Array.from({ length: 20 }, (_, i) => [`k${'abcdefghijklmnopqrstuvwxyz'[i]}`, { s: ['a'] }]))], PB.proofBookOf(Object.fromEntries(Array.from({ length: 20 }, (_, i) => [`k${'abcdefghijklmnopqrstuvwxyz'[i]}`, { s: ['a'] }]))));

// the board
for (const k of [0, 1, 0xffffffff, 2 ** 32, -1, 1.5, '3', null]) add('boardKeyOk', [k], BL.boardKeyOk(k));
for (const id of ['a'.repeat(16), 'a'.repeat(15), 'A_-9'.repeat(10), 'A_-9'.repeat(10) + 'x', 'a'.repeat(15) + '!']) add('noteIdOk', [id], BL.NOTE_ID_RE.test(id));
const board = { notices: [{ at: 100 }, { at: 200 }, {}, null], notes: [{ at: 150 }, { at: '300' }, { at: 250 }] };
for (const seen of [undefined, null, 0, 150, 199, 250, 300, '160']) add('unseenCount', [board, seen], BL.unseenCount(board, seen));
add('unseenCount', [null, 5], BL.unseenCount(null, 5));
for (const s of ['Hello', 're: hi', '  RE:x', 'Re: ', 'x'.repeat(56), 'x'.repeat(57), 'é'.repeat(56), '', null, undefined, 42, 'Ré:']) add('noteReplySubject', [s], BL.noteReplySubject(s));
console.log(`net_realm_e: ${write('net_realm_e.json')} cases`);
