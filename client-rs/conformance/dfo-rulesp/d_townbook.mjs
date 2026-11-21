// src/net/townEconBook.js createTownEconBook against the Rust (crates/dfo-rulesp town_book). Each case is one page's
// book over a scripted run: the readers' asks (shareOf, regionalOf), the Watch's ticks kept (keepWatch), a captain's
// dealings (seaDeal), claims, towns witnessed, the door's answers handed back one by one, and the clocks moved. After
// every step the case keeps what it answered, the door's calls it made and what the device stores.
const src = '../../../src/';
const { createTownEconBook, TOWN_ECON_WATCH_KEY, TOWN_ECON_REPORTED_KEY } = await import(`${src}net/townEconBook.js`);
const { rulespCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulespCases();
const rng = mulberry32(40);
const pick = (a) => a[Math.floor(rng() * a.length)];
const flush = () => new Promise((r) => setImmediate(r));

// towns: two Bay towns side by side (a quay beside its town), one further off, one past the Bay
const TOWNS = [
  { map: 200100 + 1048576 * 3, px: 100, py: 200, region: 17, location: 4 },
  { map: 200101 + 1048576 * 7, px: 101, py: 200, region: 17, location: 5 },
  { map: 50300, px: 300, py: 50, region: 2, location: 0 },
  { map: 600123 + 1048576, px: 1500, py: -20, region: 64, location: -5 },
];
const PIXELS = [[100, 200], [101, 200], [300, 50], [1500, -20], [102, 201], [7, 7]];
const ME = ['acct1', 'acct2'];
const b64 = (o) => Buffer.from(JSON.stringify(o)).toString('base64url');

for (let n = 0; n < 45; n++) {
  let now = 1.7e12 + Math.floor(rng() * 1e9);
  let relay = rng() < 0.8 ? Math.floor(now / 1000) + Math.floor(rng() * 40) - 20 : null;
  let me = pick([...ME, null]);
  const turnMs = pick([0, 3_600_000, 82_800_000]);
  const store = new Map();
  if (rng() < 0.2) store.set(TOWN_ECON_WATCH_KEY, pick(['{bad', '[]', JSON.stringify([{ r: 'k1.x.y', s: 'acct1', i: 5, e: 9 }, { r: 1 }])]));
  if (rng() < 0.2) store.set(TOWN_ECON_REPORTED_KEY, pick(['{bad', '[]', JSON.stringify({ 50300: 1, 9: 1_000_003, x: 4 })]));
  const init = Object.fromEntries(store);
  const storage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)) };
  const calls = [];
  const pending = { econ: [], witness: [], watch: [] };
  const door = {
    econ: () => new Promise((res, rej) => { calls.push(['econ']); pending.econ.push({ res, rej }); }),
    witness: (t, receipt) => new Promise((res, rej) => { calls.push(['witness', t, receipt]); pending.witness.push({ res, rej }); }),
    watch: (receipts, sea) => new Promise((res, rej) => { calls.push(['watch', receipts, sea]); pending.watch.push({ res, rej }); }),
  };
  const rolls = [];
  const book = createTownEconBook({
    door, storage, nowMs: () => now, me: () => me, turnMs,
    isTownPixel: (x, y) => TOWNS.some((t) => t.px === x && t.py === y),
    relayNowS: () => relay,
    rand: () => { const r = rng(); rolls.push(r); return r; },
  });
  const steps = [];
  const start = [now, relay, me, turnMs, init];
  const receipt = () => {
    const [x, y] = pick(PIXELS);
    const base = relay ?? Math.floor(now / 1000);
    const i = base - pick([0, 30, 300, 700, 5000]);
    const body = { s: rng() < 0.85 ? me ?? 'acct1' : 'acct3', x, y, c: Math.floor(rng() * 4e9), i, e: i + pick([60, 1200, 172800]) };
    return `k1.${b64(body)}.${rng() < 0.9 ? 'sig' : ''}`;
  };
  const seenReceipts = [];
  for (let s = 0; s < 50; s++) {
    let op;
    const roll = rng();
    if (roll < 0.15) op = ['share', pick([TOWNS[0].map, TOWNS[2].map, TOWNS[3].map, 5, null, 'x', -1])];
    else if (roll < 0.2) op = ['regional', pick([17, 2, 64, 70, 71, -1, 1.5, '17'])];
    else if (roll < 0.42) {
      const r = rng() < 0.2 && seenReceipts.length ? pick(seenReceipts) : rng() < 0.05 ? pick(['nope', 7, 'k1..']) : receipt();
      if (typeof r === 'string') seenReceipts.push(r);
      op = ['keep', r];
    } else if (roll < 0.5) op = ['sea', ...pick([[100, 200], [101, 201], [300, 50], [1500, -20], [1.5, 2]])];
    else if (roll < 0.56) op = ['claim', rng() < 0.5];
    else if (roll < 0.66) op = ['witness', rng() < 0.9 ? pick(TOWNS) : { map: 0, px: 1, py: 1, region: 1, location: 1 }];
    else if (roll < 0.86) {
      const kind = pick(['econ', 'witness', 'watch']);
      let r;
      if (kind === 'econ')
        r = pick([
          { ok: true, data: { towns: [[TOWNS[0].map, 3], [TOWNS[2].map, 0], [5, 2.5], ['x', 1], [TOWNS[3].map, 7]], regions: [[17, 40], [2, 0], [70, 5], [71, 9], [64, 12]] } },
          { ok: true, data: { towns: [[TOWNS[2].map, 12]] } },
          { ok: false, error: pick(['towns-need-account', 'server', 'towns-closed']) },
          'throw',
        ]);
      else if (kind === 'witness')
        r = pick([
          { ok: true, data: { confirmed: true } }, { ok: true, data: { why: 'known' } }, { ok: true, data: { why: 'taken', counted: true } },
          { ok: true, data: { counted: true } }, { ok: true, data: { why: 'young' } }, { ok: false, error: pick(['auth', 'server']) }, 'throw', null,
        ]);
      else
        r = pick([
          { ok: true, data: { counted: 3 } }, { ok: true, data: { full: ['100,200', '1500,-20', 'zz', 4], counted: 1 } },
          { ok: true, data: { why: { young: true } } }, { ok: false, error: pick(['bad-watch', 'towns-need-account', 'auth', 'server']) }, 'throw',
        ]);
      op = ['answer', kind, r];
    } else if (roll < 0.94) op = ['clock', pick([1000, 30_000, 300_001, 600_000, 86_400_000])];
    else if (roll < 0.97) op = ['relay', pick([null, 'step'])];
    else op = ['me', pick([...ME, null])];

    calls.length = 0;
    let out = null;
    if (op[0] === 'share') out = book.shareOf(op[1]);
    else if (op[0] === 'regional') out = book.regionalOf(op[1]);
    else if (op[0] === 'keep') out = book.keepWatch(op[1]);
    else if (op[0] === 'sea') out = book.seaDeal(op[1], op[2]);
    else if (op[0] === 'claim') void book.claim({ force: op[1] });
    else if (op[0] === 'witness') void book.witness(op[1]);
    else if (op[0] === 'answer') {
      const p = pending[op[1]].shift();
      if (p) {
        if (op[2] === 'throw') p.rej(new Error('lost'));
        else p.res(op[2]);
      } else op[2] = 'none';
    } else if (op[0] === 'clock') {
      now += op[1];
      if (relay != null) relay += Math.floor(op[1] / 1000);
    } else if (op[0] === 'relay') relay = op[1] === null ? null : Math.floor(now / 1000);
    else if (op[0] === 'me') me = op[1];
    rolls.length = 0;
    await flush();
    await flush();
    steps.push([op, out, JSON.parse(JSON.stringify(calls)), [...rolls], store.get(TOWN_ECON_WATCH_KEY) ?? null, store.get(TOWN_ECON_REPORTED_KEY) ?? null, book.watchHeldCount(), book.stopped, book.heard]);
  }
  add('book', [...start, steps.map((x) => x[0])], steps.map((x) => x.slice(1)));
}
console.log(`d_townbook: ${write('d_townbook.json')} cases`);
