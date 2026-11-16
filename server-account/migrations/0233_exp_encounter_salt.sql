-- An errand's encounter is drawn with a salt the game is never sent (src/pdaExpeditions.js). The game takes up the
-- errand's seed, so an outcome drawn from the seed alone could be read before a choice was made. Rows from before
-- keep 0, and are drawn as they were.
ALTER TABLE exp_errands ADD COLUMN enc_salt INTEGER NOT NULL DEFAULT 0;
