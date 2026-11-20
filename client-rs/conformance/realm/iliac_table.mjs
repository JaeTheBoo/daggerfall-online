// Iliac Hand's tables: the relay's table as the client reads it, the relay's frames folded by the client, the ranked
// receipts and the claims' book, the offline evening against a regular (seeded, clocked by the handed-in now), the
// forfeits' book, and the cards as items.
import { rng } from './common.mjs';
import * as C from '../../../src/net/iliac/iliacCards.js';
import * as H from '../../../src/net/iliac/iliacHand.js';
import * as R from '../../../src/net/iliac/iliacReceipt.js';
import * as T from '../../../src/net/iliac/iliacTable.js';
import * as CL from '../../../src/net/iliac/iliacClaims.js';
import * as I from '../../../src/systems/iliac/iliacItems.js';
import * as P from '../../../src/systems/iliac/iliacPatrons.js';
import * as S from '../../../src/systems/iliac/iliacTableSession.js';
import { RemoteIliacTable } from '../../../src/systems/iliac/iliacRemoteTable.js';

const rand32Of = (r) => () => Math.floor(r() * 4294967296);
const pick = (r, xs) => xs[Math.floor(r() * xs.length)];
const b64 = (s) => Buffer.from(s).toString('base64url');
const STARTER = [...C.STARTER_DECK];

/** Plays a relay table through its game, the frames each seat and the room were sent kept for the remote fold. */
function tableScenario(rec, seed, ranked) {
  const r = rng(seed);
  const c = rng(seed + 1);
  const rand32 = rand32Of(r);
  const t = T.newIliacTable({ chairs: 4 });
  const frames = [];
  const send = (msgs, now) => {
    if (!Array.isArray(msgs)) return;
    for (const m of msgs) frames.push({ to: m.to, frame: { ...structuredClone(m.frame), t: 'iliac', table: 1, now } });
  };
  const look = (now, full = true) => {
    rec.call('iliacPublicView', T.iliacPublicView, t);
    for (const id of ['alice1', 'bobby2', 'stranger']) rec.call('iliacLook', T.iliacLook, t, id);
    send(T.iliacLook(t, 'alice1'), now);
    if (!full) return;
    rec.call('iliacEmpty', T.iliacEmpty, t);
    for (const id of ['alice1', 'bobby2', 'stranger']) rec.call('iliacSeatOf', T.iliacSeatOf, t, id);
    for (const [id, chair, deck] of [
      ['carol3', 0, STARTER],
      ['carol3', 1, STARTER],
      ['carol3', 4, STARTER],
      ['carol3', 1.5, STARTER],
      ['carol3', 3, STARTER.slice(1)],
      ['carol3', 3, 'deck'],
      ['alice1', 3, STARTER],
    ])
      rec.call('iliacSitRefusal', T.iliacSitRefusal, { ...t, game: null, last: null }, { id, chair, deck });
  };
  let now = 1_000_000;
  look(now);
  send(T.iliacSit(t, { id: 'alice1', name: 'Alice', chair: 0, deck: STARTER, now, ...(ranked ? { sub: 'acctA', orderE: 9e9 } : {}) }), now);
  look(now);
  now += 500;
  send(T.iliacSit(t, { id: 'bobby2', name: 'Bob', chair: 2, deck: P.patronDeck(seed, 'loose', 1), now, ...(ranked ? { sub: 'acctB', orderE: 9e9 } : {}) }), now);
  if (ranked) {
    send(T.iliacVouch(t, { id: 'alice1', sub: 'acctA', orderE: 9e9 }), now);
    send(T.iliacVouch(t, { id: 'bobby2', sub: 'acctB', orderE: 9e9 }), now);
  }
  look(now);
  let guard = 0;
  while (guard++ < 40 && t.gameNo < 2) {
    now += 4000;
    send(T.iliacTick(t, now, rand32), now);
    if (!t.game) continue;
    for (const [p, id] of [[0, 'alice1'], [1, 'bobby2']]) {
      if (!t.game || c() < 0.15) continue; // the clock passes him
      const plays = P.patronPlays(t.game, p, 'tight', 2, c);
      now += 300;
      send(T.iliacCommit(t, { id, plays, now, gameNo: t.gameNo, turn: t.game?.turn }), now);
    }
    if (guard % 4 === 0) look(now, guard === 4);
  }
  look(now);
  if (c() < 2) send(T.iliacStand(t, { id: 'bobby2', now: now + 10 }), now + 10);
  look(now + 10);
  return frames;
}

/** The remote fold of the frames one client was sent. */
function remoteScenario(rec, myId, frames, skew) {
  const rt = new RemoteIliacTable({ myId });
  const steps = [];
  const trace = [];
  const extra = [
    { error: 'busy', now: 5 },
    { receipt: 'i1.x.y' },
    { events: 'nope' },
    { events: [{ t: 'commit', seat: 1 }, { t: 'commit', seat: 5 }, { t: 'other' }] },
    {},
  ];
  const all = frames.filter((m) => m.to === null || m.to === myId).map((m) => m.frame);
  for (let i = 0; i < all.length; i++) {
    const f = i % 9 === 4 ? extra[(i / 9) % extra.length | 0] : all[i];
    const local = (f.now ?? 1_000_000) - skew + (i % 3) * 700;
    steps.push([f, local]);
    const events = rt.apply(structuredClone(f), local);
    trace.push(structuredClone([events, rt.seat(), rt.waiting(), rt.view(), rt.clockLeft(local), rt.clockLeft(local + 30000), rt.error, rt.receipts.slice()]));
  }
  rec.note('remote', [myId, steps], trace);
}

/** An evening against a regular, the player's moves drawn here and kept as the script. */
function sessionScenario(rec, seed, temper, grade, forKeeps, opts = {}) {
  const r = rng(seed);
  const c = rng(seed + 3);
  const player = { id: 'me', name: 'Me', deck: opts.deck ?? STARTER };
  const patron = { id: 'reg', name: 'Old Tom', temper, grade, deck: P.patronDeck(seed, temper, grade) };
  let now = 50_000;
  const s = new S.IliacTableSession({ player, patron, rand32: rand32Of(r), now, forKeeps });
  const script = [];
  const trace = [[s.drain(), s.view(), s.legal(), s.over, s.stake]];
  for (let i = 0; i < 400 && !s.over; i++) {
    now += 250 + Math.floor(c() * 400);
    if (opts.leaveAt === i) {
      script.push(['leave', now]);
      trace.push([s.leave(now), s.drain(), s.view()]);
      break;
    }
    const v = s.view();
    if (!v.players[0].committed && c() < 0.4) {
      const legal = s.legal();
      let plays = [];
      for (const one of legal)
        if (c() < 0.5 && !plays.some((x) => x.card === one.card) && s.refusal([...plays, one]) === null) plays = [...plays, one];
      if (c() < 0.1) plays = [{ card: 99, holding: 0 }];
      script.push(['commit', now, plays]);
      trace.push([s.playerCommit(plays, now), s.refusal(plays), s.drain(), s.view()]);
    } else {
      script.push(['tick', now]);
      s.tick(now);
      trace.push([s.drain(), s.view(), s.legal()]);
    }
  }
  script.push(['leave', now + 1]);
  trace.push([s.leave(now + 1), s.drain(), s.view(), s.over]);
  rec.note('session', [seed, player, patron, forKeeps, script], trace);
}

function receipts(rec) {
  const good = { j: '0123456789abcdef', f: ['acctA1', 'acctB2'], r: 0, h: 'holdings', i: 1000, e: 1000 + 3600 };
  const variants = [
    good,
    { ...good, r: 2, h: 'draw' },
    { ...good, r: 2 },
    { ...good, h: 'draw' },
    { ...good, r: 1, h: 'left' },
    { ...good, h: 'bluff' },
    { ...good, j: '0123456789ABCDEF' },
    { ...good, j: '0123' },
    { ...good, f: ['acctA1', 'acctA1'] },
    { ...good, f: ['acctA1'] },
    { ...good, f: ['acctA1', 'no'] },
    { ...good, f: ['acctA1', 7] },
    { ...good, r: 3 },
    { ...good, r: '0' },
    { ...good, i: 1.5 },
    { ...good, e: 1000 },
    { ...good, e: 1000 + R.ILIAC_RECEIPT_TTL_S },
    { ...good, e: 1001 + R.ILIAC_RECEIPT_TTL_S },
    { ...good, a: 1 },
    { ...good, w: null },
    { ...good, extra: 'fine' },
    [],
    null,
    'x',
  ];
  for (const v of variants) rec.call('iliacReceiptValid', R.iliacReceiptValid, v);
  const texts = [];
  for (const v of variants) {
    const body = b64(JSON.stringify(v));
    texts.push(`i1.${body}.c2ln`, `i1.${body}.`, `i2.${body}.c2ln`, `i1.${body}`, `i1.${body}.c2ln.x`);
  }
  texts.push('i1.!!!.x', 'i1..x', 'i1.a.x', `i1.${b64('{"j":')}.x`, `i1.${b64('﻿' + JSON.stringify(good))}.s`, 'x'.repeat(700), 5, null);
  texts.push(`i1.${b64(JSON.stringify(good))}${'A'.repeat(640)}.s`);
  for (const x of texts) rec.call('readIliacReceipt', R.readIliacReceipt, x);
  return { good, sign: (c) => `i1.${b64(JSON.stringify(c))}.c2ln` };
}

async function claimsScenario(rec, { good, sign }) {
  for (const a of [
    { ok: true, data: { recorded: true } },
    { ok: true, data: { why: 'guest' } },
    { ok: true },
    { ok: false, error: 'receipt', why: 'signature' },
    { ok: false, error: 'receipt', why: 'expired' },
    { ok: false, error: 'receipt' },
    { ok: false, error: 'offline' },
    null,
    {},
  ])
    rec.call('iliacClaimVerdict', CL.iliacClaimVerdict, a);
  const answers = [
    { ok: true, data: { recorded: true, rating: 1010 } },
    { ok: false, error: 'receipt', why: 'signature' },
    { ok: true, data: { why: 'guest' } },
    { ok: true, data: { why: 'claimed', rating: 990 } },
    { ok: true, data: { why: 'claimed' } },
    { ok: true, data: { why: 'foe-unregistered' } },
    { ok: false, error: 'offline' },
    { ok: false, error: 'receipt', why: 'expired' },
  ];
  const r = rng(21);
  let nowS = 1000;
  let nowMs = 1_000_000;
  let me = 'acctA1';
  const notes = [];
  const asked = [];
  const claims = CL.createIliacClaims({
    claim: async (x) => {
      const a = answers[Math.floor(r() * answers.length)];
      asked.push([x, a]);
      return a;
    },
    nowS: () => nowS,
    nowMs: () => nowMs,
    me: () => me,
    onCounted: (d) => notes.push(['counted', d]),
    onGuest: () => notes.push(['guest']),
    onFoeGuest: () => notes.push(['foe']),
  });
  const settle = () => new Promise((res) => setTimeout(res, 0));
  const script = [];
  const trace = [];
  const games = Array.from({ length: 40 }, (_, k) => ({ ...good, j: (0x1000000000000000 + k * 7919).toString(16).slice(0, 16), f: k % 5 === 0 ? ['acctC3', 'acctB2'] : good.f, e: 1000 + 600 + k * 30 }));
  for (let i = 0; i < 120; i++) {
    const roll = r();
    let out;
    if (roll < 0.45) {
      const g = pick(r, games);
      const text = r() < 0.1 ? `i1.${b64(JSON.stringify(g))}.` : sign(g);
      script.push(['add', text, nowS, nowMs, me]);
      asked.length = 0;
      notes.length = 0;
      out = claims.add(text);
    } else if (roll < 0.8) {
      script.push(['tick', null, nowS, nowMs, me]);
      asked.length = 0;
      notes.length = 0;
      out = claims.tick();
    } else if (roll < 0.9) {
      me = pick(r, ['acctA1', 'acctB2', null, 'acctC3']);
      continue;
    } else {
      nowMs += 400_000;
      nowS += 25;
      continue;
    }
    await settle();
    await settle();
    script[script.length - 1].push(asked.map((x) => x[1]));
    trace.push([out, asked.map((x) => x[0]), notes.slice(), claims.kept()]);
    nowMs += Math.floor(r() * 90_000);
    nowS += 1;
  }
  rec.note('claims', [script, answers, 21], trace);
}

function items(rec) {
  const card = I.mintIliacCard('rat', 3);
  const lich = I.mintIliacCard('lich');
  const binder = I.mintBinder([{ name: 'Mine', cards: STARTER }]);
  const pack = I.mintCardPack(2);
  const odd = [card, lich, binder, pack, { templateIndex: 581, group: 'UselessItems2', card: 'nope' }, { templateIndex: 581, card: 'rat' },
    { templateIndex: '581', group: 'UselessItems2', card: 'rat' }, null, 5, {}, { templateIndex: 582, group: 'UselessItems2' },
    { templateIndex: 583, group: 'Weapons' }];
  for (const x of odd) {
    rec.call('isIliacCard', I.isIliacCard, x);
    rec.call('isCardPack', I.isCardPack, x);
    rec.call('isCardBinder', I.isCardBinder, x);
    rec.call('iliacCardName', I.iliacCardName, x);
    rec.call('iliacCardLines', I.iliacCardLines, x);
  }
  for (const c of [...C.ILIAC_CARDS, ...C.ILIAC_LOCATIONS]) {
    rec.call('iliacCardLines', I.iliacCardLines, { card: c.id });
    rec.call('iliacCardName', I.iliacCardName, { card: c.id });
  }
  rec.call('binderOf', I.binderOf, odd);
  rec.call('binderOf', I.binderOf, [card]);
  rec.call('binderOf', I.binderOf, 'x');
  for (const [id, n] of [['rat', 1], ['rat', 2], ['azura', 1], ['daggerfall', 1], ['nope', 1], ['rat', 0], ['rat', 1.5], ['rat', '2'], [5, 1], ['heal', undefined]])
    rec.call('mintIliacCard', I.mintIliacCard, id, n);
  for (const n of [1, 2, 2.7, 0, -3, 'x', '4', undefined, null, -0])
    rec.call('mintCardPack', I.mintCardPack, n);
  for (const d of [[], [{ name: 'A', cards: ['rat'] }], [{ name: 'x'.repeat(60), cards: [] }, { name: 7, cards: ['a', 'b'] }], [{ name: 'S', cards: 'abc' }], [{ name: 'A' }]])
    rec.call('mintBinder', I.mintBinder, d);
  const packs = [
    [card, lich, { ...card }, { ...card, stackCount: undefined }, { ...card, stackCount: '4' }, { ...lich, stackCount: 0 }],
    [card, { ...card, stackCount: { a: 1 } }],
    [],
    null,
  ];
  for (const items of packs) {
    rec.call('collectionOf', (x) => [...I.collectionOf(x)], items);
    for (const cards of [['rat'], ['rat', 'rat', 'rat', 'rat', 'rat', 'rat', 'rat'], ['lich', 'lich'], ['rat', 5], []])
      rec.call('deckHeldRefusal', I.deckHeldRefusal, cards, items);
  }
  const deck = (name, n = 3) => ({ name, cards: STARTER.slice(0, n) });
  const binders = [
    binder,
    { ...binder, decks: [deck('a'), { name: 5, cards: [] }, deck('b'), { name: 'x'.repeat(41), cards: [] }, { name: 'c', cards: Array(41).fill('rat') }, { name: 'd', cards: [''] }, null, 'x'] },
    { ...binder, decks: Array.from({ length: 14 }, (_, i) => deck(`d${i}`)) },
    { ...binder, decks: 'x' },
    { templateIndex: 581, group: 'UselessItems2', decks: [deck('a')] },
  ];
  for (const b of binders) rec.call('binderDecks', I.binderDecks, b);
  for (const b of binders)
    for (const [i, d] of [[0, deck('new')], [1, { name: '', cards: ['rat'] }], [5, deck('far')], [-1, deck('neg')], [0.5, deck('half')], [12, deck('full')], [2, { name: 'x'.repeat(50), cards: [] }]]) {
      const copy = structuredClone(b);
      rec.call('setBinderDeck', (bb, ii, dd) => [I.setBinderDeck(bb, ii, dd), bb], copy, i, d);
    }
  for (const b of binders)
    for (const i of [0, 1, 3, -1, 99, 'x']) {
      const copy = structuredClone(b);
      rec.call('dropBinderDeck', (bb, ii) => [I.dropBinderDeck(bb, ii), bb], copy, i);
    }
  const dirty = [{ ...card, value: 1 }, { ...lich, value: '300' }, { ...card, card: 'nope', value: 3 }, binders[1], binders[3], { ...binder }, 'x', null];
  rec.call('cleanBinders', (x) => (I.cleanBinders(x), x), structuredClone(dirty));
  rec.call('cleanBinders', (x) => (I.cleanBinders(x), x), 'x');
  for (const e of [{ items: [] }, {}, { items: 'x' }, { items: [binder] }, { items: [{ gold: 5 }], binderGift: 0 }, { binderGift: 1 }, { binderGift: 2.5 }, { binderGift: '1' }, null, 5]) {
    rec.call('giveBinder', (x) => [I.giveBinder(x), x], structuredClone(e));
    rec.call('giveBinderGift', (x) => [I.giveBinderGift(x), x], structuredClone(e));
    rec.call('giveBinderAtChargen', (x) => [I.giveBinderAtChargen(x), x], structuredClone(e));
  }
  rec.call('cardWorth', (x) => I.mintIliacCard(x)?.value ?? 0, 'gilded-crown');
}

function forfeits(rec) {
  const r = rng(31);
  let book = {};
  for (let i = 0; i < 80; i++) {
    const key = pick(r, ['Daggerfall/The Rat', 'Wayrest/Bull', '12', '3', 'Sentinel/Inn', `t${Math.floor(r() * 30)}`]);
    const day = Math.floor(r() * 6);
    const name = pick(r, ['Tom', 'Ann', 'Bo', 'Cy']);
    rec.call('forfeitsFor', S.forfeitsFor, book, key, day);
    book = rec.call('forfeitsAfter', S.forfeitsAfter, book, key, day, name);
  }
  for (const b of [null, [], 'x', { a: { day: 1, paid: ['x', 5] } }, { a: null }])
    rec.call('forfeitsAfter', S.forfeitsAfter, b, 'k', 2, 'Tom');
  for (const raw of [book, null, [], 'x', { a: { day: 1, paid: ['a', 2, 'b', 'c', 'd', 'e', 'f', 'g'] }, b: { day: 1.5, paid: [] }, c: { day: 2 }, d: null, 7: { day: 3, paid: [] } },
    Object.fromEntries(Array.from({ length: 30 }, (_, i) => [`k${i}`, { day: i, paid: ['x'] }]))])
    rec.call('forfeitsBookRestore', S.forfeitsBookRestore, raw);
  rec.call('forfeitsFor', S.forfeitsFor, null, 'a', 1);
  rec.call('forfeitsFor', S.forfeitsFor, { a: { day: 1, paid: 'x' } }, 'a', 1);
}

export default async (rec) => {
  for (const [seed, ranked] of [[1, false], [2, true], [3, true], [4, false]]) {
    const frames = tableScenario(rec, seed, ranked);
    remoteScenario(rec, 'alice1', frames, 250);
    if (seed < 3) remoteScenario(rec, 'bobby2', frames, -1800);
    if (seed === 4) remoteScenario(rec, 'watcher', frames, 0);
  }
  const rcp = receipts(rec);
  await claimsScenario(rec, rcp);
  const tempers = ['tight', 'loose', 'bluffer'];
  for (let i = 0; i < 7; i++) sessionScenario(rec, 300 + i, tempers[i % 3], i % 3, i % 2 === 0, i === 5 ? { leaveAt: 12 } : {});
  sessionScenario(rec, 400, 'tight', 1, true, { deck: STARTER.slice(2) });
  sessionScenario(rec, 401, 'odd', 9, true, { leaveAt: 0 });
  forfeits(rec);
  items(rec);
};
