// @ts-check
// A page held still under a window drawn over it: no press, key or screen reader reaches it until the window lets it go.

/** The child of the body that holds `node`, or null. @param {Node | null | undefined} node */
function pageRoot(node) {
  let root = node ?? null;
  while (root?.parentNode && root.parentNode !== document.body) root = root.parentNode;
  return root?.parentNode ? /** @type {HTMLElement} */ (root) : null;
}

/**
 * Holds still the page that `node` stands in, and tells `onGone` when that page leaves the document.
 * @param {Node | null | undefined} node @param {() => void} onGone
 * @returns {() => void} lets the page go
 */
export function holdPage(node, onGone) {
  const root = pageRoot(node);
  if (!root) return () => {};
  const wasHeld = root.hasAttribute('inert');
  if (!wasHeld) root.setAttribute('inert', '');
  const watch =
    typeof globalThis.MutationObserver === 'function'
      ? new globalThis.MutationObserver(() => {
          if (!root.isConnected) onGone();
        })
      : null;
  watch?.observe(document.body, { childList: true });
  return () => {
    watch?.disconnect();
    if (!wasHeld) root.removeAttribute('inert');
  };
}
