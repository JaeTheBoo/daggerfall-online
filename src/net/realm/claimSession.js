// @ts-check
// The claims mode a page is judged under. A page sets up its claims features once, from the mode its first hello
// heard (realmHomeHost.js), and keeps them until it reloads. So the home notes that boot's mode on the held clock
// (heldClock.js) and judges the page no harder: a page booted under `off` holds no ids for its plain pieces, and one
// booted under `log` opens its own card packs and portals. When the setting moves, the page plays on for a grace,
// then reloads after a checkpoint the home kept. Pure: the home (server/src/characterHome.js) and the tests run it.

/** How long a page plays on under its boot's mode after the setting moves, so a quick switch back reloads no one. */
export const CLAIMS_GRACE_MS = 15 * 60_000;
/**
 * After the grace, the page's next kept checkpoint ends its session. A page sends one at least every ten minutes
 * (realmSaves.js REALM_IDLE_CHECKPOINT_MS, pinned by test), so a session that sent none in this room is ended at once.
 */
export const CLAIMS_CHECKPOINT_ROOM_MS = 11 * 60_000;

const MODES = Object.freeze(['off', 'log', 'on']);

/** @typedef {'off' | 'log' | 'on'} ClaimMode */
/** @typedef {{ m: ClaimMode | null, ss?: number }} ClaimsBoot a page's boot mode (null: never heard) and since when */

/**
 * `value` as a boot record, or null when it is none.
 * @param {unknown} value
 * @returns {ClaimsBoot | null}
 */
export function claimsBootOf(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const record = /** @type {Record<string, unknown>} */ (value);
  const modeKnown = record.m === null || MODES.includes(/** @type {string} */ (record.m));
  if (!modeKnown) return null;
  const mode = /** @type {ClaimMode | null} */ (record.m);
  const sinceOk = Number.isSafeInteger(record.ss) && /** @type {number} */ (record.ss) >= 0;
  return sinceOk ? { m: mode, ss: /** @type {number} */ (record.ss) } : { m: mode };
}

/**
 * The record a page's boot hello leaves: the setting's mode as it stands.
 * @param {ClaimMode} relayMode the relay's `claims` setting now
 * @returns {ClaimsBoot}
 */
export const claimsBooted = (relayMode) => ({ m: relayMode });

/**
 * The mode the home judges a page's session under. A page that booted under `off` is judged `off`. One that booted
 * under `log` or `on` is judged `on` only while both its boot and the setting say `on`; otherwise `log`, which keeps
 * everything its features ask for. With no boot on record the home keeps the setting, but never cuts under `on`.
 * @param {ClaimsBoot | null | undefined} boot the page's boot record
 * @param {ClaimMode} relayMode the relay's `claims` setting now
 * @returns {ClaimMode}
 */
export function claimsOfSession(boot, relayMode) {
  const bootMode = boot?.m ?? null;
  if (bootMode === null) return relayMode === 'on' ? 'log' : relayMode;
  if (bootMode === 'off') return 'off';
  return bootMode === 'on' && relayMode === 'on' ? 'on' : 'log';
}

/**
 * Whether the page must reload to be judged as the setting says. A page that booted under `on` plays as it should
 * under `log`, so stepping down from `on` to `log` reloads no one.
 * @param {ClaimsBoot | null | undefined} boot the page's boot record
 * @param {ClaimMode} relayMode the relay's `claims` setting now
 * @returns {boolean}
 */
export function claimsStale(boot, relayMode) {
  const bootMode = boot?.m ?? null;
  if (bootMode === null) return relayMode === 'on';
  return !(bootMode === relayMode || (bootMode === 'on' && relayMode === 'log'));
}

/**
 * The boot record with `ss` set at `now` when the setting first stands apart from it, and cleared once it no longer
 * does. It rides the clock, so a reconnect or a restart starts no grace again. An unchanged record comes back as is.
 * @param {ClaimsBoot | null | undefined} boot the page's boot record
 * @param {ClaimMode} relayMode the relay's `claims` setting now
 * @param {number} now epoch ms
 * @returns {ClaimsBoot}
 */
export function claimsNoted(boot, relayMode, now) {
  const record = boot ?? { m: null };
  const stale = claimsStale(record, relayMode);
  if (stale && record.ss == null) return { ...record, ss: now };
  if (!stale && record.ss != null) return { m: record.m };
  return record;
}

/**
 * How far a stale session has gone: `play` within the grace (or when it is not stale), `checkpoint` when its next
 * kept checkpoint ends it, and `now` when it sent none in the room the grace left it.
 * @param {ClaimsBoot | null | undefined} boot the page's boot record, as claimsNoted left it
 * @param {number} now epoch ms
 * @returns {'play' | 'checkpoint' | 'now'}
 */
export function claimsSessionEnd(boot, now) {
  if (boot?.ss == null) return 'play';
  const staleFor = now - boot.ss;
  if (staleFor < CLAIMS_GRACE_MS) return 'play';
  return staleFor < CLAIMS_GRACE_MS + CLAIMS_CHECKPOINT_ROOM_MS ? 'checkpoint' : 'now';
}
