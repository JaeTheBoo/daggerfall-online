// The net parts' shared kit: mutants of a sample frame or record, so each law is held to the JS on the edges of
// every field. A leaf with no side effects (run-all runs it as a part, and it writes nothing).

/** Values a field is swapped for: the edges of the shapes the laws read. */
export const POOL = [null, 0, -0, 1, -1, 1.5, 2, 7, 20, 21, 70, 71, 128, 145, 1e9, 1e9 + 1, 2 ** 32, 2 ** 53, '', 'x', 'a:b', 'shelf:1', 'house:4', true, false, [], {}, [1], { a: 1 }];

const clone = (v) => (v === undefined ? undefined : JSON.parse(JSON.stringify(v)));

/** The sample, then each path (to depth 3) dropped and swapped for each pool value. */
export function mutants(sample, pool = POOL, depth = 3) {
  const out = [clone(sample)];
  const walk = (v, path, d) => {
    if (d > depth || v === null || typeof v !== 'object') return;
    for (const k of Object.keys(v)) {
      const p = [...path, Array.isArray(v) ? Number(k) : k];
      out.push(drop(sample, p));
      for (const x of pool) out.push(set(sample, p, x));
      walk(v[k], p, d + 1);
    }
  };
  walk(sample, [], 0);
  return out.filter((x) => x !== undefined);
}
function set(s, path, x) {
  const c = clone(s);
  let o = c;
  for (const k of path.slice(0, -1)) o = o[k];
  o[path.at(-1)] = clone(x);
  return c;
}
function drop(s, path) {
  const c = clone(s);
  let o = c;
  for (const k of path.slice(0, -1)) o = o[k];
  if (Array.isArray(o)) o.splice(path.at(-1), 1);
  else delete o[path.at(-1)];
  return c;
}

/** The case list with `undefined` arguments written as "#undef" (JSON would make them null), so a law that tells
 *  undefined from null is held on both. */
export function netCases(rulescCases) {
  const c = rulescCases();
  return { add: (name, args, answer) => c.add(name, args.map((x) => (x === undefined ? '#undef' : x)), answer), write: c.write };
}
