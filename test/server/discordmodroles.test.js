// The Discord bot's /mod and case buttons (server-account/src/discord.js). Where Discord signs players in, alone or
// beside the password, the presser's powers come from the roles Discord sends with the press itself, never from the
// word the account stored at its last sign-in, so a role taken away is gone at the next press. A press from a direct
// message or another server holds no role. Where Discord signs nobody in, the handle lists decide, as before.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { discordInteraction } from '../../server-account/src/discord.js';
import { DISCORD_ONLY, DISCORD_GUILD, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';

const PRESSER = '111111111111111111';
const MODERATOR_ROLE = '900000000000000022';
const OTHER_SERVER = '900000000000000099';
const REFUSAL = /^Only the game's moderators can do that/;

/** The service with Asynian, whom DISCORD_MODERATORS pairs with PRESSER, and Troll to look up, both registered
 *  before the realm's sign-in (`signIn`) is set, as live's accounts came across. */
async function stand(signIn) {
  const service = await standService({
    DISCORD_MODERATORS: `${PRESSER}:Asynian`,
    DISCORD_MOD_CHANNEL: '333333333333333333',
    DISCORD_BOT_TOKEN: 'bot',
    DISCORD_PUBLIC_KEY: '',
  });
  const moderator = await service.registered('Asynian');
  const troll = await service.registered('Troll');
  Object.assign(service.env, signIn);
  const database = service.env.DB._raw;
  const context = { db: service.env.DB, nowS: Math.floor(Date.now() / 1000), rand: (bytes) => globalThis.crypto.getRandomValues(bytes), subtle: globalThis.crypto.subtle };
  const quiet = { fetchFn: async () => Response.json({ ok: true }), later: (promise) => promise.catch(() => {}) };
  /** Discord's word Asynian's account stored at its last sign-in. */
  const storedWord = (admin, staff, staffMod = 0) =>
    database.prepare('UPDATE players SET discord_admin = ?, discord_staff = ?, staff_mod = ? WHERE id = ?').run(admin, staff, staffMod, moderator.id);
  /** `/mod lookup Troll` as Discord posts it: from the server with the roles it names, or (`roles` null) from a direct message. */
  const lookup = async (roles, guild = DISCORD_GUILD) => {
    const from = roles === null ? { user: { id: PRESSER } } : { guild_id: guild, member: { user: { id: PRESSER }, roles } };
    const data = { name: 'mod', options: [{ name: 'lookup', type: 1, options: [{ name: 'player', type: 3, value: troll.id }] }] };
    const answer = await discordInteraction(context, service.env, { type: 2, ...from, data }, quiet);
    return String(answer?.data?.content ?? '');
  };
  return { storedWord, lookup };
}

for (const way of ['only', 'on']) {
  test(`DISCORD_LOGIN "${way}": the press's own roles decide, never the stored word`, async () => {
    const t = await stand({ ...DISCORD_ONLY, DISCORD_LOGIN: way, DISCORD_STAFF_ROLES: `moderator:${MODERATOR_ROLE}` });
    t.storedWord(1, MODERATOR_ROLE);
    assert.match(await t.lookup([]), REFUSAL, 'both roles taken away since the last sign-in: refused at once');
    t.storedWord(0, '');
    assert.doesNotMatch(await t.lookup([MODERATOR_ROLE]), REFUSAL, 'the Moderator role, given since the last sign-in');
    assert.doesNotMatch(await t.lookup([DISCORD_ADMIN_ROLE]), REFUSAL, "Discord's admin role");
    t.storedWord(1, MODERATOR_ROLE);
    assert.match(await t.lookup([MODERATOR_ROLE], OTHER_SERVER), REFUSAL, 'a press from another server holds no role');
    assert.match(await t.lookup(null), REFUSAL, 'nor does one from a direct message');
    t.storedWord(0, '', 1);
    assert.match(await t.lookup([]), REFUSAL, '`staff_mod` is no power here');
  });
}

test('where Discord signs nobody in, the handle lists decide, and a press needs no role', async () => {
  const t = await stand({ MODERATOR_HANDLES: 'Asynian' });
  assert.doesNotMatch(await t.lookup([]), REFUSAL);
  assert.doesNotMatch(await t.lookup(null), REFUSAL, 'a direct message as well');
});
