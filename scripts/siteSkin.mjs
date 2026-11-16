// The site's skin as the build lays it into a page: the game's own tokens, kit, ground, marks, face and fonts, each
// a finished string. This is the one place the site's build takes its look from the game. The website's own
// repository carries these strings as they stand here, and none of the code that makes them.
import { ENHANCED_TOKENS, fontsUrl, FONT_PIXEL_BRAND, FONT_PIXEL_DATA } from '../src/ui/enhanced/enhancedStyle.js';
import { siteKitCss } from '../src/ui/enhanced/enhancedFrame.js';
import { PIXELIFY_FIVE_FACE } from '../src/ui/pixelifyFive.js';
import { SUPPORT_MARKS_CSS } from '../src/ui/supportAsks.js';
import { groundCss, readBuildSha } from './landingHtml.mjs';

/** The kit's roles on the site's own selectors, and on the bot's panel's (src/panel/panel.css), which the Discord
 *  bot's page draws in the site's frame (the landing page keeps its own, in enhancedFrame.js). */
export const SITE_KIT_ROLES = Object.freeze({
  window: ['.win', '.bot-panel > section'],
  header: ['.win > .win-head', '.bot-panel > section > h2'],
  panel: ['.panel', '.bot-panel .grid > div'],
  button: ['.btn', '.bot-panel .plaque'],
  primary: ['.btn.primary', '.bot-panel .doorplaques .plaque:first-child'],
  well: ['.well', ".bot-panel input:not([type='checkbox']):not([type='color'])", '.bot-panel select', '.bot-panel textarea'],
});

/** The size the night behind every page is drawn for, px. */
const GROUND_SIZE = Object.freeze([1920, 1080]);

/** Each part of the skin, as the text a page carries. `fonts` is the one fonts request, for the two faces the sheet sets. */
export const SITE_SKIN = Object.freeze({
  tokens: ENHANCED_TOKENS,
  kit: siteKitCss(SITE_KIT_ROLES),
  ground: groundCss(GROUND_SIZE[0], GROUND_SIZE[1]),
  marks: SUPPORT_MARKS_CSS,
  face: PIXELIFY_FIVE_FACE,
  fonts: fontsUrl([FONT_PIXEL_BRAND, FONT_PIXEL_DATA]),
});

/** The commit a build was made from, as the foot shows it. */
export const siteBuildSha = () => readBuildSha();
