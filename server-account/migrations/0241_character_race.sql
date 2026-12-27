-- A character's race, as its first save gave it (server-account/src/realm.js birthRaceStep). A race never changes after
-- creation, so the row keeps it for the service to read without opening the save: the anvil gives an Orc its smithing
-- margin by it (server-account/src/professions.js crafterRace). NULL for a character made before the row kept one;
-- none of those is an Orc, the race that reads it.
ALTER TABLE realm_characters ADD COLUMN race TEXT;
