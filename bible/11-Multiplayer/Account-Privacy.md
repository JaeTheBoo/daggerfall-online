# Standing, appeals and privacy

What an account may do about itself: read what stands against it, appeal a sanction, take a copy of its data, and
ask to be deleted. A banned account opens these doors too, because they are how it is heard and how it leaves. Each
is behind a switch (`APPEALS`, `ACCOUNT_DELETE`), off until the owner turns it on. DFU has none of this.

## How it works

**The standing** (`server-account/src/appeals.js` `standingOf`). The sanction that stands, the account's record
without the names of who acted, its newest appeal, and whether it may appeal now.

**An appeal** (`fileAppeal`). One appeal a sanction, in the account's own words, bounded in length and in number.
A banned account has no session, so it proves its username and password at `bannedDoor`, under a sign-in's own count
of tries, to read its standing and to appeal.

**Staff's answer** (`staffAppeals`). Staff read appeals in the panel and grant or uphold one. Granting lifts the
sanction through the moderators' one act (`server-account/src/safety.js` `modAct`), so the record, the relay and the
rule on who may lift an Admin's sanction are the same as for any unban. Whoever made a ban may take it back and may
not be the one to uphold it. With `APPEALS_DISCORD` on, the moderators' channel is told of a new appeal by name,
with none of its words.

**A copy of the data** (`server-account/src/accountExport.js`). One JSON document: the profile, devices, passkeys,
characters, saves, purchases, sanctions, appeals, blocks, guilds and letters. No secret is in it, and nothing of
another person's but a name. It says what it leaves out.

**Deletion** (`server-account/src/accountErase.js`). The owner asks, with the password, and has `ERASE_GRACE_DAYS`
to take it back. Then the site's firing erases the account: the saves first, a few a firing, then the name,
password, recovery codes, sessions, passkeys, links and letters in one batch. The row stays, with no name, so the
shared world's records still add up. The master of a guild with other members hands the guild on first.

## Rules

- A frozen account reads its standing, appeals and takes its data. It does not delete itself.
- An appeal's words are never copied to the audit log or to Discord.
- Erasure removes what says who the person is. It does not remove the world's records.

## Code and tests

- `server-account/migrations/0228_account_privacy.sql` - appeals and deletions
- `server-account/src/siteRoutes.js` - `SITE_BANNED_ROUTES`, `SITE_FROZEN_PATHS`
- `test/server/site_privacy.test.js` - every door, over the real service
- `test/staffRig.mjs` - the service with its staff signed in, for pins that act as staff

## Open

- The Privacy Policy and the Terms do not yet name appeals, the data copy or the 14 days. The owner writes those.
- A character's name stays in the world's public records after its account is erased.
