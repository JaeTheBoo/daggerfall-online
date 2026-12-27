// @ts-check
// The page's mark while the title screen stands under the menu. The title screen (introScreen.js) writes it when it
// mounts and takes it away when it is let go; the menu (ui/enhanced/enhancedMenu.js renderHome) reads it, and draws its
// home over the title instead of its own sky. One small module so the menu - which a running game mounts too - never
// imports the title screen to ask.

/** `<html data-intro-title="held">` */
export const TITLE_HELD = 'held';

/** @param {Document | undefined} [doc] */
export const titleHeld = (doc = globalThis.document) => doc?.documentElement?.dataset?.introTitle === TITLE_HELD;

/** @param {boolean} on @param {Document | undefined} [doc] */
export function holdTitle(on, doc = globalThis.document) {
  const data = doc?.documentElement?.dataset;
  if (!data) return;
  if (on) data.introTitle = TITLE_HELD;
  else delete data.introTitle;
}
