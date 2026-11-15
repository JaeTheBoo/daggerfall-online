// The account service's word on a linked member, for the bot's {character} and {rank}: the bot's binding alone may ask,
// and it answers only for a member who shows their DFO profile, only in the game's own server, never for a banned one.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';

const GAME_SERVER = '900000000000000001';
const DISCORD_ID = '900000000000000012';

test('member card: the bot learns a linked member\'s character and highest rank, and nothing it should not', async () => {
  const s = await standService({});
  const ann = await s.seated('Ann');
  const db = s.env.DB._raw;
  db.prepare('INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at, profile_open) VALUES (?, ?, ?, ?, 1)').run(DISCORD_ID, ann.id, 'ann', 1);
  db.prepare("INSERT INTO discord_state (key, value, at) VALUES ('guild', ?, 1)").run(GAME_SERVER);
  const ask = (body = { guildId: GAME_SERVER, discordId: DISCORD_ID }) => s.call('/v1/discord/member', body);
  assert.deepEqual((await ask()).body, { linked: true, character: 'Ann', rank: '' }, 'no tier yet: no rank');
  db.prepare("INSERT INTO rank_tiers (player_id, track, tier, at) VALUES (?, 'activity', 2, 1), (?, 'market', 2, 1)").run(ann.id, ann.id);
  assert.equal((await ask()).body.rank, 'Trader', 'a tie goes to the market\'s title');
  db.prepare("UPDATE rank_tiers SET tier = 3 WHERE track = 'activity'").run();
  assert.equal((await ask()).body.rank, 'Living Legend', 'the highest tier');
  assert.deepEqual((await ask({ guildId: '900000000000000002', discordId: DISCORD_ID })).body, { linked: false }, 'another server learns nothing');
  assert.deepEqual((await ask({ guildId: GAME_SERVER, discordId: '900000000000000013' })).body, { linked: false });
  db.prepare('UPDATE discord_links SET profile_open = 0').run();
  assert.deepEqual((await ask()).body, { linked: false }, 'a hidden profile says nothing');
  db.prepare('UPDATE discord_links SET profile_open = 1').run();
  db.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(4_000_000_000, ann.id);
  assert.deepEqual((await ask()).body, { linked: false }, 'nor a banned account');
  const outside = await s.fetch('https://accounts.invalid/v1/discord/member', {
    method: 'POST',
    headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.9' },
    body: JSON.stringify({ guildId: GAME_SERVER, discordId: DISCORD_ID }),
  });
  assert.deepEqual([outside.status, (await outside.json()).error], [403, 'bot-only'], 'from the internet: refused');
});
