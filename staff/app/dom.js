// The page's one way to make an element: a tag, its attributes and its children. Text is always set as text,
// so nothing a server or a player named is ever read as markup.

/**
 * @param {string} tag @param {Record<string, any> | null} [attrs] `class`, `text`, `hint` (what the element does, shown
 *   on hover and focus by hints.js and read by a screen reader), `on<event>` and plain attributes
 * @param {...(Node | string | null | undefined | false)} kids
 */
export function h(tag, attrs, ...kids) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs ?? {})) {
    if (v == null || v === false) continue;
    if (k === 'class') el.className = v;
    else if (k === 'text') el.textContent = v;
    else if (k === 'hint') {
      el.dataset.hint = String(v);
      el.setAttribute('aria-description', String(v));
    } else if (k.startsWith('on') && typeof v === 'function') el.addEventListener(k.slice(2), v);
    else if (k === 'style' && typeof v === 'object') Object.assign(el.style, v);
    else el.setAttribute(k, v === true ? '' : String(v));
  }
  for (const kid of kids) {
    if (kid == null || kid === false) continue;
    el.append(kid);
  }
  return el;
}

/** Empty an element and put these children in it. */
export function fill(el, ...kids) {
  el.replaceChildren(...kids.filter((k) => k != null && k !== false));
  return el;
}
