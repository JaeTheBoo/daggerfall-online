-- A tree or a patch that grew back after its harvest, by a gathering tool's Regrowth: 1 on the harvest it grew back from.
-- Its second harvest is a row of its own, and is never marked.
ALTER TABLE node_harvests ADD COLUMN regrown INTEGER NOT NULL DEFAULT 0;
-- The day's read of one character's harvests asks for the mark too, so its index holds it: without it, every row would be
-- read from the table as well.
DROP INDEX IF EXISTS idx_node_harvests_char_day;
CREATE INDEX idx_node_harvests_char_day ON node_harvests (player, char_id, day, node, kind, regrown);
