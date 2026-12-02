// @ts-check
// The Discord sign-in's return page, run (discord/index.html): everything it does is discordReturn.js's. Only a page
// has a document to say the answer in, so a load without one (node, the tree's load check) runs nothing.
import { runDiscordReturn } from './discordReturn.js';
import { appStorage } from '../systems/appStorage.js';

if (typeof document !== 'undefined') {
  runDiscordReturn({ document, location, history: globalThis.history, storage: /** @type {Storage} */ (appStorage()), fetch: globalThis.fetch.bind(globalThis) });
}
