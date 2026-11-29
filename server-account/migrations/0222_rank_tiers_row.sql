-- The ranks on the account's row (server-account/src/ranks.js, src/net/rankLaw.js rankTiersOf).
--
-- players.rank_tiers   the tiers the account holds, each track's first letter and its tier ('a2 m1'), kept with
--                      rank_tiers by findTiers. The titles and glyphs a tier grants are read off it (titles.js), so
--                      the token's mint reads the row it already reads. Filled here from the tiers already found.

ALTER TABLE players ADD COLUMN rank_tiers TEXT NOT NULL DEFAULT '';
UPDATE players SET rank_tiers = (
  SELECT group_concat(word, ' ') FROM (
    SELECT substr(t.track, 1, 1) || t.tier AS word FROM rank_tiers t WHERE t.player_id = players.id ORDER BY t.track
  )
) WHERE id IN (SELECT player_id FROM rank_tiers);
