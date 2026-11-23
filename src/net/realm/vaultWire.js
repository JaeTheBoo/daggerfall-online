// @ts-check
// The vault's internal API, as both sides read it: the account service (server-account/src/vault.js) and the relay's
// character homes (server/src/characterHome.js). Only the relay calls these routes. Each request carries the shared
// key, and a service without that key set answers 404, so the vault is off until both sides hold it.
import { REALM_TEXT_MAX_BYTES } from './realmSaveCodec.js';

export const VAULT_KEY_HEADER = 'x-dfo-vault-key';
export const VAULT_CHECKOUT_PATH = '/v1/vault/checkout';
export const VAULT_COMMIT_PATH = '/v1/vault/commit';
export const VAULT_RELEASE_PATH = '/v1/vault/release';
/** The record as it stands under a checkout, read again after an act the home lent its lease to. */
export const VAULT_PEEK_PATH = '/v1/vault/peek';
/** The kills the game server told a home of, credited to the character's Renown while its skills are the server's. */
export const VAULT_RENOWN_PATH = '/v1/vault/renown';
/** The most kills one such request carries: a batch of the feed's events holds far fewer. */
export const VAULT_RENOWN_KILLS_MAX = 256;
/** The guilds' regard a home's commit holds, which the Roll follows while the guilds are the server's (rollServed.js). */
export const VAULT_ROLL_PATH = '/v1/vault/roll';
/** A floor's leftovers a home proved against the spoils it rolled, into the Lost and Found (server/src/homeLost.js). */
export const VAULT_LOST_PATH = '/v1/vault/lost';
/** The Item Maker's guild share for the character a home holds, by its Enchanting here (server-account/src/enchantServed.js). */
export const VAULT_ENCHANT_PATH = '/v1/vault/enchant';
/** What the service kept of an Elite Breach claim, which a home rolls the spoils by (server-account/src/egServed.js). */
export const VAULT_EG_PATH = '/v1/vault/eg';
/** An heir's estate as the line's record holds it for the character a home holds (server-account/src/estateServed.js). */
export const VAULT_ESTATE_PATH = '/v1/vault/estate';
/** The Broker's weekly Panoply piece the account bought, claimed by the character a home holds (server-account/src/panoplyServed.js). */
export const VAULT_PANOPLY_PATH = '/v1/vault/panoply';
export const VAULT_PATHS = Object.freeze([
  VAULT_CHECKOUT_PATH,
  VAULT_COMMIT_PATH,
  VAULT_RELEASE_PATH,
  VAULT_PEEK_PATH,
  VAULT_RENOWN_PATH,
  VAULT_ROLL_PATH,
  VAULT_LOST_PATH,
]);

/** The homes' door, as the account service's HOME_DOOR sets it where homes run. `refuse`, the default, refuses what
 *  goes around a home: a tab's join of a character with a save, a tab's save past the first, and a device's copy that
 *  changes values. `measure` logs each and lets it through. A checkout answers the door, and the home tells its page. */
export const HOME_DOOR_MODES = Object.freeze(['refuse', 'measure']);

/**
 * The realm character a token lets a home check out, or null. One in play is `rc` 1 with `ci`. One at rest, after a
 * bye or a leave, is `ri`: the mint signs it with `rc` 0 when asked `home: true`, so the world never seats it.
 * @param {any} claims
 */
export const homeCharacterOf = (claims) => {
  const id = claims?.rc === 1 ? claims.ci : claims?.ri;
  return typeof id === 'string' ? id : null;
};

/** The most characters one commit carries. */
export const VAULT_GROUP_MAX = 64;
/** The most save bytes one commit carries: one save at its largest, so a full group fits one Worker invocation as a
 *  tab's largest checkpoint does. The vault answers an entry past it `busy`, for the next group. */
export const VAULT_GROUP_BYTES_MAX = REALM_TEXT_MAX_BYTES;
/** A commit request's whole body. A save rides as a JSON string, so its quotes and backslashes are escaped again:
 *  at most twice its bytes, with room for the fields around them. */
export const VAULT_BODY_MAX = 2 * VAULT_GROUP_BYTES_MAX + 1024 * 1024;

/** A refusal that says the home's checkout is no longer the current one. The home lets the character go. */
export const VAULT_FENCED = Object.freeze(['stale', 'dead', 'no-realm-character', 'banned', 'frozen']);
/** A refusal a later try may clear: the service busy, away, or held for maintenance. A commit's entry past the
 *  request's bytes or statements answers `busy`, and one whose write failed answers `server`. */
export const VAULT_TRANSIENT = Object.freeze(['offline', 'server', 'maintenance', 'overloaded', 'busy', 'no-storage']);
