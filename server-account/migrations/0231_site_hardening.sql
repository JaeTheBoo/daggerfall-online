-- The website's doors, made safe to open.
--
-- retired_handles: the sign-in name of an account that was erased. No account takes it again: a name that a role, a
-- title, a letter or an invitation was addressed to never becomes a stranger's. The trigger is the authority, as the
-- unique index is for a name still held: a write that would give a retired name fails as one that would give a taken
-- name does, so every door that names an account refuses it in the word it already says.
CREATE TABLE IF NOT EXISTS retired_handles (
  handle_lc TEXT PRIMARY KEY,
  at        INTEGER NOT NULL
);
CREATE TRIGGER IF NOT EXISTS players_handle_retired BEFORE UPDATE OF handle_lc ON players
  WHEN NEW.handle_lc IS NOT NULL AND NEW.handle_lc IS NOT OLD.handle_lc
    AND EXISTS (SELECT 1 FROM retired_handles WHERE handle_lc = NEW.handle_lc)
BEGIN
  SELECT RAISE(ABORT, 'UNIQUE constraint failed: retired_handles.handle_lc');
END;

-- A Discord link opens its account, so the only links kept are the ones Discord's own sign-in made
-- (src/discordSite.js). A link or a link code made any other way opens nothing.
DELETE FROM discord_links;
DELETE FROM discord_link_codes;

-- What the erasure's last batch and a recovery ask of these tables, each found by its key and never by a walk.
CREATE INDEX IF NOT EXISTS idx_letters_from ON letters (from_id);
CREATE INDEX IF NOT EXISTS idx_blocks_blocked ON blocks (blocked);
CREATE INDEX IF NOT EXISTS idx_passkey_challenges_player ON passkey_challenges (player_id);
CREATE INDEX IF NOT EXISTS idx_auth_device_codes_player ON auth_device_codes (player_id);
CREATE INDEX IF NOT EXISTS idx_guild_invites_by ON guild_invites (by_name);
