// @ts-check
// The Download page's entry: it marks the app for the computer the page is read on.
import { startSite } from '../siteShell.js';
import { downloadWords } from '../words/downloadPageWords.js';

/**
 * The system a browser says it runs on: `windows`, `mac` or `linux`, or null for a phone or one it cannot tell.
 * @param {{ userAgent?: string, platform?: string, userAgentData?: { platform?: string, mobile?: boolean }, maxTouchPoints?: number }|null|undefined} nav
 */
export function systemOf(nav) {
  if (nav?.userAgentData?.mobile) return null;
  const said = `${nav?.userAgentData?.platform ?? ''} ${nav?.platform ?? ''} ${nav?.userAgent ?? ''}`;
  if (/Android|iPhone|iPad|iPod/i.test(said)) return null;
  // an iPad asking for the desktop site says it is a Mac; a Mac has no touch screen
  if (/Mac/i.test(said)) return (nav?.maxTouchPoints ?? 0) > 1 ? null : 'mac';
  if (/Win/i.test(said)) return 'windows';
  if (/Linux|X11|CrOS/i.test(said)) return 'linux';
  return null;
}

/** Put the reader's own system first and name it as theirs. @param {any} doc @param {string|null} system */
export function markSystem(doc, system) {
  const mine = system ? doc.querySelector(`[data-system="${system}"]`) : null;
  if (!mine) return false;
  mine.setAttribute('data-yours', '');
  mine.querySelector('.caps')?.removeAttribute('hidden');
  mine.querySelector('.btn')?.classList.add('primary');
  mine.parentNode?.prepend(mine);
  return true;
}

if (typeof document !== 'undefined') {
  startSite({ words: { download: downloadWords } }).then(() => markSystem(document, systemOf(navigator)));
}
