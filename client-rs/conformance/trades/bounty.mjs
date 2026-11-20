// The bounty group (crates/dfo-trades src/bounty, src/hunt): the town's bounty board, a bounty in the quest log, the purse's
// words, the farm and dungeon picks, the hunt's law and book, the named mark, trophies and the gathered log, run over
// many inputs as [name, args, answer], and the hosts' ledgers driven through scripted steps with fake worlds.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import * as bb from '../../../src/systems/bounty/bountyBoard.js';
import * as bj from '../../../src/systems/bounty/bountyJournal.js';
import * as br from '../../../src/systems/bounty/bountyReward.js';
import * as hl from '../../../src/net/huntLaw.js';
import { createHuntBook } from '../../../src/net/huntBook.js';
import * as nm from '../../../src/systems/hunt/namedMark.js';
import * as tr from '../../../src/systems/hunt/trophies.js';
import * as gl from '../../../src/systems/hunt/gatheredLog.js';
import * as hh from '../../../src/scenes/huntHost.js';
import * as farms from '../../../src/scenes/bountyFarms.js';
import * as sea from '../../../src/scenes/seaBountyHost.js';
import { standBountyDungeonPack } from '../../../src/scenes/bountyDungeonPack.js';
import { createBountyHost, bountyGroups, bountyStage, compass8, bountyDungeonPixel, BOUNTY_REFUSALS } from '../../../src/scenes/bountyHost.js';
import { createHuntersMark } from '../../../src/scenes/huntersMark.js';

const tag = (v) => {
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return '#num:NaN';
    if (v === Infinity) return '#num:Infinity';
    if (v === -Infinity) return '#num:-Infinity';
    if (Object.is(v, -0)) return '#num:-0';
    return v;
  }
  if (Array.isArray(v)) return v.map(tag);
  if (v instanceof Set) return [...v].map(tag);
  if (v instanceof Map) return [...v.entries()].map(tag);
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).filter(([, x]) => typeof x !== 'function').map(([k, x]) => [k, tag(x)]));
  return v === undefined ? null : v;
};
const flush = async () => { for (let i = 0; i < 20; i++) await Promise.resolve(); };

// The made-up world both sides compute: which pixels a pack may stand on, the game's own dungeons and graveyards.
export const siteOk = (x, y) => (((x * 7 + y * 13) % 5) + 5) % 5 !== 0;
const dungeonAt = (x, y) => ((((x * 31 + y * 17) % 23) + 23) % 23 === 0 ? `Dungeon ${x},${y}` : null);
const graveyardAt = (x, y) => (((x * 3 + y) % 2) + 2) % 2 === 0;
const townName = (px, py) => `Town ${px},${py}`;
const wildOf = (px, py) => (((px + py) % 3) + 3) % 3 === 0 ? null : [[0, 1], [4, 5], [7, 6], [16, 12], [23, 15], [262, 3], [281, 2], [999, 4], [27, 20], [100, 9]].filter(([id]) => ((id + px) % 4 + 4) % 4 !== 1);

export default async function (outDir) {
  const out = {};
  const cases = [];
  const add = (name, args, answer) => cases.push([name, tag(args), tag(answer)]);

  // ── the board's law ──
  const levels = [1, 2, 3, 4, 5, 6, 9, 10, 11, 13, 14, 15, 20, 50, 99, 100, 0, -5, 2.7, NaN, Infinity, -Infinity, 1e9];
  for (const l of levels) {
    add('bountyTierIndex', [l], bb.bountyTierIndex(l));
    add('bountyTierLabel', [l], bb.bountyTierLabel(l));
    add('bountyItemRule', [l], bb.bountyItemRule(l));
    add('bountyQuarry', [l, null], [...bb.bountyQuarry(l, null)]);
    for (const [px, py] of [[1, 1], [2, 0], [5, 3], [1500, -20]]) add('bountyQuarry', [l, wildOf(px, py)], [...bb.bountyQuarry(l, wildOf(px, py))]);
    add('bountyQuarry', [l, [[4, NaN], [7, Infinity], [0, 30]]], [...bb.bountyQuarry(l, [[4, NaN], [7, Infinity], [0, 30]])]);
    for (const n of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 4.9, -3, NaN]) {
      for (const mob of [0, 22, 27, 999]) {
        add('bountyGold', [l, n, mob, false, null], bb.bountyGold(l, n, mob, false, null));
        add('bountyGold', [l, n, mob, true, null], bb.bountyGold(l, n, mob, true, null));
      }
      add('bountyGold', [l, n, 23, false, [23]], bb.bountyGold(l, n, 23, false, [23]));
      add('bountyGold', [l, n, 262, true, [262, 281, 7]], bb.bountyGold(l, n, 262, true, [262, 281, 7]));
    }
  }
  for (const n of [0, 3, 4, 5, 6, 7, 8, 9, 4.5, -1, NaN]) add('purseShare', [n], bb.purseShare(n));
  for (const id of [0, 1, 4, 9, 11, 27, 40, 41, 256, 257, 289, 290, -1, 2.5]) {
    add('bountyNames', [id], bb.bountyNames(id));
    add('bountyFoesWord', [id], bb.bountyFoesWord(id));
  }
  const hashParts = [[], [0], [1], [1, 2, 3], [-1], [4294967296], [4294967297.5], [-3.7], [NaN], [1e20], [523530, 120, 233, 0, 0x51], [12, -40, 8000, 3, 0x9a]];
  for (const p of hashParts) add('bountyHash', p, bb.bountyHash(...p));
  for (let i = 0; i < 300; i++) { const p = [i * 7919, (i * 31) % 997 - 400, i % 4, i * 13]; add('bountyHash', p, bb.bountyHash(...p)); }
  for (const m of [0, 1439, 1440, 523530, -5, NaN, 1e12, 2879.9]) add('bountyDay', [m], bb.bountyDay(m));
  const ids = ['1.2.3.0.5', '363.120.233.3.99', '363.120.233.3.0', '363.-20.4000.2.12', '1234567.9999.-9999.1.1', '12345678.1.1.0.1',
    '1.10000.1.0.1', '1.8191.1.0.1', '1.8192.1.0.1', '1.-8191.0.0.3', '1.2.3.4.5', '1.2.3.0.100', '1.2.3.0', 'x.2.3.0.5', '', ' 1.2.3.0.5',
    '01.02.03.0.05', '1.2.3.0.5\n', '1.-0.3.0.5', 'm.3.1.1.5'];
  for (const id of ids) {
    add('parseBountyId', [id], bb.parseBountyId(id));
    add('bountyHuntKey', [id], bb.bountyHuntKey(id));
    for (const l of [1, 4, 7, 15, 99]) {
      add('bountyTierFits', [id, l], bb.bountyTierFits(id, l));
      add('bountyIdAtLevel', [id, l], bb.bountyIdAtLevel(id, l));
    }
  }
  for (const [d, px, py, s, l] of [[1, 2, 3, 0, 5], [0, -5, 4000, 3, 0], [77, 0, 0, 2, 120], [5, 1, 1, 1, 2.9]]) {
    add('bountySlotKey', [d, px, py, s], bb.bountySlotKey(d, px, py, s));
    add('bountyId', [d, px, py, s, l], bb.bountyId(d, px, py, s, l));
  }
  for (let dx = -3; dx <= 3; dx++) for (let dy = -3; dy <= 3; dy++) add('compassWord', [dx, dy], bb.compassWord(dx, dy));
  for (const [dx, dy] of [[10, -1], [-7, 3], [2, 5], [-0, 0], [0.4, -9]]) add('compassWord', [dx, dy], bb.compassWord(dx, dy));
  for (let d = 0; d <= 12; d++) add('distanceWord', [d], bb.distanceWord(d));
  add('dungeonSlotsFor', [0], bb.dungeonSlotsFor(0)); add('dungeonSlotsFor', [1], bb.dungeonSlotsFor(1)); add('dungeonSlotsFor', [2], bb.dungeonSlotsFor(2)); add('dungeonSlotsFor', [5], bb.dungeonSlotsFor(5));
  add('fillStory', ['{a} and {b} and {c} {a}', { a: 'x', b: 3, c: null }], bb.fillStory('{a} and {b} and {c} {a}', { a: 'x', b: 3, c: null }));
  for (let h = 0; h < 7; h++) add('rewardStory', [{ town: 'Daggerfall', gold: 45, itemName: h % 2 ? 'an Iron Dagger' : '' }, h * 0x9e3779b1], bb.rewardStory({ town: 'Daggerfall', gold: 45, itemName: h % 2 ? 'an Iron Dagger' : '' }, h * 0x9e3779b1));
  add('rewardStory', [{ gold: 3 }, -1], bb.rewardStory({ gold: 3 }, -1));

  // towns: in the Bay, past it, at the world's edge (sites cut there)
  const towns = [[120, 233], [5, 3], [0, 0], [1500, -20], [-3, 4000], [8185, 8188], [-8188, 10], [2, 2]];
  for (const [px, py] of towns) {
    const sites = bb.bountySites(px, py, siteOk);
    const dungeons = bb.bountyDungeons(px, py, dungeonAt, graveyardAt);
    add('bountySites', [px, py], sites);
    add('bountyDungeons', [px, py], dungeons);
    add('bountyDungeonsNoGrave', [px, py], bb.bountyDungeons(px, py, dungeonAt));
    for (const day of [1, 4000]) {
      for (const level of [2, 8, 15]) {
        for (const dl of [[], dungeons.slice(0, 1), dungeons.slice(0, 2), dungeons]) {
          const wild = wildOf(px + day, py);
          const posts = bb.boardPostings({ day, px, py, name: townName(px, py), level, sites, dungeons: dl, wild });
          add('boardPostings', [{ day, px, py, name: townName(px, py), level, dungeons: dl, wild }], posts);
          if (posts[0]) add('postingFromId', [posts[0].id, { name: '', dungeons: dl, wild }], bb.postingFromId(posts[0].id, { name: '', sites, dungeons: dl, wild }));
        }
      }
    }
  }
  add('boardPostingsNoSites', [{ day: 3, px: 1, py: 1, level: 3, dungeons: [] }], bb.boardPostings({ day: 3, px: 1, py: 1, level: 3, sites: [], dungeons: [] }));
  add('boardPostingsNoSites', [{ day: 3, px: 1, py: 1, level: 3, dungeons: [{ px: 5, py: 1, name: 'Crypt', graveyard: true }] }], bb.boardPostings({ day: 3, px: 1, py: 1, level: 3, sites: [], dungeons: [{ px: 5, py: 1, name: 'Crypt', graveyard: true }] }));
  for (const s of [[[1, 2]], [[1, 2], [3, 4]], [[1, 2], [3, 4], [5, 6]]]) add('boardPostingsFewSites', [s], bb.boardPostings({ day: 9, px: 0, py: 0, name: 'Few', level: 2, sites: s }));
  add('postingFromId', ['bad', {}], bb.postingFromId('bad', {}));

  const boxSets = [
    [], [{ box: [0, 0, 0, 1, 1, 1] }], [{ box: [5, 0, 0, 6, 1, 1] }, { box: [1, 0, 0, 2, 1, 1] }],
    [{ box: [3, 0, 9, 4, 1, 10] }, { box: [3, 0, 2, 4, 1, 3] }, { box: [1, 5, 2, 2, 6, 3] }, { box: [1, 1, 2, 2, 2, 3] }, { box: [8, 0, 0, 9, 1, 1] }],
    [{ box: null }, { box: [2, 2, 2, 3, 3, 3] }, {}, { box: [1, 1, 1, 2, 2, 2] }, { box: [0, 0, 0, 1, 1, 1] }, { box: [9, 9, 9, 10, 10, 10] }],
    [{ box: [1, 0, 1] }, { box: [0, 0, 0, 2, 2, 2] }, { box: [4, 4, 4, 5, 5, 5] }],
  ];
  for (const boards of boxSets) {
    const q = bb.questBoardIndices(boards);
    add('questBoardIndices', [boards], [...q]);
    for (const c of [null, [0, 0], [4, 3], [100, -100]]) add('noticeBoardIndex', [boards, c], bb.noticeBoardIndex(boards, q, c));
  }

  // ── the ledger ──
  const recs = [
    null, 5, { held: 'x' },
    { held: [{ id: '1.2.3.0.5', takenAt: 10, killed: 2.9 }, { id: '1.2.3.0.5', takenAt: 3 }, { id: 'bad' }, null, { id: '1.2.3.1.5', takenAt: NaN, killed: -4, shared: 1, from: 'A very long companion name indeed, past 24' },
      { id: '1.2.3.2.5', from: 7 }, { id: '1.2.3.3.5' }, { id: '2.2.3.0.5' }],
      paid: ['1.2.3.0', 7, 'x'.repeat(41), 'x'.repeat(40)], dropped: ['9.1.1.1'], paidAt: { '1.2.3.0': 5, bad: -1, f: 1.5, ['y'.repeat(41)]: 3 }, droppedKilled: [1], v: 2 },
    { held: [], paid: [], dropped: [], v: 0 }, { v: 7, paidAt: { a: 9007199254740992 } },
  ];
  for (const r of recs) add('readBountyLedger', [r], bb.readBountyLedger(r));

  // a ledger walked through its operations: each step's answer and the ledger after it
  {
    const L = bb.newBountyLedger();
    const steps = [];
    const step = (op, args, fn) => { const a = fn(); steps.push([op, tag(args), tag(a), tag(structuredClone(L))]); };
    step('take', ['1.2.3.0.5', 100, {}], () => bb.takeBounty(L, '1.2.3.0.5', 100));
    step('take', ['1.2.3.0.6', 101, {}], () => bb.takeBounty(L, '1.2.3.0.6', 101));
    step('take', ['bad', 101, {}], () => bb.takeBounty(L, 'bad', 101));
    step('take', ['1.2.3.1.5', 102, { shared: true, from: 'Bjorn the Very Long Named Companion' }], () => bb.takeBounty(L, '1.2.3.1.5', 102, { shared: true, from: 'Bjorn the Very Long Named Companion' }));
    step('state', [{ slotKey: '1.2.3.1' }], () => bb.postingState(L, { slotKey: '1.2.3.1' }));
    step('state', [{ slotKey: '1.2.3.9' }], () => bb.postingState(L, { slotKey: '1.2.3.9' }));
    L.held[0].killed = 3;
    step('drop', ['1.2.3.0.5'], () => bb.dropBounty(L, '1.2.3.0.5'));
    step('drop', ['1.2.3.0.5'], () => bb.dropBounty(L, '1.2.3.0.5'));
    step('take', ['1.2.3.0.7', 200, {}], () => bb.takeBounty(L, '1.2.3.0.7', 200));
    step('take', ['1.2.3.2.5', 300, {}], () => bb.takeBounty(L, '1.2.3.2.5', 300));
    step('take', ['1.2.3.3.5', 310, {}], () => bb.takeBounty(L, '1.2.3.3.5', 310));
    step('take', ['0.9.9.0.5', 320, {}], () => bb.takeBounty(L, '0.9.9.0.5', 320));
    step('state', [{ slotKey: '1.2.3.9' }], () => bb.postingState(L, { slotKey: '1.2.3.9' }));
    step('pay', ['1.2.3.2.5', 400], () => bb.payBounty(L, '1.2.3.2.5', 400));
    step('pay', ['1.2.3.3.5', 400.5], () => bb.payBounty(L, '1.2.3.3.5', 400.5));
    step('pay', ['nope', 1], () => bb.payBounty(L, 'nope', 1));
    step('state', [{ slotKey: '1.2.3.2' }], () => bb.postingState(L, { slotKey: '1.2.3.2' }));
    step('take', ['1.2.3.2.5', 401, {}], () => bb.takeBounty(L, '1.2.3.2.5', 401));
    step('lapse', [1500], () => bb.lapseBounties(L, 1500));
    step('lapse', [1541], () => bb.lapseBounties(L, 1541));
    step('pose', [[['1.2.3.2', '1.2.3.2.5'], ['1.2.3.3', '1.2.3.3.5'], ['0.0.0.0', '0.0.0.0.1']], ['1.2.3.0.7']], () => bb.bountyPoseField(L, new Map([['1.2.3.2', '1.2.3.2.5'], ['1.2.3.3', '1.2.3.3.5'], ['0.0.0.0', '0.0.0.0.1']]), { standing: (id) => id === '1.2.3.0.7' }));
    step('prune', [3], () => bb.pruneBountyLedger(L, 3));
    step('prune', [1], () => bb.pruneBountyLedger(L, 1));
    step('restamp', [999], () => bb.restampNeverLapsed(L, 999));
    const old = bb.readBountyLedger({ held: [{ id: '1.2.3.0.5', takenAt: 3 }] });
    steps.push(['restampOld', [tag(structuredClone(old)), 777], tag(bb.restampNeverLapsed(old, 777)), tag(old)]);
    out.ledger = steps;
  }
  {
    const big = bb.newBountyLedger();
    const paid = new Map();
    for (let i = 0; i < 6; i++) { bb.takeBounty(big, `${i}.1.1.0.3`, i); }
    for (let i = 0; i < 11; i++) { paid.set(`${i}.5.5.1`, `${i}.5.5.1.3`); if (i % 3) big.paidAt[`${i}.5.5.1`] = 100 - i * 7; }
    add('bountyPoseField', [big, [...paid.entries()], []], bb.bountyPoseField(big, paid));
    add('bountyPoseField', [bb.newBountyLedger(), [], []], bb.bountyPoseField(bb.newBountyLedger(), new Map()));
  }
  for (const [row, now] of [[{ takenAt: 0 }, 100], [{ takenAt: 0 }, 2000], [null, 5], [{ takenAt: 50 }, 20]]) add('bountyMinutesLeft', [row, now], bb.bountyMinutesLeft(row, now));
  for (const m of [0, 0.2, 59, 59.01, 60, 61, 845, 1440, -3, NaN]) add('bountyTimeText', [m], bb.bountyTimeText(m));

  // the party's word
  const hk = bb.bountyHuntKey('5.1.1.0.4');
  const mateSets = [
    [],
    [{ acct: 'b', p: { px: 1, py: 2, bq: [{ i: '5.1.1.0.5', k: 2 }] } }, { acct: 'a', p: { px: 1, py: 2, bq: [{ i: '5.1.1.0.4', k: 3.5 }] } }],
    [{ acct: 'a', p: { px: 1, py: 2, h: 0, bq: [{ i: '5.1.1.0.4', a: 1 }] } }, { acct: 'z', p: { px: 9, py: 9, bq: [{ i: '5.1.1.0.5', a: 1, k: 4 }] } }, { acct: 'y', online: false, p: { bq: [{ i: '5.1.1.0.4', a: 1 }] } }],
    [{ acct: 'c', p: { px: 1, py: 2, in: 1, bq: [{ i: '5.1.1.0.4' }] } }, { acct: 'd', p: { px: 1, py: 2, bq: [{ i: '5.1.1.0.4', c: 1, k: 8 }] } }, { acct: 'e', p: { px: 1, py: 2, bq: [{ i: '5.1.1.0.15' }] } }, { acct: '', p: { px: 1, py: 2, bq: [{ i: '5.1.1.0.4' }] } }],
    [{ acct: 'c', p: { px: 1, py: 2, in: 1, bq: [{ i: '5.1.1.0.4', k: 6 }] } }, { acct: 'B', p: { px: 1, py: 2, in: 0, bq: [{ i: '5.1.1.0.4' }] } }, { acct: 'x', p: { px: '1', py: 2, bq: [{ i: '5.1.1.0.4' }] } }],
  ];
  for (const mates of mateSets) {
    for (const me of ['m', 'A', null]) for (const inside of [0, 1]) add('bountyPackOwner', [me, mates, hk, { px: 1, py: 2 }, inside], bb.bountyPackOwner(me, mates, hk, { px: 1, py: 2 }, inside));
    add('bountyPartyKills', [mates, hk], bb.bountyPartyKills(mates, hk));
  }
  for (const [r, t] of [[{ c: 1, t: 5 }, 5], [{ c: 1, t: 5 }, 6], [{ c: 1 }, 0], [{ c: 0, t: 9 }, 1], [{ c: 1, t: 5.5 }, 1], [null, 1], [{ c: 1, t: 5 }, NaN]]) add('bountyClearPays', [r, t], bb.bountyClearPays(r, t));

  // the journal, the reward's words, the host's small rules
  for (const id of ['bounty:1.2.3.0.5', 'bounty:', 'quest:1', 7, null]) add('isBountyQuestId', [id], bj.isBountyQuestId(id));
  for (const n of ['Iron Longsword', 'Elven Boots', 'Steel Gauntlets', 'Leather Greaves', 'Orcish Helm', ' amulet ', 'GreavesX', '', 'Ebony Boots of Speed']) add('bountyItemName', [{ name: n }], br.bountyItemName({ name: n }));
  add('bountyItemName', [null], br.bountyItemName(null));
  for (const it of [{ name: 'Iron Dagger', maxCondition: 200, currentCondition: 99 }, { name: 'Steel Helm', maxCondition: 0, magic: true }, { name: 'Dwarven Cuirass', maxCondition: 400, currentCondition: 400, rarity: 'rare' },
    { name: 'X', rarity: 'legendary', maxCondition: 3, currentCondition: 1 }, { name: 'Y', enchantments: [1], currentCondition: 'q', maxCondition: 10 }, { name: 'Z', artifact: true }, { name: ' Q ', rarity: 'gilded' }]) {
    add('bountyRewardRows', [45, it], br.bountyRewardRows(45, it));
  }
  for (const p of [null, { kind: 'field', count: 4 }, { kind: 'field', count: 5 }, { kind: 'field', count: 6 }, { kind: 'field', count: 7 }, { kind: 'field', count: 8 }, { kind: 'dungeon', count: 8 }]) {
    add('bountyGroups', [p], bountyGroups(p));
    for (const k of [0, 3, 4, 5, 8]) if (p) add('bountyStage', [p, k], bountyStage(p, k));
  }
  for (const [dx, dz] of [[0, 0], [1, 0], [0, 1], [-1, 0], [0, -1], [3, 3], [-2, 7], [5, -1], [-0.1, -0.1]]) add('compass8', [dx, dz], compass8(dx, dz));
  add('BOUNTY_REFUSALS', [], BOUNTY_REFUSALS);
  for (const modes of [null, { mode: 'exterior' }, { mode: 'dungeon', dungeonLocation: { mapTableData: { longitude: 12345, latitude: 23456 } } }, { mode: 'dungeon', dungeonLocation: { mapTableData: { longitude: -300, latitude: 70000 } } }, { mode: 'dungeon' }, { mode: 'dungeon', dungeonLocation: { mapTableData: { longitude: NaN, latitude: 1 } } }]) {
    add('bountyDungeonPixel', [modes, { x: 7, y: 8 }], bountyDungeonPixel(modes, () => ({ x: 7, y: 8 })));
  }
  for (const k of ['', 'a', '1.2.3.0', 'bounty:farm:x', 'ÿĀ\u{1F600}']) add('farmKeyHash', [k], farms.farmKeyHash(k));
  const farmList = Array.from({ length: 14 }, (_, i) => ({ px: (i * 37) % 23 - 5, py: (i * 11) % 17 - 3, id: i }));
  for (const [px, py, key] of [[0, 0, '1.2.3.0'], [10, 4, '9.9.9.3'], [-4, 7, 'x'], [1500, -20, '400.1500.-20.1']]) {
    add('pickFarm', [farmList, px, py, key], farms.pickFarm(farmList, px, py, key));
    add('pickFarm', [farmList.slice(0, 3), px, py, key], farms.pickFarm(farmList.slice(0, 3), px, py, key));
  }
  add('pickFarm', [[], 0, 0, 'k'], farms.pickFarm([], 0, 0, 'k'));
  for (const id of ['1.2.3.0', '363.120.233.3', '', 'ÿ']) for (const k of [0, 1, 15]) add('farmSpotLocal', [id, k], farms.farmSpotLocal(id, k));
  for (const f of [0, 1, 2, 3, 4, 9]) add('boardRetryMs', [f], sea.boardRetryMs(f));

  // the dungeon pack's lair: 25 to 90 m from the hunter, else the farthest place
  for (const [spots, feet, r] of [
    [[[0, 0, 30], [0, 0, 5], [50, 0, 50], [100, 0, 0]], [0, 0, 0], 0.7],
    [[[0, 0, 3], [0, 0, 5], [200, 3, 1]], [0, 0, 0], 0.1],
    [[[0, 0, 3], [0, 0, -5]], [0, 0, 0], 0.99],
    [[], [0, 0, 0], 0.5],
  ]) {
    const seq = [r, 0.25, 0.5, 0.75, 0.1, 0.9, 0.3, 0.6, 0.2];
    let i = 0;
    const random = () => seq[i++ % seq.length];
    const pool = { spawnLooseFoe: () => ({}), collider: {}, questSpawnSpots: () => spots, foes: [] };
    const place = { env: (o) => o, occupancy: () => () => false, freely: (env) => ({ x: env.playerFeet[0], y: env.playerFeet[1] - 0.9, z: env.playerFeet[2] }), attempts: 1 };
    const got = standBountyDungeonPack({ pool, feet, newCampId: () => 1, place, random }, { mobileType: 0, count: 2 });
    add('bountyDungeonAnchor', [spots, feet, r], got ? [got.dx, got.dz] : null);
  }
  out.cases = cases;

  // ── the hunt's law ──
  const hunt = [];
  const hadd = (name, args, answer) => hunt.push([name, tag(args), tag(answer)]);
  for (const c of [0, 1, 4, 5, 14, 15, 39, 40, 99, 100, 249, 250, 10000, -1, 2.5, NaN]) {
    hadd('huntRungOf', [c], hl.huntRungOf(c));
    hadd('huntNextRung', [c], hl.huntNextRung(c));
    hadd('huntMarksOpen', [c], hl.huntMarksOpen(c));
  }
  hadd('GAME_DAYS_PER_UTC_DAY', [], hl.GAME_DAYS_PER_UTC_DAY);
  const nows = [Date.UTC(2026, 8, 14), Date.UTC(2026, 8, 20, 17, 59, 59, 999), Date.UTC(2026, 8, 20, 18), Date.UTC(2026, 10, 20, 12), Date.UTC(2027, 0, 1), Date.UTC(2026, 0, 1)];
  for (const n of nows) {
    hadd('huntGameDayAt', [n], hl.huntGameDayAt(n));
    hadd('huntWeekAt', [n], hl.huntWeekAt(n));
    const today = hl.huntGameDayAt(n);
    const week = hl.huntWeekAt(n);
    for (const id of [`${today}.1.2.0.5`, `${today - 12}.1.2.0.5`, `${today - 13}.1.2.0.5`, `${today + 1}.1.2.3.15`, `${today + 2}.1.2.0.5`, `${Math.max(0, today)}.-40.4000.1.99`,
      hl.huntMarkId(week, 3, 4, 20), hl.huntMarkId(week - 1, 3, 4, 20), hl.huntMarkId(week - 2, 3, 4, 20), hl.huntMarkId(week + 1, 3, 4, 20), `m.${week}.9000.1.5`, 'junk', null, 5]) {
      hadd('huntClearOf', [id, n], hl.huntClearOf(id, n));
    }
  }
  for (const id of ['m.1.2.3.4', 'm.0.-5.4000.99', 'm.123456.1.1.1', 'm.1.1.1.0', 'm.1.8192.1.1', 'm.-1.1.1.1', '1.2.3.0.5']) hadd('parseHuntMarkId', [id], hl.parseHuntMarkId(id));
  for (const [w, px, py, l] of [[3, 1, 2, 5], [0, -5, 4000, 0], [12, 1, 1, 150], [7, 2, 2, 3.9]]) hadd('huntMarkId', [w, px, py, l], hl.huntMarkId(w, px, py, l));
  for (const l of [1, 3, 4, 5, 6, 9, 10, 12, 14, 15, 16, 17, 30]) for (const s of [null, 0, 1, 3, 4, 6, 10, 14, 15, 2.5]) hadd('huntTierFits', [l, s], hl.huntTierFits(l, s));
  for (let w = -2; w < 60; w++) for (const l of [1, 4, 7, 12, 20]) hadd('huntMarkOf', [w, l], hl.huntMarkOf(w, l));
  for (let w = -1; w < 30; w++) for (let tier = 0; tier < 5; tier++) {
    hadd('huntMarkSeed', [w, tier], hl.huntMarkSeed(w, tier));
    hadd('huntMarkTraits', [w, tier], nm.huntMarkTraits(w, tier));
  }
  for (const [w, px, py] of [[3, 120, 233], [4, 1500, -20], [0, 0, 0]]) {
    hadd('huntMarkSite', [w, px, py, bb.bountySites(px, py, siteOk)], hl.huntMarkSite(w, px, py, bb.bountySites(px, py, siteOk)));
    hadd('huntMarkSite', [w, px, py, []], hl.huntMarkSite(w, px, py, []));
  }
  for (const l of [1, 4, 6, 11, 15, 99]) hadd('huntMarkGold', [l], hl.huntMarkGold(l));
  hadd('MASTERY_MARKS', [], hl.MASTERY_MARKS);
  for (const o of [{}, { clears: 25 }, { clears: 750, masters: ['mining', 'enchanting', 'nope'], serpents: 40, dragons: 1, aethers: 2, firstTame: true, firstAether: true },
    { clears: 299.5, masters: 'mining', serpents: 10, dragons: 1, firstTame: 1, aethers: 1, firstAether: false }]) hadd('masteryMarksOf', [o], hl.masteryMarksOf(o));
  for (const seed of [0, 1, 0xdeadbeef, 4294967295]) {
    const r = (await import('../../../src/systems/eliteFoes.js')).eliteRng(seed);
    hadd('eliteRng', [seed], Array.from({ length: 6 }, () => r()));
  }
  // the marks a peer sees: this week's and last week's, for every tier
  for (const n of [nows[3], nows[4]]) {
    const week = hl.huntWeekAt(n);
    for (const w of [week, week - 1, week - 2]) for (let tier = 0; tier < 5; tier++) {
      const { foe } = hl.huntMarkOf(w, bb.BOUNTY_TIERS[tier].min);
      const mask = (await import('../../../src/systems/bossTraits.js')).bossTraitMask(nm.huntMarkTraits(w, tier));
      hadd('huntMarkSeen', [foe, mask, n], nm.huntMarkSeen(foe, mask, n));
      hadd('huntMarkSeen', [foe, mask + 1, n], nm.huntMarkSeen(foe, mask + 1, n));
    }
    hadd('huntMarkSeen', [999, 3, n], nm.huntMarkSeen(999, 3, n));
    hadd('huntMarkSeen', [0, '3', n], nm.huntMarkSeen(0, '3', n));
  }
  for (const foe of [0, 4, 16, 27, 41, 256, 999]) for (const ni of [null, 0, 5, 15, 16, -1]) {
    hadd('trophyTitle', [foe, ni], tr.trophyTitle(foe, ni));
    hadd('trophyItemName', [foe, ni], tr.trophyItemName(foe, ni));
  }
  for (const it of [{ templateIndex: 601, message: 4, variant: 3 }, { templateIndex: 601, message: 4, variant: 0 }, { templateIndex: 601, message: 2.5 }, { templateIndex: 600, message: 4, variant: 2 }, null]) {
    hadd('trophyTitleOf', [it], tr.trophyTitleOf(it));
  }
  for (const foe of [0, 4, 27, 41]) for (const ni of [null, 3, 16]) {
    const it = tr.mintTrophy(foe, { nameIndex: ni });
    hadd('mintTrophy', [foe, ni], it && { group: it.group, templateIndex: it.templateIndex, variant: it.variant, message: it.message, name: it.name, worldTextureArchive: it.worldTextureArchive });
  }
  for (const foe of [0, 4, 23, 999]) hadd('trophyLine', [foe], hh.trophyLine(foe));
  // a Hunter's prompt at a body
  const body = (foe, tier) => ({ foe, tier, hide: `hide:${foe}` });
  for (const b of [body(4, 2), body(16, 5), body(999, 1)]) {
    for (const o of [{}, { loot: true }, { taken: true }, { counting: true }, { where: 'not in a settlement' }, { steep: true }, { high: 3 }, { high: 2 }, { rank: 20 }, { rank: 70 }, { rank: 70, full: true }]) {
      const plan = hh.huntPlan({ body: b, taken: !!o.taken, counting: !!o.counting, rank: o.rank ?? 55, storesFull: () => !!o.full, high: o.high ?? 0, loot: !!o.loot, where: o.where ?? null, steep: !!o.steep, fullWords: 'Stores full' });
      hadd('huntPlan', [b, o], plan);
    }
  }
  for (const rep of [null, { clean: true }, { torn: true }, { score: 0.95, seconds: 0.2 }, { score: 0.95, seconds: 3 }, { score: 0.2, seconds: 3 }]) hadd('actNote', [rep], hh.huntKind({ book: { state: {} }, bodies: () => [] }).actNote(rep));
  hadd('BODY_STEEPEST_DEG', [], hh.BODY_STEEPEST_DEG);
  hadd('bodyId', [[1, 2, 171, 255, 0, 16]], hh.bodyId((b) => b.set([1, 2, 171, 255, 0, 16])));
  // the gathered log
  for (const r of [null, { fish: { 12: { n: 2, day: 3 }, x: { n: 1, day: 1 }, 123456: { n: 1, day: 1 }, 5: { n: 0, day: 1 }, 6: { n: 1, day: -1 }, 7: { n: 1.5, day: 1 } }, trophies: [1] }, { trophies: { 4: { n: 9, day: 20000 } } }]) hadd('readGathered', [r], gl.readGathered(r));
  {
    gl._resetGatheredForTests(null);
    const steps = [['trophies', 4, 100], ['trophies', 4, 101], ['fish', 900, 3.5], ['fish', 900, 4], ['trophies', -1, 1], ['nope', 1, 1], ['trophies', 2.5, 1], ['fish', 7, -2]];
    const seen = [];
    for (const [k, key, day] of steps) seen.push([k, key, day, gl.noteGathered(k, key, day), gl.gatheredOf('fish'), gl.gatheredOf('trophies')]);
    hadd('noteGathered', [], seen);
  }
  out.hunt = hunt;

  // ── the hunt's book, driven with a fake door, storage and clock ──
  out.book = [];
  for (const script of bookScripts()) out.book.push(await runBook(script));

  // ── the bounty host and the named mark host, driven headless ──
  out.host = await runBountyHost();
  out.marks = await runMarks();

  for (const [k, v] of Object.entries(out)) writeFileSync(join(outDir, `${k}.json`), JSON.stringify(v));
}

// ── the hunt's book ──────────────────────────────────────────────────
function bookScripts() {
  const DAY = 86_400_000;
  const t0 = Date.UTC(2026, 10, 20, 12);
  const today = hl.huntGameDayAt(t0);
  const id = (k, d = today) => `${d}.1.${k}.0.5`;
  const ok = (clears, extra = {}) => ({ ok: true, data: { clears, marks: 1, markDone: false, regions: { 3: 2 }, ...extra } });
  return [
    { name: 'basic', t0, responses: [ok(1), ok(2), { ok: false, error: 'offline' }, ok(3), ok(4)], storage: 'ok',
      steps: [['report', id(1), 3], ['report', id(2), null], ['report', id(3), 2.5], ['tick', 0], ['tick', 25_000], ['state'], ['report', 'bad', null], ['tick', 600_000]] },
    { name: 'dayfull', t0, responses: [{ ok: true, data: { why: 'day-full', clears: 9, account: { day: Math.floor(t0 / DAY) } } }, ok(10), ok(11), ok(12), ok(13)], storage: 'ok',
      steps: [['report', id(1), null], ['report', id(2), 4], ['tick', 30_000], ['tick', DAY], ['tick', DAY + 30_000], ['report', id(3), null]] },
    { name: 'guest', t0, responses: [{ ok: false, error: 'hunt-need-account' }, { ok: false, error: 'hunt-need-account' }, ok(5), ok(6)], storage: 'ok',
      steps: [['report', id(1), null], ['report', id(2), null], ['refresh'], ['tick', 100_000], ['tick', 300_000], ['report', id(4), null]] },
    { name: 'refused', t0, responses: [{ ok: false, error: 'hunt-late' }, { ok: false, error: 'busy' }, ok(7), ok(8), ok(9)], storage: 'broken',
      steps: [['report', id(1), null], ['report', id(2), null], ['tick', 25_000], ['who', 'acct2', 'char9'], ['report', id(5), 1], ['who', 'acct1', 'char1'], ['tick', 50_000]] },
    { name: 'clock', t0, responses: [{ ok: false, error: 'server' }, ok(1), ok(2)], storage: 'ok', preset: { 'acct1:char1': [{ id: id(1, today - 13) }, { id: id(2) }, { id: 7 }, { id: id(3), region: 1.5 }, null] },
      steps: [['tick', 0], ['tick', 13 * 7_200_000], ['tick', 13 * 7_200_000 + 25_000], ['who', 'acct1', null], ['report', id(9), null]] },
    { name: 'many', t0, responses: Array.from({ length: 40 }, () => ({ ok: false, error: 'rate' })), storage: 'ok',
      steps: [...Array.from({ length: 35 }, (_, i) => ['report', id(i + 10), i % 3 ? null : i]), ['tick', 25_000]] },
  ];
}

async function runBook(script) {
  let now = script.t0;
  let account = 'acct1', character = 'char1';
  const calls = [];
  let n = 0;
  const reply = () => script.responses[n++] ?? { ok: false, error: 'offline' };
  const door = {
    account: () => account,
    state: async (c) => { const r = reply(); calls.push({ kind: 'state', character: c, resp: r }); return structuredClone(r); },
    clear: async (c, i, region) => { const r = reply(); calls.push({ kind: 'clear', character: c, id: i, region: region ?? null, resp: r }); return structuredClone(r); },
  };
  const store = new Map();
  if (script.preset) store.set('hunt1.kept', JSON.stringify(script.preset));
  const storage = script.storage === 'broken'
    ? { getItem: (k) => store.get(k) ?? null, setItem: () => { throw new Error('full'); } }
    : { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) };
  const book = createHuntBook({ door, storage, character: () => character, now: () => now });
  const steps = [];
  for (const s of script.steps) {
    calls.length = 0;
    let answer = null;
    if (s[0] === 'report') answer = book.report(s[1], s[2]);
    else if (s[0] === 'tick') { now = script.t0 + s[1]; book.tick(); }
    else if (s[0] === 'refresh') void book.refresh();
    else if (s[0] === 'state') answer = book.state;
    else if (s[0] === 'who') { account = s[1]; character = s[2]; }
    await flush();
    steps.push({ step: tag(s), answer: tag(answer), calls: tag(structuredClone(calls)), state: tag(book.state), closed: book.closed, kept: book.kept(), waitingDay: book.waitingDay(), stored: JSON.parse(store.get('hunt1.kept') ?? 'null') });
  }
  return { name: script.name, t0: script.t0, preset: script.preset ?? null, storage: script.storage, steps };
}

// ── the bounty host ──────────────────────────────────────────────────
async function runBountyHost() {
  let now = 1440 * 400 + 100;
  let level = 5;
  let social = null;
  let outside = null, below = null, pose = null;
  const said = [];
  const notices = [];
  const pool = [];
  /** the pack stand's script: what standPack answers next, by id */
  const standScript = [];
  const stands = [];
  const entity = { gold: 0, items: [] };
  const deps = {
    now: () => now, level: () => level, entity: () => entity, townName, regionAt: () => -1,
    siteOk, dungeonAt, graveyardAt, wildAt: wildOf, placesVersion: () => 'v1',
    playerPixel: () => outside, dungeonPixel: () => below, posePixel: () => pose,
    canStand: () => true, canStandDungeon: () => true,
    standPack: (o) => standOne(o), standDungeonPack: (o) => standOne({ ...o, dungeon: true }),
    foePool: () => pool,
    say: (l) => said.push(l), showNotice: (n) => { notices.push(n); return true; }, openBoardWindow: () => {},
    social: () => social, rolls: (() => { let s = 1; return () => { s = (s * 16807) % 2147483647; return s / 2147483647; }; })(),
    hunt: null,
  };
  function standOne(o) {
    const how = standScript.shift() ?? 'far';
    stands.push({ ...o, how });
    if (how === 'none') return null;
    if (how === 'far') return { far: true, dx: 123.4, dz: -55 };
    const foes = Array.from({ length: o.count }, () => ({ dead: false, corpse: false, entity: { health: 10 } }));
    for (const f of foes) pool.push(f);
    return { foes: Promise.resolve(foes), dx: 30, dz: 40 };
  }
  const host = createBountyHost(deps);
  const town = { px: 120, py: 233, name: 'Daggerfall' };
  const posts = () => host.openBoard(town);
  void posts;
  const steps = [];
  const snap = (op, answer) => {
    const packs = [...host._packs().entries()].map(([k, v]) => [k, v.foes ? v.foes.map((f) => [!!f.dead, !!f._bountyCounted, pool.includes(f)]) : null, v.at ?? null]);
    steps.push(tag({
      op, answer, said: said.splice(0), notices: notices.splice(0).map((n) => ({ title: n.title, heading: n.heading, byMate: n.byMate })),
      stands: stands.splice(0), ledger: structuredClone(host._ledger()), pose: host.poseField(), quest: host.questLogEntries(), farms: host.farmsWanted(),
      marks: host.mapMarks(), held: host.held().map((r) => ({ id: r.id, killed: r.killed, left: r.left, shared: r.shared, from: r.from })), packs,
      board: (() => { let rows = null; deps.openBoardWindow = (w) => { rows = w.rows(); }; host.openBoard(town); return rows.map((r) => ({ id: r.posting.id, state: r.state, mates: r.mates, held: r.held })); })(),
    }));
  };
  const run = async (op, fn) => { const a = fn(); await flush(); snap(op, a ?? null); };
  const tick = () => host.tick(0.5);
  const day = bb.bountyDay(now);
  const id = (slot, lv = level) => bb.bountyId(day, town.px, town.py, slot, lv);
  const P = (i) => bb.postingFromId(i, { name: 'Daggerfall', sites: bb.bountySites(town.px, town.py, siteOk), dungeons: bb.bountyDungeons(town.px, town.py, dungeonAt, graveyardAt), wild: wildOf(town.px, town.py) });

  await run(['take', id(0)], () => host.take(id(0)));
  await run(['take', id(0)], () => host.take(id(0)));
  await run(['take', id(1, 4)], () => host.take(id(1, 4)));
  await run(['take', 'bad'], () => host.take('bad'));
  await run(['share', id(0)], () => host.share(id(0)));
  social = { acct: 'm', inParty: true, mates: [{ acct: 'k', name: 'Kara', p: { lv: 15, px: 1, py: 1 } }, { acct: 'z', name: 'Zed', p: { lv: 1 } }, { acct: 'q', p: {} }] };
  await run(['share', id(0)], () => host.share(id(0)));
  await run(['tick'], tick);
  // walk onto slot 0's pixel: the stand answers far, then none, then a pack
  const p0 = P(id(0));
  outside = { x: p0.target.px, y: p0.target.py }; pose = outside;
  standScript.push('far');
  await run(['tick'], tick);
  await run(['clock', 2], () => host.tick(2));
  standScript.push('none');
  await run(['clock', 2], () => host.tick(2));
  standScript.push('foes');
  await run(['clock', 5], () => host.tick(5));
  // kill the pack's first beasts
  const firstPack = host._packs().get(id(0))?.foes ?? [];
  for (const f of firstPack.slice(0, 2)) { f.dead = true; f.corpse = true; }
  await run(['kill', 2], tick);
  // a mate's pose: they stand the second slot's pack, kill counts, and clear it
  social = { acct: 'm', inParty: true, mates: [{ acct: 'a', name: 'Ann', p: { lv: 5, px: 0, py: 0, bq: [{ i: id(2, 4), s: 1 }, { i: id(1, 5), k: 3, a: 1 }] } }] };
  await run(['tick'], tick);
  social = { acct: 'm', inParty: true, mates: [{ acct: 'a', name: 'Ann', p: { lv: 5, px: 0, py: 0, bq: [{ i: id(1, 5), c: 1, t: now }, { i: id(3, 20), s: 1 }] } }] };
  await run(['tick'], tick);
  // the rest of the first pack falls: the pack is spent, then it stands again for what is left
  for (const f of firstPack) { f.dead = true; f.corpse = !!f.corpse; }
  await run(['kill', 'rest'], tick);
  standScript.push('foes');
  await run(['tick'], tick);
  const second = host._packs().get(id(0))?.foes ?? [];
  for (const f of second) { f.dead = true; f.corpse = true; }
  await run(['kill', 'all'], tick);
  await run(['drop', id(2, 5)], () => host.drop(id(2, 5)));
  await run(['take', id(2, 5)], () => host.take(id(2, 5)));
  await run(['take', id(1, 5)], () => host.take(id(1, 5)));
  social = null;
  now += 1440;
  await run(['clock', 'day'], tick);
  now += 3000;
  await run(['clock', 'two days'], tick);
  // an underground hunt
  level = 12;
  const dPosts = bb.boardPostings({ day: bb.bountyDay(now), px: town.px, py: town.py, name: 'Daggerfall', level, sites: bb.bountySites(town.px, town.py, siteOk), dungeons: bb.bountyDungeons(town.px, town.py, dungeonAt, graveyardAt), wild: wildOf(town.px, town.py) });
  for (const p of dPosts) await run(['take', p.id], () => host.take(p.id));
  for (const p of dPosts) {
    outside = p.kind === 'dungeon' && !p.graveyard ? null : { x: p.target.px, y: p.target.py };
    below = p.kind === 'dungeon' && !p.graveyard ? { x: p.target.px, y: p.target.py } : null;
    pose = below ?? outside;
    standScript.push('foes');
    await run(['tick', p.id], () => host.tick(5));
  }
  await run(['reset'], () => host._reset({ held: [{ id: dPosts[0].id, takenAt: now + 50, killed: 1 }], paid: [], paidIds: ['x'] }));
  await run(['tick'], tick);
  return steps;
}

// ── the named mark ───────────────────────────────────────────────────
async function runMarks() {
  const t0 = Date.UTC(2026, 10, 18, 12);
  let wall = t0;
  let clears = 41;
  let level = 8;
  const said = [], notices = [];
  let outside = null;
  const pool = [];
  const standScript = [];
  const door = {
    account: () => 'acct1',
    state: async () => ({ ok: true, data: { clears, marks: 0, markDone: false, regions: { 2: 7 } } }),
    clear: async () => ({ ok: true, data: { clears: ++clears, marks: 1, markDone: true, regions: { 2: 8 } } }),
  };
  const store = new Map();
  const deps = {
    hunt: { door, storage: { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => store.set(k, v) }, character: () => 'char1', saved: () => {} },
    now: () => 0, wallNow: () => wall, level: () => level, entity: () => ({ items: [] }), townName,
    regionAt: (px) => (px > 1000 ? 2 : -1), sitesFor: (px, py) => bb.bountySites(px, py, siteOk),
    playerPixel: () => outside, canStand: () => true,
    standPack: (o) => { const how = standScript.shift() ?? 'far'; if (how === 'none') return null; if (how === 'far') return { far: true, dx: 1, dz: 1 }; const f = { dead: false, entity: {} }; pool.push(f); return { foes: Promise.resolve([f]), dx: 3, dz: 4 }; },
    foePool: () => pool, say: (l) => said.push(l), notice: (n) => notices.push(n), repaint: () => {},
  };
  const mark = createHuntersMark(deps);
  const steps = [];
  const towns = [{ px: 120, py: 233 }, { px: 1500, py: -20 }];
  const snap = (op, answer) => steps.push(tag({
    op, answer, said: said.splice(0), notices: notices.splice(0).map((n) => ({ title: n.title, heading: n.heading, story: n.story, reward: n.reward })),
    held: mark._held(), done: [...mark._done()], quest: mark.questLogEntries(), marks: mark.mapMarks(),
    boards: towns.map((t) => { const b = mark.boardMark(t); return { rank: mark.boardRank(t), mark: b && { state: b.state, posting: b.posting } }; }),
    book: mark.book.state, kept: mark.book.kept(),
  }));
  const run = async (op, fn) => { const a = fn(); await flush(); snap(op, a ?? null); };
  await run(['start'], () => null);
  await run(['tick'], () => mark.tick(0.5));
  const id0 = hl.huntMarkId(hl.huntWeekAt(wall), 120, 233, level);
  const id1 = hl.huntMarkId(hl.huntWeekAt(wall), 1500, -20, level);
  await run(['take', 'stale'], () => mark.take(hl.huntMarkId(hl.huntWeekAt(wall) - 1, 120, 233, level)));
  await run(['take', id1], () => mark.take(id1));
  await run(['take', id0], () => mark.take(id0));
  await run(['drop', 'x'], () => mark.drop('x'));
  await run(['drop'], () => mark.drop());
  await run(['take', id0], () => mark.take(id0));
  const p = mark.postingOf(id0);
  outside = { x: p.target.px, y: p.target.py };
  standScript.push('far');
  await run(['tick'], () => mark.tick(0.5));
  standScript.push('none');
  await run(['tick', 2], () => mark.tick(2));
  standScript.push('foes');
  await run(['tick', 5], () => mark.tick(5));
  pool[0].dead = true; pool[0].corpse = true;
  await run(['kill'], () => mark.tick(0.5));
  await run(['take', id1], () => mark.take(id1));
  // a new week: the mark opens again; one taken lapses when its week ends
  wall += 7 * 86_400_000;
  const id2 = hl.huntMarkId(hl.huntWeekAt(wall), 1500, -20, 16);
  await run(['tick'], () => mark.tick(0.5));
  await run(['take', id2], () => mark.take(id2));
  wall += 7 * 86_400_000;
  await run(['tick'], () => mark.tick(0.5));
  clears = 3;
  wall += 700_000;
  await run(['tick', 'low'], () => mark.tick(0.5));
  await run(['take', hl.huntMarkId(hl.huntWeekAt(wall), 1500, -20, 16)], () => mark.take(hl.huntMarkId(hl.huntWeekAt(wall), 1500, -20, 16)));
  return { t0, steps };
}
