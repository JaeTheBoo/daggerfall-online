// The Festival's lanterns and music and the Roll's standing words (seat_festival.rs, roll_notice_host.rs).
import { festivalLanternsOf, festivalEnvironment } from '../../../src/scenes/seatFestival.js';
import { standingName, standingLine, rollMembershipsOf } from '../../../src/scenes/rollNoticeHost.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const A = (top, out) => ({ top, out });
for (const anchors of [[], [A([1, 2, 3], [0, 0, 1])], [A([-4.5, 7, 2.25], [0.7071, 0, -0.7071]), A([0, 0, 0], [-1, 0, 0])]])
  c.add('festivalLanternsOf', [anchors], festivalLanternsOf(anchors));
for (const env of ['city', 'tavern', 'wilderness', 'castle'])
  for (const f of [true, false]) c.add('festivalEnvironment', [env, f], festivalEnvironment(env, f));
for (const f of [41, 40, 42, 108, 26, 21, 29, 27, 35, 24, 33, 22, 411, 368, 410, 417, 413, 409, 415, 408, 414, 416, 0, 7, 999])
  c.add('standingName', [f], standingName(f));
// rollMembershipsOf reads the guild book; the line takes the memberships it found.
const lines = [
  [],
  [{ f: 41, delta: 0, now: 10, owed: 0 }],
  [{ f: 41, delta: 2, now: 12, owed: 0 }],
  [{ f: 41, delta: -3, now: 7, owed: 4 }],
  [{ f: 26, paid: 5, now: 30, owed: 0 }],
  [{ f: 26, paid: 5, now: 30, owed: 2 }],
  [{ f: 26, delta: 1, paid: 5, now: 31, owed: 0 }],
  [{ f: 26, delta: 1, paid: 5, now: 31, owed: 9 }],
  [{ f: 41, delta: 1, now: 3, owed: 0 }, { f: 40, delta: -1, now: 4, owed: 0 }],
  [{ f: 41, delta: 1, now: 3, owed: 0 }, { f: 40, delta: -1, now: 4, owed: 0 }, { f: 416, delta: 2, now: 9, owed: 1 }],
  [{ f: 41, delta: 1, now: 3, owed: 0 }, { f: 999, delta: 1, now: 1, owed: 0 }, { f: 408, paid: 3, now: 2, owed: 0 }],
];
const GUILD_NAME = { 41: 'FightersGuild', 40: 'MagesGuild', 26: 'Temple:Akatosh', 416: 'Order:Scarab', 408: 'Order:Candle' };
const mines = [[], [41], [41, 40], [26, 416, 408], [41, 40, 416, 26]];
for (const ch of lines)
  for (const mine of mines) {
    const book = Object.fromEntries(mine.map((f, i) => [`g${i}`, { guild: GUILD_NAME[f] }]));
    const entity = { guildMemberships: { mortal: book, vampire: {} } };
    if ([...rollMembershipsOf(entity)].sort().join() !== [...mine].sort().join()) throw new Error(`book ${mine}`);
    c.add('standingLine', [mine, ch], standingLine(entity, ch));
  }
console.log(`scenerules scenes_top3: ${c.write('scenes_top3.json')} cases`);
