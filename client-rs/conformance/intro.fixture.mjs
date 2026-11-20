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

// The title plates: each sheet's bytes as one FNV-1a 64 digest, and the specs as the JS evaluates them.
const { flameSheetPixels } = await import('../../src/ui/titleFlame.js');
const { TITLE_FLAME } = await import('../../src/ui/playerBadge.js');
const fnv = (bytes) => {
  let h = 0xcbf29ce484222325n;
  for (const b of bytes) h = BigInt.asUintN(64, (h ^ BigInt(b)) * 0x100000001b3n);
  return h.toString(16);
};
const flames = Object.entries(TITLE_FLAME).map(([key, spec]) => {
  const s = flameSheetPixels(spec);
  return { key, spec, width: s.width, height: s.height, fnv: fnv(s.data) };
});
writeFileSync(join(out, 'flame.json'), JSON.stringify(flames));

// The Tamriel trace (src/ui/tamrielTrace.js) over the player's own TAMRIEL2.IMG and TMAP00I0.IMG: digests and counts
// only, into the git-ignored fixtures/assets/ (nothing of the game's files is kept). Skipped without ARENA2.
const arena2 = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
const { existsSync, readdirSync, readFileSync } = await import('node:fs');
if (existsSync(arena2)) {
  const file = (n) => readFileSync(join(arena2, readdirSync(arena2).find((f) => f.toUpperCase() === n)));
  const { ImgFile } = await import('../../src/formats/imgFile.js');
  const { DFPalette } = await import('../../src/formats/dfPalette.js');
  const { traceTamrielPicture, paletteReader } = await import('../../src/ui/tamrielTrace.js');
  const pal = (n) => { const p = new DFPalette(); p.load(file(n), n); return p; };
  const art = pal('ART_PAL.COL');
  const picture = new ImgFile(); picture.load(file('TMAP00I0.IMG'), 'TMAP00I0.IMG', art);
  const picker = new ImgFile(); picker.load(file('TAMRIEL2.IMG'), 'TAMRIEL2.IMG', art);
  const own = pal(picture.paletteName);
  const traces = [true, false].map((niben) => {
    const t = traceTamrielPicture(picker.getDFBitmap(), picture.getDFBitmap(), paletteReader(own), { niben });
    const counts = {};
    for (const p of t.province) counts[p] = (counts[p] ?? 0) + 1;
    return { niben, w: t.w, h: t.h, land: fnv(t.land), province: fnv(t.province), counts };
  });
  mkdirSync(join(here, 'fixtures', 'assets'), { recursive: true });
  writeFileSync(join(here, 'fixtures', 'assets', 'intro-trace.json'), JSON.stringify(traces));
}
