// The law book's page half and the lone sleep's pure part (net/realm/lawBook.js, net/loneSleep.js) against
// crates/dfo-rulesc/src/net: fixtures/rulesc/net_realm_f.json. The lone cases hand the Rust side the room's kind as
// wire.js reads it, past the Bay too.
import * as LB from '../../../src/net/realm/lawBook.js';
import * as LS from '../../../src/net/loneSleep.js';
import { isCellRoom, isWorldRoom } from '../../../src/net/wire.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], { law: [LB.LAW_CRIMES, LB.TRIED_CRIMES, LB.LAW_MAPS], lone: [LS.LONE_RELAY_MIN, LS.LONE_POSE_MS, LS.LONE_HOLD_MS, LS.LONE_FIGHT_KEYS, LS.LONE_HOLD, LS.LONE_SAY, LS.LONE_GO] });

const book = { c: 13, s: 'town:m1234.Daggerfall_x', w: 1, n: 3, t: { n: 2, c: 7, s: 'interior:m5', y: 2, f: 12000, d: 900, fr: -1000 }, bn: { 0: 5, 70: 2 }, pd: { 17: 1 }, dm: 4 };
for (const b of mutants(book, undefined, 2)) {
  add('lawBookOf', [b], LB.lawBookOf(b));
  add('lawMapsOk', [b], LB.lawMapsOk(b));
}
for (const m of [{}, { 71: 1 }, { '07': 1 }, { '-1': 1 }, { 1.5: 1 }, { 3: 0 }, { 3: 2.5 }, { 69: 1, 2: 3 }, [], null]) add('lawMapOf', [m], LB.lawMapOf(m));
for (const s of ['town:m1', 'interior:m1234567890', 'interior:m12345678901', 'town:m1.', 'town:m1.a~b-c_d', `town:m1.${'x'.repeat(40)}`, `town:m1.${'x'.repeat(41)}`, 'town:1', 'house:m1', 'town:m1.a.b', 'town:m1.é', 5]) add('lawSeatOk', [s], LB.lawSeatOk(s));
for (const c of [12, 13, 1, 3, 4, 5, 7, 2, '13', null]) add('lawCrimeOk', [c], LB.lawCrimeOk(c));

for (const v of ['world276', 'world275', 'world1000', 'world', 'world 300', 'xworld300', 'world300a', 5, null, 'world0276']) add('loneSupported', [v], LS.loneSupported(v));
const rooms = ['world:10,20', 'world:-1500,2000', 'world:3000,-40', 'town:m1', 'dungeon:5', 'interior:m4.x', 'sd:1.0123456789abcdef', '', null];
for (let seed = 1; seed <= 200; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const room = pick(rooms);
  const s = { refereed: rnd() < 0.2, others: pick([0, 0, 1]), peers: pick([0, 0, 2]), room };
  add('aloneNow', [s.refereed, s.others, s.peers, isCellRoom(room), isWorldRoom(room)], LS.aloneNow(s));
  const l = { alone: rnd() < 0.8, ok: rnd() < 0.8, presence: rnd() < 0.8, room, open: rnd() < 0.8, zone: rnd() < 0.1, now: 1000, holdUntil: pick([0, 1000, 1001, -Infinity]) };
  add('loneNow', [{ ...l, cell: isCellRoom(room) }], LS.loneNow(l));
}
const pose = { wd: 1, an: 2, cn: 0, ar: 3, hk: 0, hu: 1, x: 5 };
for (const p of mutants(pose, undefined, 1)) add('fightMoved', [pose, p], LS.fightMoved(pose, p));
add('fightMoved', [null, pose], LS.fightMoved(null, pose));
console.log(`net_realm_f: ${write('net_realm_f.json')} cases`);
