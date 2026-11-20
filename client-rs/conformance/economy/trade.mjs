// Player-to-player trade's pure parts (src/net/tradeSession.js): range, the words for a trade's end, and whether an
// offer fits the frame and the commit it rides - the last read off a real TradeSession's setOffer. Writes
// fixtures/economy/trade.json.
import { economyCases } from './cases.mjs';

const src = '../../../src/';
const ts = await import(`${src}net/tradeSession.js`);

const c = economyCases();
let seed = 0x51ade;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];
const int = (lo, hi) => lo + Math.floor(rnd() * (hi - lo + 1));

// ---- range ----
const coord = () => pick([0, -0, 1, -3.25, 4.999, 5, 5.0000001, 1e-9, 123.456, -7e5, int(-20, 20) + rnd(), NaN, Infinity]);
for (let n = 0; n < 500; n++) {
  const p = () =>
    pick([
      () => [coord(), coord(), coord()],
      () => [int(-3, 3) * 1.5, rnd() * 4, -rnd() * 4, 99],
      () => [1, 2],
      () => null,
      () => [1, '2', 3],
    ])();
  const a = p();
  const b = rnd() < 0.5 && Array.isArray(a) ? a.map((x) => (typeof x === 'number' ? x + (rnd() - 0.5) * 8 : x)) : p();
  const max = pick([undefined, 0, 1, 5, 4.99, 100]);
  c.add('range', [a, b, max ?? null], { d: ts.tradeDistance(a, b), near: ts.inTradeRange(a, b, max) });
}

// ---- the words ----
for (const why of ['declined', 'left', 'busy', 'timeout', 'range', 'refused', 'cancelled', 'nope', ''])
  for (const name of [null, 'Mara', 'Ünïcode 名前', "O'Neil"]) c.add('why', [why, name], ts.tradeWhyText(why, name ?? undefined));
for (const name of [null, 'Mara', 'Ünïcode 名前'])
  c.add('words', [name], { refused: ts.tradeRefusedText(name ?? undefined), unreadable: ts.tradeUnreadableText(name ?? undefined) });
c.add('consts', [], {
  OUTBOX_TTL_MS: ts.OUTBOX_TTL_MS,
  ASK_TTL_MS: ts.ASK_TTL_MS,
  COMMIT_WAIT_MS: ts.COMMIT_WAIT_MS,
  OUTBOX_MAX: ts.OUTBOX_MAX,
  REALM_TRADE_REV_BASE: ts.REALM_TRADE_REV_BASE,
  TRADE_RANGE_M: ts.TRADE_RANGE_M,
  OFFER_TOO_BIG_TEXT: ts.OFFER_TOO_BIG_TEXT,
  OLDER_BUILD_TRADE_TEXT: ts.OLDER_BUILD_TRADE_TEXT,
});

// ---- the frame's bytes ----
const word = () => pick(['Sword', 'a "quoted" name', 'tab\there', 'line\nbreak', 'naïve', '名前', '😀 grin', '\u0001', 'back\\slash', '']);
const record = (pad) => ({
  group: pick(['Weapons', 'Armor']),
  templateIndex: int(100, 130),
  material: int(0, 9),
  value: pick([0, 1, 2.5, 1e21, 123456789, -0, 0.1]),
  name: word(),
  ...(pad ? { shortName: 'x'.repeat(pad) } : {}),
  enchantments: rnd() < 0.3 ? [{ type: 5, param: int(0, 100) }] : undefined,
});
for (let n = 0; n < 150; n++) {
  const items = Array.from({ length: int(0, 5) }, () => record(int(0, 40)));
  const g = pick([0, 1, 999, 123456]);
  const data = { k: pick(['offer', 'lock', 'cancel']), r: int(0, 1000000), items, g, to: `p${int(1, 99)}`, s: `s${int(0, 1e6)}` };
  const peer = `peer-${int(1, 999)}`;
  const s = `T${int(0, 99999)}`;
  c.add('bytes', [JSON.parse(JSON.stringify(data)), JSON.parse(JSON.stringify(items)), g, peer, s, data.r], {
    frame: ts.tradeFrameBytes(data),
    commit: ts.tradeCommitBytes({ items, g, to: peer, s, r: data.r }),
  });
}
c.add('bytes', [{}, [], 0, null, 's', 0], { frame: ts.tradeFrameBytes({}), commit: ts.tradeCommitBytes({ items: [], g: 0, s: 's', r: 0 }) });

// ---- an offer at the frame's edge, as setOffer measures it ----
for (let n = 0; n < 160; n++) {
  const count = int(1, 6);
  const target = pick([12100, 12150, 12180, 12200, 12224, 12240, 12288, 12300, 6000, 13000]);
  const items = Array.from({ length: count }, () => record(0));
  const base = JSON.stringify(items).length;
  const pad = Math.max(0, Math.floor((target - base - 120) / count) + int(-30, 30));
  const bare = JSON.parse(JSON.stringify(items)); // the records before their padding: the case carries the pad's length
  for (const it of items) it.shortName = 'y'.repeat(pad);
  const recs = JSON.parse(JSON.stringify(items));
  const gold = pick([0, 7, 99999]);
  const realm = rnd() < 0.3;
  const peer = `peer-${int(1, 9999)}`;
  const sid = `T${int(0, 999999)}`;
  const s = new ts.TradeSession({
    sid,
    me: 'me',
    peer,
    pack: { offerable: () => null, wire: () => recs, gold: () => 1e9 },
    send: () => true,
    escrow: realm ? { hold: () => null } : null,
  });
  const rev = s.rev;
  const ans = s.setOffer(items.map((item) => ({ item, count: 1 })), gold);
  c.add('fits', [bare, pad, gold, peer, sid, rev], ans.ok === true ? true : ans.why === ts.OFFER_TOO_BIG_TEXT ? false : ans.why);
}

console.log(`trade.json: ${c.write('trade.json')} cases`);
