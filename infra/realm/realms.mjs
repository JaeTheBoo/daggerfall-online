#!/usr/bin/env node
// The realms a box can serve, and the one table of their names. A box serves one realm: the beta, where testers play,
// or live. Each keeps its own state folder, systemd units, served folders and host names, so the same stack scripts
// stand up either. `--shell <realm>` prints a realm's names as shell lines for realm.sh to read.
import { isMain } from '../../tools/lib/isMain.mjs';

/** @typedef {{ page: string, pageAliases: readonly string[], accounts: string, relay: string, gameServer: string, staff: string }} RealmHosts */

/** Each realm's host names: the game's page, the names that send a browser on to it, and the four services' own. */
export const REALM_HOSTS = Object.freeze({
  beta: Object.freeze({
    page: 'beta.daggerfalljs.dev',
    pageAliases: Object.freeze([]),
    accounts: 'beta-accounts.daggerfalljs.dev',
    relay: 'beta-relay.daggerfalljs.dev',
    gameServer: 'beta-gs.daggerfalljs.dev',
    staff: 'staff.beta.daggerfalljs.dev',
  }),
  live: Object.freeze({
    page: 'daggerfalljs.dev',
    pageAliases: Object.freeze(['www.daggerfalljs.dev']),
    accounts: 'accounts.daggerfalljs.dev',
    relay: 'relay.daggerfalljs.dev',
    gameServer: 'gs.daggerfalljs.dev',
    staff: 'staff.daggerfalljs.dev',
  }),
});

/** The realms, beta first: a box that names none serves the beta. */
export const REALMS = Object.freeze(/** @type {Array<keyof typeof REALM_HOSTS>} */ (Object.keys(REALM_HOSTS)));
export const DEFAULT_REALM = 'beta';

/**
 * The realm a word names, the beta for none. Throws for a word that is no realm, so a mistyped one starts nothing.
 * @param {unknown} word @returns {keyof typeof REALM_HOSTS}
 */
export function realmOf(word) {
  const realm = String(word ?? '').trim() || DEFAULT_REALM;
  if (!REALMS.includes(/** @type {any} */ (realm))) throw new Error(`REALM is ${REALMS.join(' or ')}, not ${realm}`);
  return /** @type {keyof typeof REALM_HOSTS} */ (realm);
}

/**
 * Everything a realm's scripts name, as `NAME=value` shell lines: its folders, the start of its units' names, its
 * configs' file name, the audience its game server signs grants for (src/net/gsGrantLaw.js) and its host names.
 * @param {keyof typeof REALM_HOSTS} realm @returns {string[]}
 */
export function realmShellLines(realm) {
  const hosts = REALM_HOSTS[realmOf(realm)];
  return [
    `REALM_DIR=/srv/dfo/${realm}`,
    `REALM_UNIT=dfo-${realm}`,
    `REALM_CONFIG=wrangler.${realm}.toml`,
    `REALM_WWW=/var/www/dfo-${realm}`,
    `REALM_CLIENT=/var/www/dfo-${realm}-client`,
    `REALM_SITE=/var/www/dfo-${realm}-site`,
    `REALM_GRANT_AUDIENCE=${realm}`,
    `PAGE_HOST=${hosts.page}`,
    `PAGE_ALIASES="${hosts.pageAliases.join(' ')}"`,
    `ACCOUNTS_HOST=${hosts.accounts}`,
    `RELAY_HOST=${hosts.relay}`,
    `GAME_SERVER_HOST=${hosts.gameServer}`,
    `STAFF_HOST=${hosts.staff}`,
  ];
}

if (isMain(import.meta.url)) {
  const at = process.argv.indexOf('--shell');
  if (at < 0) {
    console.error('usage: node infra/realm/realms.mjs --shell <beta|live>');
    process.exit(2);
  }
  process.stdout.write(`${realmShellLines(realmOf(process.argv[at + 1])).join('\n')}\n`);
}
