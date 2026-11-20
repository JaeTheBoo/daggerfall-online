// The long tail's client rules as the JS runs them (crates/dfo-tail): each part in conformance/tail/<part>.mjs
// exports `run()`, which returns that part's cases (inputs and the JS's answers); this script writes them to
// fixtures/tail/<part>.json. Numbers JSON cannot hold (-0, NaN, Infinity) are written as strings by `enc`
// (conformance/tail/enc.mjs). Nothing here reads ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'tail');
mkdirSync(out, { recursive: true });

for (const part of ['revenant', 'legacy', 'sigil', 'decor', 'yards', 'song']) {
  const { run } = await import(`./tail/${part}.mjs`);
  writeFileSync(join(out, `${part}.json`), JSON.stringify(await run()));
}
