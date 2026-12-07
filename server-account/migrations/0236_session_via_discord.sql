-- How a game session was opened (server-account/src/sessionPowers.js). 1: a Discord sign-in opened it, or a device such
-- a session admitted. 0: a password, a recovery code or a guest's first session. Where Discord's roles give powers, an
-- account acts with its Discord admin and staff word only in a session that reads 1, so a password, a recovery code or
-- a session they opened holds no staff power. A session that stood before this column reads 0.
-- Read whose sessions carry staff powers: SELECT player_id FROM sessions WHERE via_discord = 1.
ALTER TABLE sessions ADD COLUMN via_discord INTEGER NOT NULL DEFAULT 0;
