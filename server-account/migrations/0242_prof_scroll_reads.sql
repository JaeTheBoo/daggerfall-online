-- A PROFESSION SCROLL'S READ (src/profScroll.js): the scroll a realm character's home took for one read, spent by the
-- reset's own batch. One row a character and read: the account that asked it, the craft it took back to rank 50, and
-- whether the reset was made. A read the service refused stays written unmade, so its voucher pays for nothing later
-- and the home gives its scroll back once.
CREATE TABLE IF NOT EXISTS prof_scroll_reads (
  char_id TEXT NOT NULL,               -- the realm character
  w TEXT NOT NULL,                     -- the read the home signed the voucher for
  player TEXT NOT NULL,                -- the account that asked the read
  profession TEXT NOT NULL,            -- the craft it named
  made INTEGER NOT NULL DEFAULT 0 CHECK (made IN (0, 1)),
  at INTEGER NOT NULL,                 -- when it was written, s
  PRIMARY KEY (char_id, w)
) WITHOUT ROWID;
