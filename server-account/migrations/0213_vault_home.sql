-- A HOME'S LEASE (src/vault.js). A checkout marks the lease it mints as a character home's. A plain checkpoint under that
-- lease is refused, so only the home commits, by the vault. A tab's join mints a lease without the mark.
ALTER TABLE realm_characters ADD COLUMN lease_home INTEGER NOT NULL DEFAULT 0;
