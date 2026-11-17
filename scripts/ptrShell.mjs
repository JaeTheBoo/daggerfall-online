// @ts-check
// The test realm's desktop app is packed from a staged copy of the shell, not from its source: every script and style
// sheet minified, which takes its comments out and shortens its names, and every page's comments taken out. A packed
// app's files can be read by anyone who has the installer, so they carry no more than they need to run. The source
// keeps its comments, and the tests read the source.
//   node scripts/ptrShell.mjs            (then, in app/: npx electron-builder --config ptr.builder.json)
import { readdirSync, readFileSync, writeFileSync, mkdirSync, rmSync, statSync } from 'node:fs';
import { join, dirname, extname, relative, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { transform } from 'esbuild';

/** What of `app/` the test realm's app is packed with: files, and folders taken whole. */
export const SHELL_PARTS = Object.freeze(['main.cjs', 'preload.cjs', 'launcherPreload.cjs', 'launcher', 'lib']);
/** The folder under `app/` the staged copy is written to, which the builder packs (app/ptr.builder.json). */
export const STAGE_DIR = 'stage-ptr';

/** How each kind of file is minified. A classic page script has no format, so the names its page shares stay. */
const HOW = Object.freeze({
  '.cjs': { loader: 'js', format: 'cjs', platform: 'node' },
  '.mjs': { loader: 'js', format: 'esm', platform: 'node' },
  '.js': { loader: 'js' },
  '.css': { loader: 'css' },
});

/** A page's text with its comments taken out. @param {string} html */
export const pageBare = (html) => html.replace(/<!--[\s\S]*?-->\s*/g, '');

/**
 * One file of the shell as it is staged: a script or a style sheet minified, a page with no comments, anything else
 * byte for byte. `module` says a `.js` file is loaded as a module by its page.
 * @param {string} name @param {Buffer} bytes @param {{ module?: boolean }} [o]
 * @returns {Promise<Buffer>}
 */
export async function staged(name, bytes, { module = false } = {}) {
  const ext = extname(name).toLowerCase();
  if (ext === '.html') return Buffer.from(pageBare(bytes.toString('utf8')), 'utf8');
  const how = /** @type {Record<string, any>} */ (HOW)[ext];
  if (!how) return bytes;
  const out = await transform(bytes.toString('utf8'), {
    ...how,
    ...(ext === '.js' && module ? { format: 'esm' } : {}),
    minify: true,
    legalComments: 'none',
    target: 'es2022',
    sourcefile: name,
  });
  return Buffer.from(out.code, 'utf8');
}

/** Every file under `dir`, as paths from `root` with forward slashes. @param {string} root @param {string} dir @returns {string[]} */
function filesUnder(root, dir) {
  const at = join(root, dir);
  if (!statSync(at).isDirectory()) return [dir];
  return readdirSync(at).flatMap((n) => filesUnder(root, join(dir, n))).map((p) => p.split(sep).join('/'));
}

/** The page scripts a page of `appDir` loads as modules, as paths from `appDir`. @param {string} appDir @param {string[]} files */
function moduleScripts(appDir, files) {
  const out = new Set();
  for (const f of files.filter((p) => p.endsWith('.html'))) {
    const html = readFileSync(join(appDir, f), 'utf8');
    for (const m of html.matchAll(/<script\b[^>]*\btype="module"[^>]*\bsrc="([^"]+)"/g)) out.add(join(dirname(f), m[1]).split(sep).join('/'));
  }
  return out;
}

/**
 * The shell of `appDir` staged into `outDir`, which is emptied first. Answers each file with its size before and
 * after. @param {{ appDir: string, outDir: string }} o
 */
export async function stageShell({ appDir, outDir }) {
  rmSync(outDir, { recursive: true, force: true });
  const files = SHELL_PARTS.flatMap((p) => filesUnder(appDir, p));
  const modules = moduleScripts(appDir, files);
  const rows = [];
  for (const f of files) {
    const bytes = readFileSync(join(appDir, f));
    const made = await staged(f, bytes, { module: modules.has(f) });
    const to = join(outDir, f);
    mkdirSync(dirname(to), { recursive: true });
    writeFileSync(to, made);
    rows.push({ file: f, was: bytes.length, now: made.length });
  }
  return rows;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const appDir = join(dirname(fileURLToPath(import.meta.url)), '..', 'app');
  const rows = await stageShell({ appDir, outDir: join(appDir, STAGE_DIR) });
  const sum = (/** @type {'was' | 'now'} */ k) => rows.reduce((n, r) => n + r[k], 0);
  console.log(`staged ${rows.length} files into ${relative(process.cwd(), join(appDir, STAGE_DIR))}: ${sum('was')} bytes to ${sum('now')}`);
}
