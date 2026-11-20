// The Season book's model (systems/seasonBook.js) against the Rust port. The festival's next dates ride each case.
import * as B from '../../../src/systems/seasonBook.js';
import { festivalAt, festivalNext } from '../../../src/net/festivalLaw.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
const DAY = 86400e3;
const NOWS = [0, 1_790_553_600e3 - 1, 1_790_553_600e3, 1_790_553_600e3 + 3 * DAY + 5, 1_792_454_400e3 + DAY, 1_793_404_800e3,
  1_794_096_000e3 + 10, 1_800_000_000e3, 1_900_000_000e3, NaN];
for (const now of NOWS) {
  add('realmSeasonAt', [now], B.realmSeasonAt(now));
  for (const [zero, open] of [[null, true], [2950, true], [2950, false], [2960, true], [2900, true], [3000, true], [2800, true]]) {
    const s = B.seatSeasonAt(now, zero, open);
    add('seatSeasonAt', [now, zero, open], s);
    if (s) add('seatSeasonTitle', [now, zero, open], B.seatSeasonTitle(s));
  }
}
const arenaBoards = [null, {}, { me: { pvp: {} } }, { me: { pvp: { rating: 1500, wins: 3, losses: 1 }, rank: 4, banner: 'red', points: 1 } },
  { me: { pvp: { rating: '1200', draws: 2 }, rank: 0, banner: 'blue', points: 7 } }, { me: { pvp: { rating: 900, wins: 1 }, rank: 2.5, banner: 'green' } }];
for (const b of arenaBoards) add('arenaStanding', [b], B.arenaStanding(b));
for (const d of [null, {}, { best: { h: 3 } }, { best: { h: 0 } }, { best: { h: '7' } }, { best: { h: 2.5 } }]) add('spireStanding', [d], B.spireStanding(d));
for (const d of [null, { me: null }, { me: { games: 0 } }, { me: { games: 1, rating: 1300 }, rows: [{ you: true, rank: 3 }] },
  { me: { games: 5, rating: 1100 }, rows: [{ rank: 1 }], pinned: { you: true, rank: 40 } }, { me: { games: 2 }, rows: 'x', pinned: null }])
  add('ladderStanding', [d], B.ladderStanding(d));
for (const [f, n] of [[null, 3], [{ n: 3, deepest: 2.7, legends: 1 }, 3], [{ n: 2, deepest: 5 }, 3], [{ n: 3, deepest: 0, legends: 0 }, 3], [{ n: 3, deepest: 1, legends: '2' }, 3]])
  add('seaStanding', [f, n], B.seaStanding(f, n));
const SRCS = [
  null,
  { now: 1_792_454_400e3 + DAY },
  { now: 1_793_404_800e3, guest: true, boards: {}, doors: { arena: true, spire: true }, zero: 2950, seatsOpen: true },
  { now: 1_800_000_000e3, signedIn: false, boards: { arena: { state: 'asking' } }, zero: 2950, seatsOpen: true },
  { now: 1_790_600_000e3, signedIn: true, doors: { arena: true }, zero: 2960, seatsOpen: true, sea: { n: 1, deepest: 3, legends: 2 },
    boards: { arena: { state: 'ok', data: arenaBoards[3] }, spire: { state: 'ok', data: { best: { h: 2 } } }, iliac: { state: 'err' },
      gambit: { state: 'ok', data: { me: null } } } },
];
for (const src of SRCS) {
  const now = Number(src?.now) || 0;
  const fest = festivalNext(now);
  const open = !!festivalAt(now);
  add('seasonBookModel', [src, fest ? [fest.fromMs, fest.toMs] : null, open], B.seasonBookModel(src));
}
console.log('b_season_book', write('b_season_book.json'));
