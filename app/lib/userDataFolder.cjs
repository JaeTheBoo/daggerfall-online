// @ts-check
// Where this copy keeps its saves, settings and updates: one rule for the loader and the shell, which must agree.
//
// The folder keeps the name the first versions created, whatever the product is called now: Electron would derive it
// from the product's name, and a rename would have left every player's saves behind.
'use strict';

const path = require('node:path');

/** The main game's folder under appData. */
const USER_DATA_FOLDER = 'Daggerfall JavaScript';

/**
 * This copy's userData folder: DAGGER_USER_DATA when it is set (a probe's temp folder, a portable install's own),
 * else the realm's folder for a realm's copy, else the main game's.
 * @param {{ appData: string, env: Record<string, string | undefined>, realm: { userData: string } | null }} where
 * @returns {string}
 */
function userDataFolder({ appData, env, realm }) {
  if (env.DAGGER_USER_DATA) return env.DAGGER_USER_DATA;
  return path.join(appData, realm ? realm.userData : USER_DATA_FOLDER);
}

module.exports = { USER_DATA_FOLDER, userDataFolder };
