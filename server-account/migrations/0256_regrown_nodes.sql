-- A tree or a patch that grew back after its harvest, by a gathering tool's Regrowth: 1 on the harvest it grew back from.
-- Its second harvest is a row of its own, and is never marked.
ALTER TABLE node_harvests ADD COLUMN regrown INTEGER NOT NULL DEFAULT 0;
