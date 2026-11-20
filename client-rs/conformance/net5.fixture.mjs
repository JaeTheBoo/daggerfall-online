// dfo-net round 5: the DFO windows' presses, the HUD's feeds and the client's signature checks, recorded off the
// real JS. Each part is a module in conformance/net5/ whose default export writes its fixtures under
// fixtures/net5/<part>/ (each file under 1 MB); crates/dfo-net/tests/net5_*.rs and dfo-netrest's tests read them.
import { readdirSync, mkdirSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net5');
const parts = readdirSync(join(here, 'net5')).filter((n) => n.endsWith('.mjs')).sort();
for (const p of parts) {
  const name = p.replace(/\.mjs$/, '');
  const dir = join(OUT, name);
  mkdirSync(dir, { recursive: true });
  const mod = await import(pathToFileURL(join(here, 'net5', p)).href);
  await mod.default(dir);
}
