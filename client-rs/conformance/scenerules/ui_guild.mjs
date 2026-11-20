// The guild windows' words (crates/dfo-scenerules src/ui/guild): the shop's names and stock, a request's age.
import { guildWareName, guildWareLook, guildShopKindName, guildWarePayerText, guildStockText } from '../../../src/ui/guild/guildShopText.js';
import { guildAskedText } from '../../../src/ui/guild/guildRequestNodes.js';
import { GUILD_REQUESTS_MAX, guildTagOf } from '../../../src/net/guild/guildLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const wares = ['insigniaarmlet', 'guildcrest', 'guildsails', 'banker', 'standard', 'crestplaque', 'throne', 'wartable', 'weaponrack', 'brazier', 'nope', ''];
for (const w of wares) c.add('ware', [w], [guildWareName(w), guildWareLook(w)]);
for (const k of ['armory', 'icon', 'sails', 'furniture', 'x']) c.add('kind', [k], guildShopKindName(k));
for (const p of ['guild', 'account', '']) c.add('payer', [p], guildWarePayerText(p));
for (const [e, left] of [[{ guild: 'throne' }, Infinity], [{ guild: 'banker' }, 3], [{ guild: 'banker' }, 1], [{ guild: 'brazier' }, 0], [{}, -1], [{ guild: 'standard' }, 1234567]])
  c.add('stock', [e, left], guildStockText(e, left));
const now = 1_800_000_000_000;
for (const at of [now / 1000, now / 1000 - 86_399, now / 1000 - 86_400, now / 1000 - 3 * 86_400 - 5, now / 1000 + 500, now / 1000 - 400 * 86_400])
  c.add('asked', [at, now], guildAskedText(at, now));
// The send button's rule, as guildAskNodes's live check writes it.
const why = (busy, tag, n) => (busy ? 'a moment' : !guildTagOf(tag ?? '') ? 'a tag of 2 to 4 letters or digits' : n >= GUILD_REQUESTS_MAX ? `${GUILD_REQUESTS_MAX} requests at most` : null);
for (const [b, tag, n] of [[true, 'AB', 0], [false, '', 0], [false, 'a', 0], [false, ' ab1 ', 0], [false, 'ABCDE', 0], [false, 'AB', 2], [false, 'AB', 3], [false, 'a-b', 0]])
  c.add('sendWhy', [b, tag, n], why(b, tag, n));
console.log(`scenerules ui_guild: ${c.write('ui_guild.json')} cases`);
