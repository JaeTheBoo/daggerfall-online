// The netrest fixtures' shared writer: [name, args, answer] cases, with the numbers JSON cannot carry (NaN, the
// infinities, -0) written as tagged strings ("#num:NaN") so the Rust tests read them back as numbers.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
export const NETREST_FIXTURES = join(here, "..", "fixtures", "netrest");

const tag = (_k, v) =>
  typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? `#num:${Object.is(v, -0) ? '-0' : String(v)}` : v;

/** A case list: `add(name, args, answer)`, then `write(file)`. */
export function netCases() {
  const cases = [];
  return {
    add: (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]),
    write(file) {
      mkdirSync(NETREST_FIXTURES, { recursive: true });
      writeFileSync(join(NETREST_FIXTURES, file), JSON.stringify(cases, tag));
      return cases.length;
    },
    /** The cases split over `parts` files `<stem>_1.json`.. so each stays under the fixtures' 1 MB bound. */
    writeSplit(stem, parts) {
      mkdirSync(NETREST_FIXTURES, { recursive: true });
      const per = Math.ceil(cases.length / parts);
      for (let i = 0; i < parts; i++)
        writeFileSync(join(NETREST_FIXTURES, `${stem}_${i + 1}.json`), JSON.stringify(cases.slice(i * per, (i + 1) * per), tag));
      return cases.length;
    },
  };
}
