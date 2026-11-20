// The chat's stamp (the page's half), the admin's voice switch and the safety law, held to the JS:
// client-rs/crates/dfo-netrest/tests/side_chat.rs reads fixtures/netrest/side_chat.json.
// Run: node client-rs/conformance/netrest/side_chat.mjs
import { netCases } from './cases.mjs';
import * as ST from '../../../src/net/safety/chatStamp.js';
import * as SL from '../../../src/net/safety/safetyLaw.js';
import * as CV from '../../../src/net/chatVoice.js';
import { channelOf, isRegionBus } from '../../../src/net/hubShards.js';
import { _b64url } from '../../../src/net/identityToken.js';
import { getPref, setPref } from '../../../src/systems/uiPrefs.js';

const { add, write } = netCases();
let s0 = 0xc4a7;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));

// ── chatStamp ──
add('stamp.consts', [], [ST.STAMP_V, ST.STAMP_TABS, ST.PUBLIC_TABS]);
const keys = ['chat:world', 'chat:world.0', 'chat:world.15', 'chat:world.16', 'chat:world.03', 'chat:region.5', 'chat:region.70', 'chat:region.71', 'chat:region.05',
  'chat:region.61.3', 'chat:region.62.0', 'chat:region.5.4', 'chat:region.5.0', 'chat:lang.de', 'chat:lang', 'chat:trade', 'chat:lfg', 'town:1234', '', 'chat:region.100'];
for (const k of keys) for (const ch of [undefined, 'party', 'guild', 'x']) add('stamp.tab', [k, ch ?? null], ST.stampTabOf(k, ch));
for (const k of keys) add('stamp.chan', [k], [channelOf(k), isRegionBus(k)]);
const sg = 'A'.repeat(86);
for (const s of [sg, 'A'.repeat(85), sg + 'A', 'A'.repeat(85) + '+', 'a-_'.repeat(28) + 'zz']) add('stamp.re', [s], ST.STAMP_RE.test(s));
const line = { tab: 'world', sub: 'acct_1', name: 'Bob', at: 1700000000000, text: 'hi "there"\n' };
const lines = [line, { ...line, tab: 'odd' }, { ...line, sub: '' }, { ...line, sub: 'x'.repeat(65) }, { ...line, name: 'n'.repeat(64) }, { ...line, at: 0 }, { ...line, at: 1.5 },
  { ...line, at: 2 ** 53 }, { ...line, text: 't'.repeat(512) }, { ...line, text: 't'.repeat(513) }, { ...line, text: '😀'.repeat(256) }, { ...line, text: '😀'.repeat(257) }, null, 'x', { ...line, name: 5 }];
for (const l of lines) add('stamp.line', [l], ST.stampableLine(l));
for (const l of lines.slice(0, 2)) add('stamp.bytes', [l], new TextDecoder().decode(ST.stampBytes(l)));
add('stamp.bytes', [{ ...line, name: 'é\u0001\\' }], new TextDecoder().decode(ST.stampBytes({ ...line, name: 'é\u0001\\' })));

// ── chatVoice ──
add('voice.consts', [], [CV.VOICE_PREF, CV.VOICE_ASK_MS, CV.voiceMeText(), CV.voiceRedText(), CV.voiceAskText(), CV.voiceShownText(), CV.voiceOpenPanelText(), CV.voiceHiddenText()]);
for (const s of ['/red x', '  /x', 'x /y', '', ' /x', '﻿/x', '\u0085/x']) add('voice.cmd', [s], CV.isCommandLine(s));
for (let run = 0; run < 12; run++) {
  setPref(CV.VOICE_PREF, run % 3 ? 'me' : 'red');
  let now = 1000;
  const said = [];
  const glyphs = run % 4 === 3 ? ['x'] : ['dev', 'x'];
  const v = CV.createChatVoice({ glyphs: () => glyphs, say: (tab, text) => said.push([tab, text]), showMe: () => new Promise(() => {}), now: () => now });
  const ops = [];
  for (let k = 0; k < 16; k++) {
    now += [100, 1000, 3999, 5000][ri(0, 3)];
    const r = rnd();
    const tab = ['world', 'party', 'trade', 'local'][ri(0, 3)];
    let out;
    if (r < 0.2) { const h = rnd() < 0.6; v.adopt({ hidden: h }); out = ['adopt', h, tab]; }
    else if (r < 0.5) { const want = rnd() < 0.5 ? 'me' : 'red'; v.pick(want, tab); out = ['pick', want, tab]; }
    else { const text = [' hello ', '/w bob hi', 'x'][ri(0, 2)]; const sent = v.send(tab, text, (tb, tx) => ['sent', tb, tx]); out = ['send', tab, text, sent]; }
    ops.push([out, now, v.mode(), v.asking(), v.hidden(), v.shown(tab), said.splice(0)]);
  }
  add('voice.run', [glyphs, run % 3 ? 'me' : 'red', ops.map((o) => [o[0].slice(0, 3), o[1]])], ops.map((o) => [o[0][3] ?? null, ...o.slice(2)]));
}

// ── safetyLaw ──
add('safety.consts', [], [SL.BLOCKS_MAX, SL.REPORT_REASONS, SL.REPORT_LINES_MAX, SL.REPORT_LINE_AGE_MS, SL.REPORT_LINE_AHEAD_MS, SL.REPORT_PICK_AGE_MS, SL.REPORT_NOTE_MAX,
  SL.LADDER_MIN, SL.LADDER_BAN_AT, SL.STRIKE_WINDOW_S, SL.BAN_DAYS_MAX, SL.BAN_DAYS_DEFAULT, SL.BAN_FOREVER, SL.SAFETY_COMMANDS, SL.modHelpLines(), SL.banRangeText()]);
for (const r of [...SL.REPORT_REASONS, 'nope', 'toString']) add('safety.label', [r], SL.reportReasonLabel(r));
for (const s of [0, 1, 2, 3, 9, -1, 1.9, NaN, '2', null, Infinity]) add('safety.ladder', [s], SL.ladderMinutes(s));
for (const d of [0, 1, 30, 365, -0]) add('safety.until', [d, 1e9], SL.banUntil(d, 1e9));
const now = 1_800_000_000_000;
const L = (sub, at, extra = {}) => ({ tab: 'world', sub, name: 'N', at, text: 't', sg, ...extra });
const bodies = [
  { target: 'acct_1', reason: 'hate', lines: [L('acct_1', now - 1000)] },
  { target: 'acct_1', reason: 'hate', note: '  why  ', lines: [L('other', now - 50), L('acct_1', now - 1000), L('acct_1', now - 1000), L('acct_1', now - 2000, { text: 'b' })] },
  { target: 'acct_1', reason: 'hate', lines: [L('acct_1', now - 25 * 3600 * 1000)] },
  { target: 'acct_1', reason: 'hate', lines: [L('acct_1', now + 61000), L('x2xx', now)] },
  { target: 'acct_1', reason: 'hate', lines: [L('x2xx', now)] },
  { target: 'acct_1', reason: 'nope', lines: [L('acct_1', now)] },
  { target: 'ab', reason: 'hate', lines: [L('acct_1', now)] },
  { target: 'acct_1', reason: 'hate', note: 5, lines: [L('acct_1', now)] },
  { target: 'acct_1', reason: 'hate', note: 'n'.repeat(201), lines: [L('acct_1', now)] },
  { target: 'acct_1', reason: 'hate', lines: [] },
  { target: 'acct_1', reason: 'hate', lines: Array.from({ length: 17 }, () => L('acct_1', now)) },
  { target: 'acct_1', reason: 'hate', lines: [L('acct_1', now, { sg: 'bad' })] },
  { target: 'acct_1', reason: 'hate', lines: [L('acct_1', now, { tab: 'x' })] },
  { target: 'acct_1', reason: 'spam', note: null, lines: [L('acct_1', now - 5), L('acct_1', now - 9), L('acct_1', now + 60000)] },
  null, [], 'x',
];
for (const b of bodies) add('safety.report', [b, now], SL.reportShape(b, now));
const order = (o) => `x.${_b64url.encode(new TextEncoder().encode(JSON.stringify(o)))}.sig`;
for (const o of [order({ o: 'mute' }), order({ o: 'ban' }), order({ o: 'staffcut' }), order({ o: 'kick' }), order([1]), 'x', 'x.@@.y', 5, null, order(null), 'x.e30'])
  add('safety.order', [o], SL.orderKindOf(o));
const cmds = ['/block Bob', '/BLOCK  Bob Smith ', '/blocked', '/blocked extra', '/rules', '/conduct', '/cases', '/modhelp', '/block', '/unblock  ', '/report Bob', '/report Bob hate',
  '/report Bob Smith SPAM', '/report Bob hate: he said x  y', '/report Bob: ' + 'n'.repeat(201), '/report : note', '/report Bob hate:', '/ban Bob', '/ban Bob 7', '/ban Bob Smith perm: cheating   lots',
  '/ban Bob forever', '/ban Bob 0', '/ban Bob 366', '/ban Bob 99999999999999999999', '/ban Bob 007', '/unban Bob', '/strikes Bob', '/case Bob', '/cases x', '/dismiss Bob', '/blockx Bob',
  'hello', '  /report Bob hate ', '/report Bob\nhate', '/report é ÉHATE', '/ban Bob\t12', '/x', '', '/case', '/report Bob x: a　b'];
for (const c of cmds) add('safety.parse', [c], SL.parseSafetyCommand(c));

console.log('side_chat:', write('side_chat.json'));
