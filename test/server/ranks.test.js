// The ranks: silver sold to other players counted once a window, hours played read, tiers kept for good, told in the
// market channel, their Discord roles given, and the board pinned there kept.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { pdaRig, fakeDiscord, snowflake } from '../pdaRig.mjs';
import {
  countSales,
  findTiers,
  tellTiers,
  giveRoles,
  keepBoard,
  rankHour,
  rankThresholdsOf,
  rankTitle,
  RANK_SETTLE_S,
  RANK_WINDOW_S,
  RANK_ROLES_MAX,
} from '../../server-account/src/ranks.js';
import { rankThresholds, rankTierOf, RANK_TRACKS } from '../../src/net/rankLaw.js';
import { pdaHour } from '../../server-account/src/pdaClock.js';
import { runCron, CRON_RANKS, HOUR_JOBS, RANK_JOBS, jobsFor } from '../../server-account/src/cron.js';

const MARKET = '555555555555555501';
const GUILD = '555555555555555502';
let rids = 0;
const rid = () => `r${++rids}`;

async function stand(extra = {}) {
  // the market's small amounts the cases below are written in; the live ones are the config's (ranks_game.test.js)
  const r = await pdaRig({ DISCORD_MARKET_CHANNEL: MARKET, RANK_MARKET_SILVER: '10000,100000,1000000', DISCORD_RANK_TOLD: 'on', ...extra });
  r.raw.prepare("INSERT INTO discord_state (key, value, at) VALUES ('guild', ?, 0)").run(GUILD);
  const now = r.nowS();
  const sale = (seller, total, { at = now - 600, currency = 'marks', buyer = null, region = 0 } = {}) =>
    r.raw
      .prepare(
        `INSERT INTO market_sales (buyer, rid, char_id, listing, seller, kind, units, price, total, tax, from_region, to_region, arrives_at, at, day, n, currency)
         VALUES (?, ?, 'c', 'l', ?, 'material', 1, ?, ?, 0, ?, ?, ?, ?, 0, 'n', ?)`,
      )
      .run(buyer ?? seller, rid(), seller, total, total, region, region, at, at, currency);
  const fill = (filler, units, price, at = now - 600) =>
    r.raw
      .prepare(
        `INSERT INTO market_fills (filler, rid, char_id, order_id, poster, material, units, price, pay, tax, at, day, n)
         VALUES (?, ?, 'c', 'o', 'someone', 'iron', ?, ?, ?, 0, ?, 0, 'n')`,
      )
      .run(filler, rid(), units, price, units * price, at);
  const auction = (seller, high, { state = 'sold', closedAt = now - 600 } = {}) =>
    r.raw
      .prepare(
        `INSERT INTO market_auctions (id, seller, char_id, region, provenance, wear, opening, fee, high, at, ends_at, state, closed_at, rid, n)
         VALUES (?, ?, 'c', 0, 'abcdefabcdefabcd', 1, 1, 1, ?, ?, ?, ?, ?, ?, 'n')`,
      )
      .run(rid(), seller, high, closedAt - 100, closedAt, state, closedAt, rid());
  const played = (id, hours) => r.raw.prepare('UPDATE players SET played_s = ? WHERE id = ?').run(hours * 3600, id);
  const tally = (id) => r.raw.prepare("SELECT points FROM rank_tally WHERE player_id = ? AND track = 'market'").get(id)?.points ?? 0;
  const tier = (id, track) => r.raw.prepare('SELECT tier, told FROM rank_tiers WHERE player_id = ? AND track = ?').get(id, track);
  return { ...r, sale, fill, auction, played, tally, tier };
}

test('RANKS: the thresholds are three rising whole numbers from the config, else the defaults; a tier is how many are reached', () => {
  assert.deepEqual(rankThresholds('activity', '10,20,30'), [10, 20, 30]);
  for (const bad of ['', '10,20', '30,20,10', '10,10,20', '1,2,x', '0,1,2', '1.5,2,3'])
    assert.deepEqual(rankThresholds('market', bad), RANK_TRACKS.market.defaults, bad);
  assert.deepEqual([0, 24, 25, 99, 100, 300, 9999].map((h) => rankTierOf(h, [25, 100, 300])), [0, 0, 1, 1, 2, 3, 3]);
  assert.equal(rankTitle('market', 3), 'Market Magnate');
  assert.equal(rankTitle('activity', 0), '');
  assert.deepEqual(rankThresholdsOf({ RANK_ACTIVITY_HOURS: '1,2,3' }).activity, [3600, 7200, 10800], 'hours read as seconds played');
});

test('RANKS: silver sold to other players is counted once - listings, filled orders and sold auctions, in the Bay or past it; never gold, an open auction or a sale still settling', async () => {
  const r = await stand();
  const a = await r.registered('Ansel');
  const b = await r.registered('Bryn');
  r.sale(a.id, 2000, { buyer: b.id });
  r.sale(a.id, 1000, { buyer: b.id, region: 65 }); // a market past the Bay (Morrowind)
  r.sale(a.id, 50_000, { buyer: b.id, currency: 'gold' });
  r.fill(a.id, 2, 1000);
  r.auction(a.id, 5000);
  r.auction(a.id, 7000, { state: 'open' });
  r.sale(a.id, 400, { buyer: b.id, at: r.nowS() - 10 });
  assert.equal(await countSales(r.ctx()), true, 'caught up');
  assert.equal(r.tally(a.id), 10_000);
  await countSales(r.ctx());
  assert.equal(r.tally(a.id), 10_000, 'a window is counted once');
  assert.equal(r.tally(b.id), 0, 'buying counts nothing');
  // the settling sale is counted once it is old enough
  const later = { ...r.ctx(), nowS: r.nowS() + RANK_SETTLE_S + 5 };
  await countSales(later);
  assert.equal(r.tally(a.id), 10_400);
  // two clock firings at once count a window once: the second's mark has moved under it
  r.sale(a.id, 600, { buyer: b.id, at: later.nowS });
  const next = { ...r.ctx(), nowS: later.nowS + RANK_SETTLE_S + 5 };
  await Promise.all([countSales(next), countSales(next)]);
  assert.equal(r.tally(a.id), 11_000);
});

test('RANKS: old sales are counted a window an hour, and the ranks are live once every table has caught up', async () => {
  const r = await stand();
  const a = await r.registered('Corin');
  r.sale(a.id, 100, { at: r.nowS() - 3 * RANK_WINDOW_S });
  r.sale(a.id, 200);
  const ctx = r.ctx();
  assert.equal(await countSales(ctx), false, 'still behind after one window');
  assert.equal(r.tally(a.id), 100);
  let runs = 1;
  while (!(await countSales(ctx))) runs++;
  assert.ok(runs >= 2 && runs <= 4, `caught up in ${runs} more hours`);
  assert.equal(r.tally(a.id), 300);
});

test('RANKS: a tier reached is kept for good and told once in the market channel; found while catching up, it is kept quietly; a banned player is not named', async () => {
  const r = await stand();
  const a = await r.registered('Dara');
  const g = await r.registered('Gale');
  const banned = await r.registered('Hask');
  r.sale(a.id, 10_000);
  await countSales(r.ctx());
  r.played(g.id, 120);
  r.played(banned.id, 30);
  r.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(r.nowS() + 3600, banned.id);
  assert.equal(await findTiers(r.ctx(), r.env, true), 3);
  assert.deepEqual({ ...r.tier(a.id, 'market') }, { tier: 1, told: 0 });
  assert.deepEqual({ ...r.tier(g.id, 'activity') }, { tier: 2, told: 0 }, 'straight to the tier reached');
  const d = fakeDiscord();
  assert.equal(await tellTiers(r.ctx(), r.env, d.fetchFn), 2);
  const posts = d.called('POST', `/channels/${MARKET}/messages`);
  assert.equal(posts.length, 1, 'one post for the hour');
  const said = JSON.stringify(posts[0].payload);
  assert.match(said, /\*\*Dara\*\* reached \*\*Peddler\*\* \(10,000 silver sold\)/);
  assert.match(said, /\*\*Gale\*\* reached \*\*Pathfinder\*\* \(100 hours played\)/);
  assert.doesNotMatch(said, /Hask/);
  assert.deepEqual(posts[0].payload.allowed_mentions, { parse: [] });
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_tiers WHERE told = 0').get().n, 0);
  assert.equal(await tellTiers(r.ctx(), r.env, d.fetchFn), 0, 'told once');
  // the thresholds raised: the tier held stays
  await findTiers(r.ctx(), { RANK_ACTIVITY_HOURS: '200,400,800' }, true);
  assert.equal(r.tier(g.id, 'activity').tier, 2);
  // found while the count catches up: kept, told already
  r.played(a.id, 30);
  await findTiers(r.ctx(), r.env, false);
  assert.deepEqual({ ...r.tier(a.id, 'activity') }, { tier: 1, told: 1 });
  // a guest never ranks
  const guest = await r.guest();
  r.played(guest.id, 500);
  await findTiers(r.ctx(), r.env, true);
  assert.equal(r.tier(guest.id, 'activity'), undefined);
});

test('RANKS: a linked player is given the tier role - found by name or made - and the lower one taken back; a player not in the server is not asked again; the bot without Manage Roles tries next hour', async () => {
  const r = await stand();
  const p = await r.linked('Ivo');
  const TRADER = '777777777777777701';
  const made = [];
  const d = fakeDiscord({
    [`GET /guilds/${GUILD}/roles`]: [{ id: TRADER, name: 'Trader' }],
    [`POST /guilds/${GUILD}/roles`]: (payload) => {
      made.push(payload);
      return { id: snowflake() };
    },
  });
  r.played(p.id, 30);
  await findTiers(r.ctx(), r.env, true);
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(made.length, 5, 'the five roles the server lacked, made once');
  assert.deepEqual(
    made.find((m) => m.name === 'Wayfarer'),
    { name: 'Wayfarer', color: 0xcd7f32, hoist: false, mentionable: false, permissions: '0' },
  );
  const wayfarer = r.raw.prepare("SELECT value FROM discord_state WHERE key = 'rank_role:activity:1'").get().value;
  assert.equal(r.raw.prepare("SELECT value FROM discord_state WHERE key = 'rank_role:market:2'").get().value, TRADER, 'found by name');
  assert.equal(d.called('PUT', `/guilds/${GUILD}/members/${p.discordId}/roles/${wayfarer}`).length, 1);
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 0, 'given once');
  // the next tier: the new role given, the old taken back, the roles not read again
  r.played(p.id, 120);
  await findTiers(r.ctx(), r.env, true);
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('DELETE', `/guilds/${GUILD}/members/${p.discordId}/roles/${wayfarer}`).length, 1);
  assert.equal(d.called('GET', `/guilds/${GUILD}/roles`).length, 1);
  // not in the server: kept as given; the bot lacking Manage Roles: nothing kept, asked again
  const away = await r.linked('Jory');
  const shut = await r.linked('Kell');
  r.played(away.id, 30);
  r.played(shut.id, 30);
  await findTiers(r.ctx(), r.env, true);
  const d2 = fakeDiscord({
    [`PUT /guilds/${GUILD}/members/${away.discordId}/roles/*`]: { status: 404, json: { message: 'Unknown Member', code: 10007 } },
    [`PUT /guilds/${GUILD}/members/${shut.discordId}/roles/*`]: { status: 403, json: { message: 'Missing Permissions', code: 50013 } },
  });
  await giveRoles(r.ctx(), r.env, d2.fetchFn);
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_roles WHERE discord_id = ?').get(away.discordId).n, 1);
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_roles WHERE discord_id = ?').get(shut.discordId).n, 0);
});

test('RANKS: the market measured again (0223) - its tiers cleared once, the silver and the activity track kept; the next hour finds each tier on the new amounts and the bot takes back a role whose tier is gone, once, and an unlinked user\'s', async () => {
  const r = await stand();
  const keeps = await r.linked('Oren'); // 3,000,000 sold: Trader on the new amounts
  const drops = await r.linked('Pim'); // 150,000 sold: no tier on the new amounts
  const gone = await r.linked('Quill'); // unlinked after the old roles were given
  r.sale(keeps.id, 3_000_000);
  r.sale(drops.id, 150_000);
  r.sale(gone.id, 150_000);
  r.played(drops.id, 30);
  await countSales(r.ctx());
  await findTiers(r.ctx(), r.env, true);
  const d = fakeDiscord();
  await giveRoles(r.ctx(), r.env, d.fetchFn);
  assert.deepEqual([keeps, drops, gone].map((p) => r.tier(p.id, 'market').tier), [3, 2, 2], 'the old amounts');
  const roleOf = (key) => r.raw.prepare('SELECT value FROM discord_state WHERE key = ?').get(key).value;
  r.raw.prepare('DELETE FROM discord_links WHERE discord_id = ?').run(gone.discordId);

  r.raw.exec(readFileSync(new URL('../../server-account/migrations/0223_market_tiers_recheck.sql', import.meta.url), 'utf8'));
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM rank_tiers WHERE track = 'market'").get().n, 0);
  assert.equal(r.tier(drops.id, 'activity').tier, 1, 'the activity track kept');
  assert.equal(r.raw.prepare('SELECT rank_tiers FROM players WHERE id = ?').get(drops.id).rank_tiers, 'a1', "the row's word drops its 'm'");
  assert.equal(r.raw.prepare('SELECT rank_tiers FROM players WHERE id = ?').get(keeps.id).rank_tiers, '');
  assert.equal(r.tally(drops.id), 150_000, 'the silver counted kept');

  const env = { ...r.env, RANK_MARKET_SILVER: '250000,2500000,25000000' };
  await findTiers(r.ctx(), env, true);
  assert.equal(r.tier(keeps.id, 'market').tier, 2, 'found again on the new amounts');
  assert.equal(r.tier(drops.id, 'market'), undefined);
  const d2 = fakeDiscord();
  assert.equal(await giveRoles(r.ctx(), env, d2.fetchFn), 3);
  assert.equal(d2.called('PUT', `/guilds/${GUILD}/members/${keeps.discordId}/roles/${roleOf('rank_role:market:2')}`).length, 1);
  assert.equal(d2.called('DELETE', `/guilds/${GUILD}/members/${keeps.discordId}/roles/${roleOf('rank_role:market:3')}`).length, 1);
  assert.equal(d2.called('DELETE', `/guilds/${GUILD}/members/${drops.discordId}/roles/${roleOf('rank_role:market:2')}`).length, 1, 'a role whose tier is gone, taken back');
  assert.equal(d2.called('DELETE', `/guilds/${GUILD}/members/${drops.discordId}/roles/${roleOf('rank_role:activity:1')}`).length, 0);
  assert.equal(d2.called('DELETE', `/guilds/${GUILD}/members/${gone.discordId}/roles/${roleOf('rank_role:market:2')}`).length, 1, 'an unlinked user\'s, taken back');
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_roles WHERE discord_id = ?').get(gone.discordId).n, 0);
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM rank_roles WHERE discord_id = ? AND track = 'market'").get(drops.discordId).n, 0);
  assert.equal(await giveRoles(r.ctx(), env, d2.fetchFn), 0, 'once');
});

test('RANKS: a banned player\'s roles are taken back while the ban stands and given again when it ends; a Discord account linked to another account holds that one\'s', async () => {
  const r = await stand();
  const p = await r.linked('Ruth');
  r.played(p.id, 30);
  await findTiers(r.ctx(), r.env, true);
  const d = fakeDiscord();
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 1);
  const wayfarer = r.raw.prepare("SELECT value FROM discord_state WHERE key = 'rank_role:activity:1'").get().value;
  const member = `/guilds/${GUILD}/members/${p.discordId}/roles/${wayfarer}`;
  r.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(r.nowS() + 3600, p.id);
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('DELETE', member).length, 1, 'taken back while banned');
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 0, 'and not given again while it stands');
  r.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(r.nowS() - 1, p.id);
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('PUT', member).length, 2, 'given again once it ends');
  // the Discord account moves to an account with no tier: the role goes with the old link
  const other = await r.linked('Saul');
  r.raw.prepare('DELETE FROM discord_links WHERE player_id = ?').run(other.id);
  r.raw.prepare('UPDATE discord_links SET player_id = ? WHERE player_id = ?').run(other.id, p.id);
  assert.equal(await giveRoles(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('DELETE', member).length, 2);
});

test('RANKS: the board is posted and pinned once in the market channel, edited only when its lists change, and names no guest or banned player', async () => {
  const r = await stand();
  const a = await r.registered('Lena');
  const b = await r.registered('Moss');
  const banned = await r.registered('Nell');
  const guest = await r.guest();
  r.sale(a.id, 2500);
  r.sale(banned.id, 9000);
  await countSales(r.ctx());
  r.played(b.id, 40);
  r.played(guest.id, 900);
  r.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(r.nowS() + 3600, banned.id);
  const d = fakeDiscord();
  assert.equal(await keepBoard(r.ctx(), r.env, d.fetchFn), 1);
  const posted = d.called('POST', `/channels/${MARKET}/messages`);
  assert.equal(posted.length, 1);
  assert.equal(d.called('PUT', `/channels/${MARKET}/pins/`).length, 1, 'pinned');
  const said = JSON.stringify(posted[0].payload);
  assert.match(said, /1\. \*\*Lena\*\* · 2,500 silver sold/);
  assert.match(said, /1\. \*\*Moss\*\* · 40 hours played/);
  assert.doesNotMatch(said, /Nell|Guest/);
  assert.equal(await keepBoard(r.ctx(), r.env, d.fetchFn), 0, 'unchanged: not edited');
  r.sale(b.id, 9000, { at: r.nowS() });
  await countSales({ ...r.ctx(), nowS: r.nowS() + RANK_SETTLE_S + 5 });
  assert.equal(await keepBoard(r.ctx(), r.env, d.fetchFn), 1);
  assert.equal(d.called('PATCH', `/channels/${MARKET}/messages/`).length, 1, 'edited in place');
  assert.match(JSON.stringify(d.called('PATCH', `/channels/${MARKET}/messages/`)[0].payload), /1\. \*\*Moss\*\* · 9,000 silver sold/);
  // no market channel: no board, no posts
  const off = await stand({ DISCORD_MARKET_CHANNEL: '' });
  const d2 = fakeDiscord();
  assert.equal(await keepBoard(off.ctx(), off.env, d2.fetchFn), 0);
  assert.equal(await tellTiers(off.ctx(), off.env, d2.fetchFn), 0);
  assert.equal(d2.calls.length, 0);
});

test('RANKS: their own firing runs them - sales counted, tiers found and told, roles given and the board kept; neither the PDA\'s hour nor the crowded hour does', async () => {
  const r = await stand();
  const p = await r.linked('Orla');
  r.sale(p.id, 12_000);
  const d = fakeDiscord({ [`GET /guilds/${GUILD}/roles`]: [] });
  await rankHour({ ...r.ctx(), fetchFn: d.fetchFn }, r.env, d.fetchFn);
  assert.equal(r.tier(p.id, 'market').tier, 1);
  assert.equal(r.tier(p.id, 'market').told, 1, 'live - nothing old to catch up - so told');
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_roles').get().n, 0, 'roles come first, for the tiers found before');
  await rankHour({ ...r.ctx(), fetchFn: d.fetchFn }, r.env, d.fetchFn);
  assert.match(JSON.stringify(d.called('POST', `/channels/${MARKET}/messages`).map((c) => c.payload)), /Orla\*\* reached \*\*Peddler/);
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_roles').get().n, 1);
  assert.deepEqual(RANK_JOBS.map(([name]) => name), ['ranks'], 'a firing of their own');
  assert.equal(jobsFor(CRON_RANKS), RANK_JOBS);
  assert.ok(!HOUR_JOBS.some(([name]) => name === 'ranks'), 'never in the crowded hour');
  const r2 = await stand();
  const q = await r2.registered('Pell');
  r2.sale(q.id, 20_000);
  await pdaHour({ ...r2.ctx(), fetchFn: fakeDiscord().fetchFn }, r2.env);
  assert.equal(r2.tier(q.id, 'market'), undefined);
});

test('RANKS: a backlog never starves the roles and the board - sixty players past a tier at launch are found in three statements, its first firing pins the board and the next gives RANK_ROLES_MAX roles (mutants: a statement a player, the ranks in the PDA\'s share)', async () => {
  const r = await stand();
  const players = [];
  for (let i = 0; i < 60; i++) players.push(await r.linked(`Rank${i}`));
  for (const p of players) r.played(p.id, 30);
  const ctx = r.ctx();
  let asked = 0;
  /** @type {string[]} */
  const sqls = [];
  const counted = { ...ctx, db: { prepare: (/** @type {string} */ sql) => (asked++, sqls.push(sql), ctx.db.prepare(sql)), batch: (/** @type {any[]} */ b) => ctx.db.batch(b) } };
  assert.equal(await findTiers(counted, r.env, false), 60);
  assert.equal(asked, 3, 'one statement a track and the rows\' words, however many');
  const plan = r.raw.prepare(`EXPLAIN QUERY PLAN ${sqls.find((q) => q.includes("'activity'"))}`).all(90_000, 360_000, 1_080_000, 2000, r.nowS(), 1).map((x) => x.detail).join(' | ');
  assert.match(plan, /idx_players_played/, 'the hours read by their index (0224), never every player row');
  r.raw.prepare('DELETE FROM rank_tiers').run();
  r.raw.prepare("UPDATE players SET rank_tiers = ''").run();
  const d = fakeDiscord({ [`GET /guilds/${GUILD}/roles`]: [] });
  const real = globalThis.fetch;
  globalThis.fetch = d.fetchFn;
  try {
    const out = await runCron(r.env, { cron: CRON_RANKS, nowS: r.nowS() });
    assert.ok(out.find((o) => o.name === 'ranks')?.ok);
    assert.equal(d.called('PUT', `/channels/${MARKET}/pins/`).length, 1, 'the board pinned the first firing');
    const next = await runCron(r.env, { cron: CRON_RANKS, nowS: r.nowS() + 900 });
    assert.ok(next.find((o) => o.name === 'ranks')?.ok);
  } finally {
    globalThis.fetch = real;
  }
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM rank_tiers WHERE track = 'activity'").get().n, 60);
  assert.equal(d.calls.filter((c) => c.method === 'PUT' && c.path.includes('/roles/')).length, RANK_ROLES_MAX, 'the next firing');
});

test('RANKS: a step refused never keeps the others from running - roles are given though the count fails, the failure kept in discord_state and the firing reported failed (mutants: one try for the hour, the error unkept)', async () => {
  const r = await stand();
  const p = await r.linked('Tam');
  r.played(p.id, 30);
  await findTiers(r.ctx(), r.env, false);
  r.raw.exec('DROP TABLE rank_tally');
  const d = fakeDiscord({ [`GET /guilds/${GUILD}/roles`]: [] });
  await assert.rejects(rankHour({ ...r.ctx(), fetchFn: d.fetchFn }, r.env, d.fetchFn), /\[ranks\] tiers: .*rank_tally/);
  assert.equal(d.calls.filter((c) => c.method === 'PUT' && c.path.includes('/roles/')).length, 1, 'the role given all the same');
  assert.equal(r.raw.prepare("SELECT COUNT(*) AS n FROM rank_roles").get().n, 1);
  assert.match(r.raw.prepare("SELECT value FROM discord_state WHERE key = 'rank_error'").get().value, /^tiers: .*rank_tally/);
});

test('RANKS: Discord refusing the tier roles is said - its status and code in the firing\'s failure and kept as rank_error, never a silent hour (mutants: the refusal answered null)', async () => {
  const r = await stand();
  const p = await r.linked('Ula');
  r.played(p.id, 30);
  await findTiers(r.ctx(), r.env, false);
  const d = fakeDiscord({ [`GET /guilds/${GUILD}/roles`]: { status: 403, json: { message: 'Missing Access', code: 50001 } } });
  await assert.rejects(rankHour({ ...r.ctx(), fetchFn: d.fetchFn }, r.env, d.fetchFn), /roles: Discord refused the server's roles \(403 50001\)/);
  assert.match(r.raw.prepare("SELECT value FROM discord_state WHERE key = 'rank_error'").get().value, /403 50001/);
  const made = fakeDiscord({ [`GET /guilds/${GUILD}/roles`]: [], [`POST /guilds/${GUILD}/roles`]: { status: 400, json: { message: 'Maximum number of guild roles reached (250)', code: 30005 } } });
  await assert.rejects(rankHour({ ...r.ctx(), fetchFn: made.fetchFn }, r.env, made.fetchFn), /refused to make the Peddler role \(400 30005\)/);
});

test('RANKS: with DISCORD_RANK_TOLD off - the config\'s word - no tier-up is posted in the market channel and a tier found is kept as told; the roles and the pinned board go on (mutants: the switch unread, the tier left untold)', async () => {
  const r = await stand({ DISCORD_RANK_TOLD: 'off' });
  const p = await r.linked('Vale');
  r.sale(p.id, 12_000);
  const d = fakeDiscord({ [`GET /guilds/${GUILD}/roles`]: [] });
  await rankHour({ ...r.ctx(), fetchFn: d.fetchFn }, r.env, d.fetchFn);
  await rankHour({ ...r.ctx(), fetchFn: d.fetchFn }, r.env, d.fetchFn);
  assert.deepEqual({ ...r.tier(p.id, 'market') }, { tier: 1, told: 1 });
  const posts = d.called('POST', `/channels/${MARKET}/messages`).map((c) => JSON.stringify(c.payload));
  assert.ok(!posts.some((said) => /reached/.test(said)), 'no tier-up post');
  assert.equal(d.called('PUT', `/channels/${MARKET}/pins/`).length, 1, 'the board still pinned');
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_roles').get().n, 1, 'the role still given');
  assert.match(readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8'), /^DISCORD_RANK_TOLD = "off"$/m);
  r.raw.prepare('UPDATE rank_tiers SET told = 0').run();
  r.raw.exec(readFileSync(new URL('../../server-account/migrations/0225_rank_told_quiet.sql', import.meta.url), 'utf8'));
  assert.equal(r.raw.prepare('SELECT COUNT(*) AS n FROM rank_tiers WHERE told = 0').get().n, 0, 'the backlog kept as told (0225)');
});
