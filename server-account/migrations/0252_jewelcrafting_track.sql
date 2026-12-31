-- Jewelcrafting becomes a craft of its own, and every character starts it at 0 XP. Smithing keeps its XP and offers the
-- anvil's choices only. A choice of the jeweler's that Smithing held is taken off it, so its holder chooses again among
-- the anvil's, free, as a first choice is, and among the jeweler's at the same ranks of Jewelcrafting.

-- nothing carries over: no Jewelcrafting track stands before this, and any stray row would bring old XP back
DELETE FROM prof_tracks WHERE profession = 'jewelcrafting';

-- a change written for the jeweler's choice is dropped; the lock it set on the next paid change stays. Where the rank
-- falls back to one of the anvil's its holder had left, the next change there is free (bit 1 at 50, 2 at 100)
UPDATE prof_tracks SET free_respec = free_respec | (CASE respec_rank WHEN 50 THEN 1 WHEN 100 THEN 2 ELSE 0 END)
  WHERE profession = 'smithing'
    AND respec_to IN ('gemcutter', 'goldsmith', 'master-jeweller', 'lapidary')
    AND (CASE respec_rank WHEN 50 THEN spec50 WHEN 100 THEN spec100 END)
      IN ('weaponsmith', 'armoursmith', 'masterwright', 'quartermaster');
UPDATE prof_tracks SET respec_rank = NULL, respec_to = NULL
  WHERE profession = 'smithing'
    AND respec_to IN ('gemcutter', 'goldsmith', 'master-jeweller', 'lapidary');

-- the jeweler's choices come off Smithing, and their day's trial with them
UPDATE prof_tracks SET spec50 = NULL, spec50_at = NULL
  WHERE profession = 'smithing' AND spec50 IN ('gemcutter', 'goldsmith');
UPDATE prof_tracks SET spec100 = NULL, spec100_at = NULL
  WHERE profession = 'smithing' AND spec100 IN ('master-jeweller', 'lapidary');

-- A piece of jewelry made before this gave its experience to Smithing. `old_track` marks it, so the first craft of each
-- accessory is still to come on the new track (professions.js craftAtAnvil, madeStatement).
ALTER TABLE prof_crafts ADD COLUMN old_track INTEGER NOT NULL DEFAULT 0 CHECK (old_track IN (0, 1));
UPDATE prof_crafts SET old_track = 1
  WHERE substr(recipe, 1, instr(recipe, ':') - 1)
    IN ('ring', 'mark', 'bracelet', 'bracer', 'amulet', 'torc', 'clothamulet', 'wand');
