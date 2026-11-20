// Renown's curve and earnings, and the town economy, held to the JS: client-rs/crates/dfo-netrest/tests/laws_b.rs reads
// fixtures/netrest/laws_b.json. Run: node client-rs/conformance/netrest/laws_b.mjs
import { netCases } from './cases.mjs';
import * as RN from '../../../src/net/renown.js';
import * as TE from '../../../src/net/townEconLaw.js';

const { add, write } = netCases();
let s0 = 0x7e3b1;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];
const odd = [0, -0, 1, -1, 2.5, -2.5, 1e9, -1e9, NaN, Infinity, -Infinity, 0.1, 0.5, 1.5, 7, 49, 50, 51, 99, 100];

// ── renown ──
add('rn.consts', [], [RN.RENOWN_MAX, RN.RENOWN_XP_MAX, RN.RENOWN_KILL_XP_PER_LEVEL, RN.RENOWN_KILL_LEVEL_MAX, RN.RENOWN_QUEST_XP_BASE,
  RN.RENOWN_QUEST_XP_PER_LEVEL, RN.RENOWN_QUEST_LEVEL_MAX, RN.RENOWN_OVER_MAX, RN.RENOWN_PARTY_BONUS_PCT, RN.RENOWN_PARTY_COUNT_MAX,
  RN.RENOWN_RATE_PCT, RN.RENOWN_RAID_QUESTS, RN.RENOWN_SERPENT_QUESTS, RN.RENOWN_HP_PER_LEVEL, RN.RENOWN_MP_PER_LEVEL,
  RN.RENOWN_XP_REPORT_MAX, RN.RENOWN_XP_HOUR_MAX, RN.RENOWN_TRACKS_MAX, RN.RENOWN_NAME_MAX, RN.RENOWN_REPORT_MS, RN.RENOWN_COALESCE_MS]);
for (const l of [...odd, ...Array.from({ length: 52 }, (_, i) => i), '12', null]) add('rn.xpFor', [l], RN.renownXpFor(l));
const xps = [...odd, 99, 100, 101, 689, 690, 5509, 5510, 2318659, 2318660, 2318661, 1e12];
for (let i = 0; i < 120; i++) xps.push(ri(0, 2400000));
for (const x of xps) {
  add('rn.forXp', [x], RN.renownForXp(x));
  add('rn.progress', [x], RN.renownProgress(x));
  add('rn.progressText', [x], RN.renownProgressText(x));
}
const renowns = [null, 1, 0, -5, 10, 27, 50, 60, 2.5, NaN, '7'];
for (const fl of [...odd, 3, 30, 31, '5', null]) for (const r of renowns) {
  add('rn.killXp', [fl, r], RN.renownKillXp(fl, r));
  add('rn.questXp', [fl, r], RN.renownQuestXp(fl, r));
}
for (const r of renowns) {
  add('rn.ceiling', [r], RN.renownCeiling(r));
  add('rn.raidXp', [r], RN.renownRaidXp(r));
  add('rn.serpentXp', [r], RN.renownSerpentXp(r));
}
for (const xp of [0, 7, 225, 383, -5, 12.7, NaN, '50', 5000]) for (const n of [1, 2, 8, 9, 0, -1, 3.5, NaN]) add('rn.partyXp', [xp, n], RN.renownPartyXp(xp, n));
for (const r of ['0123456789abcdef', '0123456789ABCDEF', '0123456789abcde', '0123456789abcdef0', 'g123456789abcdef', 7, null]) add('rn.ridOf', [r], RN.renownRidOf(r));
for (const l of [...odd, 12, 50, 51]) add('rn.text', [l], RN.renownText(l));
for (const n of [0, 1, 12, 123, 1234, 12345, 123456, 1234567, 12345678, -1234, 1234.5678, 1e21, NaN]) add('rn.grouped', [n], RN.groupedXp(n));

// ── the town economy ──
add('te.consts', [], [TE.TOWN_BASE, TE.TOWN_PROSPERITY_MAX, TE.TOWN_STANDING_DIV, TE.TOWN_RAID_TERM, TE.TOWN_PLAYERS_MAX, TE.TOWN_SEA_LANE,
  TE.TOWN_SEA_LANES_MAX, TE.TOWN_PRICE_SWING, TE.TOWN_FACTOR_FLOOR, TE.TOWN_DAY_MS, TE.TOWN_SEA_REACH_PX, TE.TOWN_SEA_TICK_S,
  TE.TOWN_ECON_DECAY, TE.TOWN_ECON_DAYS, TE.TOWN_ECON_HALF, TE.TOWN_ECON_KEPT_S, TE.TOWN_ECON_SHARE_LEAST, TE.TOWN_WATCH_CLAIM_MAX,
  TE.TOWN_WITNESS_KIND, TE.TOWN_WITNESS_HOUR, TE.TOWN_PLACE_ID_MIN, TE.TOWN_AUDIT_PAGE, TE.TOWN_AUDIT_CAPITAL_LANE,
  TE.TOWN_TIP_PATRONS_MAX, TE.TOWN_TIP_PATRONS_ROOM, TE.TOWN_CYCLE.map((w) => [w.amp, w.days]), Object.entries(TE.TOWN_EDICT_TERMS),
  TE.TOWN_BANDS, Object.entries(TE.TOWN_ECON_WEIGHTS), Object.entries(TE.TOWN_ECON_CAPS), TE.TOWN_SALE_MODES, TE.TOWN_ECON_TYPES]);
for (const t of [0, 1, 2, 3, -0, -1, 1.5, NaN]) add('te.isTown', [t], TE.isEconTown(t));
for (const l of [0, 1, 2, 3, 4, -1, 2.5, NaN, Infinity]) add('te.seaTerm', [l], TE.townSeaTerm(l));
for (const ms of [0, -1, 86399999, 86400000, 1.7e12, -86400001, NaN]) add('te.dayOf', [ms], TE.townDayOf(ms));
// keys past the Bay too: a pixel's key is only its waves' phase
const keys = [0, 1, 499999, 123456, -7, 4567890, 2 ** 31, -8191 * 1000 - 8191, 1.5];
for (const k of keys) for (const d of [0, 1, 11, 29, 20000, 20384, -3, 1e6]) add('te.cycle', [k, d], TE.townCycle(k, d));
for (let i = 0; i < 80; i++) { const k = ri(-9000000, 9000000), d = ri(19000, 22000); add('te.cycle', [k, d], TE.townCycle(k, d)); }
const seats = [null, {}, { holder: null }, { holder: { standing: 50 } }, { holder: { standing: 100, edict: 'festival' } },
  { holder: { standing: 0, edict: 'levy' } }, { holder: { standing: '80', edict: 'toString' } }, { holder: { edict: 'curfew' } },
  { holder: { standing: 73, edict: 'market-day' } }, { holder: { standing: 12.5, edict: 'open-gates' } }];
for (const s of seats) add('te.seatTerm', [s], TE.townSeatTerm(s));
for (let i = 0; i < 300; i++) {
  const t = { key: ri(-8000000, 500000), type: pick([0, 1, 2, 3]), day: ri(19500, 21000), seat: pick(seats), raided: rnd() < 0.2,
    players: pick([0, 3, 12.5, 30, 45, -2, '7', null]), lanes: pick([0, 1, 2, 3, 5, 1.5]), regional: pick([0, 100, 600, 16000, 50000, -5, '600']) };
  add('te.prosperity', [t], TE.townProsperity(t));
}
for (const p of [...odd, 14.5, 15, 34.4, 35, 64.6, 65, 84.5, 85, 150, -20]) {
  add('te.band', [p], TE.townBandOf(p));
  add('te.buy', [p], TE.townBuyFactor(p));
  add('te.sale', [p], TE.townSaleFactor(p));
  add('te.exchange', [p], TE.townExchangeFactors(p));
  for (const m of ['Buy', 'Repair', 'Sell', 'SellMagic', 'Steal']) for (const sf of [1, 0.85, 0.7, 0.9, 1.1]) add('te.shop', [p, m, sf], TE.townShopFactor(p, m, sf));
  for (const prev of [0, 50, 100, p - 1, NaN]) add('te.econLine', [p, prev], TE.townEconomyLine(p, prev));
  for (const sf of [1, 0.85, 0.7, 0.9, 1.1, 0.95]) add('te.priceLine', [p, sf], TE.townPriceLine(p, sf));
}
for (let p = 0; p <= 100; p++) for (const sf of [1, 0.9, 0.85, 0.75]) add('te.priceLine', [p, sf], TE.townPriceLine(p, sf));
const srcs = ['watch', 'trade', 'raid', 'sea', 'toString', 'nope'];
for (let i = 0; i < 60; i++) {
  const today = ri(100, 200);
  const rows = Array.from({ length: ri(0, 8) }, () => ({ day: today - ri(-2, 16), src: pick(srcs), n: pick([1, 3, 10, 0, -1, 2.5, '4']) }));
  add('te.activity', [rows, today], TE.townActivity(rows, today));
}
add('te.activity', [null, 5], TE.townActivity(null, 5));
add('te.activity', [[{ src: 'watch', n: 1 }, { day: '5', src: 'trade', n: 2 }, null], 5], TE.townActivity([{ src: 'watch', n: 1 }, { day: '5', src: 'trade', n: 2 }, null], 5));
for (const a of [...odd, 150, 1e300]) { add('te.share', [a], TE.townPlayersShare(a)); add('te.shown', [a], TE.townShareShown(a)); }
for (const m of [0, 123456, 0x341 << 20 | 600001, 4294967295, -1, 2 ** 32 + 5, 1.5, NaN]) add('te.pixelId', [m], TE.townPixelIdOf(m));
const reports = [
  { map: 123456 + (7 << 20), px: 456, py: 123, region: 17, location: 4 }, { map: 123456, px: 456, py: 123, region: 17, location: 4 },
  { map: 123457, px: 456, py: 123, region: 17, location: 4 }, { map: 0, px: 0, py: 0, region: 0, location: 0 },
  { map: 123456, px: 456, py: 123, region: 71, location: 4 }, { map: 123456, px: 456, py: 123, region: 17, location: 10000 },
  { map: (0x341 << 20) + 600001, px: 1500, py: -300, region: 64, location: -1000001 }, { map: 600001, px: 8191, py: -8191, region: 70, location: -5 },
  { map: 600001, px: 8192, py: 0, region: 70, location: -5 }, { map: 400000, px: 1500, py: 0, region: 70, location: -5 },
  { map: 600001, px: 1500, py: 0, region: 70, location: 0 }, { map: 600001, px: 1500, py: 0, region: 70, location: -2147483648 },
  { map: '123456', px: 456, py: 123, region: 17, location: 4 }, { map: 123456, px: 456.5, py: 123, region: 17, location: 4 }, null, 7,
  { map: 4294967295, px: 1000, py: 10, region: 3, location: -9 }, { map: 4294967296, px: 456, py: 123, region: 17, location: 4 },
];
for (const r of reports) {
  add('te.reportOf', [r], TE.townReportOf(r));
  const t = TE.townReportOf(r);
  if (t) { const s = TE.townReportText(t); add('te.reportText', [t], s); add('te.parseReport', [s], TE.parseTownReport(s)); }
}
for (const s of ['[123456,456,123,17,4]', '[123456, 456,123,17,4]', '[123456,456,123,17]', '{}', 'nope', '[123456.0,456,123,17,4]', '[1,2,3,4,5]', '[-0,1,2,3,4]']) add('te.parseReport', [s], TE.parseTownReport(s));
for (const [m, l] of [[123, 4], [(0x341 << 20) + 600001, -1], [600001, -1], [(0x341 << 20) + 600001, 0], [0xffffffff, -3]]) add('te.auditRank', [m, l], TE.townAuditRank(m, l));
for (const [p, q] of [[1, 0], [0, 1], [5, 5], [NaN, 3]]) add('te.trend', [p, q], TE.townTrendWord(p, q));
for (const raided of [false, true]) for (const edict of [null, 'festival', 'levy', 'toString', 'market-day', 'open-gates', 'curfew'])
  for (const players of [0, 1, 0.9, 12]) for (const lanes of [0, 2]) add('te.reasonLine', [raided, edict, players, lanes], TE.townReasonLine({ raided, edict, players, lanes }));
const areas = [null, { name: 'Ilessan Hills', tier: 'town', region: 17 }, { name: 'Ilessan Hills', tier: 'town', holder: { guild: { name: 'The Order', tag: 'ORD' } } },
  { name: 'Daggerfall', tier: 'crown', region: 17 }, { name: 'Wayrest', tier: 'crown', region: 23, holder: { guild: { name: 'Gold', tag: 'GLD' } } },
  { name: 'Sentinel', tier: 'crown', region: 20, holder: {} }, { name: 'Odd', tier: 'crown', region: 5 }, { tier: 'town' }];
for (const a of areas) add('te.areaLine', [a], TE.townAreaLine(a));
const pats = [[], [{ name: 'A' }], [{ name: 'A', tag: 'AA' }, { name: 'B' }], [{ name: 'A', tag: 'AA' }, { name: 'B', tag: '' }, { name: 'C' }],
  [{ name: 'A' }, { name: 'B' }, { name: 'C' }, { name: 'D', tag: 'X' }], [{ tag: 'T' }], [{}]];
for (const p of pats) add('te.patronsLine', [p], TE.townPatronsLine(p));
add('te.key', [456, 123], TE.townKeyOf(456, 123));
add('te.key', [-3000, 2500], TE.townKeyOf(-3000, 2500));

console.log('laws_b:', write('laws_b.json'));
