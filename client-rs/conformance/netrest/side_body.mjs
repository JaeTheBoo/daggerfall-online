// A body's digest, the body frames' projections and the owner's verdict ledger, held to the JS:
// client-rs/crates/dfo-netrest/tests/side_body.rs reads fixtures/netrest/side_body.json.
// Run: node client-rs/conformance/netrest/side_body.mjs
import { netCases } from './cases.mjs';
import * as BL from '../../../src/net/bodyLoot.js';

const { add, write } = netCases();
let s0 = 0xb0d1e5;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];
const dv = (d) => (d ? { g: d.g, l: d.l, x: d.x.toString(16), c: [...d.c] } : null);

add('body.consts', [], [BL.GRANT_FRAME_MAX, BL.RECORD_BYTES_MAX, BL.BODY_PEEK_REACH, BL.PEEK_RETRY_MS, BL.PEEK_PLACES_MAX,
  BL.BODY_ASKS_PER_S, BL.VERDICT_KEEP_MS, BL.VERDICTS_MAX, BL.TAKES_PER_S, BL.TAKE_WINDOW_MS, BL.GRANT_BACK_MS,
  BL.DIGEST_HEX_MAX, BL.GENERATION_SPACE, BL.BODY_KEYS]);

const placeVals = [0, 1, 3, 63, 64, 127, 200, 254, 255, 256, -1, 1.5, 7, 7];
for (let k = 0; k < 40; k++) {
  const taken = Array.from({ length: ri(0, 12) }, () => (rnd() < 0.8 ? ri(0, 254) : pick(placeVals)));
  add('body.hex', [taken], BL.hexOfPlaces(taken));
  const counts = Array.from({ length: ri(0, 6) }, () => [rnd() < 0.5 && taken.length ? pick(taken) : ri(0, 254), ri(1, 99)]);
  const g = ri(0, 2 ** 30), l = ri(0, 255);
  const w = BL.digestWord(g, l, new Set(taken), new Map(counts));
  add('body.word', [g, l, taken, counts, k], [w, BL.digestEntry(k, w), BL.digestKey(w)]);
}
add('body.hex', [[]], BL.hexOfPlaces([]));

const words = [
  { g: 0, l: 0, x: '' }, { g: 0, l: 0, x: '0' }, { g: 0, l: 0, x: '00' }, { g: 1, l: 4, x: 'f' }, { g: 1, l: 4, x: 'ff' },
  { g: 1, l: 8, x: 'ff' }, { g: 1, l: 255, x: 'f'.repeat(64) }, { g: 1, l: 255, x: 'f'.repeat(65) }, { g: 1, l: 256, x: '1' },
  { g: -1, l: 4, x: '1' }, { g: 1.5, l: 4, x: '1' }, { g: 2 ** 53, l: 4, x: '1' }, { g: 1, l: 4.5, x: '1' }, { g: 1, l: 4, x: 'F' },
  { g: 1, l: 4, x: 5 }, { g: 1, l: 4, x: '1', c: [] }, { g: 1, l: 4, x: '1', c: [[0, 3], [3, 1], [0, 2]] },
  { g: 1, l: 4, x: '1', c: [[4, 1]] }, { g: 1, l: 4, x: '1', c: [[1, 0]] }, { g: 1, l: 4, x: '1', c: [[1, 65535]] },
  { g: 1, l: 4, x: '1', c: [[1, 65536]] }, { g: 1, l: 4, x: '1', c: [[1]] }, { g: 1, l: 4, x: '1', c: null },
  { g: 1, l: 4, x: '1', c: 'x' }, { g: 1, l: 200, x: '8000000000000000000000000000000000000000000000001' }, null, [], 'x',
];
for (const w of words) add('body.valid', [w], dv(BL.validDigest(w)));
const entries = [[0, 1, 4, '1'], [1e9, 1, 4, '1', [[1, 2]]], [1e9 + 1, 1, 4, '1'], [-1, 1, 4, '1'], [1, 1, 4], [1, 1, 4, '1', null, 2], [2.5, 1, 4, '1'], 'x'];
for (const e of entries) {
  const v = BL.validDigestEntry(e);
  add('body.entry', [e], v ? [v.i, dv(v.digest)] : null);
}

const randWord = (l) => {
  const taken = Array.from({ length: ri(0, 10) }, () => ri(0, l - 1));
  const counts = Array.from({ length: ri(0, 4) }, () => [ri(0, l - 1), ri(1, 9)]);
  return BL.digestWord(7, l, new Set(taken), new Map(counts));
};
const slots = ['m', 'b', 'h', 'p'];
for (let k = 0; k < 50; k++) {
  const l = pick([1, 4, 30, 64, 65, 200, 255]);
  const a = randWord(l), b = randWord(pick([1, l, 255]));
  const da = BL.validDigest(a), db = BL.validDigest(b);
  const changed = BL.mergeDigest(da, db);
  const again = BL.mergeDigest(da, db);
  const items = Array.from({ length: ri(0, l + 2) }, () => (rnd() < 0.85 ? pick(['m', 'h', 'p']) : 'b'));
  const it = items.map((s) => (s === 'b' ? BL.BAD : s === 'h' ? BL.HIDDEN : s === 'p' ? { p: 1 } : undefined));
  const max = pick([0, 3, 64]);
  add('body.merge', [a, b, items, max], [changed, again, dv(da), BL.bodyStateOf(da, it), BL.placesLacking(da, it, max),
    [0, 1, 63, 64, 65, 254, 300].map((p) => BL.placeGone(da, p))]);
}
add('body.state', [], BL.bodyStateOf(null, []));

const peeks = [[0, 1, 1, 2, 254, 255, -1, 1.5, '3'], Array.from({ length: 80 }, (_, i) => i % 70), null, 'x', []];
for (const p of peeks) add('body.peek', [p], BL.validPeek(p));
const claims = [
  [{ id: 'me:s:1', p: 0, n: 1 }, { id: 'me:s:1', p: 1, n: 1 }, { id: 'you:s:1', p: 0, n: 1 }, { id: 'me:s:2', p: 255, n: 1 },
    { id: 'me:s:3', p: 3, n: 0 }, { id: 'me:s:4', p: 3, n: 65535 }, { id: 'me:s:5', p: 3, n: 65536 }, { id: 'me', p: 3, n: 1 },
    { id: 'me:', p: 3, n: 1 }, { id: 'me:bad id', p: 3, n: 1 }, null, [], 'x', { id: 'me:s:6', p: '3', n: 1 }],
  Array.from({ length: 40 }, (_, i) => ({ id: `me:s:${i}`, p: i, n: 2 })), null,
];
for (const c of claims) add('body.claims', [c, 'me'], BL.validClaims(c, 'me'));
add('body.claims', [[{ id: 'a.b:x', p: 0, n: 1 }], 'a.b'], BL.validClaims([{ id: 'a.b:x', p: 0, n: 1 }], 'a.b'));
const verdicts = [
  [['me:s:1', 1], ['me:s:1', 0, 1], ['me:s:2', 2, 0], ['me:s:2', 2, true], ['x', 1], ['me:s:3', -1], ['me:s:3', 65536], ['me:s:3', 1, 1, 1], 'x', null],
  Array.from({ length: 70 }, (_, i) => [`id:${i}`, i]), null,
];
for (const v of verdicts) add('body.verdicts', [v], BL.validVerdicts(v));
const records = [[[0, { a: 1 }], [1, [1]], [2, null], [3, 'x'], [255, {}], [-1, {}], [1.5, {}], [4], 'x'], Array.from({ length: 70 }, (_, i) => [i, { i }]), null];
for (const r of records) add('body.records', [r], BL.validRecords(r));
for (let k = 0; k < 15; k++) {
  const recs = Array.from({ length: 40 }, (_, i) => (rnd() < 0.8 ? { name: 'x'.repeat(ri(1, 900)), é: 'é'.repeat(ri(0, 50)), i } : pick([null, 0, ''])));
  const places = Array.from({ length: ri(0, 30) }, () => ri(0, 45));
  const room = pick([100, 2000, 11264, 30000]);
  add('body.page', [places, recs, room], BL.pageOfRecords(places, recs, room));
}

for (let run = 0; run < 10; run++) {
  const keepMs = pick([1000, 600000]), max = pick([1, 3, 256]);
  const L = BL.makeVerdictLedger({ keepMs, max });
  let t = 0;
  const ops = [], out = [];
  for (let k = 0; k < 30; k++) {
    t += pick([0, 10, 500, 1001, 700000]);
    const id = `p:s:${ri(0, 5)}`;
    let op, ret = null;
    if (rnd() < 0.5) {
      op = ['set', id, ['p', k, 3, ri(0, 9), ri(0, 4)], t];
      L.set(id, { to: 'p', i: k, bg: 3, p: op[2][3], g: op[2][4] }, t);
    } else if (rnd() < 0.92) {
      op = ['get', id, t];
      const e = L.get(id, t);
      ret = e ? { ...e } : null;
      if (e) e.inFlight += 1;
    } else {
      op = ['clear', id, t];
      L.clear();
    }
    ops.push(op);
    out.push([ret, L.size]);
  }
  add('body.ledger', [keepMs, max, ops], out);
}

console.log('side_body:', write('side_body.json'));
