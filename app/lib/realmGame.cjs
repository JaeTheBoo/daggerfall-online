// A realm's game, read from the realm's own host and kept on disk. The realm's servers seat one build alone, so a
// realm's copy of the app carries no game: it asks the host for each file the page asks for and keeps what it gets.
//   - a page (an .html file) is asked for every time, so a new build is seen at the next load;
//   - a file whose name carries its content's hash never changes, and is asked for once;
//   - any other file is asked for once a build: the page's build tag names the build, and a kept file of another
//     build is asked for again, with the host's own mark so an unchanged file is not sent twice.
// With the host out of reach, what is kept is served.
'use strict';

const fs = require('node:fs');
const path = require('node:path');

/** The page whose build tag names the build every other file belongs to. */
const ENTRY = 'play/index.html';
const ASK_MS = 30_000;
const SAVE_MS = 400;
const DOC_RE = /\.html?$/i;
const HASHED_RE = /(^|\/)assets\/[^/]*[-.][A-Za-z0-9_-]{8,}\.[A-Za-z0-9]+$/;
const TAG_RE = /<meta\b[^>]*\bname="build-tag"[^>]*\bcontent="([0-9a-f]{7,40})"|<meta\b[^>]*\bcontent="([0-9a-f]{7,40})"[^>]*\bname="build-tag"/i;
/** A name a Windows disk takes: no reserved character, no trailing dot or space, no device name. */
const PART_RE = /^[^\\/:*?"<>|\x00-\x1f]+$/;
const DEVICE_RE = /^(con|prn|aux|nul|com\d|lpt\d)(\.|$)/i;

/** Whether a path the page asked for is one a file may be kept under. @param {string} rel */
function relOk(rel) {
  if (typeof rel !== 'string' || !rel || rel.length > 400) return false;
  return rel.split('/').every((part) => PART_RE.test(part) && part !== '.' && part !== '..' && !/[. ]$/.test(part) && !DEVICE_RE.test(part));
}

/** The build tag a page carries, or null. @param {string} html */
function buildTagOf(html) {
  const m = TAG_RE.exec(String(html));
  return m ? (m[1] ?? m[2]) : null;
}

/**
 * The store. `respond(rel)` answers `{ file, type }` (a kept file and its content type), `{ body, type }` where the
 * disk would not keep it, or `{ status }`.
 * @param {{ root: string, base: string, fetch: typeof fetch, timeout?: (ms: number) => AbortSignal | undefined }} at
 */
function createRealmGame({ root, base, fetch, timeout = (ms) => AbortSignal.timeout(ms) }) {
  const filesDir = path.join(root, 'files');
  const indexFile = path.join(root, 'index.json');
  /** @type {{ tag: string | null, files: Record<string, { etag: string | null, type: string | null, tag: string | null }> }} */
  let index = { tag: null, files: {} };
  try {
    const kept = JSON.parse(fs.readFileSync(indexFile, 'utf8'));
    if (kept && typeof kept === 'object' && kept.files && typeof kept.files === 'object') index = { tag: typeof kept.tag === 'string' ? kept.tag : null, files: kept.files };
  } catch { /* none kept yet, or unreadable: every file is asked for */ }

  let saving = null;
  const saveNow = () => {
    saving = null;
    try {
      fs.mkdirSync(root, { recursive: true });
      const tmp = `${indexFile}.${process.pid}.tmp`;
      fs.writeFileSync(tmp, JSON.stringify(index));
      fs.renameSync(tmp, indexFile);
    } catch { /* an index that is not kept costs a second ask, never a wrong file */ }
  };
  const save = () => { if (!saving) { saving = setTimeout(saveNow, SAVE_MS); saving.unref?.(); } };
  /** Write what is waiting, now: the app is closing. */
  const flush = () => { if (saving) { clearTimeout(saving); saveNow(); } };

  const fileOf = (rel) => path.join(filesDir, ...rel.split('/'));
  const urlOf = (rel) => `${base}/${rel.split('/').map(encodeURIComponent).join('/')}`;

  async function keep(rel, bytes, entry) {
    const file = fileOf(rel);
    await fs.promises.mkdir(path.dirname(file), { recursive: true });
    const tmp = `${file}.${process.pid}.tmp`;
    await fs.promises.writeFile(tmp, bytes);
    await fs.promises.rename(tmp, file);
    index.files[rel] = entry;
    save();
    return file;
  }

  async function one(rel) {
    const file = fileOf(rel);
    const kept = Object.hasOwn(index.files, rel) ? index.files[rel] : null;
    const here = !!kept && fs.existsSync(file);
    const doc = DOC_RE.test(rel);
    const held = () => ({ file, type: kept.type });
    if (here && !doc && (HASHED_RE.test(rel) || (index.tag !== null && kept.tag === index.tag))) return held();
    let res;
    try {
      res = await fetch(urlOf(rel), { headers: here && kept.etag ? { 'If-None-Match': kept.etag } : {}, cache: 'no-store', redirect: 'error', signal: timeout(ASK_MS) });
    } catch {
      return here ? held() : { status: 502 };
    }
    if (res.status === 304 && here) {
      if (!doc && kept.tag !== index.tag) { kept.tag = index.tag; save(); }
      return held();
    }
    if (res.status === 404) return { status: 404 };
    if (!res.ok) return here ? held() : { status: 502 };
    let bytes;
    try { bytes = Buffer.from(await res.arrayBuffer()); } catch { return here ? held() : { status: 502 }; }
    const type = res.headers.get('content-type');
    if (rel === ENTRY) {
      const tag = buildTagOf(bytes.toString('utf8'));
      if (tag && tag !== index.tag) { index.tag = tag; save(); }
    }
    try {
      return { file: await keep(rel, bytes, { etag: res.headers.get('etag'), type, tag: index.tag }), type };
    } catch {
      return { body: bytes, type };
    }
  }

  /** The asks in flight, by path: a file the page asks for twice at once is fetched once. */
  const flights = new Map();
  function respond(asked) {
    if (!relOk(asked)) return Promise.resolve({ status: 400 });
    // a folder serves its index.html, as the host does
    const rel = /\.[A-Za-z0-9]+$/.test(asked) ? asked : `${asked}/index.html`;
    const flying = flights.get(rel);
    if (flying) return flying;
    const flight = one(rel).finally(() => flights.delete(rel));
    flights.set(rel, flight);
    return flight;
  }

  return { respond, flush, tag: () => index.tag };
}

module.exports = { ENTRY, relOk, buildTagOf, createRealmGame };
