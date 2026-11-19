// STUDIO1 (2026-10-17, bible/07-Rendering/Studio-Art.md): THE STUDIO'S LISTING, MADE WHERE IT IS SERVED.
//
// The studio (src/systems/studioArt/studioArt.js) is a folder the game's artists drop pictures into. What the game
// wears is what the folder holds: the dev server answers `art/studio/index.json` from a listing it keeps and makes
// again after every ask and every change it sees, and the build writes the same listing beside the pictures it copies -
// so a picture dropped in (from a checkout, or through GitHub's own upload page) is worn on a later load and the next
// deploy, and there is no list for anyone to keep. Every other pack the port carries ships a committed index made by a tool (vendor/*/*.index.json); those are
// third-party archives that change when a tool re-extracts them, and this is a folder people paint into.
//
// The folder's rules live here once, for the listing, the doctrine sweep (test/tooling/doctrine.test.js) and the
// artists' check (tools/studioArt.mjs):
//
//   public/art/studio/README.md       the artists' guide
//   public/art/studio/artists.json    the roster - each artist's folder, name and the word that approved them
//   public/art/studio/<artist>/...    an artist's own drawings, any folders deep: PNG, named by what they replace
//
// A picture the rules refuse is left out of the listing (the game draws what it drew before) and named in the
// problems; the suite fails on any problem, so none ships.
import { readdirSync, readFileSync, statSync, openSync, readSync, closeSync } from 'node:fs';
import { open, stat } from 'node:fs/promises';
import { join, relative, isAbsolute } from 'node:path';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import {
  studioFile,
  forgeCifFile,
  forgeBowFile,
  forgeCifLayerFile,
  forgeHeldFile,
  forgeWearFile,
  forgeLanternFile,
  STUDIO_DIR,
  STUDIO_INDEX,
  STUDIO_LABEL,
} from '../src/systems/studioArt/studioArt.js';
import { forgeLayerFile, forgeLayerListing } from '../src/systems/studioArt/forgeLayers.js';
import { forgeOwnFile } from '../src/systems/studioArt/forgeOwnPictures.js';

/** The studio in the tree. */
export const STUDIO_TREE = `public/${STUDIO_DIR}`;
/** The roster: `{ artists: [{ folder, name, approved }] }`. */
export const STUDIO_ROSTER = 'artists.json';
/** The artists' guide. */
export const STUDIO_README = 'README.md';
/** The largest side a picture may have, texels - a little over twice Vanilla Enhanced's largest (941), and the studio's
 *  pictures are decoded whole (the vendor tier takes no Texture detail cap). */
export const STUDIO_MAX_SIDE = 2048;
/** The widest a forge layer strip may be, texels: a cell of 256 for each of a stroke's 9 frames. The game decodes the
 *  strip and lays its cells itself (forgeLayers.js composeFrame), never as a texture, and a thrust's reach outgrows 2048
 *  only in width. */
export const FORGE_STRIP_MAX_WIDTH = 9 * 256;
/** The largest file, bytes: every picture is published with the site and the desktop app. */
export const STUDIO_MAX_BYTES = 4 * 1024 * 1024;
/** What every name in the studio may be - an artist's folder, a folder in it, a picture's file: letters, digits and
 *  `_ . -`, a letter or digit at each end (AUDIT STUDIO1 C6). The game asks for a picture by its name over the web, where
 *  `#`, `?` and `+` are not a file's (a dev server answers the page instead), git lists an accented name quoted (the
 *  doctrine's sweep could not find it), and the desktop release is checked out on Windows (no `:` or `*`, no name ending
 *  in a dot). */
export const STUDIO_NAME = /^[A-Za-z0-9](?:[A-Za-z0-9_.-]*[A-Za-z0-9])?$/;
/** The names Windows keeps for itself, with or without an extension - a folder so named would not check out there. */
export const STUDIO_RESERVED = /^(con|prn|aux|nul|com\d|lpt\d)(\.|$)/i;
/** What an artist's computer leaves in a folder and git never commits (.gitignore's): passed over, never said. */
export const STUDIO_LITTER = /^(\.DS_Store|Thumbs\.db|desktop\.ini|\._.*)$/;

/** Every file under `dir`, as paths under it, sorted - each with whether it is a link (`link`). */
function walk(dir, base = '') {
  let names;
  try {
    names = readdirSync(join(dir, base), { withFileTypes: true });
  } catch {
    return [];
  }
  const out = [];
  for (const d of names) {
    if (STUDIO_LITTER.test(d.name)) continue;
    const rel = base ? `${base}/${d.name}` : d.name;
    if (d.isDirectory()) {
      for (const file of walk(dir, rel)) out.push(file); // a folder of the forge's layers outgrows a spread's arguments
    } else out.push({ path: rel, link: d.isSymbolicLink() });
  }
  return out.sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));
}

/** A PNG's size off its header (the signature, then IHDR's width and height), or null when the bytes are no PNG. */
export function pngSize(bytes) {
  const b = Buffer.from(bytes ?? []);
  const sig = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
  if (b.length < 24 || sig.some((v, i) => b[i] !== v) || b.toString('latin1', 12, 16) !== 'IHDR') return null;
  return { width: b.readUInt32BE(16), height: b.readUInt32BE(20) };
}

/** The roster, read; `problems` gets what is wrong with it. */
export function readStudioRoster(root = process.cwd(), problems = []) {
  let doc;
  try {
    doc = JSON.parse(readFileSync(join(root, STUDIO_TREE, STUDIO_ROSTER), 'utf8'));
  } catch (e) {
    problems.push(`${STUDIO_ROSTER}: the roster will not read (${e?.message ?? e}) - no artist's pictures are worn`);
    return [];
  }
  const artists = [];
  for (const a of Array.isArray(doc?.artists) ? doc.artists : []) {
    if (
      !STUDIO_NAME.test(a?.folder ?? '') ||
      STUDIO_RESERVED.test(a.folder) ||
      typeof a.name !== 'string' ||
      !a.name ||
      typeof a.approved !== 'string' ||
      !a.approved
    ) {
      problems.push(
        `${STUDIO_ROSTER}: ${JSON.stringify(a)} - an artist needs a folder (letters, digits, _ . -), a name, and the word that approved them`,
      );
      continue;
    }
    if (artists.some((x) => x.folder.toLowerCase() === a.folder.toLowerCase())) {
      problems.push(`${STUDIO_ROSTER}: "${a.folder}" twice`);
      continue;
    }
    artists.push(a);
  }
  return artists;
}

/** The first bytes of a file - enough for a PNG's header. */
function head(file) {
  const fd = openSync(file, 'r');
  try {
    const b = Buffer.alloc(24);
    const n = readSync(fd, b, 0, 24, 0);
    return b.subarray(0, n);
  } finally {
    closeSync(fd);
  }
}

/**
 * One file judged by its path alone: `{ problem }` keeps it out, `{ entry }` is a picture whose bytes are read next, and
 * null is the studio's own guide or roster.
 * @param {string} path @param {boolean} link @param {Set<string>} folders
 */
function byName(path, link, folders) {
  if (!path.includes('/')) {
    if (path === STUDIO_ROSTER || path === STUDIO_README) return null;
    return {
      problem: `${path}: the studio's own folder holds only ${STUDIO_README} and ${STUDIO_ROSTER} - a picture goes in its artist's folder`,
    };
  }
  const artist = path.split('/')[0];
  if (path.split('/').some((n) => !STUDIO_NAME.test(n) || STUDIO_RESERVED.test(n))) {
    return {
      problem: `${path}: a name here is letters, digits and _ . - only, a letter or digit at each end (no spaces, accents, # or ? - the game asks for the picture by its name over the web)`,
    };
  }
  if (!folders.has(artist)) {
    return {
      problem: `${path}: "${artist}" is not on the roster (${STUDIO_ROSTER}) - an artist is added there before their folder is worn`,
    };
  }
  if (!/\.png$/i.test(path)) {
    return {
      problem: `${path}: only PNG pictures go in the studio (keep working files - .psd, .aseprite, .kra - outside public/; everything here is published)`,
    };
  }
  // the forge's first-person frames, their layers and their wear maps are named by their weapon file, its body layers
  // by their body, layer and animation, its held bows by their weapon code, what the left hand holds by the mod
  // archive and its layer, the hip lantern by its one sheet, and a picture of the forge's own that no record names by
  // its listed path (forgeOwnPictures.js)
  const entry =
    studioFile(path) ??
    forgeCifFile(path) ??
    forgeCifLayerFile(path) ??
    forgeLayerFile(path) ??
    forgeBowFile(path) ??
    forgeHeldFile(path) ??
    forgeWearFile(path) ??
    forgeLanternFile(path) ??
    forgeOwnFile(path);
  if (!entry) {
    return {
      problem: `${path}: the name says nothing the game wears - name it <archive>_<record>-<frame>.png (a dye after it as the game asks it: _Iron, never _iron or _Silver), a label after "${STUDIO_LABEL}" if you like (38181_1-0${STUDIO_LABEL}cart-side.png)`,
    };
  }
  if (link) {
    return {
      problem: `${path}: a link, not a picture - the picture itself goes here (what a link points at is not in the commit)`,
    };
  }
  return { entry };
}

/**
 * What a picture's bytes say: the problem that keeps it out, or null when it may be worn.
 * @param {string} path @param {{ bytes?: number, first?: Uint8Array, error?: string }} read
 */
function byBytes(path, read) {
  if (read.error !== undefined) return `${path}: will not read (${read.error})`;
  const bytes = /** @type {number} */ (read.bytes);
  if (bytes > STUDIO_MAX_BYTES)
    return `${path}: ${(bytes / 1048576).toFixed(1)} MB - a picture may be ${STUDIO_MAX_BYTES / 1048576} MB at most`;
  const size = pngSize(read.first);
  if (!size) return `${path}: not a PNG inside (re-export it as PNG)`;
  const wide = forgeLayerFile(path) ? FORGE_STRIP_MAX_WIDTH : STUDIO_MAX_SIDE;
  if (!size.width || !size.height || size.width > wide || size.height > STUDIO_MAX_SIDE)
    return `${path}: ${size.width} x ${size.height} - ${wide === STUDIO_MAX_SIDE ? `a side may be ${STUDIO_MAX_SIDE}` : `a strip may be ${wide} wide and ${STUDIO_MAX_SIDE} tall`} at most`;
  return null;
}

/** Why a file would not read, as the artist is told it. */
const readError = (err) => String(err?.code ?? err?.message ?? err);

/**
 * The pictures the game may wear, in the walk's order, each named picture's bytes asked of `readOf`; every file kept
 * out is said in `problems`. One picture a slot: the first path wins.
 * @param {{ path: string, link: boolean }[]} walked @param {Set<string>} folders @param {string[]} problems
 * @param {(path: string) => { bytes?: number, first?: Uint8Array, error?: string }} readOf
 */
function judge(walked, folders, problems, readOf) {
  const files = [];
  const keys = new Map();
  for (const { path, link } of walked) {
    const named = byName(path, link, folders);
    if (!named) continue;
    if (named.problem) {
      problems.push(named.problem);
      continue;
    }
    const bad = byBytes(path, readOf(path));
    if (bad) {
      problems.push(bad);
      continue;
    }
    const { key } = named.entry;
    if (keys.has(key)) {
      problems.push(`${path}: ${keys.get(key)} already paints ${key} - one picture a slot`);
      continue;
    }
    keys.set(key, path);
    files.push(path);
  }
  return files;
}

/**
 * THE FOLDER, READ: every picture the game may wear (`files`, paths under the studio, sorted), what keeps any other file
 * out (`problems`, one line each, said to the artist), and the roster.
 */
export function studioListing(root = process.cwd()) {
  const dir = join(root, STUDIO_TREE);
  const problems = [];
  const roster = readStudioRoster(root, problems);
  const folders = new Set(roster.map((a) => a.folder));
  const files = judge(walk(dir), folders, problems, (path) => {
    const full = join(dir, path);
    try {
      return { bytes: statSync(full).size, first: head(full) };
    } catch (err) {
      return { error: readError(err) };
    }
  });
  return { files, problems, roster };
}

/** How many pictures the kept listing reads at once: a disk answers many asks together far sooner than one by one. */
export const STUDIO_READS_AT_ONCE = 32;

/**
 * A picture's size, time and first bytes; what `had` read is kept while the size and the time are the same.
 * @param {string} full @param {{ bytes: number, mtimeMs: number, first: Uint8Array } | undefined} had
 */
async function readKept(full, had) {
  try {
    const s = await stat(full);
    if (had && had.bytes === s.size && had.mtimeMs === s.mtimeMs) return had;
    const file = await open(full, 'r');
    try {
      const b = Buffer.alloc(24);
      const { bytesRead } = await file.read(b, 0, 24, 0);
      return { bytes: s.size, mtimeMs: s.mtimeMs, first: b.subarray(0, bytesRead) };
    } finally {
      await file.close();
    }
  } catch (err) {
    return { error: readError(err) };
  }
}

/**
 * The same listing as `studioListing`, read with many pictures open at once. `kept` (path -> what was read) carries the
 * reads to the next listing, so a picture unchanged since is not opened again: the folder holds tens of thousands.
 * @param {string} [root] @param {Map<string, any>} [kept]
 */
export async function studioListingKept(root = process.cwd(), kept = new Map()) {
  const dir = join(root, STUDIO_TREE);
  const problems = [];
  const roster = readStudioRoster(root, problems);
  const folders = new Set(roster.map((a) => a.folder));
  const walked = walk(dir);
  const named = walked.filter(({ path, link }) => byName(path, link, folders)?.entry).map(({ path }) => path);
  const reads = new Map();
  let next = 0;
  const reader = async () => {
    while (next < named.length) {
      const path = named[next++];
      const read = await readKept(join(dir, path), kept.get(path));
      reads.set(path, read);
      if (read.error === undefined) kept.set(path, read);
    }
  };
  await Promise.all(Array.from({ length: STUDIO_READS_AT_ONCE }, reader));
  for (const path of [...kept.keys()]) if (!reads.has(path) || reads.get(path).error !== undefined) kept.delete(path);
  const files = judge(walked, folders, problems, (path) => reads.get(path));
  return { files, problems, roster };
}

/** The listing as the game reads it (studioArt.js STUDIO_INDEX): the forge's layer strips said by the index's names
 *  (forgeLayers.js forgeLayerListing), every other picture by its path. */
export function studioIndexJson(listing) {
  const strips = listing.files.filter((path) => forgeLayerFile(path));
  const files = listing.files.filter((path) => !forgeLayerFile(path));
  return `${JSON.stringify({ studio: 1, files, ...(strips.length ? { layers: forgeLayerListing(strips) } : {}) })}\n`;
}

/** The served path of the listing. */
export const STUDIO_INDEX_PATH = `/${STUDIO_DIR}/${STUDIO_INDEX}`;

/**
 * The dev server's listing, made on a thread of its own and kept. Reading every picture inside a request held the
 * server's one thread, and every other ask with it, for as long as the folder took to read - minutes, on Windows.
 * The listing is made when the server starts, served as last made, and made again after each ask and each change the
 * watcher sees; asks and changes that come while one is made share the next. Problems are said when they change.
 * @param {string} root @param {(problem: string) => void} say
 */
function keptStudioIndex(root, say) {
  /** @type {Worker | null} */
  let worker = null;
  try {
    worker = new Worker(new URL(import.meta.url), { workerData: { studioIndexWorker: true, root } });
    worker.unref();
  } catch {
    worker = null;
  }
  /** @type {{ ok: (v: any) => void, no: (e: any) => void }[]} */
  const waiting = [];
  const fail = (e) => {
    worker = null;
    for (const w of waiting.splice(0)) w.no(e);
  };
  worker?.on('message', (m) => {
    const w = waiting.shift();
    if (m.error === undefined) w?.ok(m);
    else w?.no(new Error(m.error));
  });
  worker?.on('error', fail);
  worker?.on('exit', () => fail(new Error('the studio listing worker stopped')));
  /** @type {string | null} */ let latest = null;
  /** @type {Promise<string> | null} */ let making = null;
  let again = false;
  let said = '';
  let closed = false;
  // a worker that will not start or has stopped leaves the listing made here, as the server made it before; a closed
  // server reads nothing more
  const madeHere = () => {
    if (closed) return { json: latest ?? studioIndexJson({ files: [] }), problems: said ? said.split('\n') : [] };
    const listing = studioListing(root);
    return { json: studioIndexJson(listing), problems: listing.problems };
  };
  const ask = () =>
    new Promise((ok, no) => {
      if (!worker) return no(new Error('no studio listing worker'));
      waiting.push({ ok, no });
      worker.postMessage('list');
    }).catch(madeHere);
  const make = () => {
    making = ask().then((/** @type {{ json: string, problems: string[] }} */ { json, problems }) => {
      const now = problems.join('\n');
      if (now !== said) for (const p of problems) say(p);
      said = now;
      latest = json;
      making = null;
      if (again) {
        again = false;
        make();
      }
      return json;
    });
    return making;
  };
  make();
  return {
    /** The listing to serve: the last made, or the first while it is made. */
    get: () => (latest !== null ? Promise.resolve(latest) : (making ?? make())),
    /** Make the listing again: now, or once after the one being made. */
    refresh() {
      if (making) again = true;
      else make();
    },
    close() {
      closed = true;
      worker?.terminate();
      worker = null;
    },
  };
}

if (!isMainThread && workerData?.studioIndexWorker) {
  const kept = new Map();
  parentPort?.on('message', async () => {
    try {
      const listing = await studioListingKept(workerData.root, kept);
      parentPort?.postMessage({ json: studioIndexJson(listing), problems: listing.problems });
    } catch (e) {
      parentPort?.postMessage({ error: String(e?.message ?? e) });
    }
  });
}

/**
 * The Vite plugin: the dev server answers the listing it keeps (made again after each ask and each change, so a picture
 * dropped in is worn on a later load), and the build writes it beside the pictures. A problem is said in the dev
 * server's log and the build's warnings; the picture it names is left out.
 */
export function studioArtIndex(root = process.cwd()) {
  return {
    name: 'studio-art-index',
    configureServer(server) {
      const dir = join(root, STUDIO_TREE);
      const index = keptStudioIndex(root, (p) => server.config.logger.warn(`[studio] ${p}`));
      server.httpServer?.once('close', () => index.close());
      server.watcher?.on('all', (_event, file) => {
        const rel = relative(dir, file);
        if (rel && !rel.startsWith('..') && !isAbsolute(rel)) index.refresh();
      });
      server.middlewares.use((req, res, next) => {
        if ((req.url ?? '').split('?')[0] !== STUDIO_INDEX_PATH) return next();
        index.get().then((json) => {
          res.setHeader('Content-Type', 'application/json');
          res.setHeader('Cache-Control', 'no-store');
          res.end(json);
          index.refresh();
        }, next);
      });
    },
    generateBundle() {
      const listing = studioListing(root);
      for (const p of listing.problems) this.warn(`[studio] ${p}`);
      this.emitFile({ type: 'asset', fileName: `${STUDIO_DIR}/${STUDIO_INDEX}`, source: studioIndexJson(listing) });
    },
  };
}
