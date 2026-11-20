// The heraldry index, the blows' queue and the Lost and Found's law, held to the JS:
// client-rs/crates/dfo-netrest/tests/side_law.rs reads fixtures/netrest/side_law.json.
// Run: node client-rs/conformance/netrest/side_law.mjs
import { netCases } from './cases.mjs';
import * as HI from '../../../src/net/heraldryIndex.js';
import { heraldryOf } from '../../../src/net/heraldryLaw.js';
import { makeHitPend } from '../../../src/net/hitPend.js';
import * as LO from '../../../src/net/lostLaw.js';

const { add, write } = netCases();
let s0 = 0x4e2a1;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));
const pick = (a) => a[ri(0, a.length - 1)];

// ── heraldry ──
const cols = ['azure', 'crimson', 'gold', 'ash', 'sable', 'nope', null];
const devs = ['wolf', 'swords', 'anvil', 'cat', 5];
const divs = [undefined, 'plain', 'pale', 'saltire', 'odd', null];
for (let i = 0; i < 120; i++) {
  const h = { field: pick(cols), border: pick(cols), device: pick(devs) };
  const d = pick(divs);
  if (d !== undefined) h.division = d;
  if (rnd() < 0.6) h.field2 = pick(cols);
  if (rnd() < 0.4) h.charge = pick(cols);
  add('herald.of', [h], heraldryOf(h));
}
for (const h of [null, [], 'x', {}]) add('herald.of', [h], heraldryOf(h));
const H = (f, b, d = 'wolf') => ({ field: f, border: b, device: d });
const g = (tag, name, h) => ({ tag, name, heraldry: h });
const srcs = [
  [g('AA', 'Alpha', H('azure', 'gold'))],
  [g('AA', 'Alpha', H('azure', 'gold')), g('AA', 'Other', H('sable', 'gold')), { seats: [{ holder: { guild: g('BB', 'Beta', H('vert', 'argent')) } }, null, { battle: { guild: g('CC', 5, H('azure', 'sable')), against: g('DD', 'Delta', H('ash', 'gold')) } }] }],
  [{ holder: { guild: g('EE', 'Eps', H('crimson', 'gold')) }, standings: [{ guild: g('FF', 'Phi', H('rose', 'teal')) }, 3, { guild: g('', 'NoTag', H('rose', 'teal')) }] }, null, 'x', [g('GG', 'Arr', H('azure', 'gold'))]],
  [g(5, 'Num', H('azure', 'gold')), g('HH', null, H('azure', 'gold', 'cat')), g('II', undefined, H('azure', 'gold'))],
];
for (const s of srcs) {
  const idx = HI.heraldryIndex(...s);
  const tags = ['AA', 'BB', 'CC', 'EE', 'FF', 'II', 'ZZ'];
  add('herald.index', [s], [[...idx].map(([t, e]) => [t, e.name, e.heraldry]), tags.map((t) => [HI.armsNamed(idx, t), HI.armsNamed(idx, t, 'Alpha'), HI.armsNamed(idx, t, null)]),
    [...HI.heraldryByTag(...s)]]);
}

// ── hitPend ──
for (let run = 0; run < 24; run++) {
  let now = 1000, room = 'r1', open = true;
  const warns = [], settled = [];
  const max = run % 3 === 0 ? 4 : 64;
  const ms = run % 4 === 0 ? 300 : 2000;
  const p = makeHitPend({ send: () => open, room: () => room, now: () => now, max, ms, warn: (l) => warns.push(l) });
  const ops = [];
  for (let k = 0; k < 30; k++) {
    now += [0, 16, 100, 500, 2100][ri(0, 4)];
    if (rnd() < 0.15) room = pick(['r1', 'r2', null]);
    if (rnd() < 0.3) open = !open;
    const r = rnd();
    let out;
    if (r < 0.6) {
      const hit = rnd() < 0.08 ? pick([null, [1], 'x']) : { n: k };
      const fate = rnd() < 0.8 ? k : null;
      out = ['send', hit, fate, p.send(hit, fate == null ? null : { sent: () => settled.push([fate, true]), dropped: () => settled.push([fate, false]) })];
    } else if (r < 0.9) out = ['flush', p.flush()];
    else { p.clear(); out = ['clear']; }
    ops.push([out, now, room, open, p.held, settled.splice(0), warns.splice(0)]);
  }
  add('pend.run', [max, ms, ops.map((o) => [o[0].slice(0, o[0][0] === 'send' ? 3 : 1), o[1], o[2], o[3]])],
    ops.map((o) => [o[0][o[0][0] === 'send' ? 3 : 1] ?? null, o[4], o[5], o[6]]));
}

// ── lostLaw ──
add('lost.consts', [], [LO.LOST_BATCH, LO.LOST_INDEX_MAX, LO.LOST_ITEM_BYTES, LO.LOST_BODY_MAX, LO.LOST_WINDOW_S, LO.LOST_WAITING_MAX, LO.LOST_OWED_MAX_MS, LO.LOST_FINAL]);
for (const d of [1, 7, 0, -1, 1.5, 2 ** 53, 'sd:5', 'sd:0', 'sd:1234567890', 'eg:0123456789abcdef:3', 'eg:0123456789ABCDEF:3', 'eg:0123456789abcdef:123456', 'x', null, '7']) {
  const k = LO.lostKillOf(d);
  add('lost.kill', [d], [k, k ? LO.lostBatchOf(k, 31) : null]);
}
for (const b of ['lost-gate-1-0', 'lost', 'x-lost-', 5, null]) add('lost.isBatch', [b], LO.isLostBatch(b));
const item = (o = {}) => ({ name: 'Sword', rarity: 'rare', ...o });
const piecesSet = [
  [{ i: 0, item: item() }], [{ i: 0, item: item({ uid: 'abc' }) }, { i: 5, item: item({ name: 'Ax' }) }], [{ i: 0, item: item() }, { i: 0, item: item() }],
  [{ i: 32, item: item() }], [{ i: -1, item: item() }], [{ i: 1.5, item: item() }], [{ i: 0, item: item({ provenance: { by: 'x' } }) }], [{ i: 0, item: item({ provenance: null }) }],
  [{ i: 0, item: item({ name: '' }) }], [{ i: 0, item: item({ name: 'n'.repeat(81) }) }], [{ i: 0, item: [1] }], [{ i: 0 }], [], Array.from({ length: 33 }, (_, i) => ({ i, item: item() })),
  [{ i: 0, item: item({ blob: 'x'.repeat(4060) }) }], [{ i: 0, item: item({ blob: 'x'.repeat(4070) }) }], [{ i: 0, item: item({ blob: 'é'.repeat(2030) }) }],
  [{ i: 0, item: item({ big: 1e21, small: 1e-7, f: 0.1 }) }], null, 'x', [null],
];
for (const ps of piecesSet) add('lost.pieces', [ps], LO.lostPiecesOf(ps));

console.log('side_law:', write('side_law.json'));
