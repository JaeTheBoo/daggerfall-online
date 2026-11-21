// spawnPlateauFloor and plateauDry (src/world/spawnedDungeons.js) against crates/dfo-rulesab spawn_ground, on a
// made-up height map: each case carries the windows the kernel read, [px, py, windows].
import * as S from '../../../src/world/spawnedDungeons.js';
import { cases, recordingWoods, PIXELS } from './cases.mjs';

const { add, write } = cases();
add('consts', [], { dry: S.SPAWN_DRY_ELEVATION, stride: S.DRY_COLUMN_STRIDE, margin: S.DRY_MARGIN });
for (const [px, py] of PIXELS) {
  const w = recordingWoods();
  const floor = S.spawnPlateauFloor(w, px, py);
  const dry = S.plateauDry(w, px, py);
  add('plateau', [px, py, w.seen], { floor, dry, over: floor > S.SPAWN_DRY_ELEVATION });
}
console.log(`dfo-rulesab a_plateau: ${write('a_plateau.json')} cases`);
