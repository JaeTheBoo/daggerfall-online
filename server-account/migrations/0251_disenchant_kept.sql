-- A disenchant no longer waits for room in the Stores. `kept` is the Arcane Essence the Stores took: all of the piece's
-- `essence` where it fit under the Stores' 5,000, what fit where it did not, none when they were full. The rest was lost.
-- Every disenchant before this one was refused unless all of its Essence fit, so each kept all of it.
ALTER TABLE prof_disenchants ADD COLUMN kept INTEGER NOT NULL DEFAULT 0 CHECK (kept >= 0);
UPDATE prof_disenchants SET kept = essence;
