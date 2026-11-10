-- Homes in a retired town layout, sold back. Two town packs once laid out the Bay's towns again. They are gone, and a
-- home's building key from one of their towns names another building, or none, in the town as it stands. Every such
-- home is sold back for all it cost: its owner is posted a Letter of Credit for the house (what a record paid), its
-- placed pieces and the rent it held, less what goes back to its tenants; a tenant one for the days left; and each
-- shared chest's goods come one piece a letter. A hired trader's stock ends, and the market's own return brings it
-- back. A guild hall pays its guild's treasury. Then the homes go, their pieces, rooms and votes with them.
-- What a character kept in its own save there (its own things, its private chests) comes back at its next boot.
-- Each write is keyed or reads rows the last statements remove, so a second run adds nothing.

INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), r.tenant, 'packroom-' || r.map_id || '-' || r.building_key || '-' || r.room,
  'The DFO Team', 'Your room was closed',
  'The home where you rented a room stood in a town layout the game no longer has. It was sold back, and your room closed. The rent for the days you did not use is in this Letter of Credit.',
  json_object('group', 'MiscItems', 'templateIndex', 275, 'name', 'Letter of Credit',
    'value', r.price * ((r.until - CAST(strftime('%s', 'now') AS INTEGER) + 86399) / 86400), 'stackCount', 1),
  CAST(strftime('%s', 'now') AS INTEGER)
FROM home_rooms r JOIN homes h ON h.map_id = r.map_id AND h.building_key = r.building_key
WHERE h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0)
  AND r.tenant IS NOT NULL AND r.price > 0 AND r.until > CAST(strftime('%s', 'now') AS INTEGER);

INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), s.player, 'packhome-' || s.map_id || '-' || s.building_key,
  'The DFO Team', 'Your home was sold back',
  CASE WHEN s.gold > 0
    THEN 'Your home stood in a town layout the game no longer has, so it was sold back for all it cost: the house, the pieces you placed and the rent it held. The gold is in this Letter of Credit. What stood in the house comes back to your pack the next time you play.'
    ELSE 'Your home stood in a town layout the game no longer has, so it is gone. What stood in the house comes back to your pack the next time you play.'
  END,
  CASE WHEN s.gold > 0
    THEN json_object('group', 'MiscItems', 'templateIndex', 275, 'name', 'Letter of Credit', 'value', s.gold, 'stackCount', 1)
  END,
  CAST(strftime('%s', 'now') AS INTEGER)
FROM (
  SELECT h.player, h.map_id, h.building_key,
    MAX(h.paid, 0)
    + (SELECT COALESCE(SUM(MAX(d.paid, 0)), 0) FROM home_decor d WHERE d.map_id = h.map_id AND d.building_key = h.building_key)
    + MAX(0, h.rent_due - (SELECT COALESCE(SUM(r.price * ((r.until - CAST(strftime('%s', 'now') AS INTEGER) + 86399) / 86400)), 0)
        FROM home_rooms r WHERE r.map_id = h.map_id AND r.building_key = h.building_key AND r.tenant IS NOT NULL
          AND r.price > 0 AND r.until > CAST(strftime('%s', 'now') AS INTEGER))) AS gold
  FROM homes h
  WHERE h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0)
    AND h.guild_id IS NULL
) s;

INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at)
SELECT lower(hex(randomblob(12))), h.player, 'packbin-' || b.rowid,
  'The DFO Team', 'Goods from a home',
  'This was in a shared chest of a home that stood in a town layout the game no longer has. The home was sold back.',
  b.item, CAST(strftime('%s', 'now') AS INTEGER)
FROM decor_bin b JOIN homes h ON h.map_id = b.map_id AND h.building_key = b.building_key
WHERE h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0)
  AND json_valid(b.item);

UPDATE market_listings SET state = 'expired', closed_at = CAST(strftime('%s', 'now') AS INTEGER),
  expires_at = MIN(expires_at, CAST(strftime('%s', 'now') AS INTEGER))
WHERE state = 'open' AND vendor_id IS NOT NULL AND EXISTS (
  SELECT 1 FROM home_decor d JOIN homes h ON h.map_id = d.map_id AND h.building_key = d.building_key
  WHERE d.map_id = market_listings.vendor_map AND d.id = market_listings.vendor_id
    AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));

UPDATE guilds SET
  treasury = MIN(1000000000, treasury + (SELECT MAX(h.paid, 0)
    + (SELECT COALESCE(SUM(MAX(d.paid, 0)), 0) FROM home_decor d WHERE d.map_id = h.map_id AND d.building_key = h.building_key)
    FROM homes h WHERE h.guild_id = guilds.id)),
  realm_gold = realm_gold + MIN(1000000000 - treasury, (SELECT MAX(h.paid, 0)
    + (SELECT COALESCE(SUM(MAX(d.paid, 0)), 0) FROM home_decor d WHERE d.map_id = h.map_id AND d.building_key = h.building_key)
    FROM homes h WHERE h.guild_id = guilds.id)),
  moved_by = 'The DFO Team', moved_at = CAST(strftime('%s', 'now') AS INTEGER), moved_kind = 'hall-sale'
WHERE EXISTS (SELECT 1 FROM homes h WHERE h.guild_id = guilds.id
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));

DELETE FROM decor_bin WHERE EXISTS (SELECT 1 FROM homes h WHERE h.map_id = decor_bin.map_id AND h.building_key = decor_bin.building_key
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));
DELETE FROM decor_access WHERE EXISTS (SELECT 1 FROM homes h WHERE h.map_id = decor_access.map_id AND h.building_key = decor_access.building_key
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));
DELETE FROM home_offers WHERE state = 'open' AND EXISTS (SELECT 1 FROM homes h WHERE h.map_id = home_offers.map_id
  AND h.building_key = home_offers.building_key
  AND h.layout IS NOT NULL AND (instr(h.layout, 'beautiful-villages@') > 0 OR instr(h.layout, 'beautiful-cities@') > 0));
DELETE FROM homes WHERE layout IS NOT NULL AND (instr(layout, 'beautiful-villages@') > 0 OR instr(layout, 'beautiful-cities@') > 0);
