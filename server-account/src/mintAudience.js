// @ts-check
// The door an identity token is minted for (src/net/identityToken.js TOKEN_AUDIENCES), read off the mint's body. A
// home's mint is the home's. A mint for the relay's rooms answers the game server's token beside the rooms' one, so
// one mint still serves every socket of a connect, and neither token opens the other's door. A body that names no door
// is a page that asks for none, and its token names none.
import { mintToken } from '../../src/net/identityToken.js';

/**
 * The door a mint's body asks for: 'home' for a home's mint, 'room' for the relay's rooms, else undefined.
 * @param {any} body the mint's request body
 * @returns {'home' | 'room' | undefined}
 */
export const mintAudienceOf = (body) => (body?.home === true ? 'home' : body?.aud === 'room' ? 'room' : undefined);

/**
 * The game server's token beside a mint for the relay's rooms: the same claims, minted for the game server. Null for a
 * mint of any other door.
 * @param {any} claims the claim set the rooms' token was minted from
 * @param {CryptoKey} key the identity key
 * @param {{ subtle: SubtleCrypto, nowS: number }} at
 * @returns {Promise<string | null>}
 */
export const gsTokenBeside = async (claims, key, at) => (claims.ad === 'room' ? mintToken({ ...claims, ad: 'gs' }, key, at) : null);
