// Iliac Hand's law: the catalog and its words, the effect language said and checked, the deck's law, whole seeded games
// played to the end (move for move: every commit, reveal, view and state), the regulars' decks and plays, and V8's tanh.
import { rng } from './common.mjs';
import * as C from '../../../src/net/iliac/iliacCards.js';
import * as H from '../../../src/net/iliac/iliacHand.js';
import * as W from '../../../src/systems/iliac/iliacCardWords.js';
import * as P from '../../../src/systems/iliac/iliacPatrons.js';

const clone = (x) => structuredClone(x);
const rand32Of = (r) => () => Math.floor(r() * 4294967296);
const pick = (r, xs) => xs[Math.floor(r() * xs.length)];

/** A random deck the law takes: thirty ids, two of a card at most, one of a legendary-or-higher. */
function randomDeck(r) {
  const deck = [];
  const n = new Map();
  while (deck.length < H.ILIAC_DECK_SIZE) {
    const c = pick(r, C.ILIAC_CARDS);
    const most = C.ILIAC_TIERS.indexOf(c.tier) >= C.ILIAC_TIERS.indexOf('legendary') ? 1 : 2;
    if ((n.get(c.id) ?? 0) >= most) continue;
    n.set(c.id, (n.get(c.id) ?? 0) + 1);
    deck.push(c.id);
  }
  return deck;
}

/** A game played to its end; `patron` plays seat 1 by a regular's temper (and seat 0 too when `both`). */
function playGame(rec, seed, decks, locations, opts = {}) {
  const r = rng(seed);
  const c = rng(seed ^ 0x5bd1e995);
  const u = rng(seed + 7);
  const st = H.newGame({ decks, rand32: rand32Of(r), ...(locations !== undefined ? { locations } : {}) });
  const script = [];
  const trace = [st ? clone(st) : null];
  if (st) {
    let guard = 0;
    while (!st.over && guard++ < 20) {
      for (const p of [0, 1]) {
        if (opts.patron && (p === 1 || opts.both)) {
          const temper = opts.temper ?? 'tight';
          const plays = P.patronPlays(st, p, temper, opts.grade ?? 2, u);
          script.push(['p', p, temper, opts.grade ?? 2]);
          trace.push([plays, H.commit(st, p, plays)]);
          continue;
        }
        if (c() < 0.25) {
          const junk = pick(c, [
            [{ card: 0, holding: 3 }],
            [{ card: 9, holding: 0 }],
            [{ card: 0, holding: 0 }, { card: 0, holding: 1 }],
            [{ card: 0.5, holding: 0 }],
            'x',
            [null],
            [{ card: 0, holding: 0 }, { card: 1, holding: 0 }, { card: 2, holding: 0 }, { card: 3, holding: 0 }],
          ]);
          script.push(['j', p, junk]);
          trace.push([H.legalPlays(st, p), H.playsRefusal(st, p, junk), H.commit(st, p, junk)]);
        }
        const legal = H.legalPlays(st, p);
        let plays = [];
        for (const one of legal)
          if (c() < 0.5 && !plays.some((x) => x.card === one.card)) {
            const next = [...plays, one];
            if (H.playsRefusal(st, p, next) === null) plays = next;
          }
        script.push(['c', p, plays]);
        trace.push([legal, H.playsRefusal(st, p, plays), H.commit(st, p, plays), H.commit(st, p, [])]);
      }
      script.push(['r', opts.viewer ?? 0]);
      const order = H.revealOrder(st);
      trace.push([order, H.reveal(st), H.powers(st), H.iliacView(st, opts.viewer ?? 0), H.iliacView(st, -1), clone(st)]);
      trace.push(H.reveal(st));
    }
    trace.push(H.result(st));
  }
  rec.note('game', [seed, decks, locations, script], trace);
}

export default async (rec) => {
  // ── the catalog and its words ──
  const words = {};
  for (const id of W.CARD_WORD_IDS) words[id] = [W.cardRules({ id }), W.cardFlavor({ id })];
  rec.note('catalog', [], {
    tiers: C.ILIAC_TIERS,
    tags: C.ILIAC_TAGS,
    emblems: C.CARD_EMBLEMS,
    cards: C.ILIAC_CARDS,
    locations: C.ILIAC_LOCATIONS,
    starter: C.STARTER_DECK,
    words,
  });
  const all = [...C.ILIAC_CARDS, ...C.ILIAC_LOCATIONS];
  for (const id of [...all.map((x) => x.id), 'nope', '', 'RAT'].slice(0, 200)) rec.call('cardById', C.cardById, id);
  for (const x of [...all.map((c) => ({ id: c.id })), { id: 'nope' }, { id: 5 }, null, {}]) {
    rec.call('cardRules', W.cardRules, x);
    rec.call('cardFlavor', W.cardFlavor, x);
  }

  // ── the effect language ──
  for (const card of all) {
    rec.call('fxText', H.fxText, card.fx, card.kind);
    for (const fx of card.fx) rec.call('fxRefusal', H.fxRefusal, fx, card.kind);
  }
  const r = rng(11);
  const kinds = ['unit', 'spell', 'prince', 'location'];
  const vals = {
    on: [...H.ILIAC_TRIGGERS, 'never', 3],
    do: [...H.ILIAC_VERBS, 'heal'],
    to: [...H.ILIAC_TARGETS, 'there', undefined],
    n: [1, 2, 3, 4, 5, 10, 11, 0, -1, 1.5, '2', null, undefined],
    tag: [...C.ILIAC_TAGS.slice(0, 6), 'robot', undefined],
    cost: [[1, 2], [0, 3], [4, 10], [2, 2], [3, 5], [3, 1], [1], [1, 'x'], undefined],
    pick: [...H.ILIAC_PICKS, 'middle', undefined],
    card: ['rat', 'lich', 'heal', 'daggerfall', 'nope', undefined],
    kind: ['spell', 'unit', undefined],
  };
  const rough = (r) => {
    const fx = {};
    for (const [k, xs] of Object.entries(vals)) {
      if ((k === 'on' || k === 'do') && r() < 0.95) fx[k] = pick(r, xs.slice(0, -1));
      else if (r() < 0.4) {
        const v = pick(r, xs);
        if (v !== undefined) fx[k] = v;
      }
    }
    return fx;
  };
  let said = 0;
  for (let i = 0; i < 3000; i++) {
    const fx = rough(r);
    const kind = pick(r, kinds);
    const no = rec.call('fxRefusal', H.fxRefusal, fx, kind);
    if (no === null && said < 1500) {
      said++;
      const list = [fx];
      while (r() < 0.5) {
        const more = rough(r);
        if (H.fxRefusal(more, kind) === null) list.push(more);
      }
      rec.call('fxText', H.fxText, list, kind);
    }
  }
  for (const junk of [null, 5, 'x', [], [1], { on: 'reveal' }]) rec.call('fxRefusal', H.fxRefusal, junk, 'unit');

  // ── the deck's law ──
  const dr = rng(12);
  rec.call('deckValid', H.deckValid, C.STARTER_DECK);
  for (let i = 0; i < 150; i++) {
    const d = randomDeck(dr);
    if (dr() < 0.3) d[Math.floor(dr() * 30)] = pick(dr, [d[0], 'daggerfall', 'nope', 7, null, 'azura', 'hircine']);
    if (dr() < 0.1) d.pop();
    if (dr() < 0.2) for (let k = 0; k < 3; k++) d[k] = d[29];
    rec.call('deckValid', H.deckValid, d);
  }
  for (const junk of [null, 'rat', {}, [], Array(30).fill('rat'), Array(30).fill('azura')]) rec.call('deckValid', H.deckValid, junk);

  // ── whole games ──
  const gr = rng(13);
  const locs = C.ILIAC_LOCATIONS.map((l) => l.id);
  for (let g = 0; g < 26; g++) {
    const decks = [g % 3 === 0 ? [...C.STARTER_DECK] : randomDeck(gr), randomDeck(gr)];
    let locations;
    if (g % 4 === 1) locations = ['privateers-hold', 'wayrest', 'mages-guild-hall'];
    else if (g % 4 === 2) locations = [pick(gr, locs), pick(gr, locs), pick(gr, locs)];
    playGame(rec, 1000 + g, decks, locations, { viewer: g % 2 });
  }
  playGame(rec, 77, [C.STARTER_DECK.slice(1), C.STARTER_DECK], undefined);
  playGame(rec, 78, [[...C.STARTER_DECK], [...C.STARTER_DECK]], ['daggerfall', 'nope', 'wayrest']);
  playGame(rec, 79, [[...C.STARTER_DECK], [...C.STARTER_DECK]], ['daggerfall', 'daggerfall', 'wayrest']);
  const tempers = ['tight', 'loose', 'bluffer'];
  for (let g = 0; g < 9; g++) {
    const temper = tempers[g % 3];
    const grade = g % 3;
    const deck = P.patronDeck(500 + g, temper, grade);
    playGame(rec, 2000 + g, [randomDeck(gr), deck], g === 4 ? ['privateers-hold', 'evermor', 'betony'] : undefined, {
      patron: true,
      temper,
      grade,
      both: g === 7,
    });
  }
  const konst = (d, v) => H.newGame({ decks: d, rand32: () => v });
  for (const v of [0, -1, 0.5, 0xffffffff, 2 ** 32, 7]) rec.call('newGameConst', konst, [C.STARTER_DECK, C.STARTER_DECK], v);
  rec.call('newGameConst', konst, [C.STARTER_DECK], 7);

  // ── the regulars ──
  for (const q of [0, 1, 6.5, 7, 7.5, 8, 13, 14, 20, 25, -3, NaN, '12', null, undefined, 'x', 1e300, ' 9 '])
    rec.call('iliacGrade', P.iliacGrade, q);
  for (const seed of [0, 1, 42, -5, 4294967295, 123456789.7]) {
    const u = P.seededUnit(seed);
    rec.note('seededUnit', [seed], Array.from({ length: 20 }, u));
  }
  for (let s = 0; s < 25; s++)
    for (const temper of [...tempers, 'odd'])
      for (const grade of [0, 1, 2, -1, 3.7]) {
        const deck = rec.call('patronDeck', P.patronDeck, s * 7919, temper, grade);
        if (s < 10) rec.call('patronDeckSound', P.patronDeckSound, deck, grade);
      }
  rec.call('patronDeckSound', P.patronDeckSound, C.STARTER_DECK, 0);
  rec.call('patronDeckSound', P.patronDeckSound, P.patronDeck(9, 'bluffer', 2), 0);
  rec.call('patronDeckSound', P.patronDeckSound, ['rat'], 2);
  const fr = rng(14);
  for (let i = 0; i < 40; i++) {
    const deck = i % 5 === 0 ? [] : i % 7 === 0 ? null : randomDeck(fr).slice(0, 1 + (i % 30));
    const x = fr();
    rec.call('forfeitCard', (d, v) => P.forfeitCard(d, () => v), deck, x);
  }
  for (const v of [0, 0.999999, 0.5]) rec.call('forfeitCard', (d, v) => P.forfeitCard(d, () => v), ['a', 'b', 'c'], v);

  // ── V8's tanh, on the board score's margins and a sweep ──
  const tr = rng(15);
  const xs = [0, -0, 1, -1, 0.5, 2, 22, 23, -30, 1e-9, 1e-300, 3e-8, NaN, Infinity, -Infinity, 0.3465, 0.3466, 1.0397, 38];
  for (let m = -40; m <= 40; m++) xs.push(m / 3, m / 5);
  for (let i = 0; i < 1500; i++) xs.push((tr() - 0.5) * 2 ** Math.floor(tr() * 12 - 4));
  for (const x of xs) rec.call('tanh', Math.tanh, x);
};
