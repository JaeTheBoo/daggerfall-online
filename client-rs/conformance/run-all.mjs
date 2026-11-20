// Runs every conformance/*.fixture.mjs: each imports the JS rules from src/ and writes its fixtures under fixtures/.
// Each runs in its own Node process: the JS keeps module state (registries, switches, clocks), so one fixture's
// setup must not leak into the next one's answers. `node run-all.mjs <name>...` runs only the named fixtures.
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const only = process.argv.slice(2);
const files = readdirSync(here)
  .filter((n) => n.endsWith('.fixture.mjs'))
  .filter((n) => only.length === 0 || only.some((o) => n.startsWith(o)))
  .sort();
let failed = 0;
for (const f of files) {
  const r = spawnSync(process.execPath, [join(here, f)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`fixtures FAILED: ${f} (exit ${r.status ?? r.signal})`);
  } else console.log(`fixtures: ${f}`);
}
process.exit(failed ? 1 : 0);
