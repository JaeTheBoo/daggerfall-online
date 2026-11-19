// Runs every conformance/*.fixture.mjs: each imports the JS rules from src/ and writes its fixtures under fixtures/.
import { readdirSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
for (const f of readdirSync(here).filter((n) => n.endsWith('.fixture.mjs')).sort()) {
  await import(pathToFileURL(join(here, f)).href);
  console.log(`fixtures: ${f}`);
}
