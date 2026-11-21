// Trades and their kin (crates/dfo-trades): runs each part in conformance/trades/*.mjs. A part's default export takes
// the folder for its group's fixtures (fixtures/trades/<part name>/) and writes them there from the real JS.
import { readdirSync, mkdirSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const partsDir = join(here, 'trades');
for (const name of readdirSync(partsDir).filter((n) => n.endsWith('.mjs')).sort()) {
  const out = join(here, 'fixtures', 'trades', name.replace(/\.mjs$/, ''));
  mkdirSync(out, { recursive: true });
  const part = await import(pathToFileURL(join(partsDir, name)).href);
  await part.default(out);
  console.log(`trades: ${name}`);
}
