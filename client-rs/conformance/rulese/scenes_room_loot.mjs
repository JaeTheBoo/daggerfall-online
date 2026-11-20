// systems/roomLoot.js against the Rust: a container's name and dice, the base's level, gender and roller, the terms'
// order, a base's signature and the bonus's supplies.
import * as R from '../../../src/systems/roomLoot.js';
import { HEALING_RECIPE_KEY, MAGICKA_RECIPE_KEY } from '../../../src/systems/healingSupply.js';
import { ruleseCases, recorder, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const rng = mulberry32(11);
add('consts', [], [R.ROOM_BASE_KINDS, R.ROOM_BASE_LUCK, R.ROOM_BASE_QUARTERS, R.ROOM_BASE_FIND, R.ROOM_LEVEL_MAX]);
for (const s of ['', 'a', 'abc', 'room-7|loot:3#0', 'é✓ 𝄞', 'x'.repeat(300)]) add('signatureOf', [s], R.signatureOf(s));
for (const k of ['loot:1', 'corpse:4', 'enc:2', 'srch:9', 'loot', 'pile:1', '', 'Loot:1']) add('isRoomBaseKind', [k], R.isRoomBaseKind(k));
for (const [r, c, g] of [['d12', 'loot:3', 0], ['d12', 'corpse:1', 1.5], ['', '', -0], ['r', 'enc:2', 1e21]])
  add('roomContainerName', [r, c, g], R.roomContainerName(r, c, g));
for (const [own, ps] of [[10, [3, 20]], [1, []], [0, []], [NaN, []], [50, [100, 100]], [200, []], [7, [0, -3, NaN]], [2.5, [2.5]], [99, [1]], [Infinity, []]])
  add('roomBaseLevel', [own, ps], R.roomBaseLevel(own, ps));
for (let i = 0; i < 60; i++) {
  const name = R.roomContainerName(`room${i % 7}`, `loot:${i}`, i % 3);
  add('roomBaseGender', [name], R.roomBaseGender(name));
}
add('roomRoller', [12, 'female'], R.roomRoller(12, 'female'));
const terms = [
  { g: 0, lv: 5, tm: 0 }, { g: 1, lv: 5, tm: 0 }, { g: 0, lv: 4, tm: 0 }, { g: 0, lv: 5, tm: 10 }, { g: 0, lv: 5, tm: 0, n: 2 },
  { g: 0, lv: 5, tm: 0, n: 1 }, { g: 0, lv: 5, tm: 0, h: 'abc' }, { g: 0, lv: 5, tm: 0, h: 'abd' }, { g: 0, lv: 5, tm: 0, h: 'B' },
];
for (const a of terms) {
  add('roomTermsBeat', [a, null], R.roomTermsBeat(a, null));
  for (const b of terms) {
    add('roomTermsBeat', [a, b], R.roomTermsBeat(a, b));
    add('sameRoomTerms', [a, b], R.sameRoomTerms(a, b));
  }
}
add('sameRoomTerms', [null, terms[0]], R.sameRoomTerms(null, terms[0]));
const pieces = [
  [], [{}], [{ group: 'Weapons', templateIndex: 113, material: 3, stackCount: 1, rarity: 'rare', enchantments: [1, 2] }],
  [{ group: 'Gems', templateIndex: 2, stackCount: 7 }, { group: null, templateIndex: 0, material: 0 }, { rarity: '', enchantments: {} }],
  [{ group: 'Books', templateIndex: 1.5, stackCount: true, material: 'x' }],
];
for (const p of pieces) add('baseSignature', [p], R.baseSignature(p));
for (const [b, o] of [[0, 0], [0.04, 0.08], [0.08, 0.04], [0, 1], [1, 1], [0.5, 2], [0.99, 1], [-0.5, 0.5], [NaN, 0.5]])
  add('bonusShare', [b, o], R.bonusShare(b, o));
const kind = (it) =>
  it.potionRecipeKey === HEALING_RECIPE_KEY ? 'healing' : it.potionRecipeKey === MAGICKA_RECIPE_KEY ? 'magicka' : ['rest', it.templateIndex];
for (let i = 0; i < 200; i++) {
  const side = i % 2 ? 'pile' : 'enemy';
  const baseQ = [0, 2, 3, 4][i % 4], ownQ = [2, 3, 4, 5, 6][Math.floor(rng() * 5)];
  const die = recorder(1000 + i);
  // a biased die so the small shares land now and then
  const roll = i % 3 ? die.roll : () => die.roll() * 0.1;
  const items = R.rollBonusSupplies([], side, baseQ, ownQ, roll);
  add('rollBonusSupplies', [side, baseQ, ownQ, die.rolls.map((v) => (i % 3 ? v : v * 0.1))], items.map(kind));
}
console.log(`rulese scenes_room_loot: ${write('scenes_room_loot.json')} cases`);
