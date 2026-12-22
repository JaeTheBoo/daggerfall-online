// @ts-check
// The front door's foot as enhancedMenu.js appendPxFoot builds it, on a test page (introDom.mjs): Tutorials and Patch
// Notes over the build line at the left; at the right, the two-question door's Options plaque holding the settings
// pages, Screenshots and About, or the classic door's row of Screenshots and About. Each plaque's press is recorded.

import { optionsPlaque } from '../src/ui/enhanced/footOptions.js';

/** The build line's words, as the foot shows them. */
export const BUILD_WORDS = 'build d9187c304908';

/** The plaques the two-question door's Options holds, top to bottom: each one's classes and words. */
export const OPTIONS_PLAQUES = Object.freeze([
  ['px-homelink door-settings', 'Settings'],
  ['px-homelink door-overhauls', 'Overhauls'],
  ['px-homelink door-replacements', 'Replacements'],
  ['px-homelink door-music', 'Music'],
  ['px-shots', 'Screenshots'],
  ['', 'About'],
]);

/** The pages the classic door's foot keeps in a row of their own. */
const CLASSIC_PAGES = Object.freeze(['Screenshots', 'About']);

/**
 * Builds the foot on the page's body.
 * @param {any} doc a test page's document (introDom.mjs introPage)
 * @param {{ door?: 'twoQuestion' | 'classic', plaqueNames?: string[] }} [options] the door, and the plaques to build:
 *   every one unless named
 * @returns {{ foot: any, pressed: string[] }}
 */
export function frontDoorFoot(doc, { door = 'twoQuestion', plaqueNames } = {}) {
  const pressed = /** @type {string[]} */ ([]);
  const box = (/** @type {string} */ className) => {
    const element = doc.createElement('div');
    element.className = className;
    return element;
  };
  const wanted = (/** @type {string} */ words) => !plaqueNames || plaqueNames.includes(words);
  const plaque = (/** @type {string} */ className, /** @type {string} */ words) => {
    const button = doc.createElement('button');
    button.className = `px-about ${className}`.trim();
    button.textContent = words;
    button.onclick = () => pressed.push(words);
    return button;
  };
  const foot = box('px-foot');
  const left = box('px-footleft');
  const reads = box('px-footreads');
  const right = box('px-footright');
  const build = doc.createElement('span');
  build.className = 'px-build';
  build.textContent = BUILD_WORDS;
  for (const [className, words] of [
    ['px-tuts door-tutorials', 'Tutorials'],
    ['px-patchnotes door-patch', 'Patch Notes'],
  ]) {
    if (wanted(words)) reads.append(plaque(className, words));
  }
  left.append(reads, build);
  if (door === 'twoQuestion') {
    const held = OPTIONS_PLAQUES.filter(([, words]) => wanted(words)).map(([className, words]) => plaque(className, words));
    right.append(optionsPlaque(held, { buildWords: BUILD_WORDS, doc }));
  } else {
    const pages = box('px-footpages');
    for (const [className, words] of OPTIONS_PLAQUES) {
      if (CLASSIC_PAGES.includes(words) && wanted(words)) pages.append(plaque(className, words));
    }
    right.append(pages);
  }
  foot.append(left, right);
  doc.body.append(foot);
  return { foot, pressed };
}
