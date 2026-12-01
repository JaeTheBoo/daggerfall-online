// The Discord sign-in's return page, run (discord/index.html): everything it does is discordReturn.js's.
import { runDiscordReturn } from './discordReturn.js';
import { appStorage } from '../systems/appStorage.js';

runDiscordReturn({ document, location, history: globalThis.history, storage: /** @type {Storage} */ (appStorage()), fetch: globalThis.fetch.bind(globalThis) });
