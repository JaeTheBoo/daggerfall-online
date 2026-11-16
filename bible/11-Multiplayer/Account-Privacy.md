# Standing, appeals and privacy

What an account may do about itself: read what stands against it, appeal a sanction, take a copy of its data, and
ask to be deleted. A banned account opens these doors too, because they are how it is heard and how it leaves. Each
is behind a switch (`APPEALS`, `ACCOUNT_DELETE`, `ACCOUNT_EXPORT`), off until the owner turns it on. DFU has none of
this.

## How it works

**The standing** (`server-account/src/appeals.js` `standingOf`). The sanction that stands, the account's record
without the names of who acted, its newest appeal, whether it may appeal, and whether it asked to be deleted. It
answers while `APPEALS` or `ACCOUNT_DELETE` is on, because it carries the notice of both; with both off it answers
`appeals-off`. A line of the record says its reason only for a ban a person made. An automatic act's reason is the
service's own working note, and a mute's is never told (`OWN_REASON_SQL`).

**An appeal** (`fileAppeal`). One appeal a sanction, in the account's own words, bounded in length and in number.
A banned account has no session, so it proves its username and password at `bannedDoor`, under a sign-in's own count
of tries, to read its standing and to appeal. That door answers only while `APPEALS` is on, and off it reads no
password and counts no try.

**Staff's answer** (`staffAppeals`). Staff read appeals in the panel and grant or uphold one. The list holds the
appeals that wait first, the longest wait at its head, then the answered ones, and says how many wait. Granting lifts the
sanction through the moderators' one act (`server-account/src/safety.js` `modAct`), so the record, the relay and the
rule on who may lift an Admin's sanction are the same as for any unban. Whoever made the ban appealed may take it
back and may not be the one to uphold it. Every read of the list is audited. The panel's bar asks for the count
alone (`tally: true`), which carries nothing of any appeal and writes no row.

**One appeal, one sanction.** A grant lifts the sanction that was appealed and no newer one. A ban or a mute is
lifted by the id of the act that was appealed, in the statement that lifts it (`unbanAccount` and `muteAccount`,
`only`), so a sanction that falls while the answer is being made stands. A sanction with no act on the record is
lifted only while no act of its kind was recorded since the appeal (`since`). A lift that finds a newer sanction
writes no act and tells the relay nothing; the appeal is answered `lifted: false`.

**An answer is made once.** The appeal is claimed before anything is lifted, so of two answers sent at once one
is made. A lift that is refused or throws gives the appeal back while the sanction still stands. An appeal is
never left granted with its sanction standing.

**The moderators' channel** (`tellAppeals`). With `APPEALS_DISCORD` on, the channel is told of an open appeal by
name, with none of its words. An appeal answered before the channel heard of it is never told. While Discord
refuses the bot, or the channel it was given is not there, the step stops, marks no appeal told, and says so once
in the log.

**A copy of the data** (`server-account/src/accountExport.js`). One JSON document, behind `ACCOUNT_EXPORT`: the
profile, devices, passkeys, characters, saves, purchases, sanctions, appeals, blocks, guilds, and the letters it
received and sent. It also holds the post the service sent the account, and the words the account wrote to the
service: its private reports, its feedback, its talks with staff, and the notes of the chat reports it filed. The
journal's part is its rank tiers, expeditions, poll votes and ships. No secret is in it, and nothing of another
person's but a name; a line staff wrote says only that staff wrote it. It says what it leaves out.

**Deletion** (`server-account/src/accountErase.js`). The owner asks, with the password, and has `ERASE_GRACE_DAYS`
to take it back. Once those days have run out nothing takes it back. Then the site's firing erases the account,
the one worked on longest ago first: the saves, a few a firing; then its guilds, left as a member who will never
act again leaves them (`guildMemberDead`); then the rest in one batch, each statement written only while the
request stands. The master of a guild with other members hands the guild on before asking. An account whose step
fails waits `ERASE_RETRY_S` before it is tried again, and holds up no other.

**The linked role at erasure.** A linked member's Discord role is taken back before the last batch, while the link
still says whose it is. Where Discord could not take the ask (no answer, 429 or a 5xx), nothing is erased and the
account waits `ERASE_RETRY_S` for a later firing. A refusal of the bot itself is logged once and holds no erasure
up; nor does a member who is not on the server.

**What erasure removes.** The sign-in name, the name given to it as a guest, the e-mail, password and recovery
codes; sessions, staff keys, passkeys, device codes and the Discord and Patreon links, with the role a Discord link
gave and a link begun through the bot; cloud saves; letters and the service's post it received; blocks; appeals;
push subscriptions; its feedback and its talks with staff; its requests to join a guild, and the invitations sent to
it or by it; and its characters' public pages. The journal's own goes too: the letters and reminders waiting for its
Discord account, its rank tiers and tally (the rank roles follow at the next firing), its expeditions, the boards it
read, and its ships at sea. A ship mid-fight stays until the fight ends, and then fades from every map.

**What erasure blanks.** Letters it sent and notes it posted stay with no sender's or author's name. A private
report it sent keeps its place in the readers' list with its words replaced (`ERASED_SUBJECT`, `ERASED_BODY`). A
chat report it filed still counts toward its case, with no note.

**The name is retired** (`retired_handles`). An erased account's sign-in name is never given again: a registration
or a staff rename that asks for it is refused as a taken name is. A role, a title, a letter or an invitation
addressed to that name therefore never reaches a stranger. A trigger on the table of accounts is the authority, as
the unique index is for a name still held. No character wears it either: the rooms read such a character by its
account's name (`wornNameOf`), and staff cannot rename a character to it.

**What erasure leaves.** The account's row, with no name, and what its characters did in the shared world: the
boards of champions, a guild's and a town's books, a house's deed. Those keep the names they were written with.
The record of sanctions against the account stays, with its reasons, for the moderators. A feedback card the bot
posted in Discord stays in Discord. Its poll votes stay, with no name, so a poll still adds up.

## Rules

- A frozen account reads its standing, appeals, takes its data and may take a deletion back. It does not ask to
  be deleted, and it is not erased while staff hold it. Its characters' public pages are not served while the
  freeze stands, as a banned account's are not.
- An appeal's words are never copied to the audit log or to Discord.
- Erasure removes what lets anyone sign in and what the account itself holds. It does not rewrite the shared
  world's records.
- A save's bytes the store would not delete are named in the log, so a person can remove them.
- Taking a deletion back has no switch: it only closes something.

## Code and tests

- `server-account/migrations/0228_account_privacy.sql` - appeals and deletions
- `server-account/migrations/0231_site_hardening.sql` - the retired names, and the indexes the last batch uses
- `server-account/src/siteRoutes.js` - `SITE_BANNED_ROUTES`, `SITE_FROZEN_PATHS`
- `test/server/site_privacy.test.js` - every door, over the real service
- `test/staffRig.mjs` - the service with its staff signed in, for pins that act as staff

## Open

- The Privacy Policy and the Terms do not yet name appeals, the data copy or the 14 days. The owner writes those.
- A guild's and a town's books write the account's name as it stood, with no id beside it. Erasure does not find
  those lines. Taking a name out of them is the owner's decision: it means a search of each book by name.
- A character's name stays in the world's public records after its account is erased.
- While Discord cannot take back a linked role, that account's erasure waits. An outage of days holds the erasure
  for as long.
