// What a player's clothes say of her (systems/clothingStanding.js) against the Rust port.
import * as C from '../../../src/systems/clothingStanding.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const TEMPLATES = [141, 143, 164, 201, 196, 150, 300, 157, 174, 160];
const GROUPS = ['MensClothing', 'WomensClothing', 'Armor', 2, 3];
const r = mulberry32(5);
const pick = (a) => a[Math.floor(r() * a.length)];
for (let i = 0; i < 60; i++) {
  const n = Math.floor(r() * 6);
  const items = [];
  for (let k = 0; k < n; k++) items.push({ templateIndex: pick(TEMPLATES), group: pick(GROUPS), equipSlot: pick([14, 16, 17, 24, 26, 1, null]) });
  const entity = { isPlayer: i % 5 !== 0, items, reactionMods: [1, 2, 3, 4, 5].slice(0, 3 + (i % 3)) };
  if (i % 4 === 1) entity.equip = { slots: Object.fromEntries(items.map((it, k) => [[14, 16, 17, 24, 26][k % 5], it])) };
  if (i % 3 === 2) entity._mods = { standing: [pick([0, 4, 15, -20, '3', null]), 2, -1, 11, 0] };
  add('wornClothing', [entity], C.wornClothing(entity));
  add('dressStanding', [entity], C.dressStanding(entity));
  const copy = structuredClone(entity);
  add('applyDressStanding', [entity], [C.applyDressStanding(copy), copy]);
}
for (const t of [9, 1, null]) for (const temple of [null, 3, -2]) {
  const p = temple === null ? {} : { _dressStanding: { temple } };
  add('dressTempleBonus', [t, temple], C.dressTempleBonus(t === null ? null : { type: t }, p));
}
console.log('b_clothing_standing', write('b_clothing_standing.json'));
