// @ts-check
// The game server's public address, as the relay names it in its welcome. A relay that knows the game server
// runs dungeon foes says where it is, so a page without `?gs=` joins it all the same. Both ends read the
// address here, so the relay never says one the client would refuse.

/** The longest address the relay names. */
export const GS_ADDRESS_MAX = 200;

/**
 * A game server's address as a client may join it: a ws or wss URL with a host, no credentials, at most
 * GS_ADDRESS_MAX long. Anything else is null.
 * @param {unknown} value
 * @returns {string|null}
 */
export function gsAddressOf(value) {
  if (typeof value !== 'string' || !value || value.length > GS_ADDRESS_MAX) return null;
  let url;
  try {
    url = new URL(value);
  } catch {
    return null;
  }
  if ((url.protocol !== 'wss:' && url.protocol !== 'ws:') || !url.hostname || url.username || url.password) return null;
  return value;
}
