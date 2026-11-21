// The powers fixtures' shared writer: [name, args, answer] cases, with the numbers JSON cannot carry (NaN, the
// infinities, -0) written as tagged strings ("#num:NaN") so the Rust tests read them back as numbers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
export const POWERS_FIXTURES = join(here, "..", "fixtures", "powers");

const tag = (_k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? `#num:${Object.is(v, -0) ? '-0' : String(v)}` : v;

/** A case list: `add(name, args, answer)`, then `write(file)`. */
export function powerCases() {
  const cases = [];
  return {
    add: (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]),
    write(file) {
      mkdirSync(POWERS_FIXTURES, { recursive: true });
      writeFileSync(join(POWERS_FIXTURES, file), JSON.stringify(cases, tag));
      return cases.length;
    },
  };
}
