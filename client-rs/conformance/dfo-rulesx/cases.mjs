// The dfo-rulesx fixtures' shared writer: [name, args, answer] cases, with the numbers JSON cannot carry (NaN, the
// infinities, -0) written as tagged strings ("#num:NaN") so the Rust tests read them back as numbers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
export const FIXTURES = join(here, "..", "fixtures", "dfo-rulesx");

const tag = (_k, v) =>
  v === undefined ? null : typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? `#num:${Object.is(v, -0) ? '-0' : String(v)}` : v;

/** A case list: `add(name, args, answer)`, then `write(file)`. */
export function rulesxCases() {
  const cases = [];
  return {
    add: (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]),
    write(file) {
      mkdirSync(FIXTURES, { recursive: true });
      const text = JSON.stringify(cases, tag);
      // Each fixture file stays under 1 MB: split a part's cases over several files instead.
      if (text.length >= 1_000_000) throw new Error(`${file}: ${text.length} bytes, over 1 MB`);
      writeFileSync(join(FIXTURES, file), text);
      return cases.length;
    },
  };
}

/** mulberry32: the fixtures' own die. */
export function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A die that records what it rolled: `roll()` draws, `rolls` is the stream the Rust side replays. */
export function recorder(seed) {
  const rng = mulberry32(seed);
  const rolls = [];
  return { roll: () => { const v = rng(); rolls.push(v); return v; }, rolls };
}
