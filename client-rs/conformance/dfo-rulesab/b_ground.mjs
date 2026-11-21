// spawnGroundDry and createSpawnGround (src/world/spawnedDungeons.js) against crates/dfo-rulesab spawn_ground, on a
// made-up height map and the default fit's Ghostfence and Red Mountain (the Rust asks dfo-rulesj's frames).
import * as S from '../../../src/world/spawnedDungeons.js';
import { ghostfenceFrame, onGhostfence } from '../../../src/world/tamriel/ghostfence.js';
import { redMountainFrame, redMountainLavaIn } from '../../../src/world/tamriel/redMountain.js';
import { cases, recordingWoods, PIXELS } from './cases.mjs';

const { add, write } = cases();
const spawn = cases();
for (const [px, py] of PIXELS) {
  const w = recordingWoods();
  add('groundDry', [px, py, w.seen], S.spawnGroundDry(w, px, py));
}

// a few pixels on the fence's line, in the lava and beside them, and the ordinary ones
const fence = [...ghostfenceFrame().band].slice(0, 12).map((k) => k.split(',').map(Number));
const rm = redMountainFrame(), lava = [];
const cx = Math.floor(rm.cx / 128), cy = Math.floor(rm.cy / 128);
for (let x = cx - 600; x <= cx + 600 && lava.length < 12; x++)
  for (let y = -1200; y <= 1200 && lava.length < 12; y += 1) if (redMountainLavaIn(x, y)) lava.push([x, y]);
if (!fence.length || !lava.length) throw new Error(`no fence (${fence.length}) or lava (${lava.length}) pixels`);
const asked = [...fence, ...lava, ...fence.map(([x, y]) => [x + 3, y]), ...PIXELS];
const w = recordingWoods();
const ground = S.createSpawnGround(w);
for (const [px, py] of [...asked, ...asked.slice(0, 20)]) {
  const before = w.seen.length;
  const dry = ground(px, py);
  spawn.add('spawnGround', [px, py, w.seen.slice(before)], { dry, fence: onGhostfence(px, py), lava: redMountainLavaIn(px, py) });
}
console.log(`dfo-rulesab b_ground: ${write('b_ground.json')} + ${spawn.write('b_spawn.json')} cases (${fence.length} fence, ${lava.length} lava)`);
