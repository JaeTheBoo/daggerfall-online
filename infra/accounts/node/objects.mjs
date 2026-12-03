// The saved objects as the account service calls them (put / get / delete / list), kept as files under their own
// keys in one folder. A put writes beside the file, syncs it and renames it in, so a reader sees the old bytes or the
// new ones and a row never names a file that a power cut left empty. Only the bytes are kept.
import { mkdir, open, readdir, readFile, rename, rm } from 'node:fs/promises';
import { dirname, join } from 'node:path';

/** A file still being written: never a key's own name, since a key's parts do not start with a dot. */
const PART_RE = /^\..*\.part$/;
let parts = 0;

/** Where a key's file is, or a throw for one that would leave the folder. @param {string} dir @param {unknown} key */
export function objectPath(dir, key) {
  const names = String(key).split('/');
  if (names.some((n) => n === '' || n === '.' || n === '..' || PART_RE.test(n) || /[\\\0]/.test(n))) throw new Error('an object key no file is kept under');
  return join(dir, ...names);
}

/** A body as bytes: a view, a buffer, text, or anything a Response reads. @param {any} body */
async function bytesOf(body) {
  if (ArrayBuffer.isView(body)) return new Uint8Array(body.buffer, body.byteOffset, body.byteLength);
  if (body instanceof ArrayBuffer) return new Uint8Array(body);
  if (typeof body === 'string') return Buffer.from(body, 'utf8');
  return new Uint8Array(await new Response(body).arrayBuffer());
}

const missing = (/** @type {any} */ e) => e?.code === 'ENOENT' || e?.code === 'ENOTDIR';

/** The store over `dir`. @param {string} dir */
export function objectFolder(dir) {
  return {
    /** @param {string} key @param {any} body */
    async put(key, body) {
      const file = objectPath(dir, key);
      const bytes = await bytesOf(body);
      const part = join(dirname(file), `.${process.pid}-${++parts}.part`);
      await mkdir(dirname(file), { recursive: true });
      try {
        const handle = await open(part, 'w');
        try {
          await handle.writeFile(bytes);
          await handle.sync();
        } finally {
          await handle.close();
        }
        await rename(part, file);
      } catch (e) {
        await rm(part, { force: true });
        throw e;
      }
      return { key, size: bytes.byteLength };
    },

    /** @param {string} key */
    async get(key) {
      let bytes = null;
      try {
        bytes = await readFile(objectPath(dir, key));
      } catch (e) {
        if (missing(e) || /** @type {any} */ (e)?.code === 'EISDIR') return null;
        throw e;
      }
      const body = new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength);
      return { key, size: body.byteLength, body, text: async () => bytes.toString('utf8'), arrayBuffer: async () => body.slice().buffer };
    },

    /** @param {string} key */
    async delete(key) {
      await rm(objectPath(dir, key), { force: true });
    },

    /** Every key that starts with `prefix`. @param {{ prefix?: string }} [o] */
    async list({ prefix = '' } = {}) {
      const cut = prefix.lastIndexOf('/');
      const under = cut < 0 ? '' : prefix.slice(0, cut);
      let found = [];
      try {
        found = await readdir(under ? objectPath(dir, under) : dir, { recursive: true, withFileTypes: true });
      } catch (e) {
        if (!missing(e)) throw e;
      }
      const from = under ? objectPath(dir, under) : dir;
      const objects = [];
      for (const f of found) {
        if (!f.isFile() || PART_RE.test(f.name)) continue;
        const inner = f.parentPath.slice(from.length).split(/[\\/]/).filter(Boolean);
        const key = [...(under ? [under] : []), ...inner, f.name].join('/');
        if (key.startsWith(prefix)) objects.push({ key });
      }
      objects.sort((a, b) => (a.key < b.key ? -1 : 1));
      return { objects, truncated: false };
    },
  };
}
