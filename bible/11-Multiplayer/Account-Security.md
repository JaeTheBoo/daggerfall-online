# Account security

What the account service does to keep an account its owner's: a secret over password hashes, a proof of work for
new accounts, a check against breached passwords, passkeys, signing a device in by a code, and signing one device
out. Each is behind a switch in `server-account/wrangler.toml`, and each is off until the owner turns it on. DFU has
no accounts.

## How it works

**The switches** (`server-account/src/siteSwitches.js`). A switch is on as the exact word `on` and off as anything
else. A switch that is on while a setting it needs is missing or malformed reads as off, and the service logs one
line that names it, once for each running copy of the service. A line names a setting and never what it holds.
`/v1/site/config` tells a page which features are on (`siteConfig`), so a page offers only what will answer.

**The secret over password hashes** (`server-account/src/passwordPepper.js`). A stored hash is sealed with HMAC under
a secret that lives only in the Worker's configuration (`PASSWORD_PEPPER`, named `<kid>:<secret>`). A copy of the
database alone then holds nothing a password can be guessed against. A row is sealed at its owner's next sign-in.
`PASSWORD_PEPPER_OLD` keeps the last secret readable while rows move to a new one. With `PASSWORD_PEPPER_SEAL` on, the
site's firing seals the rows nobody has signed in to, a page a firing (`sealStep`), and stops at the table's end.
White space round a secret's value is not part of it. A secret that is set and cannot be read is logged as an error
once, and seals nothing.

**The secret is a one-way door.** A sealed row opens only while the service holds the secret it names, so the
owner keeps four rules once `PASSWORD_PEPPER` is set. Never unset it: to stop sealing, move the value to
`PASSWORD_PEPPER_OLD` and leave `PASSWORD_PEPPER` unset, and every sealed row still opens and none is written again.
Never use a name twice: an old secret under the new one's name is refused with an error in the log, and is not read.
Never deploy a build older than `acct252`, which cannot read a sealed row. Keep `PASSWORD_PEPPER_OLD` until no row is
sealed under its name; the count below is 0 then.

```sql
SELECT COUNT(*) FROM players WHERE password LIKE 'pbkdf2-sha256-hmac$<name>$%';
```

**The proof of work** (`src/net/admitProof.js`, `server-account/src/proofDoor.js`). With `ADMIT_PROOF` on, a request
that makes an account carries a number whose hash with a challenge starts with enough zero bits. The service marks
each challenge with its own key and the block of the address it was handed to, and keeps a spent one until it would
have lapsed. Each account an address made in the hour adds one bit, up to `PROOF_STEP_MAX` more, so an address many
people share is slowed and never priced out. A harder challenge is good for longer, twice as long at the most bits
(`proofLifeFor`). The count is raised and read in one write, so proofs sent together are each weighed against their
own place; a refused proof gives its place back.

**Addresses.** An IPv6 address is counted, and its challenge marked, by its /64 (`addressBlock`), so a host that
takes a new address inside its block keeps its challenge. The game's and the site's guest call find the proof by
themselves (`provenGuest`).

**Breached passwords** (`server-account/src/breachCheck.js`). With `PASSWORD_BREACH` on, the three routes that set a
password ask a public list for the hashes that share the password's first five hash characters. The password is
hashed in the form it is kept (`normalise`), not as it was typed. The password and its whole hash never leave the
service. A list that does not answer refuses nothing.

**Passkeys** (`server-account/src/webauthn.js`, `server-account/src/passkeys.js`). WebAuthn's formats are read and
checked by the service's own code: ES256, EdDSA and RS256 keys, the origin, the site's name, the challenge, the
signature and the counter. The authenticator must have checked who holds it (a PIN, a fingerprint, a face): a
touch alone adds no passkey and signs nobody in. A challenge is kept as its hash and spent by its answer. An
account holds one unanswered challenge to add a passkey. A passkey removed while its sign-in ran opens nothing.

**The passkey site.** Passkeys are on once `PASSKEY_RP_ID` and `PASSKEY_ORIGINS` are set and well made
(`passkeySite`). The name is a bare host. Each origin is `https://host` or `https://host:port`, with no path and no
closing slash; `http://localhost` is the one plain origin, for a site run on its builder's machine. A name or an
origin no browser would say makes every ceremony fail, so one such entry reads as passkeys off.

**A device signed in by a code** (`server-account/src/deviceSignIn.js`). A device asks for a short code and a secret.
Its owner approves the code from a signed-in session, with the account's password (body field `password`), and the
device, asking with its secret, is handed a session once. The row keeps what approved it (`approved_by`): a session,
or a Discord link. The device's session is written only while that approver still stands, in the statement that
writes it. A code with no approver opens nothing. The game's account window offers it
(`src/net/websiteSignIn.js`), so the desktop app signs in with a passkey through the website.

**Signing one device out** (`server-account/src/site.js` `siteSessionDoor`). An account closes one of its own
sessions by its id. Signing out everywhere also forgets the browsers the account is told on
(`siteAfterSignOutAll`).

**The password, asked again** (`server-account/src/passwordProof.js`). Adding a passkey, linking Discord, approving
a device code and asking for deletion each ask for the account's password. A guess there spends the sign-in's own
allowance.

**A guest adds no way in.** A guest has no password to prove, so it adds no passkey, links no Discord account and
approves no device code (`not-registered`). A way in left on a guest's row would open the account that somebody
later registers on it. A registration also clears whatever ways in its row holds (`siteAfterRegister`).

**A recovery** (`recoveryClearing`). A recovery takes the account's passkeys, its Discord link, its approved device
codes and its push subscriptions with the old password. They are deleted in the batch that spends the recovery
code, each only on the row that batch gave its new password. A recovery whose clean-up cannot be written does not
happen. The linked role is taken back afterwards (`siteAfterRecover`).

## Rules

- No secret is stored in the database or shown in an approval: secrets are Worker secrets. `PASSWORD_PEPPER`,
  `PASSWORD_PEPPER_OLD`, `DISCORD_CLIENT_SECRET` and `VAPID_PRIVATE_KEY` are set by hand with `wrangler secret put`.
- A refusal says nothing a stranger could use: a wrong passkey, code or proof is one word each.
- Guessing is bounded: an address for doors with no session, an account for doors behind one. An address is its
  block (`addressBlock`), so a host that roams its own IPv6 /64 is one caller.
- A door whose switch is off says so before anything is counted: an off feature writes no row.
- The doors that only close something have no switch: signing one device out and removing a passkey.
- A table of things that lapse is swept as it is written to: each new challenge or code forgets a few lapsed ones.
  The sweep runs about once an hour, for each running copy of the service, and takes up to `SITE_SWEEP_ROUNDS`
  pages.
- A part of the site's firing that fails is logged and the rest still run. The firing then throws, so the
  schedule's record shows the failure.
- A rate window is half a day at most, because a rate row is kept one day.

## Code and tests

- `server-account/migrations/0227_account_security.sql` - the tables
- `server-account/migrations/0231_site_hardening.sql` - the indexes a recovery's deletes use
- `server-account/src/siteKeys.js` - the keys the service draws for one use each
- `test/server/password_pepper.test.js`, `test/server/site_security.test.js`, `test/server/site_passkeys.test.js`
- `test/passkeyRig.mjs` - a software authenticator for the pins
- `test/net/website_signin.test.js` - the game's side of the device code

## Open

- A session is a bearer secret in the browser's storage, as the game's is. A cookie session waits for the site's
  own domain.
- A registration does not sign out the other sessions of the guest row it names.
