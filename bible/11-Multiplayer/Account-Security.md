# Account security

What the account service does to keep an account its owner's: a secret over password hashes, a proof of work for
new accounts, a check against breached passwords, passkeys, signing a device in by a code, and signing one device
out. Each is behind a switch in `server-account/wrangler.toml`, and each is off until the owner turns it on. DFU has
no accounts.

## How it works

**The secret over password hashes** (`server-account/src/passwordPepper.js`). A stored hash is sealed with HMAC under
a secret that lives only in the Worker's configuration (`PASSWORD_PEPPER`, named `<kid>:<secret>`). A copy of the
database alone then holds nothing a password can be guessed against. A row is sealed at its owner's next sign-in.
`PASSWORD_PEPPER_OLD` keeps the last secret readable while rows move to a new one. With `PASSWORD_PEPPER_SEAL` on, the
site's firing seals the rows nobody has signed in to, a page a firing (`sealStep`), and stops at the table's end.
A secret that is set and cannot be read is logged as an error once, and seals nothing. While the service holds no
current secret, a sealed row is never written again, so it cannot lose its seal.

**The proof of work** (`src/net/admitProof.js`, `server-account/src/proofDoor.js`). With `ADMIT_PROOF` on, a request
that makes an account carries a number whose hash with a challenge starts with enough zero bits. The service marks
each challenge with its own key and the address it was handed to, keeps a spent one until it would have lapsed, and
asks one more bit for each account an address made in the hour. The count is raised and read in one write, so
proofs sent together are each weighed against their own place; a refused proof gives its place back. An IPv6
address is counted by its /64 (`addressBlock`). The game's and the site's guest call find the proof by themselves
(`provenGuest`).

**Breached passwords** (`server-account/src/breachCheck.js`). With `PASSWORD_BREACH` on, the three routes that set a
password ask a public list for the hashes that share the password's first five hash characters. The password is
hashed in the form it is kept (`normalise`), not as it was typed. The password and its whole hash never leave the
service. A list that does not answer refuses nothing.

**Passkeys** (`server-account/src/webauthn.js`, `server-account/src/passkeys.js`). WebAuthn's formats are read and
checked by the service's own code: ES256, EdDSA and RS256 keys, the origin, the site's name, the challenge, the
signature and the counter. The authenticator must have checked who holds it (a PIN, a fingerprint, a face): a
touch alone adds no passkey and signs nobody in. A challenge is kept as its hash and spent by its answer. An
account holds one unanswered challenge to add a passkey. A passkey removed while its sign-in ran opens nothing.
Passkeys are on once `PASSKEY_RP_ID` and `PASSKEY_ORIGINS` are set.

**A device signed in by a code** (`server-account/src/deviceSignIn.js`). A device asks for a short code and a secret.
Its owner approves the code from a signed-in session, and the device, asking with its secret, is handed a session
once. The row keeps which session approved it (`approved_by`): once that session is signed out, the code opens
nothing. The game's account window offers it (`src/net/websiteSignIn.js`), so the desktop app signs in with a
passkey through the website. The game stops asking by its own count of time; the service says when a code lapsed.

**Signing one device out** (`server-account/src/site.js` `siteSessionDoor`). An account closes one of its own
sessions by its id.

**The password, asked again** (`server-account/src/passwordProof.js`). Adding a passkey, linking Discord and asking
for deletion each ask for the account's password. A guess there spends the sign-in's own allowance.

**After a recovery** (`siteAfterRecover`). A recovery takes the account's passkeys and its Discord link with the old
password, then closes every session but its own once more.

## Rules

- No secret is stored in the database or shown in an approval: secrets are Worker secrets.
- A refusal says nothing a stranger could use: a wrong passkey, code or proof is one word each.
- Guessing is bounded: an address for doors with no session, an account for doors behind one.
- A table of things that lapse is swept as it is written to: each new challenge or code forgets a few lapsed ones,
  and the hourly sweep takes up to `SITE_SWEEP_ROUNDS` pages.
- A rate window is half a day at most, because a rate row is kept one day.

## Code and tests

- `server-account/migrations/0227_account_security.sql` - the tables
- `server-account/src/siteKeys.js` - the keys the service draws for one use each
- `test/server/password_pepper.test.js`, `test/server/site_security.test.js`, `test/server/site_passkeys.test.js`
- `test/passkeyRig.mjs` - a software authenticator for the pins
- `test/net/website_signin.test.js` - the game's side of the device code

## Open

- A session is a bearer secret in the browser's storage, as the game's is. A cookie session waits for the site's
  own domain.
