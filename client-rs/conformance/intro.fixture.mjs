// The intro film's timing and its authored bay (src/ui/intro/introCue.js, introMap.js), the title flame's frames
// (src/ui/titleFlame.js) and the front door's pad loop (src/ui/menu/menuPad.js), sampled over a grid.
// crates/dfo-ui-intro/tests/intro.rs reads fixtures/intro/*.json.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as cue from '../../src/ui/intro/introCue.js';
import { tamrielCentre, tamrielSpan } from '../../src/ui/intro/introTamriel.js';
import * as map from '../../src/ui/intro/introMap.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'intro');
mkdirSync(out, { recursive: true });

const times = [];
for (let t = -1; t <= 54; t += 0.61) times.push(Math.round(t * 1000) / 1000);
times.push(cue.ASCENT_TIME, cue.LANDSCAPE_HOLD_TIME, cue.TITLE_ENTER_TIME, cue.TITLE_IMPACT_TIME, cue.CREST_TIME);
const aspects = [16 / 9, 4 / 3, 0.5];
const rows = [];
for (const t of times) {
  for (const reduced of [false, true]) {
    const f = cue.introFrameAt(t, reduced);
    rows.push({
      t, reduced,
      frame: { ...f, credits: f.credits.map((c) => c.opacity), narration: f.narration.map((n) => n.opacity) },
      cams: aspects.map((a) => cue.introCameraAt(t, a, reduced)),
      sun: cue.introSunAt(t),
      air: cue.introAtmosphereAt(t),
    });
  }
}
writeFileSync(join(out, 'cue.json'), JSON.stringify({ land: { centre: tamrielCentre(), span: tamrielSpan() }, aspects, rows }));

const noise = map.makeNoise(map.INTRO_MAP_SEED);
const pts = [];
for (let i = 0; i < 400; i++) {
  const x = ((i * 0.6180339887) % 1) * 1.2 - 0.1, y = ((i * 0.7548776662) % 1) * 1.2 - 0.1;
  pts.push({ x, y, sea: map.seaDistance(x, y), oct: map.octaveNoise(noise, x * 40, y * 40), ridged: map.ridged(noise, x * 33, y * 21), raw: noise(x * 300 - 20, y * 300 - 20) });
}
writeFileSync(join(out, 'map.json'), JSON.stringify(pts));
