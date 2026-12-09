-- The level gate's rates (src/systems/loot/lootLevelGate.js): how much of the Rare and Legendary chance a character of
-- each level gets, and the level the drought starts counting at. They are kept here so they never enter the repository.
-- An Admin sets them on the staff page's Settings tab (server-account/src/lootRates.js), and the game server reads them.
-- One row at most. With no row, no loot is gated. Each tier's factor is its floor up to its hold level, then rises in a
-- straight line to 1 at its full level; with a step, the line starts at the step on the level after the hold level.
-- The checks hold the same rules as lootRatesOf, so a row written by hand is one the game can read.
CREATE TABLE IF NOT EXISTS loot_rates (
  id                INTEGER PRIMARY KEY CHECK (id = 1),
  rare_floor        REAL    NOT NULL CHECK (rare_floor BETWEEN 0 AND 1),
  rare_hold_to      INTEGER NOT NULL CHECK (rare_hold_to BETWEEN 1 AND 1000),
  rare_step         REAL    CHECK (rare_step IS NULL OR rare_step BETWEEN rare_floor AND 1),
  rare_full_at      INTEGER NOT NULL CHECK (rare_full_at BETWEEN 1 AND 1000),
  legendary_floor   REAL    NOT NULL CHECK (legendary_floor BETWEEN 0 AND 1),
  legendary_hold_to INTEGER NOT NULL CHECK (legendary_hold_to BETWEEN 1 AND 1000),
  legendary_step    REAL    CHECK (legendary_step IS NULL OR legendary_step BETWEEN legendary_floor AND 1),
  legendary_full_at INTEGER NOT NULL CHECK (legendary_full_at BETWEEN 1 AND 1000),
  drought_from      INTEGER NOT NULL CHECK (drought_from BETWEEN 1 AND 1000),
  at                INTEGER NOT NULL,
  by                TEXT,
  CHECK (rare_full_at > rare_hold_to + (rare_step IS NOT NULL)),
  CHECK (legendary_full_at > legendary_hold_to + (legendary_step IS NOT NULL))
);
