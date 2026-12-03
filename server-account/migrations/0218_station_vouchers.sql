-- A STATION'S VOUCHER (src/stationVouchers.js): the fee a realm character's home took for one crafting work, claimed by
-- the work's own batch. One row a character and work: the ask that claimed it, and whether its work was made. A voucher
-- whose work was not made stays claimed, so it pays for nothing later; the home gives its fee back once.
CREATE TABLE IF NOT EXISTS station_vouchers (
  char_id TEXT NOT NULL,               -- the realm character
  w TEXT NOT NULL,                     -- the work the home signed the fee for
  player TEXT NOT NULL,                -- the account that asked the work
  f TEXT NOT NULL,                     -- the station
  g INTEGER NOT NULL,                  -- the fee, gold
  rid TEXT NOT NULL,                   -- the work's request
  n TEXT NOT NULL,                     -- that request's nonce
  made INTEGER NOT NULL DEFAULT 0 CHECK (made IN (0, 1)),
  at INTEGER NOT NULL,                 -- when it was claimed, s
  PRIMARY KEY (char_id, w)
) WITHOUT ROWID;
