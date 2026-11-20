// The dfo-actors crate's fixtures: runs every conformance/actors/<part>.mjs (each imports the JS rules from src/
// and writes conformance/fixtures/actors/<part>.json). Each part runs in its own Node process so one part's module
// state (clocks, registries) cannot leak into the next. `node actors.fixture.mjs <part>...` runs only those.
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const dir = join(dirname(fileURLToPath(import.meta.url)), 'actors');
const only = process.argv.slice(2);
const parts = readdirSync(dir)
  .filter((n) => n.endsWith('.mjs') && n !== 'enc.mjs')
  .filter((n) => only.length === 0 || only.includes(n.replace(/\.mjs$/, '')))
  .sort();
let failed = 0;
for (const p of parts) {
  const r = spawnSync(process.execPath, [join(dir, p)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`actors part FAILED: ${p}`);
  }
}
process.exit(failed ? 1 : 0);
