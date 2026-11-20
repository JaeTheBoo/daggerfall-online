// The remaining game systems, list a (crates/dfo-sysa): runs each conformance/sysa/<part>.mjs
// in its own Node process (the JS keeps module state); each writes fixtures/sysa/<part>.json as [name, args, answer].
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const dir = join(dirname(fileURLToPath(import.meta.url)), 'sysa');
let failed = 0;
for (const f of readdirSync(dir).filter((n) => n.endsWith('.mjs') && n !== 'cases.mjs').sort()) {
  const r = spawnSync(process.execPath, [join(dir, f)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`sysa part FAILED: ${f} (exit ${r.status ?? r.signal})`);
  }
}
process.exit(failed ? 1 : 0);
