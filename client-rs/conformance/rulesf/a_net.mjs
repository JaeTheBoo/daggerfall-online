// The net files' page-side rules against the Rust (crates/dfo-rulesf net): watchReceipt.js watchDue, maulProof.js's
// kill tag, gsWear.js readGsKit, gsTripLaw.js, legalLaw.js, gsBashLaw.js bashRolled, gsPlaceUses.js isPlaceCode,
// privateInterior.js's rooms and seaPrizeLaw.js seaPrizeTook.
import * as watch from '../../../src/net/watchReceipt.js';
import * as maul from '../../../src/net/maulProof.js';
import { readGsKit } from '../../../src/net/gsWear.js';
import * as trip from '../../../src/net/gsTripLaw.js';
import * as legal from '../../../src/net/legalLaw.js';
import * as bash from '../../../src/net/gsBashLaw.js';
import { isPlaceCode } from '../../../src/net/gsPlaceUses.js';
import * as priv from '../../../src/net/privateInterior.js';
import { seaPrizeTook } from '../../../src/net/sea/seaPrizeLaw.js';
import { rulesfCases, recorder, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();

add('watchConsts', [], [watch.WATCH_RECEIPT_V, watch.WATCH_TICK_MS, watch.WATCH_MOVED_MS]);
for (const [moved, at, now] of [[0, 0, 120_000], [0, 0, 119_999], [0, 0, 300_001], [1000, 0, 300_000], [5e5, 4e5, 52e4], [5e5, 4e5, 519_999]])
  add('watchDue', [moved, at, now], watch.watchDue({ moved, at }, now));

add('maulKind', [], maul.MAUL_COLOSSUS_KIND);
for (const [x, y] of [[0, 0], [12, 4999], [1234, 77], [-3, 5], [2.5, 1]]) add('colossusKillTag', [x, y], maul.colossusKillTag(x, y));
for (const t of ['cm.1.2', 'cm.1234.9999', 'cm.12345.1', 'cm..1', 'cm.1.2.3', 'xm.1.2', 'cm.01.002', 'cm.1.', 'cm.a.1', 'cm.1.2 '])
  add('colossusOfKillTag', [t], maul.colossusOfKillTag(t));

const row = { equipSlot: 3, t: 109, m: 2, v: 0, i: 'abcdef0123456789' };
const kits = [
  { k: [['player1', [row]], ['abcd', null]] },
  { k: [['ab', [row]]] },
  { k: [] },
  { k: 'x' },
  {},
  { k: [['player1', [row, { junk: 1 }, 5, null]]] },
  { k: [['player1', [row], 3]] },
  { k: [['player1', Array(28).fill(row)]] },
  { k: Array(65).fill(['player1', null]) },
  { k: [['player_1-x', []]] },
  { k: [['p'.repeat(41), []]] },
];
for (const f of kits) add('readGsKit', [f], readGsKit(f));

add('tripConsts', [], [trip.TRIP_AHEAD_M, trip.JOURNEY_LANE_M]);
for (const [f, r] of [[100, true], [100, false], [40, false], [60, false]]) add('foeFloorOf', [f, r], trip.foeFloorOf(f, r));
const rng = mulberry32(7);
const pt = () => [Math.round((rng() - 0.5) * 4000) / 7, Math.round((rng() - 0.5) * 4000) / 3];
const lines = [[[0, 0]], [[0, 0], [100, 0]], [[0, 0], [0, 0], [50, 50]], [[3, 4], [-200, 77], [1e3, -1e3], [12.5, 0.1]]];
for (const line of lines)
  for (let i = 0; i < 12; i++) {
    const p = pt();
    add('offLineM', [p, line], trip.offLineM(p, line));
    add('lineHeading', [p, line], trip.lineHeading(p, line));
  }

add('legal', [], [legal.TERMS_VERSION, legal.PRIVACY_VERSION, legal.TERMS_URL, legal.PRIVACY_URL, legal.ACCEPTED]);
for (const v of ['2026-10-17', '2026-1-17', '20261017xx', 'abcd-ef-gh', '2026-10-170', '0000-00-00'])
  add('legalVersionOk', [v], legal.LEGAL_VERSION_RE.test(v));

add('bashConsts', [], [bash.BASH_NOTICE_CHANCE, bash.BASH_LOCK_BASE]);
for (let i = 0; i < 60; i++) {
  const r = recorder(500 + i);
  const lock = i % 26, opened = i % 3 === 0, deferred = i % 4 === 0;
  const got = bash.bashRolled(lock, opened, deferred, r.roll);
  add('bashRolled', [lock, opened, deferred, r.rolls], got);
}

for (const c of [0, 1, 2, 3, 4, '1', null, 1.5]) add('isPlaceCode', [c], isPlaceCode(c));

for (const k of ['0123456789abcdef01234567', '0123456789ABCDEF01234567', 'abc', '0123456789abcdef012345678'])
  add('caravanRoomOf', [k], priv.caravanRoomOf(k));
const prefixes = [];
for (const [a, c] of [['acct1', 'char1'], ['abc', 'char1'], ['user_42-x', 'c'.repeat(64)], ['a'.repeat(65), 'x1234'], ['good1', 'bad!']]) {
  const p = await priv.privateInteriorPrefix(a, c);
  add('privateInteriorPrefix', [a, c], p);
  if (p) prefixes.push(p);
}
for (const p of [...prefixes, 'owned:xyz', 'nope'])
  for (const [m, b] of [[12, 34], [0, 1], [-1, 5], [5, 0], [4294967296, 7], [1.5, 2], [3, -2]]) {
    add('privateInteriorRoom', [p, m, b], priv.privateInteriorRoom(p, m, b));
    add('privateBoatRoom', [p, b], priv.privateBoatRoom(p, b));
    const room = priv.privateInteriorRoom(prefixes[0], m, b);
    if (room) for (const [mm, bb] of [[m, b], [m, b + 1], [m + 4294967296, b], [m, b + 0.5]])
      add('privateInteriorMatches', [room, mm, bb], priv.privateInteriorMatches(room, mm, bb));
  }
add('privateInteriorMatches', ['caravan:0123456789abcdef01234567', 1, 1], priv.privateInteriorMatches('caravan:0123456789abcdef01234567', 1, 1));

const taken = [
  { uid: 'a', templateIndex: 5, name: 'Sword', itemGroup: 2, value: 40, count: 1 },
  { uid: 'b', name: 'Pearl', count: 3, equipSlot: 4 },
  {},
];
add('seaPrizeTook', [taken], seaPrizeTook(taken));
add('seaPrizeTook', [[]], seaPrizeTook([]));

console.log(`rulesf a_net: ${write('a_net.json')} cases`);
