// The long tail's client rules as the JS runs them (crates/dfo-tail): each part in conformance/tail/<part>.mjs
// exports `run()`, which returns that part's cases (inputs and the JS's answers); this script writes them to
// fixtures/tail/<part>.json. Numbers JSON cannot hold (-0, NaN, Infinity) are written as strings by `enc`
// (conformance/tail/enc.mjs). Nothing here reads ARENA2.
//
// Each part runs in its own Node process (`node tail.fixture.mjs <part>`): the JS keeps module state, and a part's
// load hooks (legacy's name-draw log) must see its modules load first.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'tail');
mkdirSync(out, { recursive: true });

const part = process.argv[2];
if (part) {
  const { run } = await import(`./tail/${part}.mjs`);
  writeFileSync(join(out, `${part}.json`), JSON.stringify(await run()));
} else {
  for (const p of ['revenant', 'legacy', 'sigil', 'decor', 'yards', 'song']) {
    const r = spawnSync(process.execPath, [fileURLToPath(import.meta.url), p], { stdio: 'inherit' });
    if (r.status !== 0) throw new Error(`tail part ${p} failed (exit ${r.status ?? r.signal})`);
  }
}
