-- A FALL'S SNAPSHOT (src/fallSnap.js): the coin and the letters of credit a character held when its home learned of its
-- fall in the open zone. A killer's seizure of that fall takes the last roll's tenth from the lesser of this and the
-- record. One a character and fall; a character's rows past a receipt's life go as its next one lands.
CREATE TABLE IF NOT EXISTS fall_snaps (
  char_id TEXT NOT NULL,               -- the realm character
  at INTEGER NOT NULL,                 -- the fall's time, s
  coin INTEGER NOT NULL,               -- its coin then
  paper INTEGER NOT NULL,              -- the worth of the letters the last roll may share, then
  epoch INTEGER NOT NULL,              -- the home's checkout that filed it
  filed_at INTEGER NOT NULL,           -- when the vault kept it, s
  PRIMARY KEY (char_id, at)
) WITHOUT ROWID;
