// A production build ships the forge's layer strips smaller than the tree keeps them. Many strips are byte-for-byte
// copies of another (a face no run moves, a depth two garments share): the build keeps the first of each in sorted
// order, removes the rest, and names them in the studio's listing, so the game fetches the kept file in their place.
// It can also ship each kept strip as lossless WebP, about 62% of the PNG's bytes: tools/studioWebp.py encodes them
// into a cache folder, a build run with FORGE_WEBP_CACHE naming it swaps each PNG for its WebP, and the game asks for
// the WebP by the flag this sets (src/systems/studioArt/forgeWebp.js). The listing keeps the PNG names. A strip the
// cache cannot answer stops the build before any strip is removed or swapped, so no site ships half of either.
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, linkSync, readFileSync, readdirSync, statSync, unlinkSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { STUDIO_DIR, STUDIO_INDEX } from '../src/systems/studioArt/studioArt.js';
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

/** Each strip under `layers` (a build's `art/studio/forge/layers`) by its path under it, sorted: its PNG's SHA-256.
 *  @param {string} layers @returns {Map<string, string>} */
export function stripHashes(layers) {
  return new Map(pngsUnder(layers).map((rel) => [rel, createHash('sha256').update(readFileSync(join(layers, rel))).digest('hex')]));
}

/**
 * The strips that are copies of another, by their bytes: `copies`, each kept strip (the first of those bytes in sorted
 * order) with the strips shipped as it, as the listing names them (`{ "male/a.png": ["male/b.png"] }`), and `kept`,
 * every strip that keeps its own file, with its hash. @param {Map<string, string>} hashes stripHashes'
 */
export function stripCopies(hashes) {
  const first = new Map(), kept = new Map();
  /** @type {Record<string, string[]>} */
  const copies = {};
  for (const rel of [...hashes.keys()].sort()) {
    const sha = hashes.get(rel), was = first.get(sha);
    if (was === undefined) {
      first.set(sha, rel);
      kept.set(rel, sha);
    } else (copies[was] ??= []).push(rel);
  }
  return { kept, copies };
}

/** The studio's listing (scripts/studioArtIndex.mjs) with `copies` named under its `layers` (forgeWebp.js reads them).
 *  @param {string} text the listing @param {Record<string, string[]>} copies stripCopies' */
export function listingWithCopies(text, copies) {
  const listing = JSON.parse(text);
  return `${JSON.stringify({ ...listing, layers: { ...listing.layers, copies } })}\n`;
}

/**
 * The strips under `layers` checked against the cache in `cache`: `swaps`, each PNG with the cached WebP that takes
 * its place, and `problems`, one line for each strip the cache cannot answer. `hashes` names the strips to ship, every
 * one by default. @param {string} layers @param {string} cache @param {Map<string, string>} [hashes] stripHashes'
 */
export function forgeWebpPlan(layers, cache, hashes = stripHashes(layers)) {
  if (!hashes.size) return { swaps: [], problems: [] };
  let known;
  try {
    known = JSON.parse(readFileSync(join(cache, FORGE_WEBP_MANIFEST), 'utf8'))?.files;
  } catch (e) {
    return { swaps: [], problems: [`${join(cache, FORGE_WEBP_MANIFEST)} will not read (${e?.code ?? e?.message ?? e})`] };
  }
  const swaps = [], problems = [];
  for (const [rel, sha] of hashes) {
    const png = join(layers, rel), webp = join(cache, `${rel.slice(0, -'.png'.length)}.webp`);
    const entry = known?.[rel];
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
 * The Vite plugin, on every build: the copies left out once the bundle is written. With the cache (FORGE_WEBP_CACHE
 * set and not empty) it also sets `import.meta.env.FORGE_WEBP` and swaps the kept strips for their WebP; without it
 * the build ships them as PNG. The dev server serves the tree as it is.
 * @param {{ cache?: string }} [options]
 */
export function forgeWebp({ cache = process.env[FORGE_WEBP_CACHE] } = {}) {
  let out = '';
  return {
    name: 'forge-webp',
    apply: 'build',
    ...(cache ? { config: () => ({ define: { 'import.meta.env.FORGE_WEBP': JSON.stringify('1') } }) } : {}),
    configResolved(config) {
      out = resolve(config.root, config.build.outDir);
    },
    writeBundle() {
      const layers = join(out, STUDIO_DIR, LAYER_DIR), index = join(out, STUDIO_DIR, STUDIO_INDEX);
      const { kept, copies } = stripCopies(stripHashes(layers));
      const left = Object.values(copies).flat();
      if (left.length && !existsSync(index)) {
        throw new Error(`[forge-webp] ${left.length} forge strips are copies of another, and there is no studio listing to name them in (${index})`);
      }
      const { swaps, problems } = cache ? forgeWebpPlan(layers, resolve(cache), kept) : { swaps: [], problems: [] };
      if (problems.length) {
        const shown = problems.slice(0, 20).map((line) => `  ${line}`).join('\n');
        throw new Error(`[forge-webp] ${problems.length} forge strips have no WebP to ship in ${resolve(cache)} - run`
          + ` python3 -I tools/studioWebp.py --cache <that folder>, or build without ${FORGE_WEBP_CACHE}:\n${shown}`);
      }
      if (left.length) {
        writeFileSync(index, listingWithCopies(readFileSync(index, 'utf8'), copies));
        let bytes = 0;
        for (const rel of left) {
          bytes += statSync(join(layers, rel)).size;
          unlinkSync(join(layers, rel));
        }
        console.log(`[forge-webp] ${left.length} forge strips are copies of another and ship as it: ${mb(bytes)} of PNG left out`);
      }
      if (!swaps.length) return;
      const { png, webp } = swapForgeStrips(swaps);
      console.log(`[forge-webp] ${swaps.length} forge strips shipped as WebP: ${mb(png)} as PNG, ${mb(webp)} as WebP`);
    },
  };
}
