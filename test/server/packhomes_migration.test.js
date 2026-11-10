// Migration 0215: every online home in a retired town layout sold back for what it took in - tenants their days left
// out of that sum and never more, the owner the rest, a hall's guild its treasury (its guildmaster a letter for what the
// treasury cannot hold); shared chests' goods posted, a hall's to its guildmaster; a trader's stock ended for the
// market's own return; every account that held one listed - and the homes gone. A classic home keeps all it holds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import { recordOf } from '../../server-account/src/post.js';
import { standService } from '../accountDb.mjs';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const MIGRATION = '0215_pack_homes_sold_back.sql';
const BV = 'beautiful-villages@1.4.2';
const BOTH = 'beautiful-cities@0.5.0+beautiful-villages@1.4.2';
const DAY = 86400;
const CAP = 1_000_000_000;

function before() {
  const files = readdirSync(new URL('../../server-account/migrations', import.meta.url)).filter((f) => f.endsWith('.sql')).sort();
  const at = files.indexOf(MIGRATION);
  assert.ok(at > 0, 'the migration is there');
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON');
  for (const f of files.slice(0, at)) db.exec(src(`server-account/migrations/${f}`));
  return db;
}
const run = (db) => db.exec(src(`server-account/migrations/${MIGRATION}`));

function seeded() {
  const db = before();
  const now = Math.floor(Date.now() / 1000);
  for (const id of ['p1', 'p2', 'p3', 'p4']) db.prepare('INSERT INTO players (id, guest_name, created_at, last_seen) VALUES (?, ?, 1, 1)').run(id, `Guest ${id}`);
  const guild = (id, treasury) => {
    db.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, founded_at) VALUES (?, ?, ?, ?, '[]', 1)").run(id, `Guild ${id}`, `guild ${id}`, id.toUpperCase());
    db.prepare("UPDATE guilds SET treasury = ?, realm_gold = 0, moved_by = 'seed', moved_at = 1 WHERE id = ?").run(treasury, id);
  };
  guild('g1', 5000);
  guild('g2', CAP - 1000);
  guild('g3', 0);
  const member = (player, guildId, rank, joined) => db.prepare("INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, ?, ?, 'M', ?)").run(player, `r-${player}-${guildId}`, guildId, rank, joined);
  member('p2', 'g1', 0, 5); // g1's guildmaster: p2, though p3 bought its hall and has left it
  member('p4', 'g1', 2, 6);
  member('p4', 'g2', 0, 7);
  member('p1', 'g3', 0, 8);
  const home = (mapId, key, { player = 'p1', layout = null, paid = 0, rent = 0, deed = 0, guild = null } = {}) =>
    db.prepare(`INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at, paid, rent_due, layout, deed, guild_id)
      VALUES (?, ?, ?, 'r00000000000000000001', 'Fox', 17, 'private', ?, 1, ?, ?, ?, ?, ?)`).run(mapId, key, player, paid, paid, rent, layout, deed, guild);
  home(501, 1, { layout: BV, paid: 30000, rent: 1000 }); // an owner's two pack homes and a classic one
  home(501, 10, { layout: BOTH, paid: 12000 });
  home(501, 2, { paid: 20000 });
  home(502, 3, { layout: BV, deed: 1 }); // a knight's free house, a piece paid in it
  home(504, 5, { layout: BV, paid: 100, player: 'p3' }); // its room's price raised after the tenant paid
  home(505, 6, { layout: BV, paid: 8000, player: 'p3' }); // its rent already collected
  home(503, 4, { layout: BV, paid: 50000, player: 'p3', guild: 'g1' }); // halls
  home(506, 7, { layout: BV, paid: 4000, player: 'p4', guild: 'g2' });
  home(507, 8, { layout: BV, guild: 'g3' });
  const piece = (mapId, key, id, paid) => db.prepare("INSERT INTO home_decor (map_id, building_key, id, model, place, placed_at, paid) VALUES (?, ?, ?, 41000, '{}', 1, ?)").run(mapId, key, id, paid);
  piece(501, 1, 'd1', 300); piece(501, 1, 'd2', 200); piece(501, 1, 'stall', 0); piece(501, 2, 'd9', 700); piece(502, 3, 'k1', 250); piece(503, 4, 'h1', 1000);
  const room = (mapId, key, n, tenant, price, until) => db.prepare(`INSERT INTO home_rooms (map_id, building_key, room, anchor, price, tenant, tenant_char, tenant_name, until)
    VALUES (?, ?, ?, 'a', ?, ?, 'r00000000000000000002', 'Hare', ?)`).run(mapId, key, n, price, tenant, until);
  room(501, 1, 1, 'p2', 100, now + 2 * DAY + DAY / 2); // three days left at 100
  room(501, 1, 2, 'p4', 100, now - DAY); // a tenancy run out
  room(504, 5, 1, 'p2', 10000, now + 30 * DAY); // paid 30 days at 1, priced 10,000 since
  room(505, 6, 1, 'p2', 50, now + 4 * DAY); // rent collected, four days left
  db.prepare('UPDATE homes SET rent_due = 30 WHERE map_id = 504').run();
  const bin = (mapId, key, uid, item) => db.prepare("INSERT INTO decor_bin (map_id, building_key, piece_id, uid, item) VALUES (?, ?, 'c', ?, ?)").run(mapId, key, uid, JSON.stringify(item));
  bin(501, 1, 'u1', { name: 'Gold Ring', templateIndex: 133 });
  bin(501, 1, 'u3', { templateIndex: 200 }); // no name
  bin(501, 2, 'u2', { name: 'Cup' });
  bin(503, 4, 'u4', { name: 'Guild Banner' });
  db.prepare("INSERT INTO decor_access (map_id, building_key, piece_id, kind, mode) VALUES (501, 1, 'd1', 'storage', 'guild')").run();
  db.prepare("INSERT INTO decor_access (map_id, building_key, piece_id, kind, mode) VALUES (501, 2, 'd9', 'storage', 'guild')").run();
  const offer = (id, mapId, key) => db.prepare(`INSERT INTO home_offers (id, map_id, building_key, seller, seller_char, buyer, price, keep_decor, keep_items, rev, state, at, until)
    VALUES (?, ?, ?, 'p1', 'r1', 'p2', 10, 0, 0, 1, 'open', 1, ?)`).run(id, mapId, key, now + DAY);
  offer('o1', 501, 1); offer('o2', 501, 2);
  const listing = (id, vendorId) => db.prepare(`INSERT INTO market_listings (id, seller, char_id, region, kind, units, price, fee, at, expires_at, rid, n, currency, item, vendor_map, vendor_id)
    VALUES (?, 'p1', 'r00000000000000000001', 17, 'item', 1, 50, 1, 1, ?, ?, 'n', 'gold', '{"name":"Sword"}', 501, ?)`).run(id, now + 30 * DAY, `rid-${id}`, vendorId);
  listing('l1', 'stall'); listing('l2', 'd9');
  return { db, now };
}

const posts = (db) => db.prepare('SELECT to_id, batch, subject, body, item FROM server_post ORDER BY batch').all()
  .map((r) => ({ to: r.to_id, batch: r.batch, subject: r.subject, body: r.body, item: r.item == null ? null : JSON.parse(r.item) }));
const valueOf = (sent, batch) => sent.find((p) => p.batch === batch)?.item?.value;

test('PACK-HOMES migration 0215, the money: each home pays out what it took in and no more - the house a record paid for, its pieces whole and the rent it holds; tenants their days left out of that, scaled down when a raised price would claim more; the owner the rest; a knight\'s free house its pieces; a home whose rent was collected pays its tenant from the house; classic homes and run-out tenancies nothing (mutants: the pieces at half; the tenants uncapped; the rent counted twice; the owner\'s share read from the room\'s price, not the letters posted)', () => {
  const { db } = seeded();
  run(db);
  const sent = posts(db);
  assert.equal(valueOf(sent, 'packroom-501-1-1'), 300, 'two and a half days left: three days at 100');
  assert.equal(valueOf(sent, 'packroom-501-1-2'), undefined, 'a tenancy run out pays nothing');
  assert.equal(valueOf(sent, 'packhome-501-1'), 30000 + 1000 + 500 - 300, 'the house, the rent and both pieces, less the tenant\'s days');
  assert.equal(valueOf(sent, 'packhome-501-10'), 12000, 'the owner\'s other pack home, its own letter');
  assert.equal(valueOf(sent, 'packhome-502-3'), 250, 'a knight\'s free house: its piece, not the house');
  const raised = valueOf(sent, 'packroom-504-5-1');
  assert.ok(raised <= 130 && raised > 0, `the raised price claims 300,000; the home took in 130 (${raised})`);
  assert.equal(raised + (valueOf(sent, 'packhome-504-5') ?? 0), 130, 'no gold made: the tenant and the owner share what the home took in');
  assert.equal(valueOf(sent, 'packroom-505-6-1'), 200, 'rent already collected: the tenant\'s four days come out of the house');
  assert.equal(valueOf(sent, 'packhome-505-6'), 8000 - 200);
  assert.equal(sent.find((p) => p.batch === 'packhome-501-2'), undefined, 'a classic home: no letter');
  const total = sent.filter((p) => p.item?.name === 'Letter of Credit').reduce((s, p) => s + p.item.value, 0);
  assert.equal(total, (30000 + 1000 + 500) + 12000 + 250 + 130 + 8000 + 3000 /* g2's rest past the cap */, 'every letter together is what the homes took in');
  for (const p of sent) {
    assert.ok(p.subject.length <= 80 && p.body.length <= 1200);
    assert.ok(p.body.split(/\s+/).length <= 40, `a letter is 40 words at most: ${p.batch}`);
    for (const sentence of p.body.split(/(?<=[.!?])\s+/)) assert.ok(sentence.split(/\s+/).length <= 25, `${p.batch}: ${sentence}`);
    if (p.item) assert.ok(recordOf({ item: JSON.stringify(p.item) }), `${p.batch}: a record the post can hand over`);
  }
});

test('PACK-HOMES migration 0215, halls and goods: a hall\'s cost into its treasury, one ledger line marked as the sale; past the treasury\'s cap, the rest a letter to its guildmaster; a hall that paid nothing leaves its treasury and its mark alone; shared-chest goods posted one piece a letter - a home\'s to its owner, a hall\'s to its guildmaster, a nameless piece named; the classic home\'s chest stays (mutants: the hall\'s chest to its buyer; the rest past the cap lost; the mark left on a treasury that did not move)', () => {
  const { db } = seeded();
  run(db);
  const sent = posts(db);
  const g = (id) => db.prepare('SELECT treasury, realm_gold, moved_kind FROM guilds WHERE id = ?').get(id);
  assert.equal(g('g1').treasury, 5000 + 50000 + 1000);
  assert.equal(g('g1').realm_gold, 51000);
  assert.equal(g('g2').treasury, CAP, 'the cap');
  assert.equal(valueOf(sent, 'packhall-g2'), 3000, 'what the cap could not hold');
  assert.equal(sent.find((p) => p.batch === 'packhall-g2').to, 'p4', 'to g2\'s guildmaster');
  assert.deepEqual({ ...g('g3') }, { treasury: 0, realm_gold: 0, moved_kind: null }, 'a hall that paid nothing: no move, no stale mark');
  const ledger = db.prepare("SELECT guild_id, kind, amount FROM guild_ledger WHERE kind = 'hall-sale' ORDER BY guild_id").all();
  assert.deepEqual(ledger.map((r) => [r.guild_id, r.amount]), [['g1', 51000], ['g2', 1000]]);
  assert.equal(g('g1').moved_kind, null, 'the trigger cleared the mark');
  const goods = sent.filter((p) => p.batch.startsWith('packbin-')).map((p) => [p.to, p.item.name]).sort();
  assert.deepEqual(goods, [['p1', 'Gold Ring'], ['p1', 'Goods'], ['p2', 'Guild Banner']].sort(), 'the hall\'s banner to g1\'s guildmaster, not to p3 who bought the hall');
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM decor_bin WHERE building_key = 2').get().n, 1, 'the classic home\'s cup stays');
});

test('PACK-HOMES migration 0215, the rest: a trader\'s stock in a pack home ends for the market\'s own return; every account that held a home, a hall\'s members too, is listed; the homes, their pieces, rooms, sharing and open offers go; a classic home keeps all of it; a second run adds nothing (mutants: every home\'s sharing wiped; every open offer wiped; a hall\'s members unlisted)', () => {
  const { db, now } = seeded();
  run(db);
  const listings = Object.fromEntries(db.prepare('SELECT id, state, expires_at FROM market_listings').all().map((r) => [r.id, r]));
  assert.equal(listings.l1.state, 'expired');
  assert.ok(listings.l1.expires_at <= now + 5);
  assert.equal(listings.l2.state, 'open', 'the classic home\'s trader sells on');
  const sold = db.prepare('SELECT player, map_id, building_key FROM home_pack_sold ORDER BY player, map_id, building_key').all().map((r) => [r.player, r.map_id, r.building_key]);
  assert.deepEqual(sold, [['p1', 501, 1], ['p1', 501, 10], ['p1', 502, 3], ['p1', 507, 8], ['p2', 503, 4], ['p3', 504, 5], ['p3', 505, 6], ['p4', 503, 4], ['p4', 506, 7]]);
  assert.deepEqual(db.prepare('SELECT map_id, building_key FROM homes').all().map((r) => [r.map_id, r.building_key]), [[501, 2]]);
  for (const [table, n] of [['home_decor', 1], ['home_rooms', 0], ['decor_access', 1]]) assert.equal(db.prepare(`SELECT COUNT(*) AS n FROM ${table}`).get().n, n, table);
  assert.deepEqual(db.prepare("SELECT id FROM home_offers WHERE state = 'open'").all().map((r) => r.id), ['o2']);
  assert.equal(db.prepare("SELECT name FROM sqlite_master WHERE name = 'pack_hall_back'").get(), undefined, 'its working table goes');
  const count = db.prepare('SELECT COUNT(*) AS n FROM server_post').get().n;
  const treasury = db.prepare("SELECT treasury FROM guilds WHERE id = 'g1'").get().treasury;
  run(db);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM server_post').get().n, count);
  assert.equal(db.prepare("SELECT treasury FROM guilds WHERE id = 'g1'").get().treasury, treasury);
});

test('PACK-HOMES the homes read: a build that asks for them is told the homes sold back; a build from before is shown them as held, so its boot never lets their scenes go; a home held again is no stand-in (mutants: the old build told nothing; the stand-in listed for a build that asks)', async () => {
  const { env, call, registered } = await standService();
  const fox = await registered('Fox');
  env.DB._raw.prepare('INSERT INTO home_pack_sold (player, map_id, building_key, at) VALUES (?, 501, 1, 100), (?, 502, 3, 101)').run(fox.id, fox.id);
  const asked = await call('/v1/homes/mine', { packSold: true }, fox.secret);
  assert.equal(asked.status, 200);
  assert.deepEqual(asked.body.homes, []);
  assert.deepEqual(asked.body.packSold, [[501, 1], [502, 3]]);
  const older = await call('/v1/homes/mine', {}, fox.secret);
  assert.deepEqual(older.body.homes.map((h) => [h.mapId, h.buildingKey]), [[501, 1], [502, 3]]);
  assert.equal(older.body.packSold, undefined);
  env.DB._raw.prepare(`INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at, paid)
    VALUES (501, 1, ?, 'r1', 'Fox', 17, 'private', 1, 1, 1)`).run(fox.id);
  assert.deepEqual((await call('/v1/homes/mine', {}, fox.secret)).body.homes.map((h) => [h.mapId, h.buildingKey]), [[501, 1], [502, 3]], 'held again: listed once');
});
