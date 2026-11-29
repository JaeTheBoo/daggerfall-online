-- The staff page's Characters list (server-account/src/staffCharacters.js /v1/staff/characters): the characters in play
-- now, the seat held most lately first, read off the seats alone; and every other character, the one saved most lately
-- first, read on an index instead of a sort of every character.
CREATE INDEX IF NOT EXISTS realm_characters_seated ON realm_characters (lease_at DESC, id DESC) WHERE lease IS NOT NULL;
CREATE INDEX IF NOT EXISTS realm_characters_saved ON realm_characters (updated_at DESC, id DESC);
