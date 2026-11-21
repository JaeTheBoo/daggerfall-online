// The last audit's rule gaps: guild powers, the watch's ask, the start menu, the city's prebuild, the deep's bakes and fog column (crates/dfo-rulesu): runs each conformance/dfo-rulesu/<part>.mjs
// in its own Node process (the JS keeps module state); each writes fixtures/dfo-rulesu/<part>.json as [name, args, answer].
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const dir = join(dirname(fileURLToPath(import.meta.url)), 'dfo-rulesu');
let failed = 0;
for (const f of readdirSync(dir).filter((n) => n.endsWith('.mjs') && n !== 'cases.mjs').sort()) {
  const r = spawnSync(process.execPath, [join(dir, f)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`dfo-rulesu part FAILED: ${f} (exit ${r.status ?? r.signal})`);
  }
}
process.exit(failed ? 1 : 0);
