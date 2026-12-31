// @ts-check
// A page at the online address, for the rules that ask systems/online/onlineLane.js isOnlinePage.

/**
 * Runs `fn` as a page that plays online, and puts the address back.
 * @template T
 * @param {() => T} fn
 * @returns {T}
 */
export function onlinePage(fn) {
  const { location } = globalThis;
  globalThis.location = /** @type {any} */ ({ search: '?online' });
  try {
    return fn();
  } finally {
    globalThis.location = location;
  }
}
