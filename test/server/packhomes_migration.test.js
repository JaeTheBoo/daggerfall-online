// Migration 0215: every online home in a retired town layout sold back - its owner's letter for all it cost, its
// tenant's for the days left, its shared chests' goods one piece a letter, its trader's stock ended for the market's
// own return, a guild hall's cost into its treasury - and the homes gone; a classic home untouched.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const MIGRATION = '0215_pack_homes_sold_back.sql';
const BV = 'beautiful-villages@1.4.2';
const BC = 'beautiful-cities@0.5.0';
const DAY = 86400;

function seeded() {
  const files = readdirSync(new URL('../../server-account/migrations', import.meta.url)).filter((f) => f.endsWith('.sql')).sort();
  const at = files.indexOf(MIGRATION);
  assert.ok(at > 0, 'the migration is there');
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON');
  for (const f of files.slice(0, at)) db.exec(src(`server-account/migrations/${f}`));
  const now = Math.floor(Date.now() / 1000);
  for (const [id, name] of [['p1', 'Quiet Fox'], ['p2', 'Bold Hare']])
    db.prepare('INSERT INTO players (id, guest_name, created_at, last_seen) VALUES (?, ?, 1, 1)').run(id, name);
  db.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, founded_at) VALUES ('g1', 'The Iron Oath', 'the iron oath', 'IRON', '[]', 1)").run();
  db.prepare("UPDATE guilds SET treasury = 5000, moved_by = 'seed', moved_at = 1 WHERE id = 'g1'").run();
  const home = (mapId, key, { layout = null, paid = 0, rent = 0, deed = 0, guild = null } = {}) =>
    db.prepare(`INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at, paid, rent_due, layout, deed, guild_id)
      VALUES (?, ?, 'p1', 'r00000000000000000001', 'Fox', 17, 'private', ?, 1, ?, ?, ?, ?, ?)`).run(mapId, key, paid, paid, rent, layout, deed, guild);
  home(501, 1, { layout: BV, paid: 30000, rent: 1000 });
  home(501, 2, { paid: 20000 });
  home(502, 3, { layout: BC, deed: 1 });
  home(503, 4, { layout: BV, paid: 50000, guild: 'g1' });
  const piece = (mapId, key, id, paid) =>
    db.prepare("INSERT INTO home_decor (map_id, building_key, id, model, place, placed_at, paid) VALUES (?, ?, ?, 41000, '{}', 1, ?)").run(mapId, key, id, paid);
  piece(501, 1, 'd1', 300); piece(501, 1, 'd2', 200); piece(501, 1, 'stall', 0); piece(501, 2, 'd9', 700); piece(503, 4, 'h1', 1000);
  db.prepare(`INSERT INTO home_rooms (map_id, building_key, room, anchor, price, tenant, tenant_char, tenant_name, until)
    VALUES (501, 1, 1, 'a', 100, 'p2', 'r00000000000000000002', 'Hare', ?)`).run(now + 2 * DAY + DAY / 2);
  db.prepare("INSERT INTO decor_bin (map_id, building_key, piece_id, uid, item) VALUES (501, 1, 'd1', 'u1', ?)").run(JSON.stringify({ name: 'Gold Ring', templateIndex: 133 }));
  db.prepare("INSERT INTO decor_bin (map_id, building_key, piece_id, uid, item) VALUES (501, 2, 'd9', 'u2', ?)").run(JSON.stringify({ name: 'Cup' }));
  db.prepare("INSERT INTO decor_access (map_id, building_key, piece_id, kind, mode) VALUES (501, 1, 'd1', 'storage', 'guild')").run();
  db.prepare(`INSERT INTO home_offers (id, map_id, building_key, seller, seller_char, buyer, price, keep_decor, keep_items, rev, state, at, until)
    VALUES ('o1', 501, 1, 'p1', 'r1', 'p2', 10, 0, 0, 1, 'open', 1, ?)`).run(now + DAY);
  const listing = (id, vendorId) =>
    db.prepare(`INSERT INTO market_listings (id, seller, char_id, region, kind, units, price, fee, at, expires_at, rid, n, currency, item, vendor_map, vendor_id)
      VALUES (?, 'p1', 'r00000000000000000001', 17, 'item', 1, 50, 1, 1, ?, ?, 'n', 'gold', '{"name":"Sword"}', 501, ?)`).run(id, now + 30 * DAY, `rid-${id}`, vendorId);
  listing('l1', 'stall'); listing('l2', 'd9');
  return { db, now };
}

const posts = (db) => db.prepare('SELECT to_id, batch, item FROM server_post ORDER BY batch').all()
  .map((r) => ({ to: r.to_id, batch: r.batch, item: r.item == null ? null : JSON.parse(r.item) }));

test('PACK-HOMES migration 0215: a home in a retired layout sold back whole - the owner\'s letter its paid price, its pieces whole and the rent less the tenant\'s; the tenant\'s letter the days left; a knight\'s free house a letter without gold; the shared chest\'s goods posted; the trader\'s stock ended; a hall\'s cost in its treasury; then the homes go and a classic home stands with all it holds (mutants: the pieces at half; the tenant\'s days unrefunded; the rent counted twice; a classic home sold; the hall paid to its owner; the stock left open)', () => {
  const { db, now } = seeded();
  db.exec(src(`server-account/migrations/${MIGRATION}`));
  assert.deepEqual(db.prepare('SELECT map_id, building_key FROM homes').all().map((r) => [r.map_id, r.building_key]), [[501, 2]], 'the classic home alone');
  const sent = posts(db);
  const by = (batch) => sent.find((p) => p.batch === batch);
  const owner = by('packhome-501-1');
  assert.equal(owner.to, 'p1');
  assert.equal(owner.item.name, 'Letter of Credit');
  assert.equal(owner.item.templateIndex, 275);
  assert.equal(owner.item.value, 30000 + 500 + (1000 - 300), 'the house, both pieces whole, the rent less the tenant\'s three days');
  const tenant = by('packroom-501-1-1');
  assert.equal(tenant.to, 'p2');
  assert.equal(tenant.item.value, 300, 'two and a half days left: three days at 100');
  assert.equal(by('packhome-502-3').item, null, 'a knight\'s free house: a letter, no gold');
  assert.equal(by('packhome-503-4'), undefined, 'a hall is no owner\'s');
  const bin = sent.filter((p) => p.batch.startsWith('packbin-'));
  assert.deepEqual(bin.map((p) => [p.to, p.item.name]), [['p1', 'Gold Ring']], 'the pack home\'s shared chest; the classic one\'s stays');
  const g = db.prepare("SELECT treasury, realm_gold, moved_kind FROM guilds WHERE id = 'g1'").get();
  assert.equal(g.treasury, 5000 + 50000 + 1000);
  assert.equal(g.realm_gold, 51000);
  const states = Object.fromEntries(db.prepare('SELECT id, state, expires_at FROM market_listings').all().map((r) => [r.id, r]));
  assert.equal(states.l1.state, 'expired', 'the pack home\'s trader\'s stock, for the market\'s own return');
  assert.ok(states.l1.expires_at <= now + 5);
  assert.equal(states.l2.state, 'open', 'the classic home\'s stays on sale');
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM home_decor WHERE map_id = 501 AND building_key = 1').get().n, 0);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM home_rooms').get().n, 0);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM decor_bin WHERE building_key = 1').get().n, 0);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM decor_bin WHERE building_key = 2').get().n, 1);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM decor_access').get().n, 0);
  assert.equal(db.prepare("SELECT COUNT(*) AS n FROM home_offers WHERE state = 'open'").get().n, 0);
  db.exec(src(`server-account/migrations/${MIGRATION}`));
  assert.equal(posts(db).length, sent.length, 'a second run adds nothing');
  assert.equal(db.prepare("SELECT treasury FROM guilds WHERE id = 'g1'").get().treasury, g.treasury);
});
