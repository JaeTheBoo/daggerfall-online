-- CLAUDE'S WATCHLIST ADDS (src/claudeStaff.js syncWatch). Each row is one player Claude put on one staff member's own
-- watchlist (staff_watch). Claude removes only the rows it added, once the player drops out of its top list; a player a
-- member added themselves is never recorded here, so it is never removed.
CREATE TABLE IF NOT EXISTS claude_watch (
  staff  TEXT NOT NULL,
  target TEXT NOT NULL,
  at     INTEGER NOT NULL,
  PRIMARY KEY (staff, target),
  FOREIGN KEY (staff) REFERENCES players(id) ON DELETE CASCADE,
  FOREIGN KEY (target) REFERENCES players(id) ON DELETE CASCADE
);
