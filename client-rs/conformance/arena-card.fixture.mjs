// The tavern cards' client rules as the JS answers them: the cards' law (Hold'em hands played out by a seeded policy), the
// patrons' weighing, the offline evening clocked forward, the relay's table as a client folds its frames (frames made by
// the relay's own table, net/holdemTable.js), the relay frames' validators, the cash-out receipt's reader, the stakes'
// book, a card's worth and customs, where cards come from, and the panel's words. crates/dfo-arena/tests/card.rs replays
// each from the same seeds and must answer the same. Every random draw is xorshift128 on 32-bit words, drawn the same way
// on both sides; every non-integer number is written as its IEEE bits.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as law from '../../src/net/card/cardLaw.js';
import * as pat from '../../src/systems/card/cardPatrons.js';
import * as ses from '../../src/systems/card/cardTableSession.js';
import { RemoteCardTable, SIT_REFUSALS } from '../../src/systems/card/cardRemoteTable.js';
import * as ht from '../../src/net/holdemTable.js';
import * as rc from '../../src/net/card/cardReceipt.js';
import * as stk from '../../src/net/card/cardStakes.js';
import * as worth from '../../src/net/card/cardWorthLaw.js';
import { carriedItemLists } from '../../src/net/realm/realmGoldLaw.js';
import * as src from '../../src/systems/card/cardSources.js';
import { ILIAC_CARDS, STARTER_DECK } from '../../src/net/iliac/iliacCards.js';
import * as hud from '../../src/ui/card/cardTableHud.js';
import { DECK_REFUSAL_WORDS, copiesAllowed } from '../../src/ui/card/cardBinderPage.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'arena-card');
mkdirSync(out, { recursive: true });
const save = (name, v) => writeFileSync(join(out, `${name}.json`), JSON.stringify(v));

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));

/** The table panel's model at a step: its flags drawn off the step's number (written down beside it), its card faces as
 *  card ids (-1 face down - the faces' words are the render crate's). */
const faceIds = (cs) => cs.map((c) => (c.back ? -1 : c.card));
function hudOf(i, view, legal, phase, why, online) {
  const params = {
    phase, why, stakes: view?.stakes ?? { sb: 5, bb: 10 }, friendly: i % 3 === 0, gold: i % 7 === 0, online,
    topUp: i % 5 === 0 ? 40 : null, iliac: i % 2 === 1, gambit: i % 4 === 1, packPrice: i % 6 === 0 ? 55 : null,
    staking: i % 9 === 0, log: Array.from({ length: i % 9 }, (_, k) => `line ${k}`), refused: null,
  };
  const m = hud.cardHudModel({ ...params, view, legal });
  return { params, model: { ...m, seats: m.seats?.map((x) => ({ ...x, cards: faceIds(x.cards) })), board: m.board && faceIds(m.board) } };
}

/** xorshift128 on 32-bit words: a uint32 a draw. tests/card.rs has its twin. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123 ^ Math.imul(seed, 0x9e3779b9);
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return d >>> 0;
  };
}
/** The same stream as Math.random: a uint32 over 2^32. */
const unitRng = (seed) => {
  const r = rng(seed);
  return () => r() / 4294967296;
};

// ── THE LAW ─────────────────────────────────────────────────────────────────────────────────────────────────────

const lawOut = {};
lawOut.cardText = Array.from({ length: 56 }, (_, i) => law.cardText(i - 2));
lawOut.parseCard = ['As', 'td', 'TD', '2c', '2C', 'Ax', '1s', 'A', 'Asd', '', 'kh', '9S', 'Qs'].map((t) => [t, law.parseCard(t)]);
lawOut.shuffles = [1, 2, 3, 99, 12345].map((seed) => ({ seed, deck: law.shuffleDeck(rng(seed)) }));
// hands: random 5..7 cards, their best five
{
  const r = rng(7);
  lawOut.best = [];
  for (let n = 0; n < 400; n++) {
    const k = 5 + (n % 3);
    const deck = law.shuffleDeck(r);
    const cards = deck.slice(0, k);
    lawOut.best.push({ cards, best: law.bestHand(cards) });
  }
  // made hands that sort out the categories' edges
  for (const t of [
    'As Ks Qs Js Ts', 'As 2s 3s 4s 5s', 'Ad 2c 3h 4s 5s', 'Ah Kd Qc Js Tc', 'Ah Ad Ac As Kd', '2h 2d 2c 3s 3d',
    '2h 2d 3c 3s 4d', '2h 2d 3c 5s 4d', '2h 7d 3c 5s 4d', 'Kh Kd Kc 2s 3d', '9h 9d 9c 9s 9d', '3h 4h 5h 6h 8h',
  ]) {
    const cards = t.split(' ').map(law.parseCard);
    lawOut.best.push({ cards, best: law.bestHand(cards) });
  }
  lawOut.bestShort = law.bestHand([1, 2, 3, 4]);
}
// side pots
{
  const r = rng(11);
  lawOut.pots = [];
  for (let n = 0; n < 300; n++) {
    const k = 2 + (r() % 5);
    const totals = Array.from({ length: k }, () => [0, 0, 1, 5, 10, 10, 25, 100][r() % 8]);
    const folded = Array.from({ length: k }, () => r() % 3 === 0);
    lawOut.pots.push({ totals, folded, pots: law.sidePots(totals, folded) });
  }
}
// refused tables
{
  const deck = law.freshDeck();
  const ok = { seats: [{ id: 'a', stack: 100 }, { id: 'b', stack: 100 }], button: 0, sb: 1, bb: 2, deck };
  const cases = [
    { ...ok },
    { ...ok, seats: [{ id: 'a', stack: 100 }] },
    { ...ok, seats: Array.from({ length: 7 }, (_, i) => ({ id: 's' + i, stack: 10 })) },
    { ...ok, seats: [{ id: 'a', stack: 100 }, { id: 'a', stack: 100 }] },
    { ...ok, seats: [{ id: '', stack: 100 }, { id: 'b', stack: 100 }] },
    { ...ok, seats: [{ id: 'a', stack: 0 }, { id: 'b', stack: 100 }] },
    { ...ok, seats: [{ id: 'a', stack: 1.5 }, { id: 'b', stack: 100 }] },
    { ...ok, seats: [{ id: 'a', stack: -3 }, { id: 'b', stack: 100 }] },
    { ...ok, seats: [{ id: 'a', stack: 2 ** 53 }, { id: 'b', stack: 100 }] },
    { ...ok, sb: 0 },
    { ...ok, sb: 3, bb: 2 },
    { ...ok, sb: 1.5, bb: 2 },
    { ...ok, button: -1 },
    { ...ok, button: 2 },
    { ...ok, button: 0.5 },
    { ...ok, deck: deck.slice(1) },
    { ...ok, deck: [0, ...deck.slice(1, 51), 0] },
    { ...ok, deck: [...deck.slice(0, 51), 52] },
    { ...ok, seats: [{ id: 'a', stack: 1 }, { id: 'b', stack: 1 }] },
    { ...ok, seats: [{ id: 'a', stack: 1 }, { id: 'b', stack: 3 }, { id: 'c', stack: 2 }], sb: 2, bb: 4 },
  ];
  lawOut.newHand = cases.map((c) => ({ in: c, out: law.newHand(c) }));
}
// hands played out: a seeded policy, illegal words and out-of-turn folds mixed in
const STACKS = [1, 2, 3, 5, 13, 40, 100, 200, 1000];
function playHands(seed, count) {
  const r = rng(seed);
  const hands = [];
  for (let h = 0; h < count; h++) {
    const n = 2 + (r() % 5);
    const seats = Array.from({ length: n }, (_, i) => ({ id: 's' + i, stack: STACKS[r() % STACKS.length] }));
    const sb = 1 + (r() % 3);
    const bb = sb + (r() % 4);
    const button = r() % n;
    const deck = law.shuffleDeck(r);
    let st = law.newHand({ seats, button, sb, bb, deck });
    const steps = [];
    while (st && !st.result && steps.length < 120) {
      const x = r() % 24;
      if (x === 0) {
        const seat = r() % n;
        const next = law.foldSeat(st, seat);
        steps.push({ op: 'foldSeat', seat, ok: !!next, toAct: next?.toAct ?? null });
        if (next) st = next;
        continue;
      }
      if (x === 1) {
        const seat = (st.toAct + 1 + (r() % (n - 1))) % n;
        const action = { type: ['check', 'call', 'fold'][r() % 3] };
        steps.push({ op: 'act', seat, action, ok: !!law.act(st, seat, action) });
        continue;
      }
      if (x === 2) {
        const a = law.timeoutAction(st);
        const next = law.act(st, st.toAct, a);
        steps.push({ op: 'timeout', action: a, ok: !!next, toAct: next?.toAct ?? null });
        if (next) st = next;
        continue;
      }
      const seat = st.toAct;
      const legal = law.legalActions(st, seat);
      let action;
      const y = r() % 10;
      if (y === 0) action = { type: 'fold' };
      else if (y < 4 && legal.raise) {
        const span = legal.raise.max - legal.raise.min;
        const z = r() % 8;
        const to = z === 0 ? legal.raise.min - 1 : z === 1 ? legal.raise.max + 1 : z === 2 ? legal.raise.min + 0.5 : legal.raise.min + (span > 0 ? r() % (span + 1) : 0);
        action = { type: 'raise', to };
      } else if (y === 4) action = { type: 'bogus' };
      else action = legal.check ? { type: 'check' } : { type: 'call' };
      const next = law.act(st, seat, action);
      steps.push({ op: 'act', seat, action, legal, ok: !!next, toAct: next?.toAct ?? null, street: next?.street ?? null });
      if (next) st = next;
    }
    hands.push({
      in: { seats, button, sb, bb, deck },
      steps,
      final: st,
      views: st ? [-1, h % n].map((i) => law.viewFor(st, i)) : null,
      timeout: law.timeoutAction(st),
    });
  }
  return hands;
}
lawOut.hands = playHands(2024, 50);
save('law', lawOut);

// ── THE PATRONS ─────────────────────────────────────────────────────────────────────────────────────────────────

const patOut = { chen: [], equity: [], decisions: [] };
for (let a = 0; a < 52; a++) for (let b = a + 1; b < 52; b++) patOut.chen.push(pat.chenScore([a, b]));
{
  const r = rng(31);
  for (let n = 0; n < 40; n++) {
    const deck = law.shuffleDeck(r);
    const boardLen = [0, 3, 4, 5][n % 4];
    const opp = n % 5;
    const dead = n % 7 === 0 ? deck.slice(10, 12) : [];
    const seed = 1000 + n;
    const draws = rng(seed);
    const e = pat.equity(deck.slice(0, 2), deck.slice(2, 2 + boardLen), opp, draws, 30, dead);
    patOut.equity.push({ hole: deck.slice(0, 2), board: deck.slice(2, 2 + boardLen), opp, dead, seed, e: hex(e), next: draws() });
  }
}
// decisions at states reached in played hands
{
  const r = rng(77);
  const tempers = Object.keys(pat.PATRON_TEMPERS);
  for (let n = 0; n < 120; n++) {
    const k = 2 + (r() % 5);
    const seats = Array.from({ length: k }, (_, i) => ({ id: 'p' + i, stack: STACKS[3 + (r() % 6)] }));
    let st = law.newHand({ seats, button: r() % k, sb: 1, bb: 2, deck: law.shuffleDeck(r) });
    const streets = r() % 4;
    for (let g = 0; g < 40 && st && !st.result && law.STREETS.indexOf(st.street) < streets; g++) {
      const l = law.legalActions(st, st.toAct);
      st = law.act(st, st.toAct, l.check ? { type: 'check' } : { type: 'call' }) ?? st;
    }
    if (!st || st.result) continue;
    const seat = st.toAct;
    const view = law.viewFor(st, seat);
    const legal = law.legalActions(st, seat);
    const temper = tempers[n % 3];
    const seed = 5000 + n;
    const draws = rng(seed);
    const d = pat.patronDecision({ view, seat, legal, temper: pat.PATRON_TEMPERS[temper], rand32: draws, samples: 40 });
    patOut.decisions.push({ view, seat, legal, temper, seed, d, next: draws() });
  }
}
save('patrons', patOut);

// ── THE EVENING ─────────────────────────────────────────────────────────────────────────────────────────────────

const sesOut = {};
sesOut.stakesFor = [-5, 0, 1, 6.4, 6.5, 7, 7.5, 8, 13, 13.6, 14, 20, 21, 1e9, NaN, '12', null].map((q) => [q === null || typeof q === 'string' ? q : Number.isNaN(q) ? 'NaN' : q, ses.stakesFor(q)]);
sesOut.buyInRange = [[0, 2], [39, 2], [40, 2], [199.9, 2], [500, 10], [10000, 50], [-1, 2], [400.7, 10]].map(([g, bb]) => [g, bb, ses.buyInRange(g, { bb })]);
sesOut.settleMs = [[0, false], [1, false], [2, true], [4, false], [12, true], [3, true]].map(([c, t]) => [c, t, ses.settleMs(c, t)]);
sesOut.seatPatrons = [
  [['Ana', 'Bo', 'Cy'], 2, 1, 6],
  [['Ana', 'Bo', 'Cy', 'Di', 'Ed', 'Fi', 'Gu'], 10, 2, 6],
  [['Ana', 'Bo'], 50, 3, 2],
  [[], 2, 4, 6],
  [['Ana'], 2, 5, 0],
].map(([names, bb, seed, seats]) => ({ names, bb, seed, seats, out: ses.seatPatrons(names, { bb }, rng(seed), seats) }));
{
  const names = ['Ana', 'Bo', 'Cy'];
  const book = {
    'b:1': { day: 5, bb: 2, purses: [100, 0, 30], tempers: ['loose', null, 'nope'] },
    'b:2': { day: 4, bb: 10, purses: [1.7, -3, 2 ** 60], tempers: [] },
    'b:3': { day: 5, bb: 2, purses: [50] },
  };
  sesOut.regularsFor = [
    ['b:1', 5, 2], ['b:1', 6, 2], ['b:1', 5, 10], ['b:2', 4, 10], ['b:3', 5, 2], ['none', 5, 2],
  ].map(([key, day, bb], i) => ({ book, key, day, bb, names, seed: 40 + i, out: ses.regularsFor(book, key, day, names, { bb }, rng(40 + i)) }));
  const seatsAfter = [
    { name: 'You', stack: 90, kind: 'player' },
    { name: 'Ana', stack: 0, temper: 'tight', kind: 'patron' },
    { name: 'Cy', stack: 77, temper: 'bluffer', kind: 'patron' },
  ];
  let b = {};
  sesOut.regularsAfter = [];
  for (let i = 0; i < 30; i++) {
    const key = `t${i % 27}`;
    const day = 1 + (i % 9);
    const stakes = { bb: [2, 10][i % 2] };
    b = ses.regularsAfter(b, key, day, names, stakes, i % 4 ? seatsAfter : []);
    sesOut.regularsAfter.push({ key, day, bb: stakes.bb, empty: i % 4 === 0, entries: Object.entries(b) });
  }
  sesOut.restore = [
    null, [], 5, { a: null }, { a: { day: 1, bb: 2, purses: [1, '7', -4, 2.9, 'x', null], tempers: ['tight', 'x', null] } },
    { a: { day: 1.5, bb: 2, purses: [] } }, { a: { day: 1, bb: 2, purses: [1, 2, 3, 4, 5, 6, 7] } }, { a: { day: 1, bb: 2, purses: [3], tempers: 'loose' } },
  ].map((raw) => ({ raw, out: ses.regularsBookRestore(raw) }));
}
// whole evenings, the clock moved on and the player playing by a policy of his own
{
  sesOut.evenings = [];
  const NAMES = ['Ana', 'Bo', 'Cy', 'Di', 'Ed'];
  for (let e = 0; e < 8; e++) {
    const seed = 900 + e;
    const r = rng(seed);
    const p = rng(seed + 50000);
    const stakes = ses.stakesFor(1 + (e * 3) % 20);
    const names = NAMES.slice(0, 1 + (e % 5));
    const patrons = ses.seatPatrons(names, stakes, r);
    const buy = stakes.bb * [20, 40, 100, 3][e % 4];
    const s = new ses.CardTableSession({ player: { id: 'me', name: 'You', stack: buy }, patrons, stakes, rand32: r, now: 0 });
    const steps = [];
    let now = 0;
    for (let i = 0; i < 120 && !s.over; i++) {
      now += 200 + (p() % 2400);
      s.tick(now);
      const legal = s.legal();
      let action = null, ok = null, left = null;
      if (legal && p() % 2 === 0) {
        const y = p() % 6;
        action = y === 0 ? { type: 'fold' } : y < 3 && legal.raise ? { type: 'raise', to: legal.raise.min + (p() % (legal.raise.max - legal.raise.min + 1)) } : legal.check ? { type: 'check' } : { type: 'call' };
        ok = s.playerAct(action, now);
      }
      if (p() % 300 === 0) left = s.leave(now);
      steps.push({ now, legal, action, ok, left, events: s.drain(), ...(i % 25 === 0 ? { view: s.view() } : {}), ...(i % 4 === 1 ? { hud: hudOf(i, s.view(), s.legal(), s.over ? 'over' : 'playing', s.over) } : {}) });
    }
    sesOut.evenings.push({ seed, stakes, buy, patrons, steps, view: s.view(), legalAtEnd: s.legal(), liveSeats: s.liveSeats() });
  }
}
save('session', sesOut);

// ── THE RELAY'S TABLE, AS THIS CLIENT SEES IT ───────────────────────────────────────────────────────────────────

const remoteOut = { runs: [] };
function relayRun(seed, me, chair, opts = {}) {
  const r = rng(seed);
  const p = rng(seed + 7);
  const t = ht.newTable({ chairs: 4, bb: 10 });
  const client = new RemoteCardTable({ myId: me, chair });
  let said = null, n = -1;
  const frames = [];
  const send = (msgs, now) => {
    for (const { to, frame: f } of msgs) {
      if (to !== null && to !== me) continue;
      let frame = f;
      if (to == null && f.state) {
        n++;
        const delta = opts.noDelta ? null : ht.stateDelta(said, f.state);
        said = f.state;
        frame = delta ? { events: f.events, delta, n } : { ...f, n };
        if (opts.skip && n === opts.skip) continue; // a frame this socket never heard
      } else if (f.state) frame = { ...f, n }; // a look: whole, at the number the room was last told
      const local = now + 12345 + (p() % 50);
      frames.push({ t: 'holdem', table: 0, now, ...structuredClone(frame), at: local });
    }
  };
  let now = 1000;
  const people = ['ann', 'bob', 'cat', me];
  if (opts.late) {
    // the client arrives mid-hand: its first frame is the relay's look
    for (const id of people.slice(0, 3)) send(ht.sit(t, { id, name: id.toUpperCase(), chair: people.indexOf(id), now }), now);
    frames.length = 0;
    for (let g = 0; g < 6; g++) { now += 3000; send(ht.tick(t, now, r), now); }
    frames.length = 0;
    send(ht.tableLook(t, me, now), now);
  }
  if (opts.refuse) send([{ to: me, frame: { error: opts.refuse } }], now);
  if (opts.otherFirst) send(ht.sit(t, { id: 'zed', name: 'Zed', chair, now }), now);
  for (const id of people) {
    if (opts.late && id !== me) continue;
    const m = ht.sit(t, { id, name: id.toUpperCase(), chair: people.indexOf(id), now });
    if (Array.isArray(m)) send(m, now);
    else if (id === me) send([{ to: me, frame: { error: m } }], now);
  }
  for (let i = 0; i < 32; i++) {
    now += 500 + (p() % 3000);
    send(ht.tick(t, now, r), now);
    if (t.hand && t.hand.toAct >= 0) {
      const id = t.seats[t.handSeats[t.hand.toAct]].id;
      const l = law.legalActions(t.hand, t.hand.toAct);
      const y = p() % 5;
      const action = y === 0 ? { type: 'fold' } : y === 1 && l.raise ? { type: 'raise', to: l.raise.min } : l.check ? { type: 'check' } : { type: 'call' };
      const m = ht.actAt(t, { id, action, now });
      if (Array.isArray(m)) send(m, now);
    }
    if (opts.skip && i === 20) send(ht.tableLook(t, me, now), now); // the client asks for the whole
    if (opts.standAt === i) send(ht.stand(t, { id: me, now }), now);
    if (i === 18) send([{ to: me, frame: { error: 'not your turn' } }], now);
  }
  // the client reads every frame, in order
  const steps = frames.map((f, i) => {
    client.ingest(f);
    return {
      chair: client.chair,
      confirmed: client.confirmed,
      lost: client.lost,
      error: client.error,
      needLook: client.needLook,
      n: client.n,
      said: client.said,
      seenHand: client.seenHand,
      seated: client.seated,
      legal: client.legal(),
      ...(i % 9 === 0 || i === frames.length - 1 ? { view: client.view() } : {}),
      holes: [client.holeOf(client.chair, 0), client.holeOf(client.chair, 1), client.holeOf(client.chair, 2), client.holeOf(0, 0)],
      clock: client.clockLeft(f.at + 1000),
      events: client.drain(),
      ...(i % 3 === 0 ? { hud: hudOf(i, client.view(), client.legal(), client.lost ? 'over' : 'playing', client.lost?.why ?? null, { waiting: client.seated < 2, clock: (i % 3) * 7, error: client.error, ...(i % 4 ? {} : { regulars: false }), gold: false }) } : {}),
    };
  });
  return { me, chair, frames, steps };
}
remoteOut.runs.push(relayRun(1, 'me', 3));
remoteOut.runs.push(relayRun(2, 'me', 3, { standAt: 20 }));
remoteOut.runs.push(relayRun(3, 'me', 2, { otherFirst: true }));
remoteOut.runs.push(relayRun(4, 'me', 3, { refuse: 'busy' }));
remoteOut.runs.push(relayRun(5, 'me', 3, { skip: 6 }));
remoteOut.runs.push(relayRun(6, 'me', 3, { late: true }));
remoteOut.runs.push(relayRun(7, 'me', -1, { noDelta: true }));
remoteOut.runs.push(relayRun(8, 'me', 3, { refuse: 'other game' }));
remoteOut.sitRefusals = SIT_REFUSALS;
save('remote', remoteOut);

// ── THE RELAY'S WORDS ───────────────────────────────────────────────────────────────────────────────────────────

{
  const ins = [
    null, 5, {}, { op: 'sit' }, { op: 'sit', table: 0, chair: 1, chairs: 4, bb: 10 }, { op: 'sit', table: 0, chair: 4, chairs: 4, bb: 10 },
    { op: 'sit', table: 15, chair: 0, chairs: 2, bb: 2, stake: 'xyz' }, { op: 'sit', table: 16, chair: 0, chairs: 2, bb: 2 },
    { op: 'sit', table: 0, chair: 0, chairs: 2, bb: 3 }, { op: 'sit', table: 0, chair: 0, chairs: 7, bb: 2 },
    { op: 'sit', table: 0, chair: 0, chairs: 2, bb: 2, stake: '' }, { op: 'sit', table: 0, chair: 0, chairs: 2, bb: 2, stake: 'x'.repeat(1025) },
    { op: 'sit', table: 0, chair: 0.5, chairs: 2, bb: 2 }, { op: 'sit', table: -1, chair: 0, chairs: 2, bb: 2 },
    { op: 'stand', table: 3, extra: 1 }, { op: 'look', table: 2 }, { op: 'void', table: 0, stake: 'abc' }, { op: 'void', table: 0 },
    { op: 'topup', table: 0, stake: 'abc' }, { op: 'ack', table: 0, j: 'abcdefgh12345678' }, { op: 'ack', table: 0, j: 'ABCDEFGH12345678' },
    { op: 'ack', table: 0, j: 'abc' }, { op: 'act', table: 0, action: { type: 'raise', to: 20, x: 1 } }, { op: 'act', table: 0, action: { type: 'raise', to: -1 } },
    { op: 'act', table: 0, action: { type: 'raise' } }, { op: 'act', table: 0, action: { type: 'call', to: 3 } }, { op: 'act', table: 0, action: { type: 'shove' } },
    { op: 'act', table: 0 }, { op: 'dance', table: 0 },
  ];
  const outs = [
    null, {}, { table: 0, error: 'taken' }, { table: 0, error: 'x'.repeat(41) }, { table: 0, n: -1, events: [] }, { table: 0, cashout: 'c1.x.' },
    { table: 0, cashout: 5 }, { table: 0, hole: { handNo: 1, cards: [0, 51] } }, { table: 0, hole: { handNo: 1, cards: [0, 52] } },
    { table: 0, hole: { handNo: 1, cards: [0] } }, { table: 0, turn: { handNo: 2, legal: {}, clockAt: 5 } }, { table: 0, turn: { handNo: 2, legal: null, clockAt: 5 } },
    { table: 0, events: [], delta: { bb: 10 } }, { table: 0, events: [], delta: { bb: 11 } }, { table: 0, events: [], delta: { zz: 1 } },
    { table: 0, events: [], delta: { chairs: 7 } }, { table: 0, events: [], delta: { seats: [null, { id: 'a', name: 'A', stack: 3 }] } },
    { table: 0, events: [], delta: { seats: [{ id: 'a', name: 'A', stack: -3 }] } }, { table: 0, events: [], delta: [] }, { table: 0, events: [], delta: {}, state: {} },
    { table: 0, events: [{ t: 'x' }], state: { chairs: 2, bb: 2, seats: [null, null] } }, { table: 0, events: [{}], state: { chairs: 2, bb: 2, seats: [null, null] } },
    { table: 0, events: Array(33).fill({ t: 'x' }), state: { chairs: 2, bb: 2, seats: [null, null] } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null] } }, { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], button: 2 } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], button: -1, handNo: 0, seed: 5, clockAt: 0, gold: false } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], gold: 1 } }, { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], handSeats: [0, 2] } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], hand: { board: [], seats: [] } } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], handSeats: [0, 1], hand: { board: [1, 2, 3], seats: [{}, {}] } } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], handSeats: [0, 1], hand: { board: [1, 2, 3, 4, 5, 6], seats: [{}, {}] } } },
    { table: 0, events: [], state: { chairs: 2, bb: 2, seats: [null, null], handSeats: [0, 1], hand: { board: [], seats: [{}, null] } } },
  ];
  // every frame a relay run made, too
  for (const run of remoteOut.runs.slice(0, 2)) for (const f of run.frames) outs.push(f);
  save('holdem', {
    ins: ins.map((m) => [m, ht.validHoldemIn(m)]),
    outs: outs.map((m) => [m, ht.validHoldemOut(m)]),
    consts: { clock: ht.HOLDEM_CLOCK_MS, gap: ht.HOLDEM_GAP_MS, first: ht.HOLDEM_FIRST_MS, runout: ht.HOLDEM_RUNOUT_MS, chips: ht.HOLDEM_CHIPS_BB, bbs: ht.HOLDEM_BBS, gold: ht.HOLDEM_GOLD_TABLE },
  });
}

// ── THE RECEIPT ─────────────────────────────────────────────────────────────────────────────────────────────────

{
  const b64 = (s) => Buffer.from(s, 'utf8').toString('base64url');
  const good = { s: 'acct_1234', j: 'abcdefgh12345678', r: 500, w: 'stood', i: 1000, e: 1000 + rc.CARD_RECEIPT_TTL_S };
  const claims = [
    good, { ...good, r: 0, w: 'broke' }, { ...good, r: 1, w: 'broke' }, { ...good, w: 'joined', r: 0 }, { ...good, w: 'void' },
    { ...good, w: 'nope' }, { ...good, s: 'ab' }, { ...good, s: 'a'.repeat(41) }, { ...good, s: 'bad name' }, { ...good, j: 'ABCDEFGH12345678' },
    { ...good, j: 'abc' }, { ...good, r: -1 }, { ...good, r: 1.5 }, { ...good, r: rc.CARD_CASHOUT_MAX }, { ...good, r: rc.CARD_CASHOUT_MAX + 1 },
    { ...good, e: 1000 }, { ...good, e: 1001 + rc.CARD_RECEIPT_TTL_S }, { ...good, i: 1.5 }, { ...good, n: 1 }, { ...good, a: null }, { ...good, z: 'extra' },
    [], null, 'str', { ...good, s: 5 },
  ];
  const strings = [];
  for (const c of claims) {
    const body = b64(JSON.stringify(c));
    strings.push(`c1.${body}.`, `c1.${body}.sig`, `c2.${body}.`);
  }
  strings.push('c1..', 'c1.@@.', 'c1.a.', 'c1.' + b64('{"s":') + '.', `c1.${b64(JSON.stringify(good))}`, `c1.${b64(JSON.stringify(good))}.x.y`, 'x'.repeat(401), 5, null);
  strings.push(`c1.${b64('﻿' + JSON.stringify(good))}.`, `c1.${b64(' ' + JSON.stringify(good) + '\n')}.`, `c1.${b64(JSON.stringify({ ...good, r: 1 }).replace('"r":1', '"r":1.0'))}.`, `c1.${b64(JSON.stringify(good).replace('"r":500', '"r":5e2'))}.`);
  strings.push(`c1.${b64('{"s":"acct_1234","s":"acct_9999","j":"abcdefgh12345678","r":5,"w":"stood","i":1,"e":2}')}.`);
  save('receipt', {
    valid: claims.map((c) => [c, rc.cardReceiptValid(c)]),
    read: strings.map((s) => [s, rc.readCardReceipt(s)]),
  });
}

// ── THE STAKES' BOOK ────────────────────────────────────────────────────────────────────────────────────────────

{
  const o = {};
  o.refused = [null, 'cards-x', 'bad-y', 'realm-gold', 'realm', 'offline', 5].map((e) => [e, stk.cardStakeRefused(e)]);
  o.neverAsked = [null, {}, { error: 'busy' }, { error: 'busy', unknown: true }, { error: 'offline', why: 'offline' }, { error: 'offline' }, { error: 'offline', why: 'x' }].map((r) => [r, stk.stakeNeverAsked(r)]);
  o.rids = [1, 2, 3].map((seed) => [seed, stk.mintCardRid(unitRng(seed))]);
  o.banked = [1, 12, 1234, 1234567, 1000000000].map((g) => [g, stk.cardBankedText(g)]);
  // the synchronous book over kept records
  const mem = new Map();
  const storage = { get: (k) => mem.get(k), set: (k, v) => mem.set(k, structuredClone(v)) };
  let clock = 10_000_000;
  let who = 'hero';
  const book = stk.createCardStakes({ door: {}, realm: null, wallet: null, character: () => who, region: () => 7, storage, now: () => clock });
  const stakes = [];
  for (let i = 0; i < 70; i++)
    stakes.push({
      rid: `card-r${i}`, room: ['r1', 'r2', 'r3'][i % 3], table: i % 2, bb: 10, amount: 200 + i, c: i % 5 === 0 ? 'other' : 'hero', reg: 7,
      at: clock - (i % 4 === 0 ? 120_000 : i % 4 === 1 ? 10_000 : i % 4 === 2 ? stk.CARD_STAKE_KEEP_MS + 5 : 500),
      ...(i % 3 !== 2 ? { order: `ord${i}`, id: `stake${String(i).padStart(14, '0')}` } : {}),
      ...(i % 6 === 1 ? { sat: true } : {}),
      ...(i % 7 === 0 ? { place: `Inn ${i}` } : {}),
    });
  mem.set(stk.CARD_STAKES_KEY, stakes);
  const ops = [];
  const rec = (op, v, full = false) => ops.push({ op, v: v === undefined ? null : v, ...(full ? { kept: book.kept() } : {}) });
  rec('start', null, true);
  const mintR = (j, r, w) => `c1.${Buffer.from(JSON.stringify({ s: 'acct_1234', j, r, w, i: 1, e: 2 })).toString('base64url')}.`;
  // store full: the write keeps the newest 64 and drops sat ones first
  book.prune(); rec('prune', null, true);
  rec('owed', book.owed());
  rec('elsewhere', book.elsewhere('r1'));
  rec('voidable', book.voidable('r2'));
  book.voiding('stake00000000000003'); rec('voiding', null, true);
  rec('voidable2', book.voidable('r2'));
  clock += 61_000;
  rec('voidable3', book.voidable('r2'));
  book.seated('stake00000000000004'); rec('seated', null, true);
  rec('receive1', book.receive(mintR('stake00000000000004', 300, 'stood')));
  rec('receive2', book.receive(mintR('stake00000000000004', 300, 'stood')));
  rec('receive3', book.receive(mintR('zzzzzzzzzzzzzzzz', 0, 'broke')));
  rec('receive4', book.receive('garbage'));
  for (let i = 0; i < 70; i++) book.receive(mintR(`rcpt${String(i).padStart(12, '0')}`, i, 'stood'));
  rec('receiveMany', null, true);
  who = 'other';
  rec('owedOther', book.owed());
  rec('elsewhereOther', book.elsewhere('r3'));
  o.book = { start: { stakes, now: 10_000_000 }, ops };
  o.consts = { kept: stk.CARD_KEPT_MAX, keepMs: stk.CARD_STAKE_KEEP_MS, voidAfter: stk.CARD_VOID_AFTER_MS };
  // the asking half: a fake realm act (realmSaves.js realmGoldAct's order - the call, the reserve, the answer's apply)
  // and a fake door answering from a script; every request, every wallet move and the book after each step written down
  {
    const mem2 = new Map();
    const storage2 = { get: (k) => mem2.get(k), set: (k, v) => mem2.set(k, structuredClone(v)) };
    let clock2 = 50_000_000;
    let who2 = 'hero';
    let answers = [], calls = [], log = [], phase = null;
    const wallet = (reg) => ({
      gold: () => 1000,
      pay: (n) => (log.push({ phase, op: 'pay', reg, n }), () => {}),
      bank: (n) => log.push({ phase, op: 'bank', reg, n }),
    });
    const realm = {
      act: async (a) => {
        const out = a.call({ id: 'R' });
        phase = 'reserve';
        a.reserve?.();
        phase = null;
        const r = await out;
        phase = 'apply';
        if (r?.ok) a.apply?.(r);
        phase = null;
        return r;
      },
    };
    const strip = (req) => { const { realm: _r, ...rest } = req; return rest; };
    const door = {
      stake: async (req) => (calls.push({ kind: 'stake', req: strip(req) }), answers.shift()),
      cashout: async (req) => (calls.push({ kind: 'cashout', req: strip(req) }), answers.shift()),
    };
    const say = (text) => log.push({ op: 'say', text });
    const mk = (realmOn) =>
      stk.createCardStakes({ door, realm: realmOn ? realm : null, wallet: realmOn ? wallet : null, character: () => who2, region: () => 7, storage: storage2, now: () => clock2, rand: unitRng(4242) });
    const books = { on: mk(true), off: mk(false) };
    const steps = [];
    const run = async (op, book, args, script, f) => {
      answers = script.slice(); calls = []; log = [];
      const ret = await f(books[book]);
      steps.push({ op, book, who: who2, now: clock2, args, answers: script, calls, log, ret: ret === undefined ? null : ret, kept: books.on.kept() });
      clock2 += 1000;
    };
    const st = (id) => ({ ok: true, data: { stake: `ORD-${id}`, id } });
    const sid = (k) => `stake${'abcdefghijkl'[k]}${'x'.repeat(10)}0${k}`;
    const at = (room, amount, extra = {}) => ({ room, table: 1, bb: 10, amount, ...extra });
    const stake = (name, args, ans) => run(name, 'on', args, [ans], (b) => b.stake(args));
    await stake('stake ok', at('r1', 200), st(sid(0)));
    await stake('stake refused', at('r1', 201), { ok: false, error: 'cards-bad-amount' });
    await stake('stake busy', at('r1', 202), { ok: false, error: 'busy' });
    await stake('stake lost', at('r2', 203), { ok: false, error: 'offline', unknown: true });
    await stake('stake no answer', at('r2', 204), null);
    await stake('stake topup', at('r3', 205, { topup: true, place: 'The Rusty Mug, in Daggerfall' }), st(sid(1)));
    await stake('stake no order', at('r3', 206), { ok: true, data: {} });
    await stake('stake lost again', at('r1', 207, { place: '' }), { ok: false, error: 'offline', unknown: true });
    await stake('stake offline told', at('r1', 208), { ok: false, error: 'offline', why: 'offline' });
    await run('recover', 'on', null, [{ ok: true, data: { stake: 'ORD-d', id: sid(3), repeat: true } }, { ok: true, data: { stake: 'ORD-e', id: sid(4) } }, { ok: false, error: 'cards-no-stake' }, { ok: false, error: 'offline', unknown: true }], (b) => b.recover());
    const mintR = (j, r, w) => `c1.${Buffer.from(JSON.stringify({ s: 'acct_1234', j, r, w, i: 1, e: 2 })).toString('base64url')}.`;
    const rcpts = [mintR(sid(0), 300, 'stood'), mintR(sid(1), 0, 'broke'), ...[5, 6, 7, 8, 9].map((k) => mintR(sid(k), 10 * k, 'stood'))];
    await run('receive', 'on', rcpts, [], async (b) => rcpts.map((r) => b.receive(r)));
    await run('claim', 'on', null, [
      { ok: true, data: { gold: 300 } }, { ok: true, data: { gold: 0, repeat: true } }, { ok: false, error: 'cards-receipt', why: 'signature' },
      { ok: false, error: 'cards-not-yours' }, { ok: false, error: 'cards-receipt', why: 'shape' }, { ok: false, error: 'offline', unknown: true }, null,
    ], (b) => b.claim(say));
    await run('claim again', 'on', null, [{ ok: true, data: { gold: 0 } }, { ok: true, data: { gold: 1234567 } }, { ok: true, data: { gold: 2.5 } }], (b) => b.claim(say));
    await run('claim off', 'off', null, [], (b) => b.claim(say));
    await run('stake off', 'off', at('r1', 300), [], (b) => b.stake(at('r1', 300)));
    who2 = null;
    await run('stake nobody', 'on', at('r1', 301), [], (b) => b.stake(at('r1', 301)));
    who2 = 'hero';
    await run('recover off', 'off', null, [], (b) => b.recover());
    o.asking = { start: 50_000_000, steps };
  }
  save('stakes', o);
}

// ── A CARD'S WORTH ──────────────────────────────────────────────────────────────────────────────────────────────

{
  const ids = [...ILIAC_CARDS.map((c) => c.id), 'nope', '', null, 5];
  const recs = [
    { templateIndex: 581, card: 'rat' }, { templateIndex: 581, card: 'rat', stackCount: 3 }, { templateIndex: 581, card: 'rat', stackCount: 0 },
    { templateIndex: 581, card: 'rat', stackCount: -2 }, { templateIndex: 581, card: 'rat', stackCount: 2.9 }, { templateIndex: 581, card: 'rat', stackCount: '4' },
    { templateIndex: 581, card: 'rat', stackCount: 'x' }, { templateIndex: 581, card: 'rat', stackCount: null }, { templateIndex: 581, card: 'mehrunes-razor', stackCount: true },
    { templateIndex: 581, card: 5 }, { templateIndex: 583 }, { templateIndex: 583, stackCount: 4 }, { templateIndex: 582, card: 'rat' }, null, 7, { templateIndex: '581', card: 'rat' },
    { templateIndex: 581, card: 'nope', stackCount: 9 },
  ];
  const snaps = [
    {},
    { items: [recs[0], recs[1], recs[10]], wagonItems: [recs[11]], bagItems: [recs[8], { templateIndex: 1 }] },
    { items: [recs[1]], sceneCache: { scenes: [{ decorOwn: { a: recs[11], b: recs[0], c: null, d: 5 } }, null, { decorOwn: [recs[1]] }, { decorOwn: null }] } },
    { items: STARTER_DECK.map((card) => ({ templateIndex: 581, card })) },
    { sceneCache: { scenes: 'no' } },
  ];
  save('worth', {
    tiers: ILIAC_CARDS.map((c) => [c.id, c.tier]),
    starter: STARTER_DECK,
    worth: ids.map((id) => [id, worth.cardWorth(id)]),
    records: recs.map((r) => [r, worth.isCardRecord(r), worth.isPackRecord(r), worth.cardRecordWorth(r)]),
    snaps: snaps.map((s) => ({
      lists: carriedItemLists(s),
      snap: s,
      worth: worth.cardWorthOf(s),
      packs: worth.cardPacksOf(s),
      decor: worth.decorOwnOf(s).map((x) => [x.id, x.rec]),
      counts: [...worth.cardCountsOf(s)],
      short: [['rat', 'rat'], ['rat', 'rat', 'rat', 'rat', 'rat'], STARTER_DECK, ['giant-bat'], []].map((d) => worth.deckShortOf(s, d)),
    })),
    starterWorth: worth.STARTER_DECK_WORTH,
    allowance: [-5, 0, 1, 1.9, 5, 50, NaN, 1e6].map((l) => [Number.isNaN(l) ? 'NaN' : l, worth.customsCardAllowance(l)]),
  });
}

// ── WHERE CARDS COME FROM ───────────────────────────────────────────────────────────────────────────────────────

{
  const o = { foeCards: src.FOE_CARDS, packPool: src.PACK_POOL, guildCards: src.GUILD_CARDS };
  o.foe = [];
  for (let n = 0; n < 400; n++) {
    const mobileType = [0, 1, 7, 33, 39, 40, 128, 134, 145, 300, '9', 2.5][n % 12];
    const flags = n % 13;
    const entity = n % 50 === 49 ? null : { mobileType, eliteFoe: flags === 1, champion: flags === 2 ? 1 : 0, properName: flags === 3 ? 'Bob' : '', revenant: flags === 4, worldBoss: flags === 5 };
    const seed = 3000 + n;
    const draws = unitRng(seed);
    o.foe.push({ entity, seed, out: src.foeCardRoll(entity, draws), next: hex(draws()) });
  }
  const dict = new Map([[500, { parent: 26 }], [501, { parent: 999 }]]);
  o.faction = [40, 41, 42, 108, 26, 21, 22, 411, 415, 417, 500, 501, 7, 0, -1].map((f) => [f, src.guildNameOfFaction(f), src.guildNameOfFaction(f, dict)]);
  o.guild = [];
  for (let n = 0; n < 120; n++) {
    const f = [40, 41, 42, 108, 26, 415, 7, 500][n % 8];
    const rank = [0, 3, 4, 5, 7, 10, -1, 2.5][(n >> 3) % 8];
    const seed = 6000 + n;
    const draws = unitRng(seed);
    o.guild.push({ f, rank, seed, out: src.guildCardRoll(f, rank, draws, n % 2 ? dict : null), next: hex(draws()) });
  }
  o.packs = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12].map((seed) => ({ seed, out: src.rollPackCards(unitRng(seed)) }));
  // the tables' edges: a roll at every boundary
  o.packEdge = [[0, 0.719999, 0.72, 0.999, 0.84999, 0.85, 0.979, 0.98, 0.9949, 0.995, 0.99999999]].map((xs) => xs.map((x) => [hex(x), src.rollPackCards(() => x)]));
  save('sources', o);
}

// ── THE PANEL'S WORDS ───────────────────────────────────────────────────────────────────────────────────────────

{
  const o = {};
  o.buyInPicks = [null, { min: 40, max: 40 }, { min: 40, max: 200 }].map((b) => [b, hud.buyInPicks(b)]);
  o.raisePicks = [];
  const r = rng(55);
  for (let n = 0; n < 200; n++) {
    const min = 2 + (r() % 50), max = min + (r() % 400), currentBet = r() % 40, call = r() % 30, pot = r() % 300, step = [0, 1, 2, 5, 25, 2.7][r() % 6];
    o.raisePicks.push([{ min, max }, currentBet, call, pot, step, hud.raisePicks({ min, max }, currentBet, call, pot, step)]);
  }
  // the showdowns and events every evening and relay run said
  const names = ['You', 'Ana', 'Bo', 'Cy', 'Di', 'Ed'];
  o.events = [];
  for (const ev of sesOut.evenings) for (const st of ev.steps) for (const e of st.events) o.events.push([e, 0, hud.eventLine(e, names, 0), hud.eventLine(e, names, -1)]);
  for (const run of remoteOut.runs) for (const st of run.steps) for (const e of st.events) o.events.push([e, 3, hud.eventLine(e, names, 3), hud.eventLine(e, names.slice(0, 2), 1)]);
  const extra = [
    { t: 'act', seat: 0, type: 'check', timeout: true }, { t: 'act', seat: 1, type: 'fold', timeout: true }, { t: 'act', seat: 0, type: 'call', allIn: true, paid: 0 },
    { t: 'leave', seat: 0, name: 'You', broke: true }, { t: 'leave', seat: 0, name: 'You', broke: false }, { t: 'leave', seat: 2, name: 'Bo', broke: true },
    { t: 'leave', seat: 9, name: 'Zz' }, { t: 'sit', seat: 0, name: 'You' }, { t: 'sit', seat: 4, name: 'Di' }, { t: 'topup', seat: 0, amount: 50 },
    { t: 'topup', seat: 3, name: 'Cy', amount: 50 }, { t: 'over', why: 'broke' }, { t: 'over', why: 'empty' }, { t: 'over', why: 'left' }, { t: 'zap' },
    { t: 'hand', hand: 3, button: 9 }, { t: 'act', seat: 7, type: 'raise', to: 40, bet: true },
  ];
  o.events = o.events.filter((_, i) => i % 3 === 0);
  for (const e of extra) o.events.push([e, 0, hud.eventLine(e, names, 0), hud.eventLine(e, names, -1)]);
  o.buyin = [];
  for (let i = 0; i < 24; i++) {
    const stakes = [{ sb: 1, bb: 2 }, { sb: 5, bb: 10 }, { sb: 25, bb: 50 }][i % 3];
    const buyIn = [null, { min: 40 * (i % 3 + 1), max: 40 * (i % 3 + 1) }, { min: 200, max: 1000 }, { min: 200, max: 300 }][i % 4];
    const params = { phase: 'buyin', stakes, buyIn, friendly: i % 2 === 0, gold: i % 5 === 0, online: i % 3 === 1 ? { waiting: true, clock: 0, error: null, gold: false } : null, staking: i % 7 === 0, refused: i % 4 === 3 ? 'The realm refused that stake.' : i % 8 === 1 ? '' : null, iliac: i % 2 === 1, gambit: i % 3 === 0, packPrice: i % 5 === 2 ? 40 : 0 };
    o.buyin.push({ params, model: hud.cardHudModel(params) });
  }
  o.refusals = hud.HOLDEM_REFUSALS;
  o.handSaid = hud.HAND_SAID;
  o.binder = { words: DECK_REFUSAL_WORDS, copies: ['common', 'rare', 'legendary', 'aetheric', 'gilded', 'nope', null].map((t) => [t, copiesAllowed({ tier: t })]) };
  save('hud', o);
}
console.log('arena-card fixtures written to', out);
