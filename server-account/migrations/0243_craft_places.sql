-- A CRAFT'S PLACE PAST JOURNEYMAN (src/craftSpecialize.js): a craft rises past rank 50 only once its player specializes
-- in it, and at most two crafts hold a place. One row a craft its player specialized in. A craft that already stands
-- past rank 50 holds its place by its XP, so no row is written for it here. A Profession Scroll's reset deletes the
-- craft's row, and the place is free again.
CREATE TABLE IF NOT EXISTS prof_places (
  player TEXT NOT NULL,                -- the account
  char_id TEXT NOT NULL,               -- the realm character
  profession TEXT NOT NULL,            -- the craft's track
  at INTEGER NOT NULL,                 -- when its player specialized in it, s
  PRIMARY KEY (player, char_id, profession)
) WITHOUT ROWID;
