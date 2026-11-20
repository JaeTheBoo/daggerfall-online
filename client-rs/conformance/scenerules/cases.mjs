// The scenerules fixtures' shared writer: [name, args, answer] cases, with the numbers JSON cannot carry (NaN, the
// infinities, -0) written as tagged strings ("#num:NaN") so the Rust tests read them back as numbers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
export const SCENERULES_FIXTURES = join(here, "..", "fixtures", "scenerules");

const tag = (_k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? `#num:${Object.is(v, -0) ? '-0' : String(v)}` : v;

/** A case list: `add(name, args, answer)`, then `write(file)`. */
export function sceneCases() {
  const cases = [];
  return {
    add: (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]),
    write(file) {
      mkdirSync(SCENERULES_FIXTURES, { recursive: true });
      const text = JSON.stringify(cases, tag);
      // Each fixture file stays under 1 MB: split a part's cases over several files instead.
      if (text.length >= 1_000_000) throw new Error(`${file}: ${text.length} bytes, over 1 MB`);
      writeFileSync(join(SCENERULES_FIXTURES, file), text);
      return cases.length;
    },
  };
}
