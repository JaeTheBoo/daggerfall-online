// The forge's reference: one classic sprite archive's outlines and colour classes from the player's own ARENA2,
// written to a file outside the repo for `forge.py --register` (placing the body in each record's canvas) and
// `fit.py` (fitting each frame's pose and the materials' colours). Each texel is a digit: 0 clear, 1 other, 2 skin,
// 3 boot teal, 4 cloth green; `rgb` holds each texel's colour as six hex digits. All of it is game data: it never
// enters the repo.
//   ARENA2_PATH=... node tools/sprite-forge/reference.mjs 488 /tmp/forge-ref-488.json
// A first-person weapon archive (`WEAPON04.CIF`) is read the same way for fpfit.py and fpcolour.py. Its texels are 0
// clear, 5 metal (the palette band the metal dye swaps), 6 tan (the palette's ramp a glove and cloth are drawn in),
// 7 red-brown (the ramp a boot's leather is) or 1 other.
import { readFileSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { TextureFile, texName } from '../../src/formats/textureFile.js';
import { CifRciFile } from '../../src/formats/cifRciFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';

/** The palette band a weapon's metal is drawn in: the band ChangeDye swaps for a metal (characters/dyes.js). */
const METAL_BAND = [0x70, 0x7f];
/** The palette's ramps a first-person frame's tan cloth and leather, and its red-brown leather, are drawn in. */
const TAN_RAMP = [0x40, 0x4f];
const RED_RAMP = [0x20, 0x2f];
const within = (v, [lo, hi]) => v >= lo && v <= hi;
/** A first-person texel's class from its palette index. */
const cifClass = (v) => (!v ? 0 : within(v, METAL_BAND) ? 5 : within(v, TAN_RAMP) ? 6 : within(v, RED_RAMP) ? 7 : 1);

/** A texel's class from its colour. */
export function colourClass(r, g, b) {
  if (g > r + 20 && b > r + 20) return 3;
  if (g > r + 12 && g > b + 15) return 4;
  if (r > g + 25 && r > b + 35 && r > 70) return 2;
  return 1;
}

const [archive, out] = process.argv.slice(2);
const arena2 = process.env.ARENA2_PATH;
if (!arena2 || !archive || !out) {
  console.error('usage: ARENA2_PATH=<arena2> node tools/sprite-forge/reference.mjs <archive> <out.json>');
  process.exit(2);
}
if (resolve(out).startsWith(resolve(import.meta.dirname, '../..'))) {
  console.error('write the reference outside the repo: it holds game data');
  process.exit(2);
}
const pal = new DFPalette();
pal.load(new Uint8Array(readFileSync(join(arena2, 'ART_PAL.COL'))));
const cif = /\.CIF$/i.test(archive);
const name = cif ? archive.toUpperCase() : texName(Number(archive));
const tf = cif ? new CifRciFile() : new TextureFile();
tf.load(new Uint8Array(readFileSync(join(arena2, name))), name, pal);
const records = [];
for (let r = 0; r < tf.recordCount; r++) {
  const frames = [];
  const rgb = [];
  const hex = (v) => [pal.getRed(v), pal.getGreen(v), pal.getBlue(v)].map((c) => c.toString(16).padStart(2, '0')).join('');
  for (let f = 0; f < tf.getFrameCount(r); f++) {
    const bm = tf.getDFBitmap(r, f);
    // index 0 is a sprite's clear texel
    const cls = cif ? cifClass : (v) => (v ? colourClass(pal.getRed(v), pal.getGreen(v), pal.getBlue(v)) : 0);
    frames.push(Array.from(bm.data, cls).join(''));
    rgb.push(Array.from(bm.data, hex).join(''));
  }
  const { width, height } = tf.getSize(r);
  records.push({ canvas: [width, height], frames, rgb });
}
writeFileSync(out, JSON.stringify({ archive: cif ? name : Number(archive), records }));
console.log(`${name}: ${records.length} records -> ${out}`);
