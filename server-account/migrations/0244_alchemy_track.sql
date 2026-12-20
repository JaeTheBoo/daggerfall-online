-- Alchemy becomes a craft of its own, and every character starts it at 0 XP. Provisioning keeps its XP and offers
-- Cooking's choices only. A choice of Alchemy's that Provisioning held is taken off it, so its holder chooses again
-- among Cooking's, free, as a first choice is. A Transmuter keeps transmuting: the choice moves to a new Alchemy track,
-- which may change it free once on reaching rank 100 (free_respec bit 2).

-- nothing carries over: no Alchemy track stands before this, and any stray row would bring old XP back
DELETE FROM prof_tracks WHERE profession = 'alchemy';

-- the Transmuters, read while Provisioning still says who they are: the choice that stands at 100 is a change written
-- for that rank where there is one, else the rank's own (professionLaw.js specsAt)
INSERT INTO prof_tracks (player, char_id, profession, xp, spec100, free_respec, updated_at)
  SELECT player, char_id, 'alchemy', 0, 'transmuter', 2, CAST(strftime('%s', 'now') AS INTEGER)
  FROM prof_tracks
  WHERE profession = 'provisioning'
    AND (CASE WHEN respec_to IS NOT NULL AND respec_rank = 100 THEN respec_to ELSE spec100 END) = 'transmuter';

-- a change written for Alchemy's choice is dropped; the lock it set on the next paid change stays. Where the rank falls
-- back to a Cooking choice its holder had left, the next change there is free (bit 1 at 50, 2 at 100)
UPDATE prof_tracks SET free_respec = free_respec | (CASE respec_rank WHEN 50 THEN 1 WHEN 100 THEN 2 ELSE 0 END)
  WHERE profession = 'provisioning'
    AND respec_to IN ('brewer', 'distiller', 'master-alchemist', 'transmuter')
    AND (CASE respec_rank WHEN 50 THEN spec50 WHEN 100 THEN spec100 END) IN ('cook', 'field-cook', 'chef', 'provisioner');
UPDATE prof_tracks SET respec_rank = NULL, respec_to = NULL
  WHERE profession = 'provisioning'
    AND respec_to IN ('brewer', 'distiller', 'master-alchemist', 'transmuter');

-- Alchemy's choices come off Provisioning, and their day's trial with them
UPDATE prof_tracks SET spec50 = NULL, spec50_at = NULL
  WHERE profession = 'provisioning' AND spec50 IN ('brewer', 'distiller');
UPDATE prof_tracks SET spec100 = NULL, spec100_at = NULL
  WHERE profession = 'provisioning' AND spec100 IN ('master-alchemist', 'transmuter');
