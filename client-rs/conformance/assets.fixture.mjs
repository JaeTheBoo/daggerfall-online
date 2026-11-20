// ARENA2 readers: runs every conformance/assets/*.mjs part. Each part reads real ARENA2 data with the JS readers in
// src/formats and returns a JSON-able object of what they decoded, written to fixtures/assets/<part>.json for the Rust
// tests in crates/dfo-assets/tests. Fixtures hold names, sizes, counts and FNV-1a hashes of decoded bytes, never the
// game's data itself. Without ARENA2 (ARENA2_PATH or /home/claude/dfdata/arena2; `sh tools/fetch-data.sh`) it skips.
import { existsSync, mkdirSync, readdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const arena2 = process.env.ARENA2_PATH || '/home/claude/dfdata/arena2';
if (!existsSync(arena2)) {
  console.log(`assets: no ARENA2 at ${arena2}, skipped`);
} else {
  const out = join(here, 'fixtures', 'assets');
  mkdirSync(out, { recursive: true });
  for (const f of readdirSync(join(here, 'assets')).filter((n) => n.endsWith('.mjs') && !n.startsWith('_')).sort()) {
    const part = await import(pathToFileURL(join(here, 'assets', f)).href);
    const data = await part.default(arena2);
    writeFileSync(join(out, f.replace(/\.mjs$/, '.json')), JSON.stringify(data, null, 1) + '\n');
  }
}
