// One asset for the title, the front door and its section masthead: the DFO Online wordmark over its scroll, with real
// alpha. The 1678 x 937 file is cut to the 1635 x 928 its paint covers and scaled to 1232 x 699. It is drawn with no
// blend mode, because its dark outlines are the art.
import { t } from '../systems/textManager.js'; // the mark's alt text in the player's language

export const BRAND_LOGO_URL = new URL('../assets/branding/dfo-online.png', import.meta.url).href;
// Every surface that centres the mark shifts it back by how far its paint's centre stands from the file's, measured
// from the file by test/ui/brand.test.js. The wordmark weighs on the file's own centre (0.02% off), so 0. The launcher
// sets it at its left edge.
export const BRAND_LOGO_OPTICAL_SHIFT = 0;
export const BRAND_LOGO_ALT = 'DFO Online';
/** The alt text a screen reader hears, in the player's language (BRAND_LOGO_ALT stays the English). */
export const brandLogoAlt = () => t('menu.brand.alt', BRAND_LOGO_ALT);

export function brandMark(doc = document) {
  const image = doc.createElement('img');
  image.src = BRAND_LOGO_URL;
  image.alt = brandLogoAlt();
  image.className = 'brand-logo';
  image.width = 1232;
  image.height = 699;
  image.draggable = false;
  return image;
}
