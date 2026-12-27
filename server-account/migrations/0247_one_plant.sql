-- ONE PLANT (bible/06-Systems/Professions-Arc.md): DFU keeps nine plants in both of its plant groups, a northern and a
-- southern variant of one template. Daggerfall Online makes each one ingredient, kept in the northern group's row (p1:16
-- for Red Berries). This folds every southern twin row (p2:8 to p2:17) into the northern one. A holding is added to its
-- twin, at most the row's cap. An open listing, order, writ or commission is renamed, as is every record that names
-- one, so nothing a character holds or is owed is lost. The southern-only plants keep their rows.
--
--   npx wrangler d1 migrations apply daggerfall-accounts --remote

-- What a character, a guild or a town holds: added to the northern row
INSERT INTO prof_stores (player, char_id, material, origin, qty)
  SELECT player, char_id, 'p1:' || substr(material, 4), origin, qty FROM prof_stores WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = MIN(5000, prof_stores.qty + excluded.qty);
DELETE FROM prof_stores WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO prof_carried (player, char_id, material, origin, qty)
  SELECT player, char_id, 'p1:' || substr(material, 4), origin, qty FROM prof_carried WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = MIN(5000, prof_carried.qty + excluded.qty);
DELETE FROM prof_carried WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO guild_prof_stores (guild_id, material, dep_player, dep_char, qty, moved_by, moved_at)
  SELECT guild_id, 'p1:' || substr(material, 4), dep_player, dep_char, qty, moved_by, moved_at FROM guild_prof_stores WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (guild_id, material, dep_player, dep_char) DO UPDATE SET
    qty = MIN(50000, guild_prof_stores.qty + excluded.qty),
    moved_by = CASE WHEN excluded.moved_at > guild_prof_stores.moved_at THEN excluded.moved_by ELSE guild_prof_stores.moved_by END,
    moved_at = MAX(guild_prof_stores.moved_at, excluded.moved_at);
DELETE FROM guild_prof_stores WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO prof_unbruised (player, char_id, material, qty)
  SELECT player, char_id, 'p1:' || substr(material, 4), qty FROM prof_unbruised WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (player, char_id, material) DO UPDATE SET qty = prof_unbruised.qty + excluded.qty;
DELETE FROM prof_unbruised WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO town_seat_stockpile (key, material, qty)
  SELECT key, 'p1:' || substr(material, 4), qty FROM town_seat_stockpile WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (key, material) DO UPDATE SET qty = town_seat_stockpile.qty + excluded.qty;
DELETE FROM town_seat_stockpile WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO town_seat_fort_held (key, work, material, qty)
  SELECT key, work, 'p1:' || substr(material, 4), qty FROM town_seat_fort_held WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (key, work, material) DO UPDATE SET qty = town_seat_fort_held.qty + excluded.qty;
DELETE FROM town_seat_fort_held WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO town_seat_camps (week, key, guild_id, material, qty)
  SELECT week, key, guild_id, 'p1:' || substr(material, 4), qty FROM town_seat_camps WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (week, key, guild_id, material) DO UPDATE SET qty = town_seat_camps.qty + excluded.qty;
DELETE FROM town_seat_camps WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

-- A day's prices: the units at each price added together
INSERT INTO market_prices (day, material, price, units)
  SELECT day, 'p1:' || substr(material, 4), price, units FROM market_prices WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (day, material, price) DO UPDATE SET units = market_prices.units + excluded.units;
DELETE FROM market_prices WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

INSERT INTO market_gold_prices (day, material, price, units)
  SELECT day, 'p1:' || substr(material, 4), price, units FROM market_gold_prices WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17')
  ON CONFLICT (day, material, price) DO UPDATE SET units = market_gold_prices.units + excluded.units;
DELETE FROM market_gold_prices WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

-- What is open or was recorded: renamed in place
UPDATE node_harvests SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE prof_withdrawals SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE prof_deposits SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE prof_stock SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE writs SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE market_listings SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE market_sales SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE market_orders SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE market_fills SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE guild_writs SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE guild_writ_fills SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE guild_store_ledger SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE guild_store_moves SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE town_seat_levies SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');
UPDATE town_seat_gifts SET material = 'p1:' || substr(material, 4) WHERE material IN ('p2:8', 'p2:9', 'p2:10', 'p2:11', 'p2:12', 'p2:13', 'p2:15', 'p2:16', 'p2:17');

-- A commission or a made piece of a southern recipe: the northern one, which is now the only one, so a dish made
-- either way fills a commission and turns up in a search. Its signed record keeps the old id, which still reads.
UPDATE commissions SET recipe = substr(recipe, 1, length(recipe) - 5) || 'north'
  WHERE recipe IN ('arrows:south', 'stew:south', 'supper:south', 'tart:south');
UPDATE products SET recipe = substr(recipe, 1, length(recipe) - 5) || 'north'
  WHERE recipe IN ('arrows:south', 'stew:south', 'supper:south', 'tart:south');

-- A brew's and a mix's keys and what they spent
UPDATE prof_brews SET keys = REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(keys, '"p2:8"', '"p1:8"'), '"p2:9"', '"p1:9"'), '"p2:10"', '"p1:10"'), '"p2:11"', '"p1:11"'), '"p2:12"', '"p1:12"'), '"p2:13"', '"p1:13"'), '"p2:15"', '"p1:15"'), '"p2:16"', '"p1:16"'), '"p2:17"', '"p1:17"') WHERE keys LIKE '%"p2:%';
UPDATE prof_mixes SET keys = REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(keys, '"p2:8"', '"p1:8"'), '"p2:9"', '"p1:9"'), '"p2:10"', '"p1:10"'), '"p2:11"', '"p1:11"'), '"p2:12"', '"p1:12"'), '"p2:13"', '"p1:13"'), '"p2:15"', '"p1:15"'), '"p2:16"', '"p1:16"'), '"p2:17"', '"p1:17"') WHERE keys LIKE '%"p2:%';
UPDATE prof_mixes SET spent = REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE(spent, '"p2:8"', '"p1:8"'), '"p2:9"', '"p1:9"'), '"p2:10"', '"p1:10"'), '"p2:11"', '"p1:11"'), '"p2:12"', '"p1:12"'), '"p2:13"', '"p1:13"'), '"p2:15"', '"p1:15"'), '"p2:16"', '"p1:16"'), '"p2:17"', '"p1:17"') WHERE spent LIKE '%"p2:%';
