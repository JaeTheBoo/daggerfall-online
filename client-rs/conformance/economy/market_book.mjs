// The market book (src/net/marketBook.js) and the arrivals' sweep (src/net/marketArrivals.js) for
// crates/dfo-economy/src/market_book.rs: the real book driven through reads and cancels against a fake door, its state,
// cache and kept table recorded each step; the sweep's clock driven through its answers.
import * as B from '../../../src/net/marketBook.js';
import * as A from '../../../src/net/marketArrivals.js';
import { economyCases } from './cases.mjs';

const c = economyCases();

c.add('constants', [], {
  MARKET_KEPT_KEY: B.MARKET_KEPT_KEY, MARKET_CACHE_MS: B.MARKET_CACHE_MS, MARKET_CACHE_KEPT: B.MARKET_CACHE_KEPT,
  MARKET_TRIES: B.MARKET_TRIES, MARKET_RETRY_MS: B.MARKET_RETRY_MS, MARKET_ID_MS: B.MARKET_ID_MS,
  MARKET_CLOSED_RECHECK_MS: B.MARKET_CLOSED_RECHECK_MS, MARKET_KEPT_TEXT: B.MARKET_KEPT_TEXT,
  PIECE_KEPT_ERROR: B.PIECE_KEPT_ERROR, MARKET_MOVED: B.MARKET_MOVED, PIECE_GONE: B.PIECE_GONE,
  ARRIVALS_FIRST_MS: A.ARRIVALS_FIRST_MS, ARRIVALS_AGAIN_MS: A.ARRIVALS_AGAIN_MS, ARRIVALS_SOON_MS: A.ARRIVALS_SOON_MS,
  ARRIVALS_LATE_MS: A.ARRIVALS_LATE_MS, ARRIVALS_WAIT_MAX_MS: A.ARRIVALS_WAIT_MAX_MS, ARRIVALS_TRIES: A.ARRIVALS_TRIES,
});
for (const n of ['Iron Sword', '', 'Ébony']) {
  c.add('marketArrivedText', [n], A.marketArrivedText(n));
  c.add('marketBackText', [n], A.marketBackText(n));
}
// the request id from fixed bytes
let bytes = [];
globalThis.crypto.getRandomValues = (b) => {
  for (let i = 0; i < b.length; i++) b[i] = bytes.shift() ?? 0;
  return b;
};
for (const bs of [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14], [35, 36, 37, 71, 72, 255, 254, 200, 100, 50, 25, 12, 6, 3, 1]]) {
  bytes = [...bs];
  c.add('mintMarketRid', [bs], B.mintMarketRid());
}

// the book's reads and cancels
let clock = 1_000_000;
const answers = [];
let calls = 0;
const store = new Map();
const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
let account = 'acc1';
let character = 'r00000000000000000001';
const take = async () => {
  calls++;
  return answers.shift() ?? { ok: false, error: 'offline' };
};
const door = { account: () => account, read: take, cancel: take };
const book = B.createMarketBook({ door, storage, character: () => character, now: () => clock, sleep: async () => {} });
const steps = [];
const snapState = () => ({ open: book.state.open, balance: book.state.balance, road: book.state.road, counts: book.state.counts,
  listingsMax: book.state.listingsMax, held: book.state.held, goldHeld: book.state.goldHeld });
const ok = (data) => ({ ok: true, data });
const no = (error) => ({ ok: false, error });
const q1 = { region: 17, family: 'metals', tier: 2, page: 0 };
const q2 = { region: 65, materials: ['metal:iron', 'herb:x'], currency: 'gold', pieces: ['a', 'b'], board: [3000, -2000], page: 3, sort: 'dear', recipes: ['r1', 'r2'], quality: 4 };
const q3 = { region: 0, recipes: [], material: null };
const script = [
  ['read', 'materials', q1, false, [ok({ balance: 50, road: [{ id: 1 }], counts: { listings: '3', orders: 2.7, bids: null }, listingsMax: 40, held: 5, goldHeld: 9, rows: [1] })]],
  ['read', 'materials', q1, false, []],
  ['tick', 59_999],
  ['read', 'materials', q1, false, []],
  ['tick', 1],
  ['read', 'materials', q1, false, [no('server'), no('server'), ok({ rows: [2], store: { material: 'metal:iron', own: 1 }, stores: [{ material: 'x' }, { nope: 1 }] })]],
  ['read', 'crafted', q2, false, [no('offline'), no('offline'), no('offline')]],
  ['read', 'materials', q1, true, [no('nope')]],
  ['read', 'goods', q3, false, [no('market-closed')]],
  ['tick', 299_999],
  ['read', 'goods', q3, true, [no('market-gone')]],
  ['tick', 1],
  ['read', 'goods', q3, true, [ok({ balance: 1.5, held: 'x', listingsMax: 0, counts: null })]],
  ['read', 'materials', q1, false, []],
  ['cancel', 'L1', [no('offline'), no('offline'), no('offline')]],
  ['cancel', 'L2', [ok({ piece: null, balance: 77 })]],
  ['cancel', 'L3', [no('market-not-yours')]],
  ['cancel', 'L4', [no('auth')]],
  ['cancel', 'L5', [no('rate')]],
  ['switch', 'acc2', 'r00000000000000000002'],
  ['cancel', 'L6', [no('server'), ok({})]],
  ['switch', null, 'r00000000000000000002'],
  ['cancel', 'L7', []],
];
let ridBytes = 0;
for (const op of script) {
  calls = 0;
  let result = null;
  if (op[0] === 'tick') clock += op[1];
  if (op[0] === 'switch') {
    account = op[1];
    character = op[2];
  }
  if (op[0] === 'read') {
    answers.push(...op[4]);
    result = await book.read(op[1], op[2], { force: op[3] });
  }
  if (op[0] === 'cancel') {
    answers.push(...op[2]);
    bytes = Array.from({ length: 15 }, (_, i) => (ridBytes + i) % 256);
    ridBytes += 15;
    result = await book.cancel(op[1], () => {});
  }
  answers.length = 0;
  steps.push(JSON.parse(JSON.stringify({ op, now: clock, result, calls, state: snapState(), kept: store.get(B.MARKET_KEPT_KEY) ?? null })));
}
const s = economyCases();
s.add('book', [], steps);

// the arrivals' sweep
let timers = [];
let nowMs = 5_000_000;
let readyNow = true;
const settles = [];
const roads = [];
const abook = { state: { road: [] }, me: () => 'r1', road: async () => { const r = roads.shift() ?? { ok: true }; if (r.road) abook.state.road = r.road; return r; } };
const arr = A.createMarketArrivals({ book: abook, settle: async () => settles.shift() ?? { ok: true, settled: 0, refused: [] }, ready: () => readyNow,
  later: (fn, ms) => { const t = { fn, ms, live: true }; timers.push(t); return () => { t.live = false; }; }, now: () => nowMs });
const live = () => timers.filter((t) => t.live);
const fire = async () => { const t = live().at(-1); t.live = false; await t.fn(); await new Promise((r) => setTimeout(r, 0)); };
const asteps = [];
const snapA = (op) => asteps.push(JSON.parse(JSON.stringify({ op, timer: live().length ? live().at(-1).ms : null, road: abook.state.road })));
const piece = (extra) => ({ kind: 'piece', character: 'r1', ...extra });
const ascript = [
  ['start'],
  ['ready', false], ['fire'],
  ['ready', true], ['road', { ok: true, road: [] }], ['fire'],
  ['road', { ok: false, error: 'offline' }], ['sweep'],
  ['road', { ok: true, road: [piece({ arrivesAt: 5_000 + 120, ready: false }), { kind: 'item', character: 'r2', arrivesAt: 5_000 + 30 }, { kind: 'coin', character: 'r1', arrivesAt: 5_001 }] }], ['sweep'],
  ['road', { ok: true, road: [piece({ arrivesAt: 4_000 }), piece({ arrivesAt: 'x' })] }], ['sweep'],
  ['road', { ok: true, road: [piece({ arrivesAt: 5_000 + 99_999 })] }], ['sweep'],
  ['road', { ok: true, road: [piece({ ready: true })] }], ['sweep'], ['sweep'], ['sweep'], ['sweep'], ['sweep'], ['sweep'],
  ['soon'],
  ['road', { ok: true, road: [piece({ arrivesAt: 5_000 + 40 })] }], ['poke'],
  ['road', { ok: true, road: [] }], ['settle', { ok: false, error: 'market-busy', settled: 0, refused: [] }], ['sweep'],
  ['road', { ok: true, road: [] }], ['settle', { ok: true, settled: 1, refused: ['market-gone'] }], ['sweep'],
  ['road', { ok: true, road: [] }], ['settle', { ok: true, settled: 0, refused: ['prof-need-account'] }], ['sweep'],
  ['soon'], ['start'],
];
for (const op of ascript) {
  if (op[0] === 'start') arr.start();
  if (op[0] === 'ready') readyNow = op[1];
  if (op[0] === 'road') roads.push(op[1]);
  if (op[0] === 'settle') settles.push(op[1]);
  if (op[0] === 'fire') await fire();
  if (op[0] === 'sweep') { await arr.sweep(); await new Promise((r) => setTimeout(r, 0)); }
  if (op[0] === 'soon') arr.soon();
  if (op[0] === 'poke') {
    // a press's sweep asked while one is under way: the sweep's own clock, then the press's sweep still owed
    const p = arr.sweep();
    arr.soon();
    await p;
    await new Promise((r) => setTimeout(r, 0));
  }
  snapA(op);
}
s.add('arrivals', [], asteps);
s.write('market_book_steps.json');

process.stdout.write(`economy/market_book: ${c.write('market_book.json')} cases, ${steps.length} book steps, ${asteps.length} sweep steps\n`);
