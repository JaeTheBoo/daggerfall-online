-- ALCHEMY DISCOVERIES CAPPED: a discovery, the first potion of an effect, is worth half a rank and at most 100 XP
-- (src/net/alchemyRanks.js). Each mix is replayed in the order it was made, its XP before it read on the curve that
-- ranked it (each step from one rank to the next), and what its discoveries gave past 100 XP each is taken back. It
-- runs before 0249 moves Alchemy XP onto the new curve, so it reads the XP as it was earned.
WITH curve(rank_xp, next_xp) AS (VALUES
  (0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7), (7, 8),
  (8, 9), (9, 10), (10, 11), (11, 12), (12, 13), (13, 15), (15, 17), (17, 20),
  (20, 22), (22, 25), (25, 28), (28, 32), (32, 35), (35, 40), (40, 44), (44, 49),
  (49, 55), (55, 61), (61, 68), (68, 76), (76, 84), (84, 93), (93, 104), (104, 115),
  (115, 127), (127, 141), (141, 156), (156, 173), (173, 191), (191, 212), (212, 234), (234, 259),
  (259, 287), (287, 317), (317, 350), (350, 387), (387, 428), (428, 473), (473, 522), (522, 577),
  (577, 638), (638, 705), (705, 778), (778, 860), (860, 950), (950, 1049), (1049, 1158), (1158, 1279),
  (1279, 1413), (1413, 1560), (1560, 1723), (1723, 1902), (1902, 2101), (2101, 2320), (2320, 2562), (2562, 2829),
  (2829, 3123), (3123, 3449), (3449, 3808), (3808, 4204), (4204, 4642), (4642, 5126), (5126, 5660), (5660, 6249),
  (6249, 6900), (6900, 7618), (7618, 8411), (8411, 9287), (9287, 10254), (10254, 11321), (11321, 12500), (12500, 13801),
  (13801, 15237), (15237, 16824), (16824, 18575), (18575, 20508), (20508, 22643), (22643, 25000), (25000, 27602), (27602, 30476),
  (30476, 33648), (33648, 37150), (37150, 41017), (41017, 45287), (45287, 50000), (50000, 55205), (55205, 60951), (60951, 67295),
  (67295, 74300), (74300, 82034), (82034, 90572), (90572, 100000)
),
ordered AS (
  SELECT player, char_id, xp, found,
    COALESCE(SUM(xp) OVER (PARTITION BY player, char_id ORDER BY at, rowid ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0) AS before
  FROM prof_mixes
),
taken AS (
  SELECT o.player, o.char_id, SUM(MAX(0, MIN(o.xp, o.found * ((c.next_xp - c.rank_xp + 1) / 2)) - o.found * 100)) AS back
  FROM ordered o JOIN curve c ON o.before >= c.rank_xp AND o.before < c.next_xp
  WHERE o.found > 0
  GROUP BY o.player, o.char_id
)
UPDATE prof_tracks
SET xp = MAX(0, xp - (SELECT back FROM taken t WHERE t.player = prof_tracks.player AND t.char_id = prof_tracks.char_id))
WHERE profession = 'alchemy'
  AND EXISTS (SELECT 1 FROM taken t WHERE t.player = prof_tracks.player AND t.char_id = prof_tracks.char_id AND t.back > 0);
