-- Mining's four perks do new things, so every miner may change each choice they hold once for free (free_respec bit 1 at
-- rank 50, 2 at rank 100). A choice keeps its id, and stands as the perk that has it now (src/net/miningPerks.js).
UPDATE prof_tracks SET free_respec = free_respec
    | (CASE WHEN spec50 IS NOT NULL THEN 1 ELSE 0 END)
    | (CASE WHEN spec100 IS NOT NULL THEN 2 ELSE 0 END)
  WHERE profession = 'mining';
