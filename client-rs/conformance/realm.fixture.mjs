// The realm's client rules as the JS answers them. Each part under conformance/realm/ (all but common.mjs) default-exports
// `async (rec) => {}` and records calls into the real JS with `rec.call(name, fn, ...args)`; this script writes each part
// to fixtures/realm/<part>.json. crates/dfo-realm/tests/<part>.rs replays every case and must answer the same, numbers
// bit for bit. A part runs in its own Node process: the JS keeps module state (settings, mod switches, registries).
import { readdirSync, mkdirSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { recorder } from './realm/common.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const parts = join(here, 'realm');
const out = join(here, 'fixtures', 'realm');
mkdirSync(out, { recursive: true });

const one = process.argv[2];
if (one) {
  const mod = await import(pathToFileURL(join(parts, `${one}.mjs`)).href);
  const rec = recorder();
  await mod.default(rec);
  writeFileSync(join(out, `${one}.json`), JSON.stringify(rec.cases));
  console.log(`realm/${one}: ${rec.cases.length} cases`);
} else {
  let failed = 0;
  for (const f of readdirSync(parts).filter((n) => n.endsWith('.mjs') && n !== 'common.mjs').sort()) {
    const r = spawnSync(process.execPath, [fileURLToPath(import.meta.url), f.slice(0, -4)], { stdio: 'inherit' });
    if (r.status !== 0) {
      failed++;
      console.error(`realm part FAILED: ${f}`);
    }
  }
  process.exit(failed ? 1 : 0);
}
