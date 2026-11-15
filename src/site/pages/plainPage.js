// @ts-check
// The entry of a page that is all words: it starts the shell and nothing more.
import { startSite } from '../siteShell.js';
import { SITE_WORDS } from '../words/siteWords.js';

startSite({ words: SITE_WORDS });
