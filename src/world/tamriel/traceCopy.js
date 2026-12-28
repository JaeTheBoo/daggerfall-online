// @ts-check
// The land's trace copied for a worker. Each of its arrays is copied once and the copy moved: a posted clone of the same
// arrays holds the page some three times as long, and the page keeps its own.

/**
 * @template {Record<string, any>} T
 * @param {T | null | undefined} trace the installed trace, or any bag of numbers and typed arrays
 * @returns {{ trace: T | null, buffers: ArrayBuffer[] }} its copy, and the copy's buffers for the post's transfer list
 */
export function traceCopy(trace) {
  if (!trace) return { trace: null, buffers: [] };
  /** @type {ArrayBuffer[]} */
  const buffers = [];
  const copy = Object.entries(trace).map(([field, value]) => {
    if (!ArrayBuffer.isView(value)) return [field, value];
    const array = /** @type {Uint8Array} */ (value).slice();
    buffers.push(/** @type {ArrayBuffer} */ (array.buffer));
    return [field, array];
  });
  return { trace: /** @type {T} */ (Object.fromEntries(copy)), buffers };
}
