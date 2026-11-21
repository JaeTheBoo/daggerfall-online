// The six feature hosts as recorders (see gs_hook.mjs): every method call is logged as [host, method] on
// globalThis.__gsCalls and answers false, so an `a(frame) || b(frame)` reaches both; `saw(frame, then)` runs `then`, as
// the vitals host does.
const calls = (globalThis.__gsCalls ??= []);
const host = (name) => new Proxy({}, {
  get(_, k) {
    if (typeof k !== 'string' || k === 'then') return undefined;
    return (...a) => {
      calls.push([name, k]);
      if (k === 'saw') for (const f of a) if (typeof f === 'function') f();
      return false;
    };
  },
});
export const createGsFoesHost = () => host('foes');
export const createGsMagicHost = () => host('magic');
export const createGsLootHost = () => host('loot');
export const createGsVitalsHost = () => host('vitals');
export const createGsLedHost = () => host('led');
export const createGsWearHost = () => host('wear');
