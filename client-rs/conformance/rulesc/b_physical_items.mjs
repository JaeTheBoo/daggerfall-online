// Physical Items' law (systems/physicalItems.js) against the Rust port. Rolling cases carry their roll stream.
import * as P from '../../../src/systems/physicalItems.js';
import { rulescCases, recorder } from './cases.mjs';

const { add, write } = rulescCases();
let seed = 1;

const ITEMS = [
  null, 0, {}, { group: 'UselessItems1', templateIndex: 83 }, { group: 'UselessItems1', templateIndex: 84 },
  { group: 'Weapons', templateIndex: 131 }, { group: 'Weapons', templateIndex: 120 }, { group: 'Weapons', templateIndex: 200 },
  { group: 'MiscItems', templateIndex: 287 }, { group: 'MiscItems', templateIndex: 1 }, { group: 'Armor', templateIndex: 105 },
  { group: 'Armor', templateIndex: 112 }, { group: 'Armor', templateIndex: 99 }, { group: 'Artifacts' }, { group: 'Currency' },
  { group: 'MensClothing', templateIndex: 1 }, { group: 'MetalIngredients' }, { group: 'QuestItems' }, { group: 'Odd' },
];
for (const it of ITEMS) {
  add('itemCategory', [it], P.itemCategory(it));
  add('defaultWorldHeight', [it], P.defaultWorldHeight(it));
}
const SETTINGS = [
  {},
  { 'Enemy Loot.Impulse Strength': 150, 'Enemy Categories.Gold': false, 'Enemy Categories.Books': true, 'Item Sizes.Weapons': 3,
    'Item Sizes.Armor': 0.5, 'Item Sizes.Gold': 0, 'Weapon Sizes.Longsword': 1.2, 'Weapon Sizes.Dagger': 0, 'Armor Sizes.Pauldrons': 0.05,
    'Armor Sizes.Helm': 'x', 'Enemy Loot.Physical Enemy Drops': false },
  { 'Enemy Loot.Impulse Strength': 900, 'Item Sizes.Other Items': 0.7, 'Item Sizes.Potions': NaN, 'Weapon Sizes.Arrow': 2 },
  { 'Enemy Loot.Impulse Strength': -5, 'Enemy Categories.Weapons': false, 'Enemy Loot.Physical Enemy Drops': 0 },
  { 'Enemy Loot.Impulse Strength': NaN },
];
const shown = (s) => ({ enemyDrops: s.enemyDrops, impulse: s.impulse, disabled: [...s.disabled], heights: [...s.heights], overrides: [...s.overrides] });
SETTINGS.forEach((m, i) => {
  const s = P.readPhysicalItemsSettings((k) => m[k]);
  add('readSettings', [i], shown(s));
  for (const it of ITEMS) {
    add('worldHeight', [it, i], P.worldHeight(it, s));
    add('showsOnCorpse', [it, i], P.showsOnCorpse(it, s));
  }
});
for (const it of ITEMS) {
  add('worldHeight', [it, -1], P.worldHeight(it, null));
  add('showsOnCorpse', [it, -1], P.showsOnCorpse(it, null));
  add('itemLook', [it], P.itemLook(it));
}
for (const it of [{ group: 'Weapons', templateIndex: 3, stackCount: 4, nativeMaterialValue: 2, dyeColor: 5, rarity: 'rare', artifact: true, name: 'X' },
  { group: null, stackCount: null, name: 7.5, artifact: 0 }, 'str', [1]]) add('itemLook', [it], P.itemLook(it));
for (const [w, h, wh] of [[10, 20, 1], [5, 5, 0.4], [0, 0, 1], [3, 1, 0.8]]) add('artworkSize', [w, h, wh], P.artworkSize(w, h, wh));
for (const [w, h] of [[1, 1], [0.2, 2], [NaN, 1]]) add('colliderDepth', [w, h], P.colliderDepth(w, h));
for (let k = 0; k < 20; k++) {
  const r = recorder(seed++);
  const out = P.scatterOffset(r.roll);
  add('scatterOffset', [r.rolls], out);
}
add('scatterOffset', [[0.5, 0.5, 0.3]], P.scatterOffset([0.5, 0.5, 0.3][Symbol.iterator] && (() => { const a = [0.5, 0.5, 0.3]; let i = 0; return () => a[i++]; })()));
for (const rel of [[0, 0, 0], [1, 5, 1], [-0.3, 0, 0.004], [0, 0, -2]]) for (const fresh of [true, false]) for (const imp of [2, 0.5]) {
  const r = recorder(seed++);
  add('proxyLaunch', [r.rolls, rel, fresh, imp], P.proxyLaunch(rel, fresh, imp, r.roll));
}
for (const h of [0, 0.2, 0.5, 1.5, NaN]) add('dropRadius', [h], P.dropRadius(h));
for (const [hits, ref] of [[[], 0], [[{ y: 1, ny: 0.4 }, { y: 2, ny: 0.6 }, { y: 0.5, ny: 1 }], 0.4], [[{ y: 1, ny: NaN }], 1], [[{ y: 3, ny: 0.5 }, { y: -1, ny: 0.9 }], 1]])
  add('nearestFloor', [hits.map((h) => [h.y, h.ny]), ref], P.nearestFloor(hits, ref));
for (let i = 0; i < 12; i++) add('spiralPoint', [[1, 2, 3], i], P.spiralPoint([1, 2, 3], i));
// The spiral's floor and path: pure functions of the point both sides share.
const floorAt = (p) => (Math.abs(p[0]) > 2.5 ? null : Math.floor(p[2]) * 0.1);
const clear = (a, at) => !(at[0] < -1 && at[2] > 0);
for (const [placed, radius] of [[[], 0.3], [[{ pos: [0, 0, 0], r: 0.4 }, { pos: [0.8, 0, 0.2], r: 0.3 }], 0.5], [[{ pos: [0, 0, 0], r: 50 }], 1]]) {
  const next = { i: 0 };
  const outs = [];
  for (let k = 0; k < 6; k++) {
    outs.push(P.spiralDrop([9, 9, 9], [0, 0, 0], radius, next, placed, floorAt, clear));
    outs.push(next.i);
  }
  add('spiralDrop', [placed.map((d) => [d.pos, d.r]), radius], outs);
}
// The flight: ground and walls both sides share.
const ground = (x, y, z) => (Math.abs(x) > 6 ? null : Math.floor(z) * 0.1 + (x > 3 ? 0.5 : 0));
const wall = (o, dir, len) => {
  if (dir[1] === 1) return o[1] < 3 && o[1] + len >= 3 ? 3 - o[1] : null;
  if (dir[0] > 0 && o[0] < 2 && o[0] + dir[0] * len >= 2) return (2 - o[0]) / dir[0];
  return null;
};
const bodyOut = (b) => [[...b.pos], [...b.vel], b.settled, b.quietFor, b.t, b.acc, b.grounded, b.nearGround];
const STARTS = [
  [[0, 1, 0], [3, 2, 1]], [[0, 0.05, 0], [0, 0, 0]], [[1.5, 0.5, 0.5], [6, 8, -1]], [[-1, 4, -1], [0.1, -0.5, 0.1]],
  [[5.5, 1, 0], [2, 0, 0]], [[0, 0.2, 2.2], [-0.3, 0, 0.2]],
];
for (const [pos, vel] of STARTS) for (const withWall of [true, false]) {
  const b = P.makeBody(pos, vel, [0.15, 0.2], 0.3);
  const trail = [];
  for (const dt of [0.016, 0.05, 0.3, 0.016, 0.1, 0.25, 0.25, 0.25, 0.25, 0.25, 0.25, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]) {
    trail.push(P.flyBody(b, dt, ground, withWall ? wall : null), bodyOut(b));
  }
  add('flyBody', [pos, vel, withWall], trail);
}
// The shoulder: a crowd near the ground.
const crowd = [
  [[0, 0, 0], [0, 0, 0]], [[0.1, 0, 0.05], [0.2, 0, 0]], [[0, 0, 0], [0, 0.1, 0]], [[0.9, 0, 0.9], [0, 0, 0]], [[1.1, 0, 1.0], [0.1, 0, 0]],
  [[3, 0, 3], [0, 0, 0]], [[0.2, 2, 0], [0, 0, 0]], [[-0.1, 0, -0.1], [1, 0, 0]],
];
for (const dt of [0.02, 1]) {
  const bodies = crowd.map(([p, v]) => {
    const b = P.makeBody(p, v, [0.2, 0.2], 0.4);
    b.nearGround = true;
    return b;
  });
  bodies[5].settled = true;
  P.shoulder(bodies, dt);
  add('shoulder', [crowd, dt], bodies.map((b) => [...b.vel]));
}
const ray = (withNormal) => (o, dir, len) => {
  const hits = [];
  if (dir[0] > 0 && o[0] < 1 && o[0] + dir[0] * len >= 1) hits.push({ dist: (1 - o[0]) / dir[0], normal: withNormal ? [-1, 0, 0] : undefined });
  if (dir[2] < 0 && o[2] > -1 && o[2] + dir[2] * len <= -1) hits.push({ dist: (-1 - o[2]) / dir[2], normal: withNormal ? [0, 0, 1] : undefined });
  if (dir[1] > 0 && o[1] < 5 && o[1] + dir[1] * len >= 5) hits.push({ dist: (5 - o[1]) / dir[1], normal: [0, 1, 0] });
  hits.sort((a, b) => a.dist - b.dist);
  return hits[0] ?? null;
};
for (const [from, to] of [[[0, 0, 0], [3, 0, 0]], [[0, 0, 0], [3, 0, -3]], [[0, 0, 0], [0.5, 0, -0.5]], [[0, 0, 0], [0, 0, 0]], [[0.5, 0, 0], [2, 9, 2]]])
  for (const mode of [0, 1, 2]) {
    add('constrainMove', [from, to, mode], P.constrainMove(from, to, 0.2, 0.4, mode === 0 ? null : ray(mode === 1)));
  }
for (const t of ['magic', 'rare', 'legendary', 'aetheric', 'artifact', 'gilded', 'common', '']) add('rimStrength', [t], P.PI_RIM[t] ?? null);
const ent = {};
P.markDeath(ent, 1000);
for (const at of [1000, 4999, 5000, 5001, 0]) add('diedRecently', [1000, at], P.diedRecently(ent, at));
add('diedRecently', [null, 5], P.diedRecently({}, 5));
console.log('b_physical_items', write('b_physical_items.json'));
