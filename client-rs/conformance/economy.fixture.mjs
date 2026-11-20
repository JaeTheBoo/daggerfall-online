// The economy's rules (crates/dfo-economy): runs each conformance/economy/<part>.mjs in its own Node process (the JS keeps
// module state) and each writes fixtures/economy/<part>.json as [name, args, answer] cases for the Rust tests.
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const dir = join(dirname(fileURLToPath(import.meta.url)), 'economy');
let failed = 0;
for (const f of readdirSync(dir).filter((n) => n.endsWith('.mjs') && n !== 'cases.mjs').sort()) {
  const r = spawnSync(process.execPath, [join(dir, f)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`economy part FAILED: ${f} (exit ${r.status ?? r.signal})`);
  }
}
process.exit(failed ? 1 : 0);
