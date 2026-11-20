// The loot ladder and the events' leftovers (crates/dfo-loot): runs each conformance/loot/<part>.mjs in its own Node
// process (the JS keeps module state); each writes fixtures/loot/<part>.json as [name, args, answer] cases for the Rust
// tests. The fixtures read ARENA2 (MAGIC.DEF, SPELLS.STD), so they stay out of git and every run writes them again.
import { readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const dir = join(dirname(fileURLToPath(import.meta.url)), 'loot');
let failed = 0;
for (const f of readdirSync(dir).filter((n) => n.endsWith('.mjs') && n !== 'cases.mjs').sort()) {
  const r = spawnSync(process.execPath, [join(dir, f)], { stdio: 'inherit' });
  if (r.status !== 0) {
    failed++;
    console.error(`loot part FAILED: ${f} (exit ${r.status ?? r.signal})`);
  }
}
process.exit(failed ? 1 : 0);
