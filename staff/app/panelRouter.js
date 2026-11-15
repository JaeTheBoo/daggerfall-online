// @ts-check
// Where the panel is: the address's hash, as a path and its own query. `#/player/<id>` and `#/tool/v1/staff/notes?target=<id>`
// are links staff can keep and send, so every view is reached by one.

/**
 * A hash taken apart: `{ path, parts, query }`. `#/case/abc?from=reports` is path `/case/abc`, parts `['case', 'abc']`.
 * @param {string} hash
 */
export function readHash(hash) {
  const text = String(hash ?? '').replace(/^#/, '') || '/home';
  const cut = text.indexOf('?');
  const path = cut < 0 ? text : text.slice(0, cut);
  const query = Object.fromEntries(new URLSearchParams(cut < 0 ? '' : text.slice(cut + 1)));
  return { path, parts: path.split('/').filter(Boolean).map((part) => decodeURIComponent(part)), query };
}

/** A hash for a path and a query. @param {string} path @param {Record<string, string|number|boolean|null|undefined>} [query] */
export function hashFor(path, query = {}) {
  const asked = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) if (value !== null && value !== undefined && value !== '') asked.set(key, String(value));
  const tail = asked.toString();
  return `#${path}${tail ? `?${tail}` : ''}`;
}
