-- A station spends every origin, gold's too. A smelt's products made with a unit bought with gold stay gold's, as walled
-- as their goods, beside the own, bought and loose ones it already counted.
ALTER TABLE prof_smelts ADD COLUMN gold INTEGER NOT NULL DEFAULT 0 CHECK (gold >= 0);
