// Part c's Materials Bag, made words and the law acts' home words (crates/dfo-sysa materials_bag, made_words,
// law_acts): seeded pack, bag and wagon lists of minted materials and other pieces run through the real JS for
// tests/c_bag.rs. Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as mb from '../../../src/systems/materialsBag.js';
import { mintMaterialItem } from '../../../src/systems/professions/profItems.js';
import { entityMaxEncumbrance } from '../../../src/combat/formulas.js';
import { madeAnswered, madeReset } from '../../../src/systems/madeWords.js';
import { brewItems } from '../../../src/systems/alchemyItems.js';
import { proofOf } from '../../../src/systems/proofTold.js';
import { POTIONS } from '../../../src/net/alchemyLaw.js';
import { lawRefused, lawHomeSaid } from '../../../src/systems/lawActs.js';
import * as msr from '../../../src/systems/musicSheetRow.js';

const { add, write } = sysaCases();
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
const R = rng(20261123);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const clone = (v) => JSON.parse(JSON.stringify(v));

const KEYS = mb.materialKeys();
add('materialKeys', [], KEYS);
const BAG = { group: 'UselessItems2', templateIndex: 600, stackCount: 1, weightInKg: 0.5 };
const piece = (key) => {
  const it = mintMaterialItem(key);
  if (!it) return { group: 'Weapons', templateIndex: 113, stackCount: 1 };
  it.stackCount = int(1, 30);
  const r = R();
  if (r < 0.05) it.questItem = true;
  else if (r < 0.1) it.foodStage = 1;
  else if (r < 0.14) it.equipSlot = 3;
  else if (r < 0.18) it.enchantments = [{ type: 1 }];
  else if (r < 0.25) it.counterBought = true;
  return it;
};

for (let c = 0; c < 150; c++) {
  const few = Array.from({ length: 4 }, () => pick(KEYS));
  const list = (n) => Array.from({ length: int(0, n) }, () => piece(pick(few)));
  const entity = {
    stats: { strength: int(10, 100) },
    items: list(5),
    bagItems: list(5),
    wagonItems: R() < 0.5 ? list(3) : [],
    goldPieces: int(0, 3000),
  };
  if (R() < 0.6) entity.items.push({ ...BAG });
  const before = clone(entity);
  const maxKg = entityMaxEncumbrance(entity);
  const key = pick(few);
  const out = {
    keyOf: [...entity.items, ...entity.bagItems, ...entity.wagonItems].map((it) => mb.materialKeyOfItem(it)),
    held: [mb.heldOf(entity, key), mb.heldOf(entity, key, { counter: false })],
    heldKeys: mb.heldKeysOf(entity),
    unitKg: mb.unitKgOf(key),
    room: mb.roomFor(entity, key),
    refusal: entity.bagItems.map((it) => mb.bagStoreRefusal(it)),
    mayLeave: mb.bagMayLeave(entity),
  };
  const op = pick(['take', 'take', 'mint', 'give', 'empty']);
  const n = int(0, 40);
  const stamp = R() < 0.6 ? `s${c}` : null;
  const order = pick(['all', 'spend', 'nope', null]);
  const counter = R() < 0.4;
  const sell = R() < 0.3; // the bag sold before a take's undo
  if (op === 'take') {
    const { taken, back } = mb.takeCarried(entity, key, n, stamp, order, { counter });
    out.taken = taken;
    out.mid = clone(entity);
    if (sell) entity.items = entity.items.filter((it) => !mb.hasBag([it]));
    out.backHasBag = mb.hasBag(entity.items);
    back();
  } else if (op === 'mint') out.got = mb.mintCarried(entity, key, n);
  else if (op === 'give') out.got = mb.giveCarried(entity, key, n);
  else out.got = mb.emptyBagIntoPack(entity);
  out.after = clone(entity);
  out.takes = mb.bagTakesOf(entity);
  add('bag', [before, key, maxKg, op, n, stamp, order, counter, sell], out);
}
add('bagTakesOf', [], [mb.bagTakesOf(null), mb.bagTakesOf({ bagTakes: 3 }), mb.bagTakesOf({ bagTakes: { a: 1 } })]);

// ---- madeWords.js: one potion's stack told again and again
// The proof store is kept across cases, as the page keeps it: a potion told again carries its words on.
for (let c = 0; c < 60; c++) {
  madeReset(() => 0);
  const p = pick(POTIONS.slice(0, 12));
  const words = Array.from({ length: int(1, 8) }, () =>
    R() < 0.1 ? 'x'.repeat(int(300, 900)) : pick(['a', 'b', 'c', 'd', 'e', 'f', 'g']) + int(0, 3),
  );
  const told = words.map((w) => {
    madeAnswered({ potion: p.id, mw: w });
    return proofOf(brewItems({ potion: p.id })[0])?.pf?.mg ?? null;
  });
  add('madeWords', [p.id, words], told);
}

// ---- lawActs.js: the realm's refusal and the home's words
add('lawRefused', [], lawRefused());
const hex = (n) => Array.from({ length: n }, () => '0123456789abcdef'[int(0, 15)]).join('');
for (let c = 0; c < 60; c++) {
  const a = {};
  if (R() < 0.8) a.lh = pick([1, 1, 0, '1', true]);
  if (R() < 0.8) a.at = pick(['seat', 3, '']);
  if (R() < 0.8) a.r = pick([hex(64), hex(64), hex(63), hex(64).toUpperCase(), 5]);
  add('lawHomeSaid', [a], lawHomeSaid(a));
}

// ---- musicSheetRow.js: the sheet music's template row
add('MUSIC_SHEET_ROW', [], [msr.MUSIC_SHEET_TEMPLATE, msr.MUSIC_SHEET_GROUP, msr.MUSIC_SHEET_ROW]);

console.log(`sysa c_bag: ${write('c_bag.json')} cases`);
