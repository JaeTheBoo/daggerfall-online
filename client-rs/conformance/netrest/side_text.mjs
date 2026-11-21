// A ranked game's receipt, the heralds' card and the journal's pages, held to the JS:
// client-rs/crates/dfo-netrest/tests/side_text.rs reads fixtures/netrest/side_text.json.
// Run: node client-rs/conformance/netrest/side_text.mjs
import { netCases } from './cases.mjs';
import * as IR from '../../../src/net/iliac/iliacReceipt.js';
import { iliacClaimVerdict } from '../../../src/net/iliac/iliacClaims.js';
import * as HC from '../../../src/net/herald/heraldCard.js';
import * as JP from '../../../src/net/journalPage.js';
import * as MB from '../../../src/net/marksBook.js';
import { _b64url } from '../../../src/net/identityToken.js';

const { add, write } = netCases();
let s0 = 0x7e11a;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const ri = (lo, hi) => lo + Math.floor((hi - lo + 1) * rnd());
const pick = (a) => a[ri(0, a.length - 1)];
const ALPH = 'abcAZ09 -_\'.,!<@&>*`é— \t\n';
const str = (n) => Array.from({ length: n }, () => ALPH[ri(0, ALPH.length - 1)]).join('');

// ── the receipt ──
const enc = new TextEncoder();
const b64 = (o) => _b64url.encode(enc.encode(typeof o === 'string' ? o : JSON.stringify(o)));
const good = () => ({ j: '0123456789abcdef', f: ['acct_one', 'acct-two'], r: 0, h: 'holdings', i: 1800000000, e: 1800000000 + 3600 });
const breaks = [
  (c) => c,
  (c) => ({ ...c, r: 2, h: 'draw' }),
  (c) => ({ ...c, r: 1, h: 'left' }),
  (c) => ({ ...c, r: 2 }),
  (c) => ({ ...c, h: 'draw' }),
  (c) => ({ ...c, r: 3 }),
  (c) => ({ ...c, r: '0' }),
  (c) => ({ ...c, r: 1.0, h: 'power' }),
  (c) => ({ ...c, j: '0123456789ABCDEF' }),
  (c) => ({ ...c, j: '0123456789abcde' }),
  (c) => ({ ...c, j: 5 }),
  (c) => ({ ...c, h: 'nope' }),
  (c) => ({ ...c, f: ['acct_one', 'acct_one'] }),
  (c) => ({ ...c, f: ['acct_one'] }),
  (c) => ({ ...c, f: ['acct_one', 'ab'] }),
  (c) => ({ ...c, f: ['acct_one', 'a'.repeat(40)] }),
  (c) => ({ ...c, f: ['acct_one', 'a'.repeat(41)] }),
  (c) => ({ ...c, f: ['acct_one', 'bad id'] }),
  (c) => ({ ...c, f: 'acct_one' }),
  (c) => ({ ...c, e: c.i }),
  (c) => ({ ...c, e: c.i + 7 * 24 * 3600 }),
  (c) => ({ ...c, e: c.i + 7 * 24 * 3600 + 1 }),
  (c) => ({ ...c, i: 1.5 }),
  (c) => ({ ...c, i: 2 ** 53, e: 2 ** 53 + 1 }),
  (c) => ({ ...c, e: '1800003600' }),
  (c) => ({ ...c, a: 'p' }),
  (c) => ({ ...c, w: null }),
  (c) => ({ ...c, l: 0 }),
  (c) => ({ ...c, signed: false }),
  (c) => ({ ...c, extra: 1 }),
];
for (const b of breaks) {
  const c = b(good());
  add('iliac.valid', [c], IR.iliacReceiptValid(c));
  for (const sig of ['', 'AAAA']) {
    const r = `i1.${b64(c)}.${sig}`;
    add('iliac.read', [r], IR.readIliacReceipt(r));
  }
}
for (const c of [null, [], 'x', 5, {}]) add('iliac.valid', [c], IR.iliacReceiptValid(c));
const body = b64(good());
const reads = [
  null, 5, '', 'i1', `i1.${body}`, `i2.${body}.`, `i1.${body}.x.y`, `i1.${body}.`, `i1.${body}.sig`, `i1.%%.`,
  `i1.${b64('not json')}.`, `i1.${b64('[1,2]')}.`, `i1.${b64('null')}.`, `i1.${body}${'A'.repeat(640)}.`,
  `i1.${b64('﻿' + JSON.stringify(good()))}.`, `i1.${body.slice(0, -1)}.`,
];
for (const r of reads) add('iliac.read', [r], IR.readIliacReceipt(r));
const answers = [
  null, {}, { ok: true }, { ok: 1, data: { why: 'guest' } }, { ok: true, data: { why: 'counted' } }, { ok: false },
  { ok: false, error: 'receipt' }, { ok: false, error: 'receipt', why: 'signature' }, { ok: false, error: 'receipt', why: 'clock' },
  { ok: false, error: 'receipt', why: 'expired' }, { ok: false, error: 'net', why: 'expired' }, { ok: 0, error: 'receipt', why: 'future' },
  { ok: '', error: 'receipt', why: 'verify-threw' }, { ok: false, error: 'receipt', why: 5 },
];
for (const a of answers) add('iliac.verdict', [a], iliacClaimVerdict(a));
add('iliac.consts', [], [IR.ILIAC_HOW, IR.ILIAC_RECEIPT_V, IR.ILIAC_RECEIPT_TTL_S, IR.ILIAC_RECEIPT_MAX]);

// ── the heralds' card ──
add('herald.consts', [], [Object.entries(HC.HERALD_FAMILIES).map(([k, f]) => [k, f.name, f.colour, f.thread]),
  ['gate', 'serpent', 'abyss', 'spire', 'ketch', 'nope'].map(HC.heraldCss),
  [HC.HERALD_CONTENT_MAX, HC.HERALD_TITLE_MAX, HC.HERALD_TEXT_MAX, HC.HERALD_FIELDS_MAX, HC.HERALD_FIELD_NAME_MAX,
    HC.HERALD_FIELD_VALUE_MAX, HC.HERALD_FOOTER_MAX, HC.HERALD_EMBED_MAX]]);
const hooks = [
  'https://discord.com/api/webhooks/123/abc', ' https://discordapp.com/api/v10/webhooks/12345678901234567890/a_b-C \n',
  'https://ptb.discord.com/api/v9/webhooks/1/x', 'https://canary.discordapp.com/api/webhooks/1/x',
  'https://discord.com/api/v100/webhooks/1/x', 'https://discord.com/api/webhooks/123456789012345678901/x',
  'https://discord.com/api/webhooks/1/' + 'a'.repeat(128), 'https://discord.com/api/webhooks/1/' + 'a'.repeat(129),
  'http://discord.com/api/webhooks/1/x', 'https://evil.com/api/webhooks/1/x', 'https://discord.com/api/webhooks/1/x/y',
  'https://discord.com/api/webhooks//x', 'https://xptb.discord.com/api/webhooks/1/x', null, undefined, 5, '',
];
for (const h of hooks) add('herald.hook', [h ?? null], HC.heraldWebhook(h));
const roles = ['123456789012345', '1234567890123456789012', ' 123456789012345678 ', '12345678901234a', 123456789012345678, null, ''];
for (const r of roles) add('herald.role', [r], [HC.heraldRole(r), HC.heraldThread(r)]);
for (const [h, t] of [['https://h', null], ['https://h', ''], ['https://h', '123']]) add('herald.url', [h, t], HC.heraldPostUrl(h, t));
const names = ['Ann', '  - -Bran  the  Bold ', '@everyone', '<@&123> Cid', 'a'.repeat(30), '-'.repeat(5), 'Ünïcödé Näme', "O'Neil-Smith", 5, null, true, ['a', 'b'], { a: 1 }];
for (const n of names) add('herald.name', [n], HC.heraldName(n));
for (let i = 0; i < 40; i++) {
  const n = str(ri(0, 40));
  add('herald.name', [n], HC.heraldName(n));
}
for (const ms of [0, 999, 1000, 1799999999999, -1, -1001, 1.5e12 + 0.5]) add('herald.when', [ms], [HC.heraldStamp(ms, 'R'), HC.heraldWhen(ms)]);
const whos = [
  [[], 0], [['Ann'], 0], [['Ann', 'Bran'], 3], [['Ann', '', '@@', 'Cid'], 2], [['Ann'], 2], [['Ann'], 1.5], [['Ann', 'Bran', 'Cid'], 10],
  ['Ann', 4], [null, 4], [['Ann'], null], [['Ann'], '5'], [['Ann'], -3], [[5, 'B'], 9],
];
for (const [ns, n] of whos) add('herald.who', [ns, n], HC.heraldWho(ns, n));
add('herald.who', [['Ann', 'Bran']], HC.heraldWho(['Ann', 'Bran']));
const fams = ['gate', 'serpent', 'abyss', 'spire', 'ketch', 'nope', 5];
for (let i = 0; i < 90; i++) {
  const o = { family: pick(fams), moment: pick(['Omen', 'Slain', '', str(ri(2000, 2100))]), title: str(pick([0, 10, 255, 256, 257, 300])) };
  if (rnd() < 0.7) o.text = rnd() < 0.2 ? pick(['', 0, 7]) : str(pick([10, 4096, 4097, 5000, 7000]));
  if (rnd() < 0.8) {
    o.fields = Array.from({ length: ri(0, 30) }, () => {
      const f = [pick(['When', 'Where', '', ' ', str(ri(1, 300))]), pick(['x', '', '  ', null, false, 0, 12, str(ri(1, 1100))])];
      if (rnd() < 0.3) f.push(pick([false, true, null, 0]));
      return f;
    });
  }
  if (rnd() < 0.5) o.role = pick(['123456789012345678', 'bad', null, 123456789012345678]);
  if (rnd() < 0.4) o.ping = pick(['', 'Ping!', null, str(2100)]);
  const card = HC.heraldCard(o);
  add('herald.card', [o], [card, HC.heraldEmbedSize(card)]);
}
add('herald.size', [null], HC.heraldEmbedSize(null));
add('herald.size', [{ embeds: [{ title: 5, fields: 'x', footer: { text: null } }] }], HC.heraldEmbedSize({ embeds: [{ title: 5, fields: 'x', footer: { text: null } }] }));

// ── the journal's pages ──
for (const e of ['no-words', 'page-long', 'line-long', 'head-long', 'no-page', '']) add('page.refusal', [e], JP.pageRefusalText(e));
for (const [head, lines] of [['', ['a', '', 'b']], ['4E 201', ['x']], ['h', []], ['', []]])
  add('page.letter', [head, lines], JP.letterOfPage({ head, lines }));
for (const [n, h] of [['Ann', 'F'], ['', null], [null, ''], ['Bran', null]])
  add('page.text', [n ?? '', h ?? ''], [JP.pageOfferText(n, h), JP.pageShownText(n), JP.pageTooFarText(n)]);
add('page.consts', [], [JP.PAGE_LETTER_SUBJECT, JP.PAGE_HOLD_MS, JP.PAGE_NOTICE_MS, JP.PAGE_OFFERS_MAX, JP.PAGE_UNSUPPORTED_TEXT,
  JP.PAGE_NO_READERS_TEXT, JP.PAGE_GONE_TEXT]);
for (let run = 0; run < 12; run++) {
  let t = 0;
  const offers = new JP.PageOffers({ now: () => t });
  const got = new Map();
  const ops = [];
  const out = [];
  const ids = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j'];
  for (let k = 0; k < 40; k++) {
    t += pick([0, 1000, 20000, 31000, 200000, 300001]);
    const r = rnd();
    let op, ret = null;
    if (r < 0.45) {
      op = ['offer', pick(ids), { head: '', lines: [str(3)] }, pick(['Ann', '', null]), t];
      ret = offers.offer(op[1], op[2], op[3]);
    } else if (r < 0.75) {
      op = ['get', pick(ids), t];
      const g = offers.get(op[1]);
      if (g) got.set(op[1], [...(got.get(op[1]) ?? []), g.page]);
      ret = g;
    } else if (r < 0.9) {
      op = ['mark', pick(ids), pick(['last', 'first']), t];
      const pages = got.get(op[1]) ?? [];
      if (pages.length) offers.markKept(op[1], op[2] === 'last' ? pages[pages.length - 1] : pages[0]);
    } else if (r < 0.97) {
      op = ['keep', ids.filter(() => rnd() < 0.7), t];
      offers.keepOnly(new Set(op[1]));
    } else {
      op = ['clear', t];
      offers.clear();
    }
    ops.push(op);
    out.push([structuredClone(ret), [...offers.held.keys()]]);
  }
  add('page.offers', [ops], out);
}

// ── the silver book's words ──
add('marks.consts', [], [MB.MARKS_PENDING_KEY, MB.FIND_DROPS, MB.MARKS_FINAL, MB.MARKS_TRIES, MB.MARKS_RETRY_MS,
  Object.entries(MB.FIND_WORDS), MB.FINDS_OWED_MAX, MB.MARKS_OWED_KEY, MB.MARKS_TEXT.kept,
  [MB.MARKS_TEXT.capped, MB.MARKS_TEXT.cappedRaid, MB.MARKS_TEXT.cappedSerpent, MB.MARKS_TEXT.cappedEg]]);
const amounts = [0, 1, 999, 1000, 1234567, 2.5, -1500, 1e21, 0.1234];
for (const a of amounts)
  for (const b of [0, 1240, 1e6]) {
    const g = rnd() < 0.5 ? { name: 'Iron Wolves' } : null;
    add('marks.text', [a, b, g?.name ?? null], [MB.MARKS_TEXT.struck(a, b), MB.MARKS_TEXT.deed(a, g), MB.MARKS_TEXT.contract(a, g),
      MB.MARKS_TEXT.sold(a, b), MB.MARKS_TEXT.settled(a, b), MB.MARKS_TEXT.movedIn(a), MB.MARKS_TEXT.movedOut(a)]);
  }
for (const k of ['corpse', 'pile', 'search', 'gather', 'nope'])
  for (const b of [12, 1.5, null]) add('marks.found', [3, b, k], MB.MARKS_TEXT.found(3, b ?? undefined, k));
for (let i = 0; i < 6; i++) {
  const bytes = Array.from({ length: 15 }, () => ri(0, 255));
  add('marks.rid', [bytes], MB.mintMarksRid((b) => b.set(bytes)));
}

console.log('side_text:', write('side_text.json'));
