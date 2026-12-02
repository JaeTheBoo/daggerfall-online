// Discord's word on an account's staff power, on the real service over a stand-in Discord (test/discordStandIn.mjs).
// In the game, an account with a staff power of its own asks Discord again within STAFF_DISCORD_FRESH_S
// (server-account/src/discordLogin.js discordGate), not once a day. Discord's no takes the admin word back, and that
// word makes an Admin only where Discord signs players in (titles.js discordAdmin). There, an account may not
// register a name a config list holds (discordLogin.js namesRefusedAtRegister).
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { STAFF_DISCORD_FRESH_S } from '../../server-account/src/discordLogin.js';
import { isDeveloper } from '../../server-account/src/titles.js';
import { standInDiscord, gameSignIn, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, SERVICE_BASE } from '../discordStandIn.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord, person } = stood;

/** The service where Discord is the only way in, and its reads and writes of an account's Discord word. */
async function stand(/** @type {Record<string, string>} */ extra = {}) {
  const service = await standService({ ...DISCORD_ONLY, ...extra });
  const database = service.env.DB._raw;
  return {
    service,
    database,
    /** Discord's word on the account made older than a staff power lets it stand. */
    age: (/** @type {string} */ playerId) =>
      database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(STAFF_DISCORD_FRESH_S + 60, playerId),
    accountRow: (/** @type {string} */ playerId) => database.prepare('SELECT * FROM players WHERE id = ?').get(playerId),
    mintToken: (/** @type {string} */ secret) => service.call('/v1/auth/token', {}, secret),
  };
}

test("in the game, an Admin's Discord word stands fifteen minutes and a player's a day: a role taken away ends the Admin within them", async () => {
  const { service, database, age, accountRow, mintToken } = await stand();
  person('lead', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  person('tester', [DISCORD_PLAYER_ROLE]);
  const admin = await gameSignIn(service, discord, 'lead');
  const player = await gameSignIn(service, discord, 'tester');
  assert.equal(isDeveloper(accountRow(admin.id), service.env), true);

  age(player.id);
  const before = discord.refreshes;
  assert.equal((await mintToken(player.secret)).status, 200);
  assert.equal(discord.refreshes, before, "a player's word of the day still stands");

  age(admin.id);
  assert.equal((await mintToken(admin.secret)).status, 200, 'the role still held');
  assert.equal(discord.refreshes, before + 1, "an Admin's word is asked again");

  discord.people.lead.roles = [DISCORD_PLAYER_ROLE];
  age(admin.id);
  assert.equal((await mintToken(admin.secret)).status, 200, 'a player still');
  assert.equal(accountRow(admin.id).discord_admin, 0);
  assert.equal(isDeveloper(accountRow(admin.id), service.env), false, 'and no Admin, within fifteen minutes of losing the role');

  // a Moderator an Admin made holds a power of the account's own, and is held the same way
  database.prepare('UPDATE players SET staff_mod = 1 WHERE id = ?').run(player.id);
  age(player.id);
  const asked = discord.refreshes;
  assert.equal((await mintToken(player.secret)).status, 200);
  assert.equal(discord.refreshes, asked + 1);
});

test("Discord's no takes the admin word back; beside the password a stale word refuses nothing and makes no Admin", async () => {
  const { service, database, age, accountRow, mintToken } = await stand();
  person('dropped', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const dropped = await gameSignIn(service, discord, 'dropped');
  assert.equal(accountRow(dropped.id).discord_admin, 1);

  discord.people.dropped.roles = [];
  age(dropped.id);
  assert.deepEqual(Object.values(await mintToken(dropped.secret)), [403, { error: 'discord-again' }]);
  assert.equal(accountRow(dropped.id).discord_admin, 0, 'the word goes with the role');

  // a word kept from before, and the realm set to Discord beside the password: the account acts, and its stale word,
  // which no token renews, is taken back before the request reads it
  database.prepare('UPDATE players SET discord_admin = 1 WHERE id = ?').run(dropped.id);
  service.env.DISCORD_LOGIN = 'on';
  const response = await service.fetch(`${SERVICE_BASE}/v1/account`, { headers: { authorization: `Bearer ${dropped.secret}` } });
  assert.equal(response.status, 200, 'beside the password a stale word refuses nothing');
  assert.equal(JSON.stringify(await response.json()).includes('developer'), false);
  assert.equal(accountRow(dropped.id).discord_admin, 0, 'the stale word is taken back');
  const heldWord = { ...accountRow(dropped.id), discord_admin: 1 };
  assert.equal(isDeveloper(heldWord, service.env), true, 'beside the password a word Discord still stands by counts');
  assert.equal(isDeveloper(heldWord, { ...service.env, DISCORD_LOGIN: undefined }), false, 'where Discord signs nobody in, no stored word makes an Admin');
});

test('where Discord is the only way in, an account may not register a name a list holds; elsewhere a listed player registers their own', async () => {
  const { service, database } = await stand({ DISCIPLE_HANDLES: 'Dutchess' });
  person('nameless', [DISCORD_PLAYER_ROLE]);
  const nameless = await gameSignIn(service, discord, 'nameless');
  // every name its Discord name gave was taken, so it was given none
  database.prepare('UPDATE players SET handle = NULL, handle_lc = NULL WHERE id = ?').run(nameless.id);
  const register = (/** @type {string} */ handle) => service.call('/v1/auth/register', { handle, password: 'a good long one', ...ACCEPTED }, nameless.secret);
  assert.deepEqual(Object.values(await register('Dutchess')), [400, { error: 'handle-taken' }]);
  assert.deepEqual(Object.values(await register('DUTCHESS')), [400, { error: 'handle-taken' }], 'in any case');
  assert.equal((await register('Freely')).status, 200, 'a name no list holds is its to take');

  const live = await standService({ DISCIPLE_HANDLES: 'Dutchess' });
  await live.registered('Dutchess');
});
