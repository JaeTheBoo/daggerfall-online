// The procedural textures' shades: how often each palette index is drawn in each surface archive (walls, floors,
// roofs, dungeons - every archive whose records are solid), read from the player's ARENA2 and written as shares to
// src/world/procTex/procShades.js, so a recipe's material is drawn in the shades its archive uses, in the same
// proportions. Only shares are written - never a texel.
//   ARENA2_PATH=... node tools/procTexShades.mjs           write the shades
//   ARENA2_PATH=... node tools/procTexShades.mjs --check   exit 1 if the written shades differ from the files
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TextureFile, UNSUPPORTED_FILENAMES } from '../src/formats/textureFile.js';
import { isMain } from './lib/isMain.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
export const SHADES_FILE = 'src/world/procTex/procShades.js';
/** An archive is a surface's when at most this share of its texels is clear (a sprite's are far more). */
const SOLID = 0.01;

/** Each solid archive's shades as text: a run, `@` its first shade, then per-mille shares shade by shade. */
export function readShades(arena2) {
  const out = {};
  const names = readdirSync(arena2).filter((f) => /^TEXTURE\.\d{3}$/i.test(f));
  for (const f of names.sort()) {
    const name = f.toUpperCase();
    if (UNSUPPORTED_FILENAMES.includes(name)) continue;
    const t = new TextureFile();
    t.load(new Uint8Array(readFileSync(join(arena2, f))), name);
    const counts = new Float64Array(256);
    let total = 0,
      clear = 0;
    for (let r = 0; r < t.recordCount; r++) {
      const data = t.getDFBitmap(r, 0)?.data;
      if (!data) continue;
      for (const v of data) {
        if (v) counts[v]++;
        else clear++;
        total++;
      }
    }
    if (!total || clear / total > SOLID) continue;
    const drawn = total - clear;
    const runs = [];
    for (let run = 0; run < 16; run++) {
      const shares = Array.from({ length: 16 }, (_, shade) => Math.round((1000 * counts[run * 16 + shade]) / drawn));
      const lo = shares.findIndex((v) => v > 0);
      if (lo < 0) continue;
      let hi = 15;
      while (shares[hi] === 0) hi--;
      runs.push(`${run}@${lo}:${shares.slice(lo, hi + 1).join(',')}`);
    }
    out[Number(name.slice(8))] = runs.join(' ');
  }
  return out;
}

export function shadesSource(shades) {
  const lines = Object.entries(shades).map(([a, v]) => `  ${a}: '${v}',`);
  return `// @ts-check
// Each solid TEXTURE archive's shades, written by tools/procTexShades.mjs from the player's files: per run,
// \`run@first:shares\` - the per-mille share of the archive's texels each shade takes, from its first shade on.
// Shares only, never a texel.

/** @type {Record<number, string>} */
export const SHADES = {
${lines.join('\n')}
};

/**
 * An archive's shades as counts by palette index - only those within \`runs\` (\`[run, lightest, darkest]\` each)
 * when given - for a material drawn in its archive's proportions; null when the archive or the runs hold none.
 * @param {number} archive
 * @param {number[][]} [runs]
 * @returns {Record<number, number> | null}
 */
export function shadesOf(archive, runs) {
  const text = SHADES[archive];
  if (!text) return null;
  /** @type {Record<number, number>} */
  const out = {};
  let any = false;
  for (const part of text.split(' ')) {
    const [head, list] = part.split(':');
    const [run, first] = head.split('@').map(Number);
    list.split(',').forEach((share, k) => {
      const shade = first + k;
      const kept = !runs || runs.some(([want, lo, hi]) => want === run && shade >= lo && shade <= hi);
      if (kept && Number(share) > 0) {
        out[run * 16 + shade] = Number(share);
        any = true;
      }
    });
  }
  return any ? out : null;
}
`;
}

if (isMain(import.meta.url)) {
  const a2 = process.env.ARENA2_PATH;
  if (!a2) {
    console.error('set ARENA2_PATH to the game files (sh tools/fetch-data.sh)');
    process.exit(2);
  }
  const src = shadesSource(readShades(a2));
  const file = join(ROOT, SHADES_FILE);
  if (process.argv.includes('--check')) {
    const now = readFileSync(file, 'utf8');
    if (now !== src) {
      console.error(`${SHADES_FILE} differs from the files: node tools/procTexShades.mjs`);
      process.exit(1);
    }
    console.log(`${SHADES_FILE} matches`);
  } else {
    writeFileSync(file, src);
    console.log(`wrote ${SHADES_FILE}`);
  }
}
