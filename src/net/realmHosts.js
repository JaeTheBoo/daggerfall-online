// @ts-check
// The realms' host names, the one table of them: the boxes' scripts stand each realm up under these
// (infra/realm/realms.mjs), and the page reads them to know its realm's own servers. The account service's sign-in
// token opens the player's character on any server that trusts that service, so the page hands one only to a realm's
// own relay or game server, or to a server on this machine. A link or a setting can name any address.

/** @typedef {{ page: string, pageAliases: readonly string[], accounts: string, relay: string, gameServer: string, staff: string }} RealmHosts */
/** A realm server the page joins with the player's sign-in, as REALM_HOSTS names its host. @typedef {'relay' | 'gameServer'} RealmServerRole */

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

/** The names this machine answers to: a player's own private server, or a developer's. A link cannot reach them. */
const LOOPBACK_HOSTS = Object.freeze(['localhost', '127.0.0.1']);

/**
 * Whether the page may hand the player's sign-in to the server at `address`: a realm's own server in `role`, over
 * wss, or any ws or wss server on this machine.
 * @param {unknown} address a ws or wss URL, as a link or a setting names it
 * @param {RealmServerRole} role which of a realm's servers it must be
 * @returns {boolean}
 */
export function isRealmServer(address, role) {
  if (typeof address !== 'string') return false;
  let url;
  try {
    url = new URL(address);
  } catch {
    return false;
  }
  if (url.protocol !== 'ws:' && url.protocol !== 'wss:') return false;
  if (LOOPBACK_HOSTS.includes(url.hostname)) return true;
  return url.protocol === 'wss:' && Object.values(REALM_HOSTS).some((hosts) => hosts[role] === url.hostname);
}

/**
 * The first of `addresses` the page may hand the player's sign-in to as a `role` server (isRealmServer), or null when
 * none may be.
 * @param {readonly unknown[]} addresses the candidates, the most wanted first
 * @param {RealmServerRole} role which of a realm's servers each must be
 * @returns {string | null}
 */
export function firstRealmServer(addresses, role) {
  const trusted = addresses.find((address) => isRealmServer(address, role));
  return typeof trusted === 'string' ? trusted : null;
}
