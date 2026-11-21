// Makes sd_voice.json from the JS (scenes/superDungeon/sdVoice.js): a scripted run of lines, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/sd_voice.mjs
import { writeFileSync } from 'node:fs';
import { createSdVoice } from '../../../../../../src/scenes/superDungeon/sdVoice.js';

let t = 0,
  covered = false,
  shown = [];
const v = createSdVoice({ show: (text, s) => shown.push(`${text}|${s}`), now: () => t, covered: () => covered });
const script = [
  [0, 'say', 'The Remnant wakes and the hall shakes under it.', 0],
  [100, 'say', 'Readout one.', 2],
  [200, 'say', 'A note on the floor.', 1],
  [300, 'say', 'Hearts: five stand.', 1, 'hearts'],
  [400, 'say', 'Hearts: four stand.', 1, 'hearts'],
  [500, 'say', 'Readout one.', 2],
  [2500, 'frame'],
  [3000, 'say', 'The Dragon Break comes now, so every fighter must strike the Echoes.', 0],
  [3500, 'frame'],
  [5000, 'frame', null, null, null, true],
  [9000, 'frame', null, null, null, true],
  [9500, 'say', 'Under the window.', 1, null, true],
  [10000, 'frame'],
  [13000, 'frame'],
  [16000, 'frame'],
  [16100, 'say', 'Hearts: three stand.', 1, 'hearts'],
  [16200, 'say', 'Hearts: two stand.', 1, 'hearts'],
  [16300, 'say', 'Late readout.', 2],
  [16400, 'leave'],
  [17000, 'say', 'A turn.', 0],
  [17100, 'say', 'Another turn.', 0],
  [17200, 'clear'],
  [30000, 'frame'],
  [30100, 'say', 'Readout two.', 2],
  [30200, 'say', 'Turn cuts it.', 0],
  [40000, 'frame'],
];
const out = [];
for (const [at, op, text, rank, key, cov] of script) {
  t = at;
  covered = !!cov;
  shown = [];
  if (op === 'say') v.say(text, rank, key ?? null);
  else if (op === 'frame') v.frame();
  else if (op === 'leave') v.leave();
  else v.clear();
  out.push({ t, op, text, rank, key: key ?? null, covered, shown, waiting: v.waiting() });
}
writeFileSync(new URL('sd_voice.json', import.meta.url), JSON.stringify(out));
