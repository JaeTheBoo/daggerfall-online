// Runs one assets part (node conformance/run-part.mjs <name>) and writes its fixture, as assets.fixture.mjs does for
// all of them: a quick loop while porting one part.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const arena2 = process.env.ARENA2_PATH || '/home/claude/dfdata/arena2';
const out = join(here, 'fixtures', 'assets');
mkdirSync(out, { recursive: true });
for (const name of process.argv.slice(2)) {
  const part = await import(pathToFileURL(join(here, 'assets', `${name}.mjs`)).href);
  writeFileSync(join(out, `${name}.json`), JSON.stringify(await part.default(arena2), null, 1) + '\n');
  console.log(`fixture: ${name}`);
}
