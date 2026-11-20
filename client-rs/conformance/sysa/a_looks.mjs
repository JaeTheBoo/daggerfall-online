// Part a's looks and the Wardrobe (crates/dfo-sysa appearances), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_looks.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import { rriOn } from '../items/boot.mjs';
import * as ap from '../../../src/systems/appearances.js';
import { ALL_LOOKS, lookCode, lookOfPiece, appearanceOf, pieceKind } from '../../../src/net/appearanceLaw.js';
import { equipTableOf } from '../../../src/systems/equip.js';
import { totalGoldAmount } from '../../../src/systems/court.js';

const { add, write } = sysaCases();
rriOn(); // the mod on, its patches laid, as the client boots
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261125);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const opt = (p, o) => (R() < p ? o : {});
const lookOf = (a) => ({ t: a.t, m: a.m, v: a.v });

// the catalogue, each look's fee, name and style
add('ap.all', [], ALL_LOOKS.map((a) => [lookCode(a), a.kind, ap.wardrobeFee(a), ap.lookName(a), ap.lookStyle(a)]));
for (const k of ['head', 'bow', 'lightFlail', 'x']) add('ap.kind', [k], ap.kindName(k));
for (let s = -1; s < 28; s++) add('ap.slot', [s], ap.slotName(s));
for (const b of [2, 6, 13, 0, 99, null]) add('ap.shop', [b], ap.isWardrobeShop(b));

const piece = () => {
  const armor = R() < 0.5;
  const t = armor ? pick([int(102, 112), int(515, 526)]) : pick([int(113, 131), 513, 514]);
  const m = armor ? pick([0, 0x100, 0x103, 0x200 + int(0, 9), 0x20a, 3]) : pick([int(0, 9), 10, 1.5]);
  return {
    group: R() < 0.92 ? (armor ? 'Armor' : 'Weapons') : pick(['Armor', 'Weapons', 'Books']),
    templateIndex: t,
    ...opt(0.9, { material: m }),
    ...opt(0.6, { variant: pick([int(0, 7), 1.5, -1]) }),
    ...opt(0.04, { artifact: true }),
    ...opt(0.04, { rarity: pick(['gilded', 'rare']) }),
    ...opt(0.3, { appearance: R() < 0.8 ? lookOf(pick(ALL_LOOKS)) : pick([{ t: 102, m: 0, v: 9 }, { t: '102', m: 0, v: 0 }, 5]) }),
    ...opt(0.1, { ap: R() < 0.8 ? [pick(ALL_LOOKS).t, 0, 0] : [113, 1, 0] }),
  };
};
for (let i = 0; i < 600; i++) {
  const it = piece();
  add('ap.piece', [it], [lookOfPiece(it) ? lookCode(lookOfPiece(it)) : null, appearanceOf(it) ? lookCode(appearanceOf(it)) : null, pieceKind(it) ?? null, ap.lookLine(it)]);
}
const keys = ALL_LOOKS.map(lookCode);
const entity = () => ({
  appearances: R() < 0.1 ? null : Array.from({ length: int(0, 30) }, () => (R() < 0.9 ? pick(keys) : pick(['1.2.3', 7, null]))),
  items: Array.from({ length: int(0, 8) }, piece),
  ...opt(0.5, { wagonItems: Array.from({ length: int(0, 4) }, piece) }),
  ...opt(0.3, { bagItems: [piece(), null, 4] }),
});
for (let i = 0; i < 150; i++) {
  const e = entity();
  const before = clone(e);
  const groups = ap.lookGroups(e).map((g) => [g.kind, g.held, g.total]);
  const count = ap.looksCount(e);
  const n = ap.noteHeldLooks(e);
  add('ap.note', [before], [groups, [count.held, count.total], n, clone(e.appearances)]);
}
// the Wardrobe: a worn table, the gold carried, and a look asked for
for (let i = 0; i < 220; i++) {
  const e = entity();
  e.goldPieces = pick([0, 10, 100, 5000]);
  const slots = Array.from({ length: 27 }, () => (R() < 0.4 ? piece() : null));
  e.equip = { slots };
  let table;
  try {
    table = equipTableOf(e);
  } catch {
    table = null;
  }
  if (table !== slots) throw new Error('the fixture needs equipTableOf to read equip.slots');
  const worn = slots.filter(Boolean);
  const item = R() < 0.8 && worn.length ? pick(worn) : piece();
  const look = pick([lookOf(pick(ALL_LOOKS)), null, { t: 1, m: 0, v: 0 }, ...(ap.looksForPiece(e, item).slice(0, 3).map(lookOf))]);
  const before = clone(e);
  const isWorn = slots.includes(item);
  const gold = totalGoldAmount(e);
  const pieces = ap.wardrobePieces(e).map((p) => [p.slot, p.kind]);
  const forPiece = ap.looksForPiece(e, item).map(lookCode);
  const refusal = ap.wearRefusal(e, item, look);
  const itemBefore = clone(item);
  const w = ap.wearAppearance(e, item, look);
  const afterWear = clone(item);
  const cleared = ap.clearAppearance(e, item);
  add('ap.wardrobe', [before, itemBefore, clone(look), isWorn, gold], [pieces, forPiece, refusal, [w.ok, w.reason, w.fee], afterWear, [cleared.ok, cleared.reason], clone(item)]);
}
console.log(`sysa a_looks: ${write('a_looks.json')} cases`);
