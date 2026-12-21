// ONE PLANT: the migration that folds each southern twin plant row (p2:8 to p2:17) into its northern row (p1:N), run on
// a database built from every migration before it, with rows of both twins seeded.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import { SHARED_PLANTS } from '../../src/systems/item/itemTemplatesData.js';

const ONE_PLANT = '0247_one_plant.sql';
const sql = (f) => readFileSync(new URL(`../../server-account/migrations/${f}`, import.meta.url), 'utf8');
const BEFORE = readdirSync(new URL('../../server-account/migrations', import.meta.url))
  .filter((f) => f.endsWith('.sql') && f < ONE_PLANT)
  .sort();

/** A database at the migration before ONE PLANT, with one player, one character's guild and the rows `seed` adds. */
function seeded(seed) {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON');
  for (const f of BEFORE) db.exec(sql(f));
  db.prepare("INSERT INTO players (id, guest_name, created_at, last_seen) VALUES ('pa', 'Quiet Fox', 1, 1)").run();
  db.prepare(
    "INSERT INTO guilds (id, name, name_key, tag, ranks, founded_at) VALUES ('g1', 'The Iron Oath', 'the iron oath', 'IRON', '[]', 1)",
  ).run();
  seed(db);
  db.exec(sql(ONE_PLANT));
  return db;
}

const rows = (db, q) => db.prepare(q).all().map((r) => ({ ...r }));
const store = (db, material, qty, origin = 'own') =>
  db
    .prepare("INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES ('pa', 'c1', ?, ?, ?)")
    .run(material, origin, qty);

test('ONE PLANT: the migration names every shared plant and no southern-only one', () => {
  const twins = SHARED_PLANTS.map((t) => `'p2:${t}'`).join(', ');
  const lists = sql(ONE_PLANT).match(/IN \('p2:[^)]*\)/g);
  assert.ok(lists.length >= 20);
  for (const list of lists) assert.equal(list, `IN (${twins})`);
});

test('ONE PLANT: a southern holding is added to its northern twin, by origin, at most the cap', () => {
  const db = seeded((d) => {
    store(d, 'p1:16', 40);
    store(d, 'p2:16', 25);
    store(d, 'p2:16', 7, 'bought');
    store(d, 'p1:9', 4990);
    store(d, 'p2:9', 30);
    store(d, 'p2:21', 12); // a southern-only plant keeps its row
  });
  const left = rows(db, 'SELECT material, origin, qty FROM prof_stores ORDER BY material, origin');
  assert.deepEqual(left, [
    { material: 'p1:16', origin: 'bought', qty: 7 },
    { material: 'p1:16', origin: 'own', qty: 65 },
    { material: 'p1:9', origin: 'own', qty: 5000 },
    { material: 'p2:21', origin: 'own', qty: 12 },
  ]);
});

test('ONE PLANT: the bag, a guild store and a day of prices fold the same way', () => {
  const db = seeded((d) => {
    const bag = d.prepare(
      "INSERT INTO prof_carried (player, char_id, material, origin, qty) VALUES ('pa', 'c1', ?, 'own', ?)",
    );
    bag.run('p2:12', 3);
    const guild = d.prepare(
      "INSERT INTO guild_prof_stores (guild_id, material, dep_player, dep_char, qty, moved_by, moved_at) VALUES ('g1', ?, '', '', ?, ?, ?)",
    );
    guild.run('p1:13', 49990, 'old', 10);
    guild.run('p2:13', 100, 'new', 20);
    const price = d.prepare('INSERT INTO market_prices (day, material, price, units) VALUES (5, ?, ?, ?)');
    price.run('p1:8', 3, 10);
    price.run('p2:8', 3, 4);
    price.run('p2:8', 9, 1);
  });
  assert.deepEqual(rows(db, 'SELECT material, qty FROM prof_carried'), [{ material: 'p1:12', qty: 3 }]);
  assert.deepEqual(rows(db, 'SELECT material, qty, moved_by, moved_at FROM guild_prof_stores'), [
    { material: 'p1:13', qty: 50000, moved_by: 'new', moved_at: 20 },
  ]);
  assert.deepEqual(rows(db, 'SELECT material, price, units FROM market_prices ORDER BY price'), [
    { material: 'p1:8', price: 3, units: 14 },
    { material: 'p1:8', price: 9, units: 1 },
  ]);
});

test('ONE PLANT: an open listing, a writ, a commission and a made dish name the northern plant or recipe', () => {
  const db = seeded((d) => {
    d.prepare(
      `INSERT INTO market_listings (id, seller, char_id, region, kind, material, units, own, price, fee, at, expires_at, rid, n)
       VALUES ('l1', 'pa', 'c1', 17, 'material', 'p2:15', 6, 6, 4, 1, 1, 99, 'r1', 'n')`,
    ).run();
    d.prepare(
      `INSERT INTO writs (id, kind, day, region, slot, material, tier, qty, pay, renown, expires_at)
       VALUES ('w1', 'court', 1, 17, 0, 'p2:10', 0, 5, 5, 0, 99)`,
    ).run();
    const ask = d.prepare(
      `INSERT INTO commissions (id, poster, poster_char, region, recipe, pay, at, expires_at, rid, n)
       VALUES (?, 'pa', 'c1', 17, ?, 10, 1, 99, ?, 'n')`,
    );
    ask.run('k1', 'stew:south', 'r1');
    ask.run('k2', 'arrows:south', 'r2');
    ask.run('k3', 'stew:hearth', 'r3');
    const made = d.prepare(
      `INSERT INTO products (provenance, owner, char_id, recipe, template, material, quality, seed, record, made_at)
       VALUES (?, 'pa', 'c1', ?, 685, 0, -1, 1, 'rec', 1)`,
    );
    made.run('00000000000000a1', 'stew:south');
    made.run('00000000000000a2', 'longsword:iron');
  });
  assert.deepEqual(rows(db, 'SELECT material FROM market_listings'), [{ material: 'p1:15' }]);
  assert.deepEqual(rows(db, 'SELECT material FROM writs'), [{ material: 'p1:10' }]);
  assert.deepEqual(rows(db, 'SELECT recipe FROM commissions ORDER BY id'), [
    { recipe: 'stew:north' },
    { recipe: 'arrows:north' },
    { recipe: 'stew:hearth' },
  ]);
  assert.deepEqual(rows(db, 'SELECT recipe, record FROM products ORDER BY provenance'), [
    { recipe: 'stew:north', record: 'rec' },
    { recipe: 'longsword:iron', record: 'rec' },
  ]);
});

test("ONE PLANT: a mix's keys and spends name the northern plant, and a southern-only key stays", () => {
  const db = seeded((d) => {
    d.prepare(
      `INSERT INTO prof_mixes (player, rid, char_id, keys, record, tries, made, failed, spent, worth, xp, found, at, n)
       VALUES ('pa', 'r1', 'c1', ?, '{}', 1, 1, 0, ?, 1, 1, 0, 1, 'n')`,
    ).run('["p2:16","p2:21","p2:17"]', '{"p2:16":1,"p2:21":1,"p2:17":1}');
  });
  assert.deepEqual(rows(db, 'SELECT keys, spent FROM prof_mixes'), [
    { keys: '["p1:16","p2:21","p1:17"]', spent: '{"p1:16":1,"p2:21":1,"p1:17":1}' },
  ]);
});
