// The King's Gambit as the JS plays it: the law (units, armies, boards, sight, whole seeded games through gambitAct and
// finishTurn with legal and illegal commands), the regulars' play and their table session, the relay's words as the
// client checks them, the guest's turned eye, the receipt reader and the remote session. crates/dfo-arena/tests/gambit.rs
// replays every input and must land on the same outputs. Big outputs (a state, a tick's events) are recorded as a digest
// of their canonical JSON: keys sorted, an integer as its digits, any other number as its IEEE hex.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as KG from '../../src/net/kingsGambit.js';
import * as GT from '../../src/net/gambit/gambitTable.js';
import { gambitStakeOk, GAMBIT_ONLINE_STAKES } from '../../src/net/gambit/gambitStakes.js';
import { readGambitReceipt } from '../../src/net/gambit/gambitReceipt.js';
import * as GP from '../../src/systems/gambit/gambitPatrons.js';
import * as GS from '../../src/systems/gambit/gambitTableSession.js';
import { RemoteGambitTable, RemoteGambitSession } from '../../src/systems/gambit/gambitRemoteTable.js';
import { regularCrown, gambitRegulars } from '../../src/scenes/gambitTableGame.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'arena-gambit');
mkdirSync(out, { recursive: true });

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => {
  buf.setFloat64(0, x);
  return buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0');
};
/** Canonical JSON: keys sorted, integers as digits, other numbers as h<hex>. */
export function canon(v) {
  if (v === null || v === undefined) return 'null';
  if (typeof v === 'number')
    return Number.isInteger(v) && Math.abs(v) <= 2 ** 53 ? String(v === 0 ? 0 : v) : `"h${hex(v)}"`;
  if (typeof v === 'boolean' || typeof v === 'string') return JSON.stringify(v);
  if (Array.isArray(v)) return `[${v.map(canon).join(',')}]`;
  return `{${Object.keys(v)
    .filter((k) => v[k] !== undefined)
    .sort()
    .map((k) => `${JSON.stringify(k)}:${canon(v[k])}`)
    .join(',')}}`;
}
/** Two FNV-1a 32 passes over the canonical text's code units: 16 hex. */
export function digest(v) {
  const s = canon(v);
  let a = 0x811c9dc5,
    b = 0x050c5d1f;
  for (let i = 0; i < s.length; i++) {
    const c = s.charCodeAt(i);
    a = Math.imul(a ^ c, 0x01000193);
    b = Math.imul(b ^ c, 0x01000193) ^ (b >>> 15);
  }
  return (a >>> 0).toString(16).padStart(8, '0') + (b >>> 0).toString(16).padStart(8, '0');
}

/** xorshift128, 32-bit words; seeded per stream (the motor fixtures' generator). */
export function rng(seed) {
  let a = 123456789 ^ seed,
    b = 362436069,
    c = 521288629,
    d = 88675123 ^ Math.imul(seed, 0x9e3779b9);
  return () => {
    const t = a ^ (a << 11);
    a = b;
    b = c;
    c = d;
    d = d ^ (d >>> 19) ^ (t ^ (t >>> 8));
    return d >>> 0;
  };
}
/** Broken sources by name - the Rust side builds the same. */
const BAD = {
  nan: () => NaN,
  neg: () => -1,
  frac: () => 1.5,
  big: () => 2 ** 32,
  zero: () => 0, // a 32-bit draw, never out of range: drawBelow accepts it at once
  stuck: () => 0xffffffff, // thrown back by every drawBelow whose m does not divide 2^32: the draws' bound refuses it
};
const write = (name, data) => {
  const text = JSON.stringify(data);
  writeFileSync(join(out, name), text);
  console.log(name, text.length);
};

// ── THE LAW: UNITS, ROSTER, ARMIES ─────────────────────────────────────────────────────────────────────────────────
const law = {};
{
  const ids = [-1, 147, 146, 200, 1000];
  for (let i = 0; i <= 42; i++) ids.push(i);
  for (let i = 128; i <= 146; i++) ids.push(i);
  law.units = [];
  for (const id of ids)
    for (const king of [false, true])
      for (const ranged of [false, true]) law.units.push({ id, king, ranged, out: KG.makeUnit(id, { king, ranged }) });
  law.roster = KG.KG_ROSTER;
  law.kings = KG.KG_KINGS;
  law.centerOut = KG.KG_CENTER_OUT;

  const n = rng(7);
  const rosterIds = KG.KG_ROSTER.map((u) => u.id);
  const armies = [
    [],
    [0],
    [128, 131],
    [39],
    [146],
    [143],
    [1.5],
    ['0'],
    null,
    'x',
    {},
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [31, 31, 31, 31, 31],
    [-1],
  ];
  for (let i = 0; i < 60; i++) {
    const len = n() % 14;
    const a = [];
    for (let k = 0; k < len; k++) a.push(rosterIds[n() % rosterIds.length]);
    armies.push(a);
  }
  law.armies = [];
  for (const a of armies)
    for (const budget of [0, 100, 300, 450, 10000])
      law.armies.push({
        army: a,
        budget,
        refusal: KG.armyRefusal(a, budget),
        cost: Array.isArray(a) && a.every(Number.isInteger) ? KG.armyCost(a) : null,
        recruit: Array.isArray(a) && a.every(Number.isInteger) ? [0, 31, 128, 39, 999].map((id) => KG.canRecruit(a, id, budget)) : null,
      });

  law.autofill = [];
  for (let i = 0; i < 80; i++) {
    const seed = 1000 + i;
    const start = armies[11 + (i % 40)];
    if (!Array.isArray(start) || !start.every(Number.isInteger)) continue;
    const budget = [0, 5, 6, 100, 220, 300, 360, 450, 10000][i % 9];
    const src = i % 13 === 5 ? 'stuck' : i % 17 === 3 ? 'nan' : i % 19 === 4 ? 'zero' : 'ok';
    const out = KG.autoFill(start, budget, src === 'ok' ? rng(seed) : BAD[src]);
    law.autofill.push({ seed, start, budget, src, out });
  }

  law.nextDouble = [0, 1, 2 ** 31, 0xffffffff, 12345678].map((v) => hex(KG.nextDouble(() => v)));
  law.roundDiv = [];
  for (const num of [-17, -9, -8, -7, -4, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 13, 100])
    for (const den of [1, 2, 3, 4, 8, 12, 56]) law.roundDiv.push([num, den, KG.roundDiv(num, den)]);
  law.blows = [];
  for (const atk of [0, 1, 2, 3, 9, 12, 16, 24, 40, 42, 100]) {
    for (const v of [0, 1, 2 ** 30, 2 ** 31, 3 * 2 ** 30, 0xffffffff, 0x7fffffc0, 123456789, 3000000000]) {
      const u = KG.nextDouble(() => v);
      law.blows.push([atk, hex(u), KG.blowRoll(atk, u)]);
    }
  }
  law.warningsArmAt = [0, 1, 2, 3, 4, 5, 10, 11].map((r) => [r, KG.warningsArmAt(r)]);

  // the boards: many seeds, each digested; a few in full; their path maps, sight lines and walks
  law.maps = [];
  for (let s = 0; s < 300; s++) {
    const m = KG.buildMap(rng(5000 + s));
    const e = { seed: 5000 + s, h: digest(m), layout: m.layout, playable: KG.mapIsPlayable(m.tiles) };
    if (s < 4) e.full = m;
    if (s < 40) {
      const p = rng(s + 77);
      const paths = [];
      for (let k = 0; k < 6; k++) {
        const c = (p() % 19) - 2,
          r = (p() % 17) - 2;
        paths.push([c, r, digest(KG.pathMap(m.tiles, c, r))]);
      }
      let los = '';
      for (let k = 0; k < 120; k++) {
        const a = [p() % 15, p() % 13, p() % 15, p() % 13];
        los += KG.hasLineOfSight(m.tiles, ...a) ? '1' : '0';
      }
      e.paths = paths;
      e.los = los;
    }
    law.maps.push(e);
  }
  law.openField = KG.buildMap(BAD.zero);

  // newGambit's refusals
  const good = [[0, 128], [31]];
  law.newGambit = [
    { armies: good, src: 'ok' },
    { armies: good, src: 'nan' },
    { armies: good, src: 'zero' },
    { armies: good, src: 'stuck' },
    { armies: [[0]], src: 'ok' },
    { armies: [[0], [0], [0]], src: 'ok' },
    { armies: [[0], 'x'], src: 'ok' },
    { armies: [[0], []], src: 'ok' },
    { armies: good, src: 'ok', potions: [9, 0] },
    { armies: good, src: 'ok', potions: [10, 0] },
    { armies: good, src: 'ok', potions: [1.5, 0] },
    { armies: good, src: 'ok', potions: [1] },
    { armies: good, src: 'ok', budgets: [0, 300] },
    { armies: good, src: 'ok', budgets: [300, 10001] },
    { armies: good, src: 'ok', budgets: [-1, 300] },
    { armies: [[31, 31, 31, 31, 31, 31], [0]], src: 'ok', budgets: [10000, 300] },
    { armies: [[31, 31, 31, 31, 31, 31], [0]], src: 'ok' },
  ].map((c, i) => {
    const st = KG.newGambit({
      armies: c.armies,
      rand32: c.src === 'ok' ? rng(9000 + i) : BAD[c.src],
      ...(c.potions ? { potions: c.potions } : {}),
      ...(c.budgets ? { budgets: c.budgets } : {}),
    });
    return { ...c, seed: 9000 + i, out: st ? digest(st) : null };
  });
}
write('law.json', law);

// ── WHOLE GAMES THROUGH gambitAct AND finishTurn ────────────────────────────────────────────────────────────────────
function candidates(st, side) {
  const moves = [],
    attacks = [],
    potions = [];
  for (const p of st.pieces) {
    if (p.side !== side) continue;
    for (const [c, r] of KG.reachable(st, p)) moves.push({ type: 'move', piece: p.id, col: c, row: r });
    for (const t of KG.foesInRange(st, p)) attacks.push({ type: 'attack', piece: p.id, target: t.id });
    if (p.hp < p.maxHp) potions.push({ type: 'potion', piece: p.id });
  }
  return { moves, attacks, potions };
}
function illegal(st, side, pick) {
  const mine = st.pieces.filter((p) => p.side === side);
  const theirs = st.pieces.filter((p) => p.side !== side);
  const m = mine[pick() % Math.max(1, mine.length)]?.id ?? 0;
  const f = theirs[pick() % Math.max(1, theirs.length)]?.id ?? 0;
  const full = mine.find((p) => p.hp >= p.maxHp)?.id ?? m;
  const list = [
    null,
    'x',
    [],
    {},
    { type: 'fly' },
    { type: 'move' },
    { type: 'move', piece: m, col: 1.5, row: 2 },
    { type: 'move', piece: m, col: -1, row: 0 },
    { type: 'move', piece: m, col: 7, row: 6 },
    { type: 'move', piece: f, col: 7, row: 6 },
    { type: 'move', piece: '0', col: 0, row: 0 },
    { type: 'attack', piece: m, target: m },
    { type: 'attack', piece: m, target: 999 },
    { type: 'attack', piece: m, target: f },
    { type: 'attack', piece: m },
    { type: 'potion', piece: full },
    { type: 'potion', piece: f },
    { type: 'potion' },
    { type: 'end', piece: 'x' },
    { type: 'move', piece: m, col: 1e300, row: 0 },
  ];
  return list[pick() % list.length];
}

const games = [];
for (let g = 0; g < 16; g++) {
  const pick = rng(31000 + g);
  const src = rng(21000 + g);
  const budgets = [300, [60, 100, 220, 300, 360, 450][g % 6]];
  const potions = [g % 10, (g * 3) % 10];
  const a0 = KG.autoFill([], budgets[0], rng(41000 + g));
  const a1 = KG.autoFill([], budgets[1], rng(51000 + g));
  if (!a1.length) a1.push(KG.KG_ROSTER[0].id);
  let st = KG.newGambit({ armies: [a0, a1], rand32: src, potions, budgets });
  const game = { seed: 21000 + g, armies: [a0, a1], budgets, potions, start: digest(st), steps: [] };
  if (g < 2) game.startFull = st;
  for (let step = 0; step < 400 && !st.over; step++) {
    const r = pick() % 100;
    const bad = pick() % 40 === 0 ? ['nan', 'neg', 'frac', 'big', 'stuck'][pick() % 5] : null;
    const rand = bad ? BAD[bad] : src;
    let rec;
    if (st.ending || r < 3) {
      const res = KG.finishTurn(st, rand);
      rec = { op: 'fin', src: bad };
      if ('refused' in res) rec.refused = res.refused;
      else {
        rec.ev = g < 2 ? res.events : digest(res.events);
        rec.h = digest(res.state);
        st = res.state;
      }
    } else {
      const side = r < 8 ? 1 - st.turn : r < 9 ? 2 : st.turn;
      let cmd;
      const c = candidates(st, side);
      if (r >= 85) cmd = illegal(st, side, pick);
      else if (c.attacks.length && pick() % 10 < 6) cmd = c.attacks[pick() % c.attacks.length];
      else if (c.potions.length && pick() % 10 === 0) cmd = c.potions[pick() % c.potions.length];
      else if (c.moves.length && pick() % 20 !== 0) cmd = c.moves[pick() % c.moves.length];
      else cmd = { type: 'end' };
      rec = { op: 'act', side, cmd, src: bad };
      if (cmd?.type === 'move') {
        const p = KG.pieceById(st, cmd.piece);
        if (p) rec.path = KG.reachPath(st, p, cmd.col, cmd.row);
      }
      const res = KG.gambitAct(st, side, cmd, rand);
      if ('refused' in res) rec.refused = res.refused;
      else {
        rec.ev = g < 2 ? res.events : digest(res.events);
        rec.h = digest(res.state);
        st = res.state;
      }
    }
    game.steps.push(rec);
  }
  game.end = digest(st);
  game.over = st.over;
  if (g < 2) game.endFull = st;
  games.push(game);
}
write('games.json', games);

// ── THE REGULARS: TIERS, THEIR PLAY, THE SESSION, THE NIGHT'S BOOK ───────────────────────────────────────────────────
const regulars = {};
{
  const seeds = [0, 1, 2, 3, 99, 12345, 0x7fffffff, 0x80000000, 0xffffffff, 4294967295, 777777777];
  const n = rng(3);
  for (let i = 0; i < 60; i++) seeds.push(n());
  regulars.tiers = seeds.map((s) => [s, GP.tierFor(s).key]);
  regulars.crowns = [];
  for (const s of seeds.slice(0, 30))
    for (const mine of GS.GAMBIT_CROWNS.concat(['nowhere'])) regulars.crowns.push([s, mine, regularCrown(s, mine)]);
  const chairs = seeds.slice(0, 7).map((seed, i) => ({ name: `R${i}`, seed, chair: (i * 5) % 7 }));
  regulars.regulars = { in: chairs, out: gambitRegulars(chairs).map((r) => [r.name, r.tier.key]) };
  regulars.crownIndex = ['orsinium', 'sentinel', 'wayrest', 'daggerfall', 'x', null].map((k) => [k, GS.crownIndex(k)]);
  regulars.stakeOf = [];
  for (const t of GP.GAMBIT_TIERS) for (const m of [0, 1, 2, 3, 5, 1.5]) regulars.stakeOf.push([t.key, m, GS.stakeOf(t, m)]);

  // a regular's step on its own: bad tiers, broken sources, the wrong turn
  const base = GP.dealRegular({ army: [0, 128], tier: GP.GAMBIT_TIERS[1], rand32: rng(77) });
  regulars.stepBase = base;
  regulars.steps = [];
  const turned = { ...base, turn: 1 };
  for (const [tier, ai, st] of [
    [{ blunder: 0 }, 'ok', turned],
    [{ blunder: 1 }, 'ok', turned],
    [{ blunder: 2 }, 'ok', turned],
    [{ blunder: -0.1 }, 'ok', turned],
    [{ blunder: 0.5 }, 'nan', turned],
    [{ blunder: 0.5 }, 'stuck', turned],
    [{ blunder: 0.5 }, 'ok', base],
    [{ blunder: 0.5 }, 'ok', { ...turned, ending: true }],
    [{ blunder: 0.5 }, 'ok', { ...turned, actions: 1 }],
    [{ blunder: 0.5 }, 'zero', turned],
  ]) {
    const r = GP.regularStep(st, 1, tier, ai === 'ok' ? rng(88) : BAD[ai], rng(99));
    regulars.steps.push({ tier: tier.blunder, ai, which: st === base ? 'base' : st === turned ? 'turned' : st.ending ? 'ending' : 'last', out: r ? { cmd: r.cmd, ev: r.events, h: digest(r.state) } : null });
  }

  // whole evenings: the player's presses against the session's clock
  regulars.sessions = [];
  for (let g = 0; g < 16; g++) {
    const pick = rng(61000 + g);
    const seed = rng(62000 + g)();
    const tier = GP.tierFor(seed);
    const army = KG.autoFill([], 300, rng(63000 + g));
    if (g === 15) army.push(9999); // a refused army: over at once
    const stake = [0, 10, 50, 100, 1.5][g % 5];
    const s = new GS.GambitTableSession({
      army,
      regular: { name: `Reg${g}`, seed, tier },
      stake,
      rand32: rng(64000 + g),
      now: 1000,
    });
    const rec = { g, seed, army, stake, init: digest(s.drain()), ticks: [] };
    let now = 1000;
    for (let i = 0; i < 1500 && !(s.over && s.shown); i++) {
      now += [50, 100, 300, 900, 1300][pick() % 5];
      const t = { now };
      const r = pick() % 100;
      if (s.playing() && s.state.turn === 0 && !s.state.ending && r < 40) {
        const c = candidates(s.state, 0);
        let cmd;
        if (r < 4) cmd = illegal(s.state, 0, pick);
        else if (c.attacks.length && r < 30) cmd = c.attacks[pick() % c.attacks.length];
        else if (c.moves.length && r < 37) cmd = c.moves[pick() % c.moves.length];
        else if (c.potions.length && r < 38) cmd = c.potions[pick() % c.potions.length];
        else cmd = { type: 'end' };
        t.cmd = cmd;
        t.ret = s.act(cmd, now);
      } else if (r === 99 && i > 200) {
        t.forfeit = true;
        s.forfeit(now);
      } else s.tick(now);
      t.ev = digest(s.drain());
      t.turn = s.turnOf();
      regulars.sessions.length === 0 && i < 8 && (t.full = s.state);
      rec.ticks.push(t);
    }
    rec.over = s.over;
    rec.settlement = s.settlement();
    rec.state = s.state ? digest(s.state) : null;
    regulars.sessions.push(rec);
  }

  // the night's book
  const ops = [];
  let book = {};
  const k = rng(5);
  for (let i = 0; i < 80; i++) {
    const key = `t${k() % 30}`,
      day = 100 + Math.floor(i / 20) + (k() % 2),
      name = ['Ann', 'Bo', 'Cy', 'Di', 'Ed', 'Flo', 'Gus', '7', '10'][k() % 9],
      net = [10, -10, 50, -200, 1.5, 0][k() % 6];
    book = GS.gambitPursesAfter(book, key, day, name, net);
    const tier = k() % 4;
    ops.push({ key, day, name, net, tier, book: JSON.stringify(book), paid: GS.gambitNightPaid(book, key, day, name), left: GS.gambitNightLeft(book, key, day, name, GP.GAMBIT_TIERS[tier]) });
  }
  regulars.book = ops;
  const raws = [
    'null',
    '[]',
    '"x"',
    '{}',
    JSON.stringify(book),
    '{"a":{"day":1,"net":{"x":1,"y":1.5,"z":"q"}},"b":{"day":1.5,"net":{}},"c":{"day":2,"net":[]},"d":null,"9":{"day":3,"net":{"b":1,"2":2,"a":3}}}',
    '{"a":{"day":1,"net":{"n1":1,"n2":2,"n3":3,"n4":4,"n5":5,"n6":6,"n7":7}}}',
    JSON.stringify(Object.fromEntries(Array.from({ length: 30 }, (_, i) => [`k${i}`, { day: i, net: { a: i } }]))),
    '{"a":{"day":1,"net":{"x":1,"x":2}},"5":{"day":2,"net":{}},"1":{"day":2,"net":{}}}',
    '{"a":{"day":9007199254740992,"net":{}},"b":{"day":-3,"net":{"z":-9007199254740991}}}',
  ];
  regulars.restore = raws.map((raw) => ({ raw, out: JSON.stringify(GS.gambitPursesRestore(JSON.parse(raw))) }));
  regulars.restoreBooks = raws.slice(3).map((raw) => {
    const b = GS.gambitPursesRestore(JSON.parse(raw));
    const after = GS.gambitPursesAfter(b, 'a', 1, 'x', 5);
    return { raw, after: JSON.stringify(after) };
  });
}
write('regulars.json', regulars);

// ── THE WIRE: THE RELAY'S WORDS, THE GUEST'S EYE, THE RECEIPT ────────────────────────────────────────────────────────
const wire = {};
{
  const ins = [
    null,
    'x',
    [],
    {},
    { op: 'look', table: 0 },
    { op: 'look', table: 16 },
    { op: 'look', table: 15 },
    { op: 'look', table: -1 },
    { op: 'look', table: 1.5 },
    { op: 'unready', table: 3, extra: 1 },
    { op: 'nope', table: 0 },
    { op: 'sit', table: 0, chair: 1, chairs: 2, crown: 3 },
    { op: 'sit', table: 0, chair: 2, chairs: 2, crown: 3 },
    { op: 'sit', table: 0, chair: 0, chairs: 7, crown: 0 },
    { op: 'sit', table: 0, chair: 0, chairs: 6, crown: 4 },
    { op: 'sit', table: 0, chair: 0, chairs: 6 },
    { op: 'ready', table: 1, army: [] },
    { op: 'ready', table: 1, army: [0, 1, 10000] },
    { op: 'ready', table: 1, army: [0, 1, 10001] },
    { op: 'ready', table: 1, army: [0, -1] },
    { op: 'ready', table: 1, army: 'x' },
    { op: 'ready', table: 1, army: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    { op: 'ready', table: 1, army: [0], crown: 2, stake: 'abc' },
    { op: 'ready', table: 1, army: [0], crown: 4 },
    { op: 'ready', table: 1, army: [0], stake: '' },
    { op: 'ready', table: 1, army: [0], stake: 'x'.repeat(1024) },
    { op: 'ready', table: 1, army: [0], stake: 'x'.repeat(1025) },
    { op: 'ready', table: 1, army: [0], stake: 5 },
    { op: 'ready', table: 1, army: [0], crown: null },
    { op: 'ack', table: 2, j: '0123456789abcdef' },
    { op: 'ack', table: 2, j: '0123456789ABCDEF' },
    { op: 'ack', table: 2 },
    { op: 'act', table: 2, gameNo: 3, cmd: { type: 'end', piece: 4 } },
    { op: 'act', table: 2, cmd: { type: 'end' } },
    { op: 'act', table: 2, gameNo: -1, cmd: { type: 'end' } },
    { op: 'act', table: 2, gameNo: 9007199254740992, cmd: { type: 'end' } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'move', piece: 3, col: 14, row: 12, x: 1 } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'move', piece: 3, col: 15, row: 12 } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'move', piece: 10001, col: 1, row: 1 } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'attack', piece: 3, target: 10000 } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'attack', piece: 3 } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'potion', piece: 3, target: 1 } },
    { op: 'act', table: 2, gameNo: 0, cmd: { type: 'potion' } },
    { op: 'act', table: 2, gameNo: 0, cmd: null },
    { op: 'forfeit', table: 2 },
    { op: 'forfeit', table: 2, gameNo: 4 },
    { op: 'stand', table: 2, gameNo: 'x' },
    { op: 'stand', table: 2, gameNo: null },
  ];
  wire.ins = ins.map((m) => ({ m, out: GT.validGambitIn(m) }));

  // frames off a real relay table, then mutated
  const t = GT.newGambitTable({ chairs: 4, gold: true });
  const src = rng(8080);
  const frames = [];
  const push = (msgs) => {
    if (Array.isArray(msgs)) for (const m of msgs) frames.push({ table: 3, ...m.frame, now: 5 });
  };
  push(GT.gambitSit(t, { id: 'alice', name: 'Alice', chair: 0, crown: 1, now: 1, sub: 'subAAAA' }));
  push(GT.gambitSit(t, { id: 'bob', name: 'Bob', chair: 2, crown: 3, now: 2, sub: 'subBBBB' }));
  push(GT.gambitReady(t, { id: 'alice', army: [0, 128, 31], now: 3, stake: { j: 'j1', sub: 'subAAAA', amount: 50 } }));
  push(GT.gambitReady(t, { id: 'bob', army: [31, 141], now: 4, stake: { j: 'j2', sub: 'subBBBB', amount: 50 } }));
  push(GT.gambitTick(t, 4000, src));
  let now = 4000;
  for (let i = 0; i < 400 && t.game; i++) {
    now += 1000;
    const side = t.game.turn;
    const c = candidates(t.game, side);
    if (t.endAt !== null) push(GT.gambitTick(t, now, src));
    else {
      const cmd = c.attacks[0] ?? c.moves[(i * 7) % Math.max(1, c.moves.length)] ?? { type: 'end' };
      push(GT.gambitCommand(t, { id: side === 0 ? 'alice' : 'bob', cmd, gameNo: t.gameNo, now, rand32: src }));
    }
  }
  push(GT.gambitStand(t, { id: 'bob', now: now + 1 }));
  wire.framesCount = frames.length;
  const bases = [frames[4], frames[6], frames[frames.length - 2], frames[frames.length - 1]];
  wire.bases = bases;
  wire.baseValid = bases.map((f) => GT.validGambitOut(f));
  const mk = rng(4242);
  const VALS = [null, 0, 1, -1, 2, 1.5, 15, 16, 10000, 10001, 1e6, 1000001, 'x', '', true, false, [], {}, [0, 0], 'king', 'open-field', 'fire', 9007199254740992];
  const paths = (v, p = [], acc = []) => {
    acc.push(p);
    if (v && typeof v === 'object') for (const k of Object.keys(v)) paths(v[k], [...p, Array.isArray(v) ? Number(k) : k], acc);
    return acc;
  };
  const muts = [];
  for (let b = 0; b < bases.length; b++) {
    const all = paths(bases[b]).filter((p) => p.length > 0);
    for (let i = 0; i < 260; i++) {
      const p = all[mk() % all.length];
      const del = mk() % 4 === 0;
      const val = VALS[mk() % VALS.length];
      const f = structuredClone(bases[b]);
      let o = f;
      for (const k of p.slice(0, -1)) o = o[k];
      const last = p[p.length - 1];
      if (del) {
        if (Array.isArray(o)) o.splice(last, 1);
        else delete o[last];
      } else o[last] = structuredClone(val);
      muts.push({ b, p, del, val, out: GT.validGambitOut(f), st: f.state?.game ? GT.validGambitState(f.state.game) : null });
    }
  }
  wire.muts = muts;
  wire.extraOut = [
    null,
    { table: 0, error: 'x'.repeat(40) },
    { table: 0, error: 'x'.repeat(41) },
    { table: 16, error: 'x' },
    { table: 0, receipt: 'g1.x.y' },
    { table: 0, receipt: 5 },
    { table: 0, receipt: 'x'.repeat(641) },
    { table: 0, events: [], state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, game: null, last: null } },
    { table: 0, events: [{ t: 'zzz' }], state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, game: null } },
    { table: 0, events: [{ t: 'result', winner: null, how: 'void' }], state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, game: null, pot: 0 } },
    { table: 0, events: [{ t: 'result', winner: 2, how: 'void' }], state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, game: null } },
    { table: 0, events: [{ t: 'leave', seat: 1, name: null }, { t: 'game', gameNo: 1, layout: 'open-field', crowns: [0, 3] }], state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, game: null, last: { winner: null, how: 'x', game: null } } },
    { table: 0, events: Array.from({ length: 65 }, () => ({ t: 'x' })), state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, game: null } },
    { table: 0, events: [], state: { chairs: 2, seats: [null, null], gameNo: 0, clockAt: 0, endAt: null, game: null } },
  ].map((m) => ({ m, out: GT.validGambitOut(m) }));

  // the guest's eye
  wire.flips = frames.filter((_, i) => i % 9 === 0).slice(0, 12).map((f) => ({
    in: f.state.game ?? null,
    ev: f.events,
    out: f.state.game ? GT.flipGambitState(f.state.game) : null,
    evOut: f.events.map(GT.flipGambitEvent),
  }));
  wire.unflip = [{ type: 'move', piece: 1, col: 0, row: 0 }, { type: 'attack', piece: 1, target: 2 }, { type: 'end' }].map((c) => [c, GT.unflipCommand(c)]);

  wire.stakes = [0, 10, 50, 200, 1000, 5000, 100, '10', null, 10.5].map((a) => [a, gambitStakeOk(a)]);
  const b64 = (o) => Buffer.from(typeof o === 'string' ? o : JSON.stringify(o)).toString('base64url');
  const good = { j: '0123456789abcdef', f: ['subAAAA', 'subBBBB'], r: 1, h: 'king', i: 100, e: 200 };
  const receipts = [
    `g1.${b64(good)}.`,
    `g1.${b64(good)}.c2ln`,
    `g2.${b64(good)}.`,
    `g1.${b64(good)}`,
    `g1.${b64(good)}..`,
    `g1..`,
    `g1.${b64(good)}=.`,
    `g1.${b64(good)}A.`,
    `g1.${b64({ ...good, a: 1 })}.`,
    `g1.${b64({ ...good, r: 2 })}.`,
    `g1.${b64({ ...good, h: 'void' })}.`,
    `g1.${b64({ ...good, f: ['subAAAA', 'subAAAA'] })}.`,
    `g1.${b64({ ...good, f: ['sub', 'subBBBB'] })}.`,
    `g1.${b64({ ...good, e: 100 })}.`,
    `g1.${b64({ ...good, e: 100 + 7 * 24 * 3600 })}.`,
    `g1.${b64({ ...good, e: 101 + 7 * 24 * 3600 })}.`,
    `g1.${b64({ ...good, i: 1.5 })}.`,
    `g1.${b64({ ...good, j: '0123456789abcdeg' })}.`,
    `g1.${b64({ ...good, x: null })}.`,
    `g1.${b64({ ...good, extra: 'ok' })}.`,
    `g1.${b64('[1]')}.`,
    `g1.${b64('not json')}.`,
    `g1.${b64('{"j":"0123456789abcdef","f":["subAAAA","subBBBB"],"r":1.0,"h":"left","i":1e2,"e":2e2}')}.`,
    `g1.${Buffer.from([0xff, 0xfe, 0x7b]).toString('base64url')}.`,
    `g1.${b64({ ...good, f: ['subéAAA', 'subBBBB'] })}.`,
    'x'.repeat(700),
    `g1.${b64({ ...good, h: 'x'.repeat(600) })}.`,
  ];
  wire.receipts = receipts.map((r) => [r, readGambitReceipt(r)]);
}
write('wire.json', wire);

// ── THE REMOTE TABLE AND SESSION: a relay's game as each seat and a watcher read it ───────────────────────────────
const remote = {};
{
  const t = GT.newGambitTable({ chairs: 2 });
  const src = rng(7070);
  const frames = [];
  const push = (msgs) => {
    if (Array.isArray(msgs)) for (const m of msgs) frames.push({ table: 0, ...m.frame });
  };
  push(GT.gambitSit(t, { id: 'alice', name: 'Alice', chair: 0, crown: 1, now: 1 }));
  push(GT.gambitSit(t, { id: 'bob', name: 'Bob', chair: 1, crown: 3, now: 2 }));
  push(GT.gambitReady(t, { id: 'alice', army: [0, 128], now: 3 }));
  push(GT.gambitReady(t, { id: 'bob', army: [31], now: 4 }));
  push(GT.gambitTick(t, 4000, src));
  const dealt = frames.length;
  let now = 4000;
  for (let i = 0; i < 44 && t.game; i++) {
    now += 700;
    if (t.endAt !== null) push(GT.gambitTick(t, now, src));
    else {
      const side = t.game.turn;
      const c = candidates(t.game, side);
      const cmd = c.attacks[0] ?? c.moves[(i * 5) % Math.max(1, c.moves.length)] ?? { type: 'end' };
      push(GT.gambitCommand(t, { id: side === 0 ? 'alice' : 'bob', cmd, gameNo: t.gameNo, now, rand32: src }));
    }
  }
  push(GT.gambitForfeit(t, { id: 'bob', gameNo: t.gameNo, now: now + 1 }));
  remote.frames = frames.map((f, i) => ({ ...f, now: 10_000 + i * 700 }));
  remote.dealt = dealt;
  remote.seats = [];
  for (const [who, side, watch] of [['alice', 0, false], ['bob', 1, false], ['carl', 0, true]]) {
    const table = new RemoteGambitTable({ myId: who });
    const sent = [];
    let session = null;
    const log = [];
    let local = 20_000;
    for (let i = 0; i < remote.frames.length; i++) {
      const f = remote.frames[i];
      const events = table.apply(f, local);
      const e = { seat: table.seat(), ready: [table.ready(0), table.ready(1)], clock: table.clockLeft(local + 300), other: table.other()?.id ?? null };
      if (!session && f.state.game) {
        session = new RemoteGambitSession({
          side,
          game: f.state.game,
          gameNo: f.state.gameNo,
          send: (c) => (sent.push(c), sent.length % 7 !== 3),
          forfeit: () => true,
          now: local,
          watch,
          midway: i !== dealt,
        });
      } else if (session) session.feed(events, f.state);
      if (session) {
        // a press of the seat's own on every other frame: the law's check on the board as told, held or sent
        if (i % 2 === 0 && !watch) {
          const c = candidates(session.state, 0);
          const cmd = i % 10 === 4 ? { type: 'fly' } : (c.attacks[0] ?? c.moves[i % Math.max(1, c.moves.length)] ?? { type: 'end' });
          e.cmd = cmd;
          e.ret = session.act(cmd, local);
        }
        for (const dt of [100, 300, 600]) session.tick(local + dt);
        e.ev = digest(session.drain());
        e.turn = session.turnOf();
        e.state = digest(session.state);
        e.settle = session.settlement();
        e.held = session.held.length;
      }
      log.push(e);
      local += 700;
    }
    // the clock left by ticks with nothing new: a lost send let go, the result's beat
    const tail = [];
    if (session) {
      for (const dt of [1000, 3000, 4000, 6000]) {
        session.tick(local + dt);
        tail.push(session.drain());
      }
      session.forfeit(local);
    }
    remote.seats.push({ who, side, watch, log, tail, sent, over: session?.over ?? null, skew: table.skew, error: table.error });
  }
  // a refusal's frame, and a skew read off it
  const tb = new RemoteGambitTable({ myId: 'x' });
  remote.refusal = { ev: tb.apply({ table: 0, error: 'stale', now: 500 }, 200), error: tb.error, skew: tb.skew, seat: tb.seat(), clock: tb.clockLeft(0) };
  // a result this socket never heard, read off the table's `last`
  const last = remote.frames[remote.frames.length - 1];
  const s2 = new RemoteGambitSession({ side: 1, game: remote.frames[dealt].state.game, gameNo: remote.frames[dealt].state.gameNo, send: () => true, forfeit: () => true, now: 0 });
  s2.feed([], { ...last.state, game: null });
  s2.tick(10);
  s2.tick(5000);
  remote.told = { ev: s2.drain(), over: s2.over };
}
write('remote.json', remote);
