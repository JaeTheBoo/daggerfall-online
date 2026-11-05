// @ts-check
// Whether the front door has a menu open over its title: a section, or a window over the home. The boot menu says so on
// every repaint; the intro's theme listens, quiet under a menu and at its own level on the bare title. No DOM and no
// audio here, so the menu carries no weight for it.

let open = false;
const listeners = new Set();

/** The boot menu's word: a menu is open (true) or the title stands bare (false). Listeners hear changes only. */
export function setMenuOpen(value) {
  const next = !!value;
  if (next === open) return;
  open = next;
  for (const fn of [...listeners]) fn(open);
}

/** Whether a menu is open now. */
export const menuOpen = () => open;

/** Hear every change; the returned call stops it. */
export function onMenuOpen(fn) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}
