// One asset for the title, the front door and its section masthead: the owner's Daggerfall Online wordmark, cut to the
// paint (outside it only pixels of alpha 8 or less, dropped) and otherwise his file as he made it. It draws as it is:
// no blend mode, because its dark outlines and shadow are the art.
import { t } from '../systems/textManager.js'; // L10N4: the mark's alt text in the player's language

export const BRAND_LOGO_URL = new URL('../assets/branding/daggerfall-online.png', import.meta.url).href;
// The letters at mid-height (the D's red at x 127 to the last paint at 1944, of 2033) centre 0.9% of the width right of
// the file's, and every surface that centres the mark draws it that far back (the film's title, the door and the
// masthead, the site's page). test/ui/brand.test.js measures it from the file, so the next logo reddens there rather
// than in a layout. The launcher sets the mark at its left edge and is not moved.
export const BRAND_LOGO_OPTICAL_SHIFT = 0.009;
export const BRAND_LOGO_ALT = 'Daggerfall Online';
/** L10N4: the alt text a screen reader hears, in the player's language (BRAND_LOGO_ALT stays the English). */
export const brandLogoAlt = () => t('menu.brand.alt', BRAND_LOGO_ALT);

export function brandMark(doc = document) {
  const image = doc.createElement('img');
  image.src = BRAND_LOGO_URL;
  image.alt = brandLogoAlt();
  image.className = 'brand-logo';
  image.width = 2033;
  image.height = 687;
  image.draggable = false;
  return image;
}
