// The provinces' ground, the Motherlodes, the stations' vouchers, the update notices, moderation's command and lines,
// the card's answering gate and the one-seat lock, held to the JS: client-rs/crates/dfo-netrest/tests/laws_d.rs reads
// fixtures/netrest/laws_d.json. Run: node client-rs/conformance/netrest/laws_d.mjs
import { netCases } from './cases.mjs';
import * as PN from '../../../src/net/provinceNodes.js';
import * as ML from '../../../src/net/motherlodeLaw.js';
import * as ST from '../../../src/net/stationLaw.js';
import * as UN from '../../../src/net/updateNotice.js';
import * as MD from '../../../src/net/moderation.js';
import * as PC from '../../../src/net/profileCard.js';
import * as OS from '../../../src/net/oneSeat.js';

const { add, write } = netCases();
let s0 = 0xd00d;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];

// ── the provinces' ground: every region 0..70, and none past ──
const regions = [...Array(72).keys(), -1, -0, NaN];
for (const r of regions) {
  add('pn.ores', [r], PN.provinceOres(r));
  for (const k of [...PN.RICH_KINDS, 'food']) {
    add('pn.richness', [r, k], PN.richness(r, k));
    add('pn.climates', [r, k, 231], PN.richClimates(r, k, 231));
    add('pn.climates', [r, k, 224], PN.richClimates(r, k, 224));
  }
}
add('pn.consts', [], [PN.RICH_KINDS, PN.PROVINCE_ORE_SLOTS, PN.CYRODIIL_CLIMATE]);

// ── the Motherlodes ──
add('ml.consts', [], [ML.MOTHERLODE_SALT, ML.MOTHERLODES_A_DAY, ML.MOTHERLODE_STRIKERS, ML.MOTHERLODE_SILVER, ML.MOTHERLODE_TIER, ML.MOTHERLODE_RANK,
  ML.MOTHERLODE_THIRD_S, ML.MOTHERLODE_RISE_SPREAD_S, ML.MOTHERLODE_OPEN_S, ML.MOTHERLODE_WARN_S, ML.MOTHERLODE_SENSE_WARN_S, ML.MOTHERLODE_WATCH_S,
  ML.MOTHERLODE_WATCH_AHEAD_S, ML.MOTHERLODE_ORES, ML.MOTHERLODE_CLIMATES, ML.MOTHERLODE_YIELD]);
for (const [i, at] of [[100, 100], [100 - 600, 100], [99 - 600, 100], [130, 100], [131, 100], [100.5, 100], [NaN, 100]]) add('ml.watchOk', [i, at], ML.motherlodeWatchOk(i, at));
for (const key of ['mlode:0:0', 'mlode:20500:2', 'mlode:20500:3', 'mlode:01:0', 'mlode:1234567:1', 'mlode:12345678:1', 'mlode:5:-1', 'mlode:5', 'xlode:5:1', 'mlode:5:1 ']) add('ml.parseKey', [key], ML.parseMotherlodeKey(key));
for (let d = 20400; d < 20460; d++) for (const k of [0, 1, 2]) {
  add('ml.times', [d, k], ML.motherlodeTimes(d, k));
  add('ml.key', [d, k], ML.motherlodeKey(d, k));
  for (const r of [null, 17, 23, 20, 26, 16, 9, 19, 64, 65, 70, 67, 31]) add('ml.ore', [d, k, r], ML.motherlodeOre(d, k, r));
}
for (const c of [223, 224, 231, 232, 233, 0, NaN]) add('ml.ground', [c], ML.motherlodeGround(c));
const climates = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232];
for (let i = 0; i < 80; i++) {
  const cands = Array.from({ length: ri(0, 9) }, () => ({ x: ri(-8300, 8300), y: ri(-8300, 8300), climate: pick(climates), region: pick([null, 17, 23, 64, 65, 70, 5, 26]) }));
  if (rnd() < 0.5) for (let j = 0; j < ri(0, 4); j++) cands.push({ x: ri(0, 999), y: ri(0, 499), climate: pick([226, 230, 224, 225]), region: pick([17, 9, 26]) });
  if (rnd() < 0.2) cands.push({ x: 100, y: -3000, climate: 226, region: 64 }, { x: 1.5, y: 3, climate: 226, region: 1 });
  const day = ri(20000, 21000);
  add('ml.sites', [day, cands], ML.motherlodeSites(day, cands));
}
for (const lode of [null, { opensAt: 100, closesAt: 200 }]) for (const now of [99, 100, 199, 200]) add('ml.open', [lode, now], ML.motherlodeOpen(lode, now));
for (const roll of [0, 1, 2, 3, -1, 1.7, NaN]) for (const clean of [false, true]) add('ml.yield', [roll, clean], ML.motherlodeYield(roll, clean));
for (const s of [false, true]) add('ml.warn', [s], ML.motherlodeWarnS(s));

// ── the stations ──
add('st.fees', [], Object.entries(ST.STATION_FEES));
for (const f of ['alchemy', 'jewel', 'fire', 'toString', '', 5]) { add('st.ok', [f], ST.stationOk(f)); if (typeof f === 'string') add('st.decor', [f], ST.decorStationOf(f)); }
for (const v of [[1, 2], [-(2 ** 31), 0], [-(2 ** 31) - 1, 0], [2 ** 32 - 1, 2 ** 32 - 1], [2 ** 32, 0], [1, -1], [1.5, 2], [1], [1, 2, 3], '1,2', null, ['1', 2]]) add('st.freeRoom', [v], ST.freeRoomOk(v));
const w = '0123456789abcdef', sig = 'a'.repeat(64);
for (const v of [`${w}.forge.50.${sig}`, `${w}.alchemy.25.${sig}`, `${w}.alchemy.50.${sig}`, `${w}.fire.50.${sig}`, `${w}.forge.050.${sig}`, `${w}.Forge.50.${sig}`,
  `${w}.forge.50.${sig}x`, `${w}x.forge.50.${sig}`, `${w}.forge.50`, `${w}.workbench.50.${sig}`, `${w}.toString.50.${sig}`, `${w}.jewel.1234567890.${sig}`, 5, null]) add('st.voucher', [v], ST.voucherParts(v));
add('st.voucherText', [w, 'forge', 50, sig], ST.voucherText(w, 'forge', 50, sig));
for (const id of [w, w.toUpperCase(), w + '0', sig]) { add('st.workId', [id], ST.WORK_ID_RE.test(id)); add('st.sigOk', [id], ST.STATION_SIG_RE.test(id)); }

// ── the update notices: whole sequences on a fresh page ──
add('un.consts', [], [UN.RELAY_RESTART_TEXT, UN.BUILD_UPDATE_TEXT, UN.RELAY_SEEN_MAX, UN.RELAY_NOTICE_MIN_MS, UN.BUILD_POLL_MS, UN.BUILD_FETCH_TIMEOUT_MS]);
const versions = ['a', 'b', ' a ', '', 'x'.repeat(32), 'x'.repeat(33), null, 7, 'c', 'd'];
for (let i = 0; i < 30; i++) {
  UN.resetUpdateNotice();
  const steps = [];
  let now = 1e6;
  const len = i === 0 ? 40 : ri(1, 12);
  for (let j = 0; j < len; j++) {
    const v = i === 0 ? `v${j}` : pick(versions);
    now += pick([0, 1000, 29999, 30000, 60000]);
    steps.push([v, now, UN.relayVersionSeen(v, now)]);
  }
  add('un.relay', [steps], null);
}
for (let i = 0; i < 20; i++) {
  UN.resetUpdateNotice();
  const tags = ['abc', 'def', ' abc', '', 'ghi', null];
  const steps = Array.from({ length: ri(1, 8) }, () => { const l = pick(tags), m = pick(tags); return [l, m, UN.buildUpdateSeen(l, m)]; });
  add('un.build', [steps], null);
}
for (const html of ['<meta name="build-tag" content="abc123">', '<META NAME="build-tag" CONTENT="x">', '<meta content="z" name="build-tag">', '<meta name="build-tag">',
  '<meta name="build-tag" content="">', '<meta name="other" content="q"><meta charset="u" name="build-tag" content="r">', '<metaname="build-tag" content="q">',
  '<meta\tname="build-tag"\tcontent="tabbed">', '<meta name="build-tag" data-content="no">', '', 'nothing', null]) add('un.tagOf', [html], UN.buildTagOf(html));

// ── moderation ──
add('md.consts', [], [MD.MUTE_MAX_MIN, MD.MUTE_DEFAULT_MIN, MD.MUTE_USAGE, MD.muteRangeText()]);
for (const t of ['/mute Bob', '/mute Bob 10', '/MUTE Bob 10', '/mute Gentle Wind 45', '/mute Gentle Wind', '/mute Bob 0', '/mute Bob 10081', '/mute Bob 10080', '/mute',
  '/mute   ', '/unmute', '/unmute Bob Two ', '/mutex Bob', '/mute 12', '/mute Bob 12 34', '/mute Bob x34', '/mute Bob\n12', ' /mute Bob 5 ', 'hello', '/mute Bob 99999999999999999999',
  '/mute\tBob\t7', '/mute Bob 007', '/mute Bo\nb 5', '/mute Bob 1.5']) add('md.parse', [t], MD.parseModCommand(t));
for (const [u, n] of [[0, 100], [100, 100], [101, 100], [160, 100], [161, 100], [100 + 60 * 10080, 100], [NaN, 5]]) add('md.mutedText', [u, n], MD.mutedText(u, n));
{
  const gate = MD.mutedNotices();
  const steps = [];
  for (const [u, t] of [[5, 0], [5, 100], [5, 1999], [5, 2001], [6, 2002], [5, 2003], [5, 9000]]) steps.push([u, t, gate(u, t)]);
  add('md.notices', [steps], null);
}
for (const [name, minutes, carried] of [['Bob', 0, true], ['Bob', 1, true], ['Bob', 45, true], ['Bob', 1, false], ['Bob', 10080, false]]) {
  const r = await MD.muteNamed({ sub: 's', name }, minutes, { links: carried ? [{ sendMuteOrder: () => true }] : [], mute: async () => ({ ok: true, data: { order: 'o' } }), refusal: (e) => e });
  add('md.answer', [name, minutes, carried], r);
}

// ── the card's answering gate ──
add('pc.consts', [], [PC.CARD_WAIT_MS, PC.CARD_ANSWER_MS, PC.CARD_ANSWER_ASKERS_MAX]);
for (let i = 0; i < 12; i++) {
  const max = pick([2, 3, 64]), gate = PC.createCardAnswerGate({ max });
  const steps = [];
  let now = 0;
  for (let j = 0; j < 40; j++) {
    now += pick([0, 500, 1999, 2000, 3000]);
    const who = pick(['a', 'b', 'c', 'd', '', null]);
    const t = rnd() < 0.05 ? NaN : now;
    steps.push([who, t, gate.pass(who, t), gate.size()]);
  }
  add('pc.gate', [max, steps], null);
}

// ── the one-seat lock: a scripted channel ──
class Chan { constructor() { this.sent = []; } postMessage(m) { this.sent.push(m); } close() {} }
for (let i = 0; i < 15; i++) {
  let ch = null, lost = 0, clock = 1000;
  const lock = OS.createSeatLock({ Channel: class extends Chan { constructor() { super(); ch = this; } }, nonce: 'n5', onLost: () => lost++, now: () => clock });
  const steps = [];
  for (let j = 0; j < 14; j++) {
    const r = rnd();
    if (r < 0.25) { clock += pick([0, 5, -5]); lock.claim(); steps.push(['claim', clock, ch.sent.at(-1), lock.held, lost]); }
    else if (r < 0.32) { lock.release(); steps.push(['release', 0, null, lock.held, lost]); }
    else {
      const m = { t: pick(['seat', 'seat', 'other']), n: pick(['n1', 'n9', 'n5', 'n5']), at: pick([clock - 10, clock, clock + 10, 1000, NaN]) };
      const before = ch.sent.length;
      ch.onmessage({ data: m });
      steps.push(['heard', m, ch.sent.length > before ? ch.sent.at(-1) : null, lock.held, lost]);
    }
  }
  add('os.lock', [steps], null);
}
add('os.consts', [], [OS.SEAT_CHANNEL, OS.SEAT_NOTICE, OS.SEAT_MID_TEXT, OS.PLAY_HERE_LABEL]);

console.log('laws_d:', write('laws_d.json'));
