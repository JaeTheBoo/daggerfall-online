// The dev server's eager `?url` globs, each URL written where the module would have imported it. Vite's dev server
// turns every entry of `import.meta.glob(..., { eager: true, query: '?url', import: 'default' })` into an import of a
// module of one line, `export default "/the/file"`, and the vendored mods' globs name over 13,000 pictures and sounds:
// a page asked the server for each of those modules before it ran. The URL each one exports is written in its place.
// Dev only: the build bundles the globs as before.
import { dirname, isAbsolute, relative, resolve } from 'node:path';

/** An import Vite's glob expansion writes for one `?url` entry: its binding and the file it names. */
const GLOB_URL_IMPORT = /import \{ default as (__vite_glob_\d+_\d+) \} from "([^"?]+)\?url";?/g;

/** Whether `file` is inside `dir`. */
const inside = (dir, file) => {
  const rel = relative(dir, file);
  return rel !== '' && !rel.startsWith('..') && !isAbsolute(rel);
};

/**
 * The module's code with each `?url` glob import written as the URL it exports, or null when there is none to write. A
 * file under the root and outside the public folder is served at its path from the root behind `base`, its path encoded
 * as a URI - the URL Vite's own module exports. Any other import is left to Vite, an SVG too (Vite may inline a small one).
 * @param {string} code @param {string} id @param {string} root @param {string} [publicDir] @param {string} [base]
 */
export function inlineGlobUrls(code, id, root, publicDir = '', base = '/') {
  if (!code.includes('__vite_glob_')) return null;
  const prefix = base.endsWith('/') ? base : `${base}/`;
  let written = 0;
  const out = code.replace(GLOB_URL_IMPORT, (line, name, spec) => {
    if (/\.svg$/i.test(spec)) return line;
    const file = spec.startsWith('/') ? resolve(root, `.${spec}`) : resolve(dirname(id.split('?')[0]), spec);
    if (!inside(root, file) || (publicDir && inside(publicDir, file))) return line;
    written++;
    return `const ${name} = ${JSON.stringify(encodeURI(`${prefix}${relative(root, file).split('\\').join('/')}`))};`;
  });
  return written ? out : null;
}

/** The Vite plugin, for the dev server only; it runs after the glob expansion and before the imports are resolved. */
export function devGlobUrls() {
  let root = process.cwd();
  let publicDir = '';
  let base = '/';
  return {
    name: 'dev-glob-urls',
    apply: /** @type {const} */ ('serve'),
    enforce: /** @type {const} */ ('post'),
    configResolved(config) {
      root = config.root;
      publicDir = config.publicDir || '';
      const origin = (config.server.origin ?? '').replace(/\/$/, '');
      base = `${origin}${/** @type {any} */ (config).decodedBase ?? '/'}`;
    },
    transform(code, id) {
      const out = inlineGlobUrls(code, id, root, publicDir, base);
      // each import is replaced where it stands and no line is added, so every mapping below it holds
      return out === null ? null : { code: out, map: null };
    },
  };
}
