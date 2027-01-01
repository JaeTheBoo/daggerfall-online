#!/usr/bin/env node
// @ts-check
// The special gems' outlines, read off their pictures: which pixels of each the stone of the chipping game hides
// (src/net/chipStone.js). The account service replays that game and draws nothing, so it holds the outlines alone.
//
//   node tools/gemShapes.mjs           write src/net/gemShapes.js
//   node tools/gemShapes.mjs --check   exit 1 if it is not what the pictures say
import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { SPECIAL_GEMS } from '../src/net/specialGemLaw.js';
import { isMain } from './lib/isMain.mjs';
import { readPng } from './pngIO.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const OUT = join(ROOT, 'src/net/gemShapes.js');

/** A picture's outline: its sides, and a row of base-32 digits for each line, a bit a pixel from the left.
 *  @param {string} file */
function shapeOf(file) {
  const { width, height, data } = readPng(readFileSync(join(ROOT, 'public/art/special-gems', file)));
  const rows = Array.from({ length: height }, (_, y) => {
    let bits = 0;
    for (let x = 0; x < width; x++) bits = bits * 2 + (data[(y * width + x) * 4 + 3] > 0 ? 1 : 0);
    return bits.toString(32);
  });
  return `${width} ${rows.join(' ')}`;
}

/** The module's text, as the pictures say it now. */
export function gemShapesText() {
  const rows = SPECIAL_GEMS.map(({ id }) => `  '${id}': '${shapeOf(`${id}.png`)}',`);
  return `// @ts-check
// Written by tools/gemShapes.mjs from the special gems' pictures (public/art/special-gems/): each one's width, then a
// base-32 number for each of its lines, a bit a pixel. src/net/chipStone.js reads them.

/** Each gem's outline, by its id. @type {Readonly<Record<string, string>>} */
export const GEM_SHAPES = Object.freeze({
${rows.join('\n')}
});
`;
}

if (isMain(import.meta.url)) {
  const text = gemShapesText();
  if (process.argv.includes('--check')) {
    if (readFileSync(OUT, 'utf8') !== text) {
      console.error('src/net/gemShapes.js is not what the pictures say. Run node tools/gemShapes.mjs');
      process.exit(1);
    }
  } else writeFileSync(OUT, text);
}
