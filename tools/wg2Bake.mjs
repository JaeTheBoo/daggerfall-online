// THE BAKE TOOL. Makes a region's bake offline - the erosion a client
// never runs - and writes it gzipped where the game serves it: `node tools/wg2Bake.mjs <id|all> [--out dir]`.
// `--check` bakes again and compares each print with the file's, writing nothing; `--doc <package.json>` applies an editor
// package as the authored overrides (its base must be the served bake); `--province <Key>` bakes a province's tiles
// (tiling.js; `--tile`, `--overlap`) and prints their manifest rows; `--lean` writes the runtime planes alone (a
// published tile's cut, bakeCodec.js RUNTIME). Reads the repository alone: no ARENA2. Each town is minted from its book in
// the ledger (TOWN_BOOKS), so a building that stands again keeps its id, slot and home key; a bake written to the
// game's own directory writes the books it minted back. `--byte-law` writes the far views' height of each byte
// (BYTE_LAW_FILE) from geology.js byteMetres, and bakes nothing.
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync, gunzipSync } from 'node:zlib';
import { isMain } from './lib/isMain.mjs';
import { TEST_REGIONS, testRegion } from '../src/world/gen2/testRegions.js';
import { bakeRegion, bakeTowns } from '../src/world/gen2/regionBake.js';
import { encodeBake, decodeBake, bakePrint } from '../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../src/world/gen2/regionSampler.js';
import { generateBakedTown } from '../src/world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../src/world/gen2/settle/settlementValidate.js';
import { mintIds, settlementMapId } from '../src/world/gen2/settle/buildingRecord.js';
import { TEST_SETTLEMENTS } from '../src/world/gen2/settle/testSettlements.js';
import { provinceTiles } from '../src/world/gen2/tiling.js';
import { worldManifest, GENERATORS } from '../src/world/gen2/manifest.js';
import { PROVINCE_OF_ID } from '../src/world/tamriel/tamrielLand.js';
import { importPackage } from '../src/world/gen2/edit/contentPackage.js';
import { docTowns, regionTowns } from '../src/world/gen2/edit/editLayers.js';
import { settlementOnPixel } from '../src/world/settlement/settlementPlaces.js';
import { setTamrielFit, tamrielFit } from '../src/world/tamriel/tamrielFrame.js';
import { canonReady } from '../src/world/gen2/canon.js';
import { byteMetres } from '../src/world/gen2/geology.js';

await canonReady();   // the relief is its own chunk: loaded before any bake reads the canon

export const BAKE_DIR = 'public/worldgen2';

/** The table of each byte's far height the seam reads (byteLaw.js). */
export const BYTE_LAW_FILE = 'src/world/gen2/byteLaw.js';
/** byteLaw.js's text: every byte's far height from byteMetres, each number as JavaScript reads it back exactly. */
export function byteLawSource() {
  const rows = [];
  for (let b = 0; b < 256; b += 8) rows.push(`  ${Array.from({ length: 8 }, (_, i) => String(byteMetres(b + i))).join(', ')},`);
  return [
    '// @ts-check',
    "// THE FAR VIEWS' HEIGHT OF EACH WOODS BYTE, metres over the sea: geology.js byteMetres, written out by",
    "// `node tools/wg2Bake.mjs --byte-law`. The seam blends a region's byte in these metres on every thread, and most of",
    '// those threads never load the landforms that make them. wg2_seam.test.js holds the table to byteMetres.',
    '/** byte -> metres. */',
    'export const BYTE_METRES = Object.freeze([',
    ...rows,
    ']);',
    '',
    "/** The lowest byte whose far height is nearest `metres`. The table never falls; the sea's bytes share one height.",
    ' *  @param {number} metres */',
    'export function byteNearest(metres) {',
    '  let lo = 0, hi = 255;',
    '  while (lo < hi) {',
    '    const mid = (lo + hi) >> 1;',
    '    if (BYTE_METRES[mid] < metres) lo = mid + 1;',
    '    else hi = mid;',
    '  }',
    '  const over = BYTE_METRES[lo] >= metres;',
    '  if (over && (lo === 0 || BYTE_METRES[lo] - metres < metres - BYTE_METRES[lo - 1])) return lo;',
    '  let below = over ? lo - 1 : lo;',
    '  while (below > 0 && BYTE_METRES[below - 1] === BYTE_METRES[below]) below--;',
    '  return below;',
    '}',
    '',
  ].join('\n');
}

/** The ledger of the towns' books: each town's ordinal and the book its ids were minted from. */
export const TOWN_BOOKS = 'src/world/gen2/data/townBooks.json';
/** The ledger as it stands. @returns {Record<string, { ordinal: number, book: any }>} */
export const townLedger = () => (existsSync(TOWN_BOOKS) ? JSON.parse(readFileSync(TOWN_BOOKS, 'utf8')).towns ?? {} : {});
/** The ledger with `books` minted for `towns` laid over it, its towns in id order. */
export function ledgerWith(ledger, towns, books) {
  const next = { ...ledger };
  for (const t of towns) next[t.id] = { ordinal: t.ordinal, book: books.get(t.id) };
  return Object.fromEntries(Object.keys(next).sort().map((id) => [id, next[id]]));
}

/** Bake one region spec to its bytes and print, and the books its towns were minted to. */
export function bakeBytes(spec, doc = null, lean = false, ledger = townLedger()) {
  const bake = bakeRegion(spec, { doc });
  // the region's towns: the prototypes and any the document placed, made on the bake's own ground (regionBake.js bakeTowns),
  // never on a pixel a published settlement holds under the bake's own fit
  const { removed } = docTowns(doc), towns = regionTowns(TEST_SETTLEMENTS.filter((t) => t.region === spec.id), doc);   // a document's town of a prototype's id stands in its place
  const was = tamrielFit(), books = Object.entries(ledger).map(([id, row]) => /** @type {[string, any]} */ ([id, row.book]));
  const held = (px, py) => settlementOnPixel(px, py)?.name ?? null;
  setTamrielFit(spec.fit);
  let made;
  try {
    made = bakeTowns(encodeBake(bake), towns, regionSampler, { generate: generateBakedTown, problems: settlementProblems, mint: mintIds, mapId: settlementMapId }, decodeBake, { books, removed, held });
  } finally {
    setTamrielFit(was);
  }
  bake.towns = made.towns;
  const bytes = encodeBake(bake, { lean });
  return { bytes, print: bakePrint(bytes), towns: towns.map((t) => ({ id: t.id, ordinal: t.ordinal })), books: made.books };
}
/** A served bake's raw bytes (its gzip opened). @param {string} file */
export const readBake = (file) => new Uint8Array(gunzipSync(readFileSync(file)));

if (isMain(import.meta.url)) {
  const args = process.argv.slice(2), arg = (k) => (args.includes(k) ? args[args.indexOf(k) + 1] : null);
  if (args.includes('--byte-law')) {
    writeFileSync(BYTE_LAW_FILE, byteLawSource());
    console.log(`${BYTE_LAW_FILE}: 256 bytes' far heights`);
    process.exit(0);
  }
  const which = args.find((a) => !a.startsWith('--') && ![arg('--out'), arg('--doc'), arg('--province'), arg('--tile'), arg('--overlap')].includes(a)) ?? 'all', out = arg('--out') ?? BAKE_DIR, check = args.includes('--check');
  const province = arg('--province'), m = worldManifest();
  const theatre = province ? Number(Object.keys(PROVINCE_OF_ID).find((t) => PROVINCE_OF_ID[t] === province)) : 0;
  if (province && !theatre) { console.error(`no province ${province}: ${Object.values(PROVINCE_OF_ID).join(', ')}`); process.exit(2); }
  const specs = province ? provinceTiles(m.fit, theatre, province, { tile: Number(arg('--tile') ?? 128), overlap: Number(arg('--overlap') ?? 12), seed: m.worldSeed })
    : which === 'all' ? TEST_REGIONS : [testRegion(which)];
  if (specs.some((s) => !s)) { console.error(`no region ${which}: ${TEST_REGIONS.map((r) => r.id).join(', ')}`); process.exit(2); }
  let bad = 0;
  const pkgFile = arg('--doc');
  for (const spec of specs) {
    let doc = null;
    if (pkgFile) {
      const got = importPackage(JSON.parse(readFileSync(pkgFile, 'utf8')), bakePrint(readBake(join(BAKE_DIR, `${spec.id}.wg2.gz`))));
      if (got.refused) { console.error(`${spec.id}: the package is refused - ${got.refused.join('; ')}`); process.exit(1); }
      doc = got.doc;
    }
    const t0 = Date.now(), baked = bakeBytes(spec, doc, args.includes('--lean')), { bytes, print } = baked, file = join(out, `${spec.id}.wg2.gz`);
    if (check) {
      const had = existsSync(file) ? bakePrint(readBake(file)) : '(none)';
      if (had !== print) bad++;
      console.log(`${spec.id}: ${print} (file ${had}) ${had === print ? 'same' : 'DIFFERENT'} in ${Date.now() - t0} ms`);
      continue;
    }
    mkdirSync(out, { recursive: true });
    const gz = gzipSync(bytes, { level: 9 });
    writeFileSync(file, gz);
    if (out === BAKE_DIR && baked.towns.length) writeFileSync(TOWN_BOOKS, `${JSON.stringify({ towns: ledgerWith(townLedger(), baked.towns, baked.books) }, null, 2)}\n`);
    console.log(`${spec.id}: ${print}, ${bytes.length} bytes (${gz.length} gzipped) in ${Date.now() - t0} ms -> ${file}`);
    if (spec.tiling) console.log(`  manifest row: ${JSON.stringify({ id: spec.id, rect: spec.rect, bake: `${spec.id}.wg2`, print, generator: GENERATORS[GENERATORS.length - 1], revision: 1, tiling: spec.tiling, core: spec.core })}`);
  }
  if (bad) process.exit(1);
}
