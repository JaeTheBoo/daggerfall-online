-- Homes in a retired town layout, sold back. Two town packs once laid out the Bay's towns again. They are gone, and a
-- home's building key from one of their towns names another building, or none, in the town as it stands. Each such
-- home is sold back for what it took in: what a record paid for the house, its placed pieces and the rent it holds.
-- Tenants get back their days left out of that sum, never more than it; the owner gets the rest, a guild hall's guild
-- its treasury (and a letter to its guildmaster for any part the treasury cannot hold). Shared chests' goods are
-- posted, a trader's stock ends for the market's own return, and every account that held a home is listed, so its
-- builds' boots give back what each character kept there. Then the homes go. A second run finds no home to sell.

CREATE TABLE IF NOT EXISTS home_pack_sold (
  player       TEXT NOT NULL,
  map_id       INTEGER NOT NULL,
  building_key INTEGER NOT NULL,
  at           INTEGER NOT NULL,
  PRIMARY KEY (player, map_id, building_key),
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);

INSERT OR IGNORE INTO home_pack_sold (player, map_id, building_key, at)
SELECT h.player, h.map_id, h.building_key, CAST(strftime('%s', 'now') AS INTEGER)
FROM homes h
WHERE h.guild_id IS NULL AND h.layout IS NOT NULL
  AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0);

INSERT OR IGNORE INTO home_pack_sold (player, map_id, building_key, at)
SELECT DISTINCT m.player, h.map_id, h.building_key, CAST(strftime('%s', 'now') AS INTEGER)
FROM homes h JOIN guild_members m ON m.guild_id = h.guild_id
WHERE h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0);

WITH sold AS (
  SELECT h.map_id, h.building_key,
    MAX(h.paid, 0) + MAX(h.rent_due, 0)
      + (SELECT COALESCE(SUM(MAX(d.paid, 0)), 0) FROM home_decor d WHERE d.map_id = h.map_id AND d.building_key = h.building_key) AS worth,
    (SELECT COALESCE(SUM(r.price * ((r.until - CAST(strftime('%s', 'now') AS INTEGER) + 86399) / 86400)), 0)
      FROM home_rooms r WHERE r.map_id = h.map_id AND r.building_key = h.building_key AND r.tenant IS NOT NULL
        AND r.price > 0 AND r.until > CAST(strftime('%s', 'now') AS INTEGER)) AS owed
  FROM homes h
  WHERE h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0)
)
INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), x.tenant, x.batch, 'The DFO Team', 'Your room was closed',
  'The home where you rented a room stood in a town layout the game no longer has. It was sold back, and your room closed. This letter pays back the days you did not use.',
  json_object('group', 'MiscItems', 'templateIndex', 275, 'name', 'Letter of Credit', 'value', x.value, 'stackCount', 1),
  CAST(strftime('%s', 'now') AS INTEGER)
FROM (
  SELECT r.tenant, 'packroom-' || r.map_id || '-' || r.building_key || '-' || r.room AS batch,
    CASE WHEN s.owed <= s.worth THEN r.price * ((r.until - CAST(strftime('%s', 'now') AS INTEGER) + 86399) / 86400)
      ELSE (r.price * ((r.until - CAST(strftime('%s', 'now') AS INTEGER) + 86399) / 86400) * s.worth) / s.owed END AS value
  FROM home_rooms r JOIN sold s ON s.map_id = r.map_id AND s.building_key = r.building_key
  WHERE r.tenant IS NOT NULL AND r.price > 0 AND r.until > CAST(strftime('%s', 'now') AS INTEGER)
) x
WHERE x.value > 0;

INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), s.player, 'packhome-' || s.map_id || '-' || s.building_key,
  'The DFO Team', 'Your home was sold back',
  CASE WHEN s.gold > 0
    THEN 'Your home stood in a town layout the game no longer has, so it was sold back. This letter pays what it took in. What you kept in it comes back the next time you play.'
    ELSE 'Your home stood in a town layout the game no longer has, so it is gone. What you kept in it comes back the next time you play.'
  END,
  CASE WHEN s.gold > 0
    THEN json_object('group', 'MiscItems', 'templateIndex', 275, 'name', 'Letter of Credit', 'value', s.gold, 'stackCount', 1)
  END,
  CAST(strftime('%s', 'now') AS INTEGER)
FROM (
  SELECT h.player, h.map_id, h.building_key,
    MAX(0, MAX(h.paid, 0) + MAX(h.rent_due, 0)
      + (SELECT COALESCE(SUM(MAX(d.paid, 0)), 0) FROM home_decor d WHERE d.map_id = h.map_id AND d.building_key = h.building_key)
      - (SELECT COALESCE(SUM(CAST(json_extract(p.item, '$.value') AS INTEGER)), 0) FROM server_post p
          WHERE p.batch LIKE 'packroom-' || h.map_id || '-' || h.building_key || '-%')) AS gold
  FROM homes h
  WHERE h.guild_id IS NULL AND h.layout IS NOT NULL
    AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0)
) s;

INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), x.to_id, 'packbin-' || x.rid, 'The DFO Team', x.subject, x.body, x.item,
  CAST(strftime('%s', 'now') AS INTEGER)
FROM (
  SELECT b.rowid AS rid,
    CASE WHEN h.guild_id IS NULL THEN h.player
      ELSE (SELECT m.player FROM guild_members m WHERE m.guild_id = h.guild_id ORDER BY m.rank, m.joined_at, m.rowid LIMIT 1) END AS to_id,
    CASE WHEN h.guild_id IS NULL THEN 'Goods from your home' ELSE 'Goods from your guild hall' END AS subject,
    CASE WHEN h.guild_id IS NULL
      THEN 'This was in a shared chest of your home. The home stood in a town layout the game no longer has, and it was sold back.'
      ELSE 'This was in a shared chest of your guild''s hall. The hall stood in a town layout the game no longer has, and it was sold back.'
    END AS body,
    CASE WHEN json_type(b.item, '$.name') = 'text' AND length(json_extract(b.item, '$.name')) BETWEEN 1 AND 80 THEN b.item
      ELSE json_set(b.item, '$.name', 'Goods') END AS item
  FROM decor_bin b JOIN homes h ON h.map_id = b.map_id AND h.building_key = b.building_key
  WHERE h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0)
    AND json_valid(b.item) AND json_type(b.item) = 'object'
) x
WHERE x.to_id IS NOT NULL;

UPDATE market_listings SET state = 'expired', closed_at = CAST(strftime('%s', 'now') AS INTEGER),
  expires_at = MIN(expires_at, CAST(strftime('%s', 'now') AS INTEGER))
WHERE state = 'open' AND vendor_id IS NOT NULL AND EXISTS (
  SELECT 1 FROM home_decor d JOIN homes h ON h.map_id = d.map_id AND h.building_key = d.building_key
  WHERE d.map_id = market_listings.vendor_map AND d.id = market_listings.vendor_id
    AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));

CREATE TABLE IF NOT EXISTS pack_hall_back (guild_id TEXT PRIMARY KEY, gold INTEGER NOT NULL);
INSERT OR REPLACE INTO pack_hall_back (guild_id, gold)
SELECT h.guild_id,
  MAX(0, MAX(h.paid, 0) + MAX(h.rent_due, 0)
    + (SELECT COALESCE(SUM(MAX(d.paid, 0)), 0) FROM home_decor d WHERE d.map_id = h.map_id AND d.building_key = h.building_key)
    - (SELECT COALESCE(SUM(CAST(json_extract(p.item, '$.value') AS INTEGER)), 0) FROM server_post p
        WHERE p.batch LIKE 'packroom-' || h.map_id || '-' || h.building_key || '-%'))
FROM homes h
WHERE h.guild_id IS NOT NULL AND h.layout IS NOT NULL
  AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0);

INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), x.to_id, 'packhall-' || x.guild_id, 'The DFO Team', 'Your guild hall was sold back',
  'Your guild''s hall stood in a town layout the game no longer has, so it was sold back. The treasury was full, so this letter pays the rest.',
  json_object('group', 'MiscItems', 'templateIndex', 275, 'name', 'Letter of Credit', 'value', x.rest, 'stackCount', 1),
  CAST(strftime('%s', 'now') AS INTEGER)
FROM (
  SELECT g.id AS guild_id, b.gold - MAX(0, 1000000000 - g.treasury) AS rest,
    (SELECT m.player FROM guild_members m WHERE m.guild_id = g.id ORDER BY m.rank, m.joined_at, m.rowid LIMIT 1) AS to_id
  FROM guilds g JOIN pack_hall_back b ON b.guild_id = g.id
) x
WHERE x.rest > 0 AND x.to_id IS NOT NULL;

UPDATE guilds SET
  treasury = MIN(1000000000, treasury + (SELECT b.gold FROM pack_hall_back b WHERE b.guild_id = guilds.id)),
  realm_gold = realm_gold + MIN(1000000000, treasury + (SELECT b.gold FROM pack_hall_back b WHERE b.guild_id = guilds.id)) - treasury,
  moved_by = 'The DFO Team', moved_at = CAST(strftime('%s', 'now') AS INTEGER), moved_kind = 'hall-sale'
WHERE treasury < 1000000000 AND EXISTS (SELECT 1 FROM pack_hall_back b WHERE b.guild_id = guilds.id AND b.gold > 0);
DROP TABLE pack_hall_back;

DELETE FROM decor_bin WHERE EXISTS (SELECT 1 FROM homes h WHERE h.map_id = decor_bin.map_id AND h.building_key = decor_bin.building_key
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));
DELETE FROM decor_access WHERE EXISTS (SELECT 1 FROM homes h WHERE h.map_id = decor_access.map_id AND h.building_key = decor_access.building_key
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));
DELETE FROM home_offers WHERE state = 'open' AND EXISTS (SELECT 1 FROM homes h WHERE h.map_id = home_offers.map_id
  AND h.building_key = home_offers.building_key
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));
DELETE FROM homes WHERE layout IS NOT NULL AND (instr(layout, 'beautiful-villages@') > 0 OR instr(layout, 'beautiful-cities@') > 0);
