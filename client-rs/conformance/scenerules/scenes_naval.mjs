// The sea's scene rules (crates/dfo-scenerules/src/scenes/naval.rs).
import { bearingWords, lineOver, idSalt, watchesFar, hullKept } from '../../../src/scenes/naval/navalHost.js';
import { dueOnHull } from '../../../src/scenes/naval/navalSeaSet.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const b of [0, 22.4, 22.5, -30, 67.5, 90, -112.4, 112.5, 157.4, 157.5, -180, 200, -0, NaN]) c.add('bearingWords', [b], bearingWords(b));
for (const [a, b] of [[[0, 1, 0], [4, 3, 2]], [[0, -1, 0], [4, -3, 2]], [[0, -1, 0], [4, 3, 2]], [[1, 2, 3], [5, -2, 7]], [[0, 0, 0], [1, 0, 1]]])
  for (const fl of [0, 0.5, -2]) c.add('lineOver', [a, b, fl], lineOver(a, b, fl));
for (const id of [null, '', 'local', 'peer1', 'Ünïcode-ß', '0123456789abcdef', 5]) c.add('idSalt', [id], idSalt(id));
const ships = [];
for (const state of ['afloat', 'sunk']) for (const mode of ['sail', 'engage', 'board']) for (const lashed of [false, true]) for (const pos of [[0, 0, 0], [6000, 9, 0]])
  ships.push({ state, mode, lashed, pos });
for (const s of ships) for (const eye of [null, [0, 0, 100]]) for (const f of [false, true]) {
  const e = { id: 'e1', ship: { ...s, damage: { state: s.state } } };
  c.add('watchesFar', [s, eye, f], watchesFar(e, eye, () => new Set(f ? ['e1'] : [])));
  for (const deck of [false, true]) for (const prize of [null, { fate: null }, { fate: 'sold' }]) for (const boardingId of [null, 'e1', 'x'])
    c.add('hullKept', [s, deck, boardingId === 'e1', !!prize && !prize.fate, f],
      hullKept({ ...e, deck: deck ? [1] : [], prize }, { fought: new Set(f ? ['e1'] : []), boardingId }));
}
for (const k of [1, 0.5, 2, 0]) for (const [h, s] of [[10, 4], [NaN, 3], [Infinity, -2]]) {
  const hurt = dueOnHull({ hull: h, sail: s }, { hull: k });
  c.add('dueOnHull', [h, s, k], [hurt.hull, hurt.sail]);
}
console.log(`scenerules scenes_naval: ${c.write('scenes_naval.json')} cases`);
