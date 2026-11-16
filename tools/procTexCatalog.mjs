// The procedural textures' catalog: every TEXTURE archive's record sizes and frame counts, read from the player's
// ARENA2 and written as numbers to src/world/procTex/procCatalog.js, so a recipe paints each record at its own size and the
// tests can walk every record without the game's files. Only sizes and counts are written - never a texel.
//   ARENA2_PATH=... node tools/procTexCatalog.mjs           write the catalog
//   ARENA2_PATH=... node tools/procTexCatalog.mjs --check   exit 1 if the written catalog differs from the files
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { TextureFile, UNSUPPORTED_FILENAMES } from '../src/formats/textureFile.js';
import { isMain } from './lib/isMain.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
export const CATALOG_FILE = 'src/world/procTex/procCatalog.js';

/** Each archive's records as run-length text: `WxH` or `WxHfF` (F frames) a record, `*N` for N alike in a row. */
export function readCatalog(arena2) {
  const out = {};
  const names = readdirSync(arena2).filter((f) => /^TEXTURE\.\d{3}$/i.test(f));
  for (const f of names.sort()) {
    const name = f.toUpperCase();
    if (UNSUPPORTED_FILENAMES.includes(name)) continue;
    const t = new TextureFile();
    t.load(new Uint8Array(readFileSync(join(arena2, f))), name);
    const recs = [];
    for (let r = 0; r < t.recordCount; r++) {
      const { width, height } = t.getSize(r);
      const frames = t.getFrameCount(r);
      recs.push(`${width}x${height}${frames > 1 ? `f${frames}` : ''}`);
    }
    const runs = [];
    for (const r of recs) {
      const last = runs[runs.length - 1];
      if (last && last[0] === r) last[1]++;
      else runs.push([r, 1]);
    }
    out[Number(name.slice(8))] = runs.map(([r, n]) => (n > 1 ? `${r}*${n}` : r)).join(' ');
  }
  return out;
}

export function catalogSource(cat) {
  const lines = Object.entries(cat).map(([a, v]) => `  ${a}: '${v}',`);
  return `// @ts-check
// Every TEXTURE archive's record sizes and frame counts, written by tools/procTexCatalog.mjs from the player's files:
// \`WxH\` a record (\`fN\` its frames when more than one), \`*N\` for N alike in a row. Numbers only, never a texel.

/** @type {Record<number, string>} */
export const CATALOG = {
${lines.join('\n')}
};

/** An archive's records as \`{ width, height, frames }\`, or null for an archive the catalog does not hold. */
export function catalogRecords(archive) {
  const text = CATALOG[archive];
  if (text === undefined) return null;
  const out = [];
  for (const part of text.split(' ')) {
    const m = /^(\\d+)x(\\d+)(?:f(\\d+))?(?:\\*(\\d+))?$/.exec(part);
    if (!m) throw new Error(\`procTex catalog: bad entry '\${part}' in archive \${archive}\`);
    for (let k = 0; k < Number(m[4] ?? 1); k++) out.push({ width: Number(m[1]), height: Number(m[2]), frames: Number(m[3] ?? 1) });
  }
  return out;
}
`;
}

if (isMain(import.meta.url)) {
  const a2 = process.env.ARENA2_PATH;
  if (!a2) {
    console.error('set ARENA2_PATH to the game files (sh tools/fetch-data.sh)');
    process.exit(2);
  }
  const src = catalogSource(readCatalog(a2));
  const file = join(ROOT, CATALOG_FILE);
  if (process.argv.includes('--check')) {
    const now = readFileSync(file, 'utf8');
    if (now !== src) {
      console.error(`${CATALOG_FILE} differs from the files: node tools/procTexCatalog.mjs`);
      process.exit(1);
    }
    console.log(`${CATALOG_FILE} matches`);
  } else {
    writeFileSync(file, src);
    console.log(`wrote ${CATALOG_FILE}`);
  }
}
