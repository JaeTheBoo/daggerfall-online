// Feeds every client frame the Rust crate encodes (cargo run --example relay_dump) back through the JS's own
// parseClient: each must be taken, and read as the JS read the frame the fixture was made from.
//   node client-rs/conformance/relay.crosscheck.mjs
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { isDeepStrictEqual } from 'node:util';
import { parseClient } from '../../src/net/wire.js';

const here = dirname(fileURLToPath(import.meta.url));
const fixtures = new Map(JSON.parse(readFileSync(join(here, 'fixtures/relay/c2r.json'), 'utf8')).map((e) => [e.name, e]));
const out = execFileSync('cargo', ['run', '-q', '-p', 'dfo-wire', '--example', 'relay_dump'], { cwd: join(here, '..'), encoding: 'utf8', maxBuffer: 64 << 20 });
let n = 0;
const bad = [];
for (const line of out.split('\n').filter(Boolean)) {
  const r = JSON.parse(line);
  if (r.refused) { bad.push(`${r.name}: rust refused (${r.refused})`); continue; }
  const js = parseClient(r.text, { hasHello: r.has_hello });
  if (js.error) bad.push(`${r.name}: the JS refuses the Rust text (${js.error}): ${r.text.slice(0, 160)}`);
  else if (!isDeepStrictEqual(js, fixtures.get(r.name).parsed)) bad.push(`${r.name}: the JS reads the Rust text otherwise`);
  n++;
}
if (bad.length) { console.error(bad.join('\n')); process.exit(1); }
console.log(`relay crosscheck: ${n} Rust-encoded client frames, each read by parseClient as the JS's own`);
