-- THE VAULT'S LEASE EPOCH (src/vault.js). Every join counts it up as it mints a new lease, so a character home that
-- checked a character out can tell a newer checkout from its own. A vault commit names the epoch it holds and lands
-- only while that epoch and its lease still stand.
ALTER TABLE realm_characters ADD COLUMN lease_epoch INTEGER NOT NULL DEFAULT 0;
