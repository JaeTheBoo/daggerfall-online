// A production build can ship the forge's layer strips as lossless WebP, about 62% of the PNGs' bytes. The tree keeps
// the PNGs. tools/studioWebp.py encodes them into a cache folder, and a build run with FORGE_WEBP_CACHE naming that
// folder puts each strip's WebP in place of the PNG it wrote. The listing keeps the PNG names, and the game asks for the
// WebP by the flag this sets (src/systems/studioArt/forgeWebp.js). A strip with no WebP, or one made from other bytes,
// stops the build before any strip is swapped, so a site never ships some strips of one kind and some of the other.
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, linkSync, readFileSync, readdirSync, statSync, unlinkSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { STUDIO_DIR } from '../src/systems/studioArt/studioArt.js';
import { LAYER_DIR } from '../src/systems/studioArt/forgeLayers.js';

/** The variable that names the cache folder; without it the build ships the PNGs. */
export const FORGE_WEBP_CACHE = 'FORGE_WEBP_CACHE';
/** The cache's list of strips (tools/studioWebp.py): `{ encoder, files: { "<body>/<name>.png": { sha256, webp } } }`,
 *  each strip's PNG by its SHA-256 and its WebP's size in bytes. */
export const FORGE_WEBP_MANIFEST = 'manifest.json';

/** Every PNG under `dir`, as paths under it with / between folders, sorted; none when there is no folder. */
function pngsUnder(dir, at = '') {
  if (!existsSync(join(dir, at))) return [];
  const out = [];
  for (const entry of readdirSync(join(dir, at), { withFileTypes: true })) {
    const path = at ? `${at}/${entry.name}` : entry.name;
    if (entry.isDirectory()) out.push(...pngsUnder(dir, path));
    else if (path.endsWith('.png')) out.push(path);
  }
  return out.sort();
}

/**
 * The strips under `layers` (a build's `art/studio/forge/layers`) checked against the cache in `cache`: `swaps`, each
 * PNG with the cached WebP that takes its place, and `problems`, one line for each strip the cache cannot answer.
 * @param {string} layers @param {string} cache
 */
export function forgeWebpPlan(layers, cache) {
  const pngs = pngsUnder(layers);
  if (!pngs.length) return { swaps: [], problems: [] };
  let known;
  try {
    known = JSON.parse(readFileSync(join(cache, FORGE_WEBP_MANIFEST), 'utf8'))?.files;
  } catch (e) {
    return { swaps: [], problems: [`${join(cache, FORGE_WEBP_MANIFEST)} will not read (${e?.code ?? e?.message ?? e})`] };
  }
  const swaps = [], problems = [];
  for (const rel of pngs) {
    const png = join(layers, rel), webp = join(cache, `${rel.slice(0, -'.png'.length)}.webp`);
    const entry = known?.[rel];
    const sha = createHash('sha256').update(readFileSync(png)).digest('hex');
    if (!entry) problems.push(`${rel}: not in the cache`);
    else if (entry.sha256 !== sha) problems.push(`${rel}: the cache's WebP was made from other bytes`);
    else if (!existsSync(webp) || statSync(webp).size !== entry.webp) problems.push(`${rel}: the cache's WebP is missing or cut short`);
    else swaps.push({ png, webp, out: `${png.slice(0, -'.png'.length)}.webp` });
  }
  return { swaps, problems };
}

/**
 * Each PNG of the plan removed and its WebP put in its place: linked where the cache is on the same disk (the encoder
 * writes a new file for each strip and never into one it made, so a link keeps its bytes), copied where it is not.
 * Answers the bytes before and after. @param {{ png: string, webp: string, out: string }[]} swaps
 */
export function swapForgeStrips(swaps) {
  let png = 0, webp = 0;
  for (const { png: from, webp: cached, out } of swaps) {
    png += statSync(from).size;
    unlinkSync(from);
    try {
      linkSync(cached, out);
    } catch {
      copyFileSync(cached, out);
    }
    webp += statSync(out).size;
  }
  return { png, webp };
}

const mb = (bytes) => `${(bytes / 1e6).toFixed(1)} MB`;

/**
 * The Vite plugin. Without the cache (FORGE_WEBP_CACHE unset or empty) it does nothing, and the build ships the PNGs.
 * With it, the build sets `import.meta.env.FORGE_WEBP` and swaps the strips once the bundle is written.
 * @param {{ cache?: string }} [options]
 */
export function forgeWebp({ cache = process.env[FORGE_WEBP_CACHE] } = {}) {
  if (!cache) return { name: 'forge-webp' };
  let layers = '';
  return {
    name: 'forge-webp',
    apply: 'build',
    config: () => ({ define: { 'import.meta.env.FORGE_WEBP': JSON.stringify('1') } }),
    configResolved(config) {
      layers = resolve(config.root, config.build.outDir, STUDIO_DIR, LAYER_DIR);
    },
    writeBundle() {
      const { swaps, problems } = forgeWebpPlan(layers, resolve(cache));
      if (problems.length) {
        const shown = problems.slice(0, 20).map((line) => `  ${line}`).join('\n');
        throw new Error(`[forge-webp] ${problems.length} forge strips have no WebP to ship in ${resolve(cache)} - run`
          + ` python3 -I tools/studioWebp.py --cache <that folder>, or build without ${FORGE_WEBP_CACHE}:\n${shown}`);
      }
      const { png, webp } = swapForgeStrips(swaps);
      console.log(`[forge-webp] ${swaps.length} forge strips shipped as WebP: ${mb(png)} as PNG, ${mb(webp)} as WebP`);
    },
  };
}
