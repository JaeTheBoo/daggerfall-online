// dfo-scene's port-b pieces against the JS (crates/dfo-scene/tests/portb_scene.rs): runs each
// conformance/portb-scene/<part>.mjs in its own Node process; each writes fixtures/portb-scene/<part>.json.
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const dir = join(dirname(fileURLToPath(import.meta.url)), 'portb-scene');
let failed = 0;
for (const f of readdirSync(dir).filter((n) => n.endsWith('.mjs') && !n.startsWith('_')).sort()) {
  const r = spawnSync(process.execPath, [join(dir, f)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`portb-scene part FAILED: ${f} (exit ${r.status ?? r.signal})`);
  }
}
process.exit(failed ? 1 : 0);
