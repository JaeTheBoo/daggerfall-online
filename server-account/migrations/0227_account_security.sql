-- Account security on the website.
--
-- site_state: one row a named fact the site's clock keeps between firings (where a pass over a table stopped).
CREATE TABLE IF NOT EXISTS site_state (
  name  TEXT PRIMARY KEY,
  value TEXT NOT NULL,
  at    INTEGER NOT NULL
);

-- auth_proofs: a proof of work that was spent to make an account, kept until its challenge would have lapsed, so
-- one proof makes one account.
CREATE TABLE IF NOT EXISTS auth_proofs (
  id         TEXT PRIMARY KEY,
  expires_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_auth_proofs_expires ON auth_proofs (expires_at);

-- auth_device_codes: a device asking to be signed in from the website. `code_hash` is the short code a person
-- types, `device_hash` the secret the device polls with; both are kept only as hashes. `player_id` is set by the
-- signed-in account that approves it, and the row is deleted when the device takes its session. `approved_by` is
-- the session that approved it: a code it approved opens nothing once that session is signed out.
CREATE TABLE IF NOT EXISTS auth_device_codes (
  code_hash   TEXT PRIMARY KEY,
  device_hash TEXT NOT NULL UNIQUE,
  label       TEXT,
  created_at  INTEGER NOT NULL,
  expires_at  INTEGER NOT NULL,
  player_id   TEXT,
  approved_by TEXT,
  approved_at INTEGER,
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_auth_device_codes_expires ON auth_device_codes (expires_at);

-- passkeys: a WebAuthn credential an account signs in with. `id` is the credential's own id (base64url), `public_key`
-- its key as a JWK, `alg` its COSE algorithm, `sign_count` the authenticator's last count.
CREATE TABLE IF NOT EXISTS passkeys (
  id         TEXT PRIMARY KEY,
  player_id  TEXT NOT NULL,
  public_key TEXT NOT NULL,
  alg        INTEGER NOT NULL,
  sign_count INTEGER NOT NULL DEFAULT 0,
  label      TEXT,
  created_at INTEGER NOT NULL,
  last_used  INTEGER,
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_passkeys_player ON passkeys (player_id);

-- passkey_challenges: a challenge handed out for one ceremony, kept only as its hash and spent by the answer that
-- carries it. `player_id` is set for a registration; a sign-in's is not known until it is answered.
CREATE TABLE IF NOT EXISTS passkey_challenges (
  id         TEXT PRIMARY KEY,
  kind       TEXT NOT NULL,
  player_id  TEXT,
  expires_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_passkey_challenges_expires ON passkey_challenges (expires_at);
