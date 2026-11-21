// The realm's page laws, fourth part (practicePace's page half, pieceBookShape, realmSaveCodec's plain part) against
// crates/dfo-rulesc/src/net/realm: fixtures/rulesc/net_realm_d.json.
import * as PP from '../../../src/net/realm/practicePace.js';
import * as PB from '../../../src/net/realm/pieceBookShape.js';
import * as RC from '../../../src/net/realm/realmSaveCodec.js';
import { gzipSync } from 'node:zlib';
import { rulescCases } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], { paced: [PP.PACED, PP.SERVED_COUNTS, PP.FREE_COUNTS],
  piece: [PB.ARRIVALS_MAX, PB.ACCEPTED_MAX, PB.AWAY_MAX, PB.STACK_ROOMS_MAX, PB.OFFERED_MAX, PB.BOUGHT_MAX, PB.WORN_MAX, PB.WEAR_MOST, PB.UNPROVED_MAX, PB.MENDS_PAID_MAX, PB.SERVED_KEPT_MAX, PB.PIECE_MARKS_MAX],
  codec: RC.REALM_TEXT_MAX_BYTES });

const practice = { seen: { 3: 4, 16: 2, 18: 0, 5: 7, x: 1, '021': 3 }, pt: 9000, r: 8000, b: 250, j: 7000, s: 6000, sv: 2.5, sa: 5000, sw: -3 };
for (const p of mutants(practice, undefined, 2)) {
  add('practiceOf', [p], PP.practiceOf(p));
  add('practiceCounts', [p?.seen], PP.practiceCounts(p?.seen));
}
add('practiceOf', [{ ...practice, pt: undefined }], PP.practiceOf({ ...practice, pt: undefined }));

const u = (n) => n.toString(16).padStart(16, '0');
const book = {
  ar: [[u(1), 'a'], [u(2), 'x'.repeat(17)], ['XYZ', 'a']],
  up: [[u(3), '']],
  aw: [[u(4), 'b']],
  of: [[u(5), 'c']],
  gv: [u(6), 'nope', u(7)],
  un: [u(8), u(8), u(9)],
  sk: { abc: 2, ABC: 3, 7: 1, zz: 0 },
  ot: { q1: 5 },
  bt: [[u(1), 0], [u(2), -1]],
  bk: { r1: [3, 4], r2: [0, 1], R3: [1, 1] },
  wr: [[u(1), 5, 2], [u(2), 1e8, 1], [u(1), 6, 3]],
  rp: [[u(3), 2.5]],
  sr: [['g', { a: 1 }, 2], ['s:abc.12', {}, 1], ['s:abc.123', {}, 1], ['h', [], 1]],
  pm: [['h', '', 'mark', 0, -1], ['g', u(1), 'm', 1, 7], ['g', 'bad', 'm', 1, 7], ['s:a.1', u(2), 'x'.repeat(17), 0, 0]],
};
add('pieceBookOf', [book], PB.pieceBookOf(book));
for (const k of Object.keys(book)) for (const b of mutants({ [k]: book[k] }, undefined, 2)) add('pieceBookOf', [b], PB.pieceBookOf(b));
add('pieceBookOf', [{ gv: Array.from({ length: 300 }, (_, i) => u(i)), wr: Array.from({ length: 140 }, (_, i) => [u(i % 135), i, 1]) }], PB.pieceBookOf({ gv: Array.from({ length: 300 }, (_, i) => u(i)), wr: Array.from({ length: 140 }, (_, i) => [u(i % 135), i, 1]) }));
for (const c of [0, -1, 1e7, 1e7 + 1, 2.5, '3', null, Infinity]) add('wearOk', [c], PB.wearOk(c));

const enc = new TextEncoder();
const bytesCases = [
  ['plain', [...enc.encode('{"a":1}')]],
  ['bom', [0xef, 0xbb, 0xbf, ...enc.encode('hi')]],
  ['bad', [0x61, 0xff, 0xc3, 0x28, 0xe2, 0x82]],
  ['gz', [...gzipSync(Buffer.from('hello hello hello'))]],
  ['short', [0x1f, 0x8b, 1]],
  ['empty', []],
];
for (const [name, b] of bytesCases) {
  const bytes = new Uint8Array(b);
  const text = RC.isGzip(bytes) ? 'gzip' : await RC.saveTextOf(bytes, 5);
  add('saveText', [name, b, 5], { gz: RC.isGzip(bytes), size: bytes.byteLength >= 4 ? RC.gzipSizeOf(bytes) : null, text });
  add('saveText', [name, b, 100], { gz: RC.isGzip(bytes), size: bytes.byteLength >= 4 ? RC.gzipSizeOf(bytes) : null, text: RC.isGzip(bytes) ? 'gzip' : await RC.saveTextOf(bytes, 100) });
}
console.log(`net_realm_d: ${write('net_realm_d.json')} cases`);
