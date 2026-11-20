// The realm's small page laws, third part (madeBook, servedPieceLaw, spoilBookShape, spoilKills, giftBook, the sea's
// season, stepLaw/stepSay, raiseWord) against crates/dfo-rulesc/src/net: fixtures/rulesc/net_realm_c.json.
import * as MB from '../../../src/net/realm/madeBook.js';
import * as SP from '../../../src/net/realm/servedPieceLaw.js';
import * as SB from '../../../src/net/realm/spoilBookShape.js';
import * as SK from '../../../src/net/realm/spoilKills.js';
import * as GB from '../../../src/net/realm/giftBook.js';
import * as SS from '../../../src/net/sea/seaSeasonLaw.js';
import * as SL from '../../../src/net/realm/stepLaw.js';
import { stepWords, bodyPlaced, _resetStepSay } from '../../../src/net/stepSay.js';
import { setTimeScale } from '../../../src/systems/timeScale.js';
import { sendRaiseWord } from '../../../src/net/raiseWord.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], { gift: [GB.GIFT_KIND, GB.GIFT_GROUP, GB.GIFT_TEMPLATES, GB.GIFTS], made: MB.MADE_SPENT_MAX, served: [SP.SERVED_PIECE_KINDS, SP.IDENTIFY_PIECES_MOST, SP.SOUL_KIND_MAX],
  spoil: [SB.SPOIL_ROLL_KIND, SB.SPOIL_POOLS, SB.SPOIL_EARNED, SB.SPOIL_RECEIPT_MAX, SB.SPOIL_OPEN_MAX, SB.SPOIL_DONE_MAX, SB.SPOIL_SLOTS_MAX, SB.SPOIL_LEVEL_MOST, SB.SPOIL_KILL_MARK, SB.SPOIL_KILL_ROWS_MAX, SB.ERRAND_ROWS_MAX],
  kills: [SK.EARNED_DAYS_BACK, SK.EARNED_DAYS_AHEAD, SK.GAME_DAYS_PER_WEEK], sea: [SS.SEA_DEEPEST_MAX, SS.SEA_SEASON_ROWS, SS.SEA_SEASON_LAST_ROWS],
  step: [SL.STEP_PACE_MAX, SL.STEP_UNITS_PER_M, SL.STEP_PLACED_MAX, SL.STEP_SAY_MS] });

// the made book
const id = (n, t = '') => n.toString(16).padStart(16, '0') + t;
for (const b of mutants({ f: 5, s: [[id(1), 3], [id(2, '.1'), 9]] })) {
  add('madeBookOf', [b], MB.madeBookOf(b));
  add('madeSpentIn', [b, id(1)], MB.madeSpentIn(b?.s?.every?.(Array.isArray) ? b : null, id(1)));
  add('madeUnderFloor', [b, 4], MB.madeUnderFloor(b, 4));
}
for (const v of [id(1, '.3'), id(1, '.'), 'G'.repeat(16), 'abc', id(255, '.2'), `${id(1)}x`]) add('madeBookOf', [{ s: [[v, 1]] }], MB.madeBookOf({ s: [[v, 1]] }));
for (let seed = 1; seed <= 10; seed++) {
  const rnd = mulberry32(seed);
  const s = Array.from({ length: 90 + Math.floor(rnd() * 12) }, (_, i) => [id(i), Math.floor(rnd() * 1000)]);
  const book = { ...(rnd() < 0.5 ? { f: Math.floor(rnd() * 50) } : {}), s };
  const at = Math.floor(rnd() * 1000);
  add('madeSpent', [book, id(999), at], MB.madeSpent(book, id(999), at));
}
add('madeSpent', [null, id(1), 3], MB.madeSpent(null, id(1), 3));

// served pieces
for (const ev of [...mutants({ k: 'soul', t: 1023, ok: 1 }), ...mutants({ k: 'conj', x: 28, r: 3 }), ...mutants({ k: 'idfy', u: [id(1), id(2)], y: [id(2)] }), { k: 'conj', x: 29, r: 0 }, { k: 'idfy', u: [id(1), id(1)], y: [] }, { k: 'idfy', u: [id(1)], y: [id(1), id(1)] }])
  add('servedPieceValid', [ev], SP.servedPieceValid(ev));
for (const [t, ch] of [[{}, { m: [{ uid: id(1), a: 1 }, { uid: id(1) }, { uid: 'x' }, null, { uid: id(2) }] }], [{ items: [{ uid: id(2) }] }, { m: [{ uid: id(2) }, { uid: id(3), n: [1] }] }], [{ items: 'x' }, { m: [{ uid: id(4) }] }], [null, { m: [] }], [{}, { m: 'x' }], [{}, null]]) {
  const tc = JSON.parse(JSON.stringify(t));
  add('servedPiecesAdded', [t, ch], { n: SP.servedPiecesAdded(tc, ch), target: tc });
}

// the spoils book
const sample = {
  o: [['ab1', 5, 30, [0, ['g', 2], ['p:x9', 1], ['s:zz', 3]]], ['zz', 0, 1, []]],
  d: [['ab1', 3]],
  k: [[12, 1, 400, 2], [5, 0, 401, 1]],
  tp: 7,
  er: [['e1', 'run:the bay', 'Fetch', 'Wolf', 42, 3, [0.5, -1, 1, 0], [2, 0.5]], ['e2', 'r', 'A', 'B', 0, 0, [0, 0, 0, 0], 0]],
  rc: [['run:x', 9]],
  st: [['s1', 77, 'hideout', { r: 1 }]],
};
for (const b of mutants(sample, undefined, 1)) add('spoilBookOf', [b], SB.spoilBookOf(b));
add('spoilBookOf', [{ o: Array.from({ length: 40 }, (_, i) => [`o${i}`, i, 2, []]), k: Array.from({ length: 1030 }, (_, i) => [i, 0, 1, 1]) }], SB.spoilBookOf({ o: Array.from({ length: 40 }, (_, i) => [`o${i}`, i, 2, []]), k: Array.from({ length: 1030 }, (_, i) => [i, 0, 1, 1]) }));

// kills
const MS = [1_789_344_000_000, 1_800_000_000_000, 1_790_000_123_456, 0];
for (const ms of MS) add('killDayAt', [ms], SK.killDayAt(ms));
for (let seed = 1; seed <= 120; seed++) {
  const rnd = mulberry32(300 + seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const ms = 1_790_000_000_000 + Math.floor(rnd() * 5e9);
  const today = SK.killDayAt(ms);
  const rows = Array.from({ length: Math.floor(rnd() * 6) }, () => [pick([0, 1, 12, 13, 30, 255]), pick([0, 1, 3]), today - Math.floor(rnd() * 20), 1 + Math.floor(rnd() * 4)]);
  const kills = Array.from({ length: Math.floor(rnd() * 5) }, () => ({ t: pick([0, 1, 12, 13, 30, 255, -1, 1.5, '12', 2000]), ...(rnd() < 0.4 ? { hm: pick([1, 0, true]) } : {}) }));
  add('killRowsLive', [rows, today], SK.killRowsLive(rows, today));
  add('killRowsHeard', [rows, kills, ms], SK.killRowsHeard(rows, kills, ms));
  const spent = seed % 9 === 0 ? 'x' : Array.from({ length: Math.floor(rnd() * 3) }, () => pick([[0, 1], [1, 9], [7, 1], [0, -1], 'x', [1.5, 1]]));
  add('killRowsSpent', [rows, spent], SK.killRowsSpent(rows, spent));
}

// the sea's season
for (const d of [0, 1, 400, 523530 / 1440, 600, 900.7, -5, '700', null, undefined, NaN, 'x', 1e6]) add('seaSeasonOfDay', [d], SS.seaSeasonOfDay(d));
const board = { season: 3, ends: 99, deep: [{ name: 'A', n: 5 }, { name: '', n: 1 }, null], legends: [{ name: 'B', n: 2 }], mine: { deep: { rank: 2, n: 4 }, legends: { rank: 0 } }, last: { deep: [{ name: 'C', n: 1 }, { name: 'D' }, { name: 'E' }, { name: 'F' }] } };
for (const b of [{ ...board, legends: [{ name: 'x'.repeat(64), n: 2 }, { name: 'x'.repeat(65) }, { name: 'é'.repeat(33) }] }, { ...board, deep: Array.from({ length: 12 }, (_, i) => ({ name: `n${i}`, n: i })) }])
  add('readSeaSeasonBoard', [b], SS.readSeaSeasonBoard(b));
for (const b of mutants(board, undefined, 2)) add('readSeaSeasonBoard', [b], SS.readSeaSeasonBoard(b));

// step words
for (const jp of [undefined, 0, 1, 255, 256, 1.5, '3']) for (const tv of [undefined, 1, 2, 100, 101, 2.5]) add('stepSaidOf', [jp, tv], SL.stepSaidOf(jp, tv));
for (let seed = 1; seed <= 20; seed++) {
  const rnd = mulberry32(700 + seed);
  _resetStepSay();
  const ops = [];
  const outs = [];
  let now = 1_000_000;
  for (let k = 0; k < 30; k++) {
    now += Math.floor(rnd() * 40_000);
    if (rnd() < 0.3) {
      ops.push(['placed', now]);
      bodyPlaced(now);
      outs.push(null);
    } else {
      const scale = [1, 1, 2, 3.5, 10, 150, 0.5][Math.floor(rnd() * 7)];
      setTimeScale(scale);
      ops.push(['words', now, scale]);
      outs.push(stepWords(now));
    }
  }
  add('stepScript', [ops], outs);
}
setTimeScale(1);
_resetStepSay();

// the raise word
const said = [];
const online = (room) => ({ room, sendSdRaise: (to) => (said.push(['sd', to]), true), sendEg: (k, f) => (said.push(['eg', k, f]), true), sendKetch: (k, f) => (said.push(['ketch', k, f]), true) });
for (const room of ['sd:1.0123456789abcdef', 'sd:3.p0', 'sd:3.p100', 'eg:0123456789abcdef', 'eg:abc', 'ketch:x', 'region:3', '', null]) for (const to of ['', 'bob', 5]) {
  said.length = 0;
  const ok = sendRaiseWord(online(room), to);
  add('raiseWord', [room, to], { ok, said: said[0] ?? null });
}
console.log(`net_realm_c: ${write('net_realm_c.json')} cases`);
