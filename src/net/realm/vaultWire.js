// @ts-check
// The vault's internal API, as both sides read it: the account service (server-account/src/vault.js) and the relay's
// character homes (server/src/characterHome.js). Only the relay calls these routes. Each request carries the shared
// key, and a service without that key set answers 404, so the vault is off until both sides hold it.

export const VAULT_KEY_HEADER = 'x-dfo-vault-key';
export const VAULT_CHECKOUT_PATH = '/v1/vault/checkout';
export const VAULT_COMMIT_PATH = '/v1/vault/commit';
export const VAULT_RELEASE_PATH = '/v1/vault/release';
/** The record as it stands under a checkout, read again after an act the home lent its lease to. */
export const VAULT_PEEK_PATH = '/v1/vault/peek';
export const VAULT_PATHS = Object.freeze([VAULT_CHECKOUT_PATH, VAULT_COMMIT_PATH, VAULT_RELEASE_PATH, VAULT_PEEK_PATH]);

/** The most characters one commit carries. */
export const VAULT_GROUP_MAX = 64;
/** The most save bytes one commit carries. A single save past it still goes, alone. */
export const VAULT_GROUP_BYTES_MAX = 32 * 1024 * 1024;
/** A commit request's whole body: its saves, with room for the JSON around them. */
export const VAULT_BODY_MAX = VAULT_GROUP_BYTES_MAX + 2 * 1024 * 1024;

/** A refusal that says the home's checkout is no longer the current one. The home lets the character go. */
export const VAULT_FENCED = Object.freeze(['stale', 'dead', 'no-realm-character', 'banned', 'frozen']);
/** A refusal a later try may clear: the service busy, away, or held for maintenance. */
export const VAULT_TRANSIENT = Object.freeze(['offline', 'server', 'maintenance', 'overloaded', 'busy', 'no-storage']);
