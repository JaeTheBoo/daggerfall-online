// The page tells a browser to keep the build's own files a year and never ask again, since the build names each of
// them by its content. Only those: the page, the desktop app's files and a miss get no such word.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const page = read('infra/realm/realm-page.sh');
const viteConfig = read('vite.config.js');

const KEEP_A_YEAR = 'Cache-Control "public, max-age=31536000, immutable"';

/** The page's own site in the Caddy config the script writes, from its name to the staff site's. */
function pageSite() {
  const start = page.indexOf('cat > /etc/caddy/sites/page.caddy <<EOF\n');
  assert.ok(start > 0, "the script writes the page's site");
  const config = page.slice(start, page.indexOf('\nEOF\n', start));
  return config.slice(config.indexOf('\n$PAGE_HOST {\n'), config.indexOf('\n$STAFF_SITE {\n'));
}

test("the page keeps the build's files under /assets/ a year, only those that are there (mutant: every file kept; the miss kept)", () => {
  const site = pageSite();
  const servedBlock = site.slice(site.indexOf('\n\thandle {\n'), site.lastIndexOf('\n\t}'));
  assert.match(servedBlock, /\n\t\troot \* \$WWW\n/, "the block that serves the build's directory");
  assert.ok(
    servedBlock.includes('\n\t\t@built {\n\t\t\tpath /assets/*\n\t\t\tfile\n\t\t}\n'),
    'the files under /assets/, and only one that is there',
  );
  assert.ok(servedBlock.includes(`\n\t\theader @built ${KEEP_A_YEAR}\n`), 'are kept a year');
  assert.ok(
    servedBlock.indexOf('header @built') < servedBlock.indexOf('file_server'),
    'said before the file is served',
  );
  assert.equal(page.split('immutable').length - 1, 1, 'nothing else the script serves is kept that way');
});

test('every file under the build\'s assets/ is named by its content', () => {
  const namings = [...viteConfig.matchAll(/\b(?:asset|chunk|entry)FileNames\s*:\s*(['"`])([^'"`]*)\1/g)];
  for (const [, , naming] of namings) assert.match(naming, /\[hash\]/, `${naming} carries the content's hash`);
  assert.doesNotMatch(viteConfig, /\bassetsDir\s*:/, "the build's files stay under assets/");
  assert.equal(existsSync(new URL('../../public/assets', import.meta.url)), false, 'no file is copied there under its own name');
});
