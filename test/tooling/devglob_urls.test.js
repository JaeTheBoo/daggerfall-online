// The dev server's eager `?url` globs (scripts/devGlobUrls.mjs): each entry's URL written where its one-line module was
// imported - the URL Vite's own module exports - so a page asks for none of those modules.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync, realpathSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createServer } from 'vite';
import { inlineGlobUrls, devGlobUrls } from '../../scripts/devGlobUrls.mjs';

test('dev glob URLs: a ?url import becomes the URL its module exports; a public file, a file outside the root and any other import are left', () => {
  const root = join(tmpdir(), 'devglob-root');
  const id = join(root, 'src', 'a', 'mod.js').split('\\').join('/');
  const code = [
    [
      'import { default as __vite_glob_0_0 } from "../../vendor/pack/x 1.png?url";',
      'import { default as __vite_glob_0_1 } from "/vendor/pack/y.mp3?url";',
      'import { default as __vite_glob_1_0 } from "../../public/art/z.png?url";',
      'import { default as __vite_glob_1_1 } from "../../../outside/w.png?url";',
      'import { default as __vite_glob_2_0 } from "../../vendor/pack/q.txt?raw";',
      'import { default as __vite_glob_3_0 } from "../../vendor/pack/s.svg?url";',
    ].join(''),
    'export const all = { a: __vite_glob_0_0, b: __vite_glob_0_1 };',
  ].join('\n');
  const out = inlineGlobUrls(code, id, root, join(root, 'public'));
  assert.match(out, /const __vite_glob_0_0 = "\/vendor\/pack\/x%201\.png";/, 'a relative import, its path encoded as Vite encodes it');
  assert.match(out, /const __vite_glob_0_1 = "\/vendor\/pack\/y\.mp3";/, 'an import from the root');
  assert.match(out, /import \{ default as __vite_glob_1_0 \} from "\.\.\/\.\.\/public\/art\/z\.png\?url";/, 'a public file is left');
  assert.match(out, /import \{ default as __vite_glob_1_1 \} from "\.\.\/\.\.\/\.\.\/outside\/w\.png\?url";/, 'a file outside the root is left');
  assert.match(out, /from "\.\.\/\.\.\/vendor\/pack\/q\.txt\?raw";/, 'a ?raw import is left');
  assert.match(out, /from "\.\.\/\.\.\/vendor\/pack\/s\.svg\?url";/, 'an SVG is left to Vite, which may inline it');
  assert.match(inlineGlobUrls(code, id, root, '', '/sub/'), /const __vite_glob_0_1 = "\/sub\/vendor\/pack\/y\.mp3";/, 'behind the base');
  assert.equal(out.split('\n').length, code.split('\n').length, 'no line added, so the mappings below hold');
  assert.equal(inlineGlobUrls('export const a = 1;', id, root), null, 'nothing to write');
  assert.equal(inlineGlobUrls(code.replace(/\?url/g, '?raw'), id, root), null, 'no ?url import');
});

test('dev glob URLs: on a real dev server the module carries the URLs Vite\'s own ?url modules export, and asks for none of them', async () => {
  const root = realpathSync.native(mkdtempSync(join(tmpdir(), 'devglob-')));   // a Windows temp path may be a short name the server will not serve from
  try {
    mkdirSync(join(root, 'pack', 'sub dir'), { recursive: true });
    for (const f of ['a.png', 'sub dir/b.png']) writeFileSync(join(root, 'pack', f), 'not a picture, and no matter');
    writeFileSync(join(root, 'main.js'), "export const urls = import.meta.glob('./pack/**/*.png', { eager: true, query: '?url', import: 'default' });\n");
    const serve = (plugins) =>
      createServer({ configFile: false, root, logLevel: 'silent', plugins, optimizeDeps: { noDiscovery: true }, server: { middlewareMode: true, watch: null, ws: false } });
    const plain = await serve([]);
    const inlined = await serve([devGlobUrls()]);
    try {
      const before = /** @type {any} */ (await plain.transformRequest('/main.js')).code;
      const after = /** @type {any} */ (await inlined.transformRequest('/main.js')).code;
      const asked = [...before.matchAll(/from "([^"]+\?import&url)"/g)].map((m) => m[1]);
      assert.equal(asked.length, 2, 'without the plugin the page asks for a module a picture');
      for (const url of asked) {
        const mod = /** @type {any} */ (await plain.transformRequest(url)).code;
        const exported = JSON.parse(mod.match(/^export default (".*?")/)[1]);
        assert.ok(after.includes(JSON.stringify(exported)), `${exported} written in place`);
      }
      assert.doesNotMatch(after, /\?import&url/, 'with it the page asks for none');
    } finally {
      await plain.close();
      await inlined.close();
    }
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
