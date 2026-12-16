-- The gathering's regional tables as staff save them (server-account/src/gatherTables.js, src/net/regionalVersions.js).
-- Each row is one version, numbered from 1, its tables as JSON. A roll whose half hour starts at or after `from_s`
-- draws by the newest version in force then; with none in force, the code's own tables stand
-- (src/net/regionalNodes.js). The rows are the change log too: who saved each version, when, and why.
-- Read the version in force now: SELECT version, from_s, saved_by FROM gather_tables WHERE from_s <= unixepoch() ORDER BY version DESC LIMIT 1.
CREATE TABLE IF NOT EXISTS gather_tables (
  version  INTEGER PRIMARY KEY CHECK (version >= 1),
  tables   TEXT NOT NULL,
  from_s   INTEGER NOT NULL,
  saved_at INTEGER NOT NULL,
  saved_by TEXT NOT NULL,
  note     TEXT NOT NULL DEFAULT ''
);
