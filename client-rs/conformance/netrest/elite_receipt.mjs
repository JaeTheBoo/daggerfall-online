// THE BREACH'S RECEIPT as the client reads it, held to the JS: client-rs/crates/dfo-netrest/tests/elite_receipt.rs
// reads fixtures/netrest/elite_receipt.json. Run: node client-rs/conformance/netrest/elite_receipt.mjs
import { netCases } from './cases.mjs';
import * as R from '../../../src/net/eliteGates/egReceipt.js';
import { egCallBytes } from '../../../src/net/eliteGates/egCallSig.js';

const { add, write } = netCases();
const b64 = (s) => Buffer.from(s, 'utf8').toString('base64url');
const rec = (c, sig = 'sig') => `e1.${b64(typeof c === 'string' ? c : JSON.stringify(c))}.${sig}`;

const base = { b: '0123456789abcdef', s: 'acct_01', z: 'abcdefghij012345', i: 1_700_000_000, e: 1_700_000_000 + 3600 };
const w = { ...base, q: 'w', c: 7, h: 12, t: 3600, n: 2, ew: 5, l: 40, w: 1234 };
const x = { ...base, q: 'x', c: 7, h: 12, t: 3600, n: 2, ew: 5, l: 40, why: 'fall' };
const v = { ...base, q: 'v' };
const claims = [w, x, v, null, [], 'w', 5];
const tweak = {
  n0: 1, k: 1, o: 1, d: 1, x: 1, r: 1, y: 1, q: 'z', b: '0123456789ABCDEF', s: 'ab', z: 'abc', i: 1.5, e: 1_700_000_000,
  c: -1, h: 100_000, t: 7 * 24 * 3600 + 1, n: 9, ew: 1000, l: 0, rh: 1, lk: 'lord', ft: 7, an: 5, co: [3, '0123456789ab'],
  td: 60, sh: 1000, m: [1, 2, 3, 4, 5, 6], nr: 1, fl: 2, lb: 1, vs: [[3, 2], [99, 3]], rl: [1, 19_999], wg: [0, 31, 4], why: 'seal', w: 7,
};
const bad = {
  rh: [0, 2, true], lk: ['Lord', '', 'abcdefghijklmnopq', 5], ft: [8, -1], an: [-1, 2 ** 30], co: [[0, '0123456789ab'], [9, '0123456789ab'], [3, '0123456789aB'], [3, '0123456789a'], [3], '3'],
  td: [-1, 7 * 24 * 3600 + 1], sh: [1001, 0.5], m: [[1, 2, 3, 4, 5], [1, 2, 3, 4, 5, 1_000_000], [1, 2, 3, 4, 5, -0], 'm'], nr: [2, 0], fl: [3], lb: [0],
  vs: [[[100, 1]], [[1, 0]], [[1, 2, 3]], Array.from({ length: 33 }, () => [1, 1]), Array.from({ length: 32 }, (_, i) => [i, 1])],
  rl: [[0], [20_000], Array.from({ length: 65 }, () => 1), Array.from({ length: 64 }, (_, i) => i + 1)], wg: [[0, 1, 2, 3], [32], [-1], 'x'],
  why: ['nope', 5, 'home', 'void', 'forsake'], w: [0, 20_000, 19_999], s: ['ab_c', 'a'.repeat(41), 'a b c d', 'a'.repeat(40)], z: ['abcdefghij01234Z', 'a'.repeat(33), 'a'.repeat(32)],
  e: [1_700_000_000 + 7 * 24 * 3600, 1_700_000_000 + 7 * 24 * 3600 + 1], i: [-0, 2 ** 53],
};
const cases = [];
for (const c of claims) cases.push(c);
for (const c of [w, x, v]) {
  for (const [k, val] of Object.entries(tweak)) cases.push({ ...c, [k]: val });
  for (const [k, vals] of Object.entries(bad)) for (const val of vals) cases.push({ ...c, [k]: val });
  for (const k of Object.keys(c)) {
    const d = { ...c };
    delete d[k];
    cases.push(d);
  }
}
for (const c of cases) {
  add('valid', [c], R.egReceiptValid(c));
  add('read', [rec(c)], R.readEgReceipt(rec(c)));
  add('read', [rec(c, '')], R.readEgReceipt(rec(c, '')));
}
// odd strings
const wj = JSON.stringify(w);
for (const r of ['', 'e1..', 'e1.' + b64(wj), 'e2.' + b64(wj) + '.s', 'e1.' + b64(wj) + '.s.t', 'e1.' + b64(wj) + '=.s', 'e1.' + b64(wj) + 'A.s',
  'e1.' + b64(wj).slice(0, -1) + '.s', 'e1.' + b64(wj) + '+.s', rec('﻿' + wj), rec(wj + ' '), rec(' ' + wj), rec('{"q":'), rec('[]'),
  rec(wj.replace('"w":1234', '"w":1234.0')), rec(wj.replace('"c":7', '"c":7e0')), rec(wj.replace('"l":40', '"l":-0')),
  rec(wj.replace('"l":40', '"l":4e1')), rec(wj.replace('}', ',"w":5}')), rec(wj.replace('}', ',"zz":"é中"}')),
  rec(wj.replace('}', ',"zz":"' + 'x'.repeat(400) + '"}')), rec(wj.replace('}', ',"zz":"' + 'x'.repeat(380) + '"}'), ''),
  'e1.' + b64(wj).replace(/./, 'é') + '.s']) add('read', [r], R.readEgReceipt(r));

// the company's tag
for (const subs of [[], ['a'], ['b', 'a'], ['a', 'b'], ['acct_01', 'acct_02', 'zz'], ['é', 'e', 'Z', '\u{1F600}', '～'], Array.from({ length: 8 }, (_, i) => `s${i * 37}`), ['', ',']]) {
  add('tag', [subs], R.egCompanyTag(subs));
  add('co', [R.egCompanyTag(subs)], R.egCompanyValid(R.egCompanyTag(subs)));
}
for (const m of [[0, 0, 0, 0, 0, 0], [999_999, 1, 2, 3, 4, 5], [1.5, 0, 0, 0, 0, 0], null, [0, 0, 0, 0, 0, '0']]) add('measures', [m], R.egMeasuresValid(m));

// the call's signed bytes
for (const [op, ew, site] of [[3, undefined, [1, 2, 3.5, -0, 0.1 + 0.2, 1e21]], [0, 7, [-1, 1e-7, 2 ** 53, -2.5, 100, Math.PI]], [12.25, 0, [500, 300, 0, 0, 0, 0]]]) {
  const [px, py, x0, y, z, yaw] = site;
  const c = { b: '0123456789abcdef', os: 'acct_01', o: 'Sir Name', op, ew, site: { px, py, x: x0, y, z, yaw } };
  add('call', [c.b, c.os, c.o, op, ew ?? null, site], egCallBytes(c));
}
add('consts', [], [R.EG_RECEIPT_V, R.EG_RECEIPT_TTL_S, R.EG_RECEIPT_MAX, R.EG_RECEIPT_KINDS, R.EG_END_WHYS, R.EG_RECEIPT_TRIMS, R.EG_RECEIPT_LIST_MAX, R.EG_RECEIPT_RELS_MAX, R.EG_ANNALS_BITS_MAX, R.EG_SHARE_WHOLE, R.EG_MEASURES, R.EG_MEASURE_MAX, R.EG_CO_TAG_HEX]);
write('elite_receipt.json');
