// The day's sea vaults (systems/sea/seaVaults.js) against the Rust port. The isles are the host's: the ruins the
// picks may visit are written out, cell by cell.
import * as V from '../../../src/systems/sea/seaVaults.js';
import { isleOfCell, isleName } from '../../../src/world/ethericSea.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
for (const b of ['shallows', 'reaches', 'deep', 'abyss']) add('vaultWaters', [b], V.vaultWaters(b));
const ruins = new Map();
const cell = ([x, y]) => [Math.floor((x - 64) / 10), Math.floor((y + 7680) / 10)];
for (const band of ['deep', 'abyss']) {
  const w = V.vaultWaters(band);
  const [a0, b0] = cell([w.x0, w.y0]), [a1, b1] = cell([w.x1, w.y1]);
  for (let cy = b0 - 11; cy <= b1 + 11; cy++) for (let cx = a0 - 11; cx <= a1 + 11; cx++) {
    const isle = isleOfCell(cx, cy);
    if (isle?.kind === 'ruin') ruins.set(`${cx},${cy}`, [cx, cy, isle.px, isle.py, isleName(isle)]);
  }
}
add('ruins', [], [...ruins.values()]);
for (const day of [0, 1, 2, 7, 31, 365, 1000, 12345, -3, 4.7, NaN, 2 ** 40]) add('seaVaultPicks', [day], V.seaVaultPicks(day));
console.log('b_sea_vaults', write('b_sea_vaults.json'));
