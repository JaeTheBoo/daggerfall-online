# Accounts and cloud saves

The account service: who a player is online, the name the world reads, cloud copies of saves, and everything an
account holds (titles, glyphs, auras, Renown, letters, the server's post). It is a Cloudflare Worker of its own
(`server-account/`, D1 for records and R2 for save blobs), apart from the relay, so an account deploy never drops a
connected player. The player meets it at the front door (sign in, register, guest), the profile card on the pause menu,
the Online pane's character tiles, and the cloud line on save tiles. DFU has no accounts.

## How it works

**Two Workers.** The relay (`server/`) carries rooms, poses and chat; the account service carries accounts, sessions,
saves and everything durable. They trust each other through a signed identity token: the service mints it
(`/v1/auth/token`, Ed25519, its public half at `/v1/pubkey`), the relay verifies it. A token lives at most `MAX_TTL_S`
(five minutes, `src/net/identityToken.js`) and carries the name the room reads (`n`), the realm character and the badges
(titles, glyphs, guild tag, effects kit). No client writes its own name: the relay reads it out of the token.

**Each token names its door.** A token carries the door it is minted for (`ad`, `TOKEN_AUDIENCES`): a relay room,
a character's home or the game server. The page asks for the relay's rooms (`aud: 'room'`). The mint then answers
the game server's token beside the rooms' one (`gsToken`, `server-account/src/mintAudience.js`), so one mint still
serves a connect. A home's mint (`home: true`) is the home's. Each door refuses a token minted for another
(`verifyToken`'s `aud`): a room, a home and the vault's checkout, the game server and `/v1/gs/seat`. A token that
names no door opens none (`audienceOk`). A mint body that names no door is an older page's, and gets the rooms'
token and the game server's. So an older page keeps the rooms and its home, but the game server refuses it until
the page reloads or the desktop app updates.

**The game server's seat** (`server-account/src/gsSeat.js`, `/v1/gs/seat`). The game server forwards the token its player
joined with, the game server's own. The service checks it with its own public key and answers the realm character's save number, the save when
the number is not the one the game server holds, and the list of pieces taken out of the home it names. That list is the
owner's, whoever asks: the game server stands one room for every viewer.

**The game server's grants** (`server-account/src/gsGrants.js`, `/v1/gs/grant`). The game server posts the loot its
rooms grant, in signed batches (`game-server/src/grantFeed.js`). The signature covers the service's environment,
`GS_GRANT_AUDIENCE` (live when unset; the beta's config sets beta), so a key shared by mistake signs nothing the other
takes. The service checks it with `GS_GRANT_PUBLIC_KEY`, refuses a bad grant alone, and writes each grant whose
character the account owns once into `gs_grants`, keyed by its uid. A uid written already for another character or
piece is a clash: logged, counted in the answer, and not written. A stale batch answers 409 with the service's time,
and the game server signs it again. A realm checkpoint reads the grants (`06-Systems/Integrity-Arc.md`). With no key
the route answers 503, writes nothing, and no checkpoint reads a grant.

**Accounts** (`server-account/src/accounts.js`).
- *Guest*: `/v1/auth/guest` makes an account with a generated two-word name (`server-account/src/guestName.js`).
- *Registered*: `/v1/auth/register` with a handle and a password. A handle starts with a letter, up to 24 characters,
  no spaces (`src/net/handleShape.js` `HANDLE_RE`), never an email address (`handleLooksLikeEmail`), and passes the name
  filter. A password is `PASSWORD_MIN`..`PASSWORD_MAX` (8 to 200), stored as PBKDF2-SHA256
  (`server-account/src/password.js`). Where Discord signs players in, a name any config list holds is answered
  `handle-taken` (`discordLogin.js` `namesRefusedAtRegister`).
- *Recovery*: a set of `RECOVERY_SET_SIZE` (8) codes, each spent alone, only their hashes kept. A new set comes from the
  profile behind the password and one current code (`/v1/auth/recover` uses a code).
- *Sessions*: one per device, idle out after a year (`SESSION_IDLE_S`). Logins are rate limited (`LOGIN_MAX` per
  `LOGIN_WINDOW_S`).
- *Session lookup*: a secret not in `mintSecret`'s shape (`SECRET_RE`) is refused before any D1 statement. A secret
  the primary did not know, or one signed out or idle, is refused from the isolate's memory for `SESSION_MISS_KEPT_S`
  (ten minutes), at most `SESSION_MISS_KEYS` of them. A replica's miss is never kept: the session may be new.
- *Address ceiling*: one address gets `ADDRESS_MAX` requests a minute across every route, then 429 `rate`, before any
  D1 statement. It is counted twice: per isolate (`overAddressRate`), and across every isolate in a location by
  Cloudflare's rate limiter (`overAddressLimit`, the `ADDRESS_LIMIT` binding in `server-account/wrangler.toml`). A
  missing or failing limiter refuses no one. The relay's service binding carries no address and is not counted. The
  first per-isolate refusal each window logs `[rate] address over its ceiling` with the address.
- *Terms*: a new account ticks the Terms of Service and the Privacy Policy (`terms/index.html`, `privacy/index.html`)
  before it exists: on the register form, or, for a Discord account new here, on the card's Create an account step
  once Discord has answered (`ui/accountFlow.js` `AGREEMENTS`). Signing in asks nothing.

**The name the room reads** (`NAME_AS`): the account's, or the realm character's, the player's choice on the profile
card; the mint signs it.

**Cloud saves** (`server-account/src/saves.js`, `/v1/saves`). For registered accounts only. The blob and its screenshot
live in R2 (`SAVE_MAX_BYTES` 4 MiB, `SHOT_MAX_BYTES` 256 KiB), the card (name, character, time) in D1, at most
`SAVES_MAX` (60) an account. Offline, the cloud is a backup and a transfer: the local save stays the truth
(`src/systems/cloudSaves.js`). A save only in the cloud appears on the Load screen and can be pulled down. Online
characters are the realm's, where the service holds the truth (`06-Systems/Realm-Arc.md`).

**The front door and the Online pane.** Sign-in sits at the front door; online play needs a token, which a guest also
holds under its generated name. The Online pane is the account's realm characters as tiles, with one card above them
only while nobody is signed in.

**The profile card** shows the portrait, registered date, time played, titles and glyphs to wear, the name choice, the
Patreon and Discord links, the recovery codes, the duel record and Renown.

**Titles, glyphs and auras** (`server-account/src/titles.js`). Derived at every ask, never stored where they can be
derived: Founder (an account first played by `FOUNDER_UNTIL`), the Patreon tiers (`server-account/src/patreon.js`
`PATREON_TITLES`: Disciple, Apostle, Herald, Hierophant, following the linked pledge), Developer
(`DEVELOPER_HANDLES` in `server-account/wrangler.toml`, with the Seraph Wings aura), Moderator (`MODERATOR_HANDLES`,
the blue shield, `/mute` and `/unmute`), the Dungeon Master, firsts and season and event honours, the Marks of Mastery,
and personal titles with their own glyph and aura made for named players. A glyph can be taken off.

**Renown** (`src/net/renown.js`). An online-only level on top of Daggerfall's, each character's own: health
(`RENOWN_HP_PER_LEVEL`) and magicka (`RENOWN_MP_PER_LEVEL`) a level, earned by kills, quests, raids and serpents at
`RENOWN_RATE_PCT` (three quarters), at most `RENOWN_XP_HOUR_MAX` an hour by the page's word. The kills the game
server credits under `skills:server` have no such bound (`11-Multiplayer/Server-Character.md`). The HUD shows a bar
with no numbers.

**The server's post** (`server-account/src/post.js`, `/v1/post/*`). A mailbox beside the hourglass: letters from the
team and gifts, written by the operator's workflow (`tools/sendServerPost.mjs`). The **Lost and Found**
(`server-account/src/lostSpoils.js`, `/v1/post/lost`) holds what a boss's floor still held when the player left.
With `LOST_SPOILS=home` the page's own send is refused (`lost-home`), and only the character's home sends a
floor's pieces, by the vault (`/v1/vault/lost`, Server-Character.md, Spoils). The default, `page`, takes both.
Player letters are `06-Systems/Community-Arc.md`; private reports `06-Systems/Private-Reports.md`.

**Operator tools.** A developer can issue a new recovery code (`tools/reissueRecoveryCode.mjs`), grant a customs pass
(`tools/customsPass.mjs`) or read an Abyss Dungeon's clears (`tools/sdClears.mjs`). A customs pass works only while
customs is open: while it is closed, the service refuses the grant (`customs-closed`).

## Rules

- The wall is at cloud saves: guests and registered players both connect, chat and play; cloud saves need a registered
  account (Mac).
- No typing a name and entering: the name over a head is the token's (Mac).
- The account's name is used online (Mac), or the character's by the player's choice (Mac).
- Usernames are never email addresses (the owner).
- Recovery: a set of codes in the profile; a new set needs the password and one code (Mac).
- Terms and Privacy are ticked before an account exists; existing accounts are not asked (Mac). A Discord sign-in
  goes straight to Discord, and asks for them only to make a new account (the owner).
- Renown sits on top of Daggerfall's level, each character's own; every source pays three quarters (Mac).
- Online is the realm's; the Online pane is the save tiles (Mac).
- The Cloudflare credential is not rotated (Mac); it stays in the repository's secrets, never in a file or a command
  line.
- The account deploy and the relay deploy are separate; a relay deploy happens only when `RELAY_VERSION` moves.

## Code and tests

- `server-account/src/service.js` - routes, versions, body bounds, replicas
- `server-account/src/accounts.js`, `server-account/src/password.js`, `server-account/src/signing.js` - accounts,
  sessions, passwords, recovery, token signing
- `server-account/src/saves.js`, `src/systems/cloudSaves.js` - cloud saves
- `server-account/src/titles.js`, `server-account/src/patreon.js` - titles and the Patreon link
- `server-account/src/post.js`, `server-account/src/lostSpoils.js` - the server's post and the Lost and Found
- `src/net/accountClient.js`, `src/net/identityToken.js`, `src/net/handleShape.js` - the client and the shared laws
- `test/server/accountflow.test.js`, `test/server/accountworker.test.js`, `test/net/identitytoken.test.js` - accounts,
  the Worker and the token
- `test/server/cloudsaves.test.js` - cloud saves
- `test/server/recoveryset.test.js`, `test/server/audit_recoveryset.test.js` - recovery codes
- `test/net/handleemail.test.js`, `test/net/nameas_service.test.js`, `test/net/nameas_client.test.js` - names
- `test/server/acc3titles.test.js`, `test/server/acc4played.test.js`, `test/server/founder5.test.js`,
  `test/server/patreon_link.test.js` - titles, time played, Founder, Patreon
- `test/net/renown1.test.js`, `test/server/renown_char.test.js` - Renown
- `test/server/serverpost_service.test.js`, `test/server/lostspoils_service.test.js` - the post
- `test/server/audit0929_terms.test.js` - the Terms gate
- `test/server/discordlogin.test.js`, `test/server/discordrenew.test.js`, `test/server/discordbeside.test.js` - sign-in
  through Discord, its renewal, and Discord beside the password with Link Discord, Change Discord and Unlink
- `test/server/staffpowersession.test.js` - a staff power acts only in a session a Discord sign-in opened


## Sign-in through Discord

`server-account/src/discordLogin.js`. `DISCORD_LOGIN = "on"` puts Discord beside the password and the guest, for any
Discord account; live runs it. `"only"` makes it the one way in, for a Discord account that holds one of
`DISCORD_LOGIN_ROLES` on the server `DISCORD_LOGIN_GUILD`; the beta runs it. There, guest, password and recovery
sign-ins are refused, and an account acts only while Discord's word on its role is under a day old (`discord-again`
sends it to ask again). Unset, the service is as it was.

**Beside the password.** Under `on`, the server's roles are read where `DISCORD_LOGIN_GUILD` is set, for staff powers
and The Prototype alone, never as a way in: a player off the server signs in holding no role. An account acts whatever
Discord says (`discordWordKept`). A link whose word is too old is renewed as under `only`. Not renewed (no token,
Discord's no, Discord silent), its admin, staff and tester word is set to 0 until a sign-in or renewal says it again.

**Linking Discord.** A signed-in account links a Discord account from the Discord row under Patreon's on its profile
card ("Link Discord", `ui/enhanced/enhancedAccount.js` `discordRow`; `/v1/account`'s `discord`, `discordCardOf`).
`/v1/account/discord/link` (`linkDiscordStart`) begins it as a sign-in's start does, its state naming the account
(`discord_logins.link_player`, migration 0233). Discord's answer is collected the same way, by the same pass. Its
finish writes the account's `discord_signins` row and opens no session (`linkFinish`). From then on, Sign in with
Discord opens that account. It is refused `discord-linked` where the account has a Discord account already,
`discord-taken` ("Discord already paired with account", here and on the return page) where that Discord account
signs in to another account, and `claim-taken` where live tied the
account to another Discord account. The row then shows the Discord name.

**Unlinking Discord.** The row offers "Unlink" beside a linked Discord account where `/v1/account`'s
`discord.canUnlink` says so: Discord is not the only way in, and the account has a password. Unlink posts to
`/v1/account/discord/unlink` (`unlinkDiscord`), which deletes the account's `discord_signins` row and sets its admin,
staff and tester word to 0. It signs out every other session with `via_discord` 1: one a Discord sign-in opened, or a
device such a session admitted. The session that asked stays, set to 0. It also deletes the account's row in main's
`discord_links`, so the next link is not refused `claim-taken`. Elsewhere it is refused `discord-sole-way`. The row then
offers Link Discord again, so a player who linked the wrong Discord account can link the right one.

**Changing Discord.** A linked row also offers "Change Discord", which moves the account to another Discord account in
one step, so an account made through Discord is never left without a way in. `/v1/account/discord/change`
(`changeDiscordStart`) is refused `discord-change-fresh` unless a Discord sign-in opened the session in the last
`DISCORD_CHANGE_FRESH_S` (15 minutes), so the Discord account linked now proves itself first. It begins as a link does,
with `discord_logins.link_replaces` (migration 0250) naming the Discord account it replaces. It asks Discord with
`prompt=consent`, so Discord's page shows and the player can switch accounts there. An account with no Discord account
has nothing to replace, so its change is a link.

**A change's answer.** `changeFinish` moves the `discord_signins` row to the Discord account that answered, only while
the row still names the replaced one (`discord-state` if not). It writes the new account's role word and deletes the
live tie, as Unlink does. It is refused `discord-change-same` for the same Discord account, and `discord-taken` for one
that signs in to another account. Where Discord is the only way in, the new account needs a role that gets in, as a
sign-in does. The sessions stay: the old Discord account proved itself just before.

**Any member.** With `DISCORD_LOGIN_ANY_MEMBER = "on"` beside `"only"`, any member of the server gets in, and no role
list is needed. A member still in the server's screening is refused as a non-member (`discord-member`). Each renewal
asks again, so a member who left the server is refused at the next one. An Admin still comes from
`DISCORD_ADMIN_ROLES` alone. Any other word leaves the role list deciding.

**The Staff Panel.** The panel's doors (`server-account/src/staff.js`) take no game session, so each one asks the
same check itself (`staffDiscordRefusal`). Where Discord signs players in, the password doors (`/v1/staff/login`,
`/v1/staff/enroll`) answer `discord-only` to every try (`passwordDoorsShut`): a staff session comes from the staff
site's Discord door alone (`Staff-Page.md`). A session from before acts only while its member holds a Discord role
and passes the check. Signing out stays open. An order from outside the panel (`staffOrder.js`) runs for Discord's
admin role alone, and asks the check first, since no session stands behind it.

**Every power is a Discord role.** Where Discord signs players in (`only` or `on`, `titles.js`
`discordGivesPowers`), no handle list in the config grants a power (`powerList`), and neither does an account's own
`staff_mod`, such as one copied from live. A new account takes its name from Discord or its own choice, so a
stranger could take a listed name nobody holds. Discord's admin role (`DISCORD_ADMIN_ROLES`) is the developer, and
also reads private reports, builds and approves POIs, and orders. The staff position `moderator`
(`DISCORD_STAFF_ROLES`) moderates in the game, and `events` holds the Dungeon Master title and its commands
(`holdsDiscordPosition`). No one holds the owner's doors or Shadow Fang there. A title that is only worn still comes
from its list. A new account never takes a name any list names (`listedHandles`), neither from Discord nor by
registering; it takes the name with two digits instead.

**Discord's admin role counts only there.** `players.discord_admin` keeps Discord's word at the last sign-in or
renewal, and `titles.js` `discordAdmin` reads it only where Discord signs players in, the one place it is asked again.
Off, nothing asks Discord again, so the stored word makes nobody an Admin. A renewal Discord refuses (the role or the member gone,
the token taken back) sets it to 0 along with dropping the token. `players.discord_staff` keeps the staff page's
position roles the same way (`Staff-Page.md`, Staff positions); the two above are also powers in the game.

**A staff power needs a Discord session.** Each game session keeps how it was opened (`sessions.via_discord`,
migration 0236). A Discord sign-in opens one that reads 1, and so does a device such a session admits
(`/v1/auth/session`). A password, a recovery code or a guest's first session reads 0, and a claim's session reads
what the claiming session did. In a session that reads 0, the account acts without its Discord admin and staff word
(`sessionPowers.js` `actingAccount`). Its token carries no staff glyph, the game's staff doors (`/v1/mod/*`,
`/v1/dev/*`) refuse it, and Hide me does not hide it. Live keeps the password, and the service renews a linked
account's word with its kept Discord token, so this keeps a password from carrying a staff power. The stored word
stays for the staff page and the Discord sessions, and the tester title stays.

**The QA Testers' title.** `players.discord_tester` keeps Discord's word on the tester roles (`DISCORD_TESTER_ROLES`)
the same way: written at each sign-in and renewal, and set to 0 by a renewal Discord refuses. Where Discord signs
players in, a holder holds the title The Prototype (`titles.js` `discordTester`). It is a title only and gives no
power. A role taken away ends it at the next renewal, within a day. Beta and live both name the QA Tester role
(`infra/realm/realmConfigs.mjs` `REALM_DISCORD.testers`). The title's plate is a storm with blue lightning arcing
through it, behind black letters edged in white (`src/ui/titleFlame.js` `paintLightning`).

**Staff hold Discord's word shorter.** A staff door holds it to `STAFF_DISCORD_FRESH_S` (15 minutes), not a day,
and so does the game for an account with a staff power of its own, `discord_admin` or a position's role
(`discordGate`). Past that the service asks Discord again with the kept token, as the game does when its day is up,
and the request that asked acts on the answer.
A role taken away in Discord refuses the very request that learned it (`staff-session`), and the staff site's
sign-in reads Discord's word anew each time. A staff act takes it at most a minute old (`staff.js` `staffActs`), and
the open staff page renews it every five minutes (`Staff-Page.md`, The open page renews the word). Signing out everywhere (`closeAllSessions`) ends the account's staff
sessions with its game ones.

The page keeps a random word and sends its hash to `/v1/auth/discord/start`, which answers Discord's link. Discord
sends the player back to `/v1/auth/discord/callback`, where the service spends the code, reads who they are and, where
a role decides, their roles. Discord's access token is used once and never kept.

**Who collects it.** A sign-in is collected only by the one who began it, so a link one person began and sent to
another signs in nobody. Every start names a way back (`back`): the callback sends that same browser on there with a
one-time pass, kept as its hash in `discord_logins.pass` (migration 0229), and only the pass collects it. `page` is the game's own return page (`DISCORD_LOGIN_PAGE`, `discord/index.html`, `src/net/discordReturn.js`),
which collects the session with the pass and the word the game page left on the device. The desktop app names a
loopback address instead (`http://127.0.0.1:<port>/discord` alone), and the pass rides its query (`Desktop-App.md`).
No other address is taken, so the pass never goes to whoever began a sign-in.

**No way back is no sign-in.** A start that names no way back is refused (`body`). The service answers every site,
so a web page in the player's own browser could start one and collect it there. A callback whose way back the config
no longer names spends nothing and shows "This sign-in ran out". A wrong pass opens nothing and spends nothing.

**Renewing the role's word.** Where the roles are read, the service keeps the refresh token Discord gives at each sign-in,
sealed under its own key (`IDENTITY_PRIVATE_KEY`, `server-account/src/sealed.js`). When the word goes stale, the next call renews
it (`discordRenew`): it spends the token, reads the role again with the new access token and keeps the token Discord
gives in its place. One call at a time spends it; another waits for the outcome. Under `only`, a role or membership
gone, or a token Discord refuses, lets the token go and refuses `discord-again` as before. Discord not answering keeps the token and
holds the next try off a minute. A token unused for 30 days is not opened, and the player signs in again.

**In play.** Every refusal `discord-again` is heard in `call` (`net/accountClient.js` `onDiscordAgain`). Once a token
minter is made in the page, `ui/discordAgainPrompt.js` opens the sign-in card over the game with the line "Sign in with
Discord again to keep playing." It opens none over the menu's own account card. The session stays stored until the
card's sign-in replaces it, so the next token mint goes on with the new one.

An account made through Discord is an ordinary one, named after its Discord name, with no password. A new one is made only after the
documents are ticked. `discord_signins` holds each account's Discord account.

**A new Discord account.** Sign in with Discord opens Discord's page at the press, ticking nothing. Where no game
account stands behind the Discord account and nothing was ticked, the finish answers `discord-terms` and keeps the
sign-in (`take`'s `hold`). The return page leaves its pass for the game card, and the card shows Create an account
(`discordNew`): the two boxes, then Create account with Discord, which finishes the same sign-in with the ticks. No
second visit to Discord is needed, the sign-in's ten minutes still bound it, and a wrong pass or word spends nothing. Both realms' values are in
`infra/realm/realmConfigs.mjs` (`REALM_DISCORD`). Its application keeps a secret, `DISCORD_CLIENT_SECRET` in the secrets file
(`Hosting.md`, The Discord client secret). Without it, or with a wrong one, Discord refuses every sign-in.

**Linking a live account** (the beta's alone). An account made through Discord has no password. It may link an
account that has one by
its name and password at `/v1/account/claim` (`claimAccount`), such as the player's account copied from live to the
beta. Its row in `discord_signins` moves onto that account for good, and both accounts are signed out everywhere. The
account left behind keeps its rows but has no way in. An account with a password is linked already and is refused
`claim-linked`. One tied to another Discord account already is refused `claim-taken`: one that account signs in to
here, or one live tied to it (main's `discord_links`, copied with live's data). The password spends sign-in's own
allowance, and both refusals come only after it is right. One Discord account tries ten claims an hour
(`DISCORD_CLAIM_TRIES`), whichever names it tries, so one password tried across many names stops there.

Where Discord is the only way in, the signed-in card of an account made through Discord offers "Link live account"
(the `claim` stage of `ui/accountFlow.js`). It asks for the name and password as signing in does. A linked account has
a password, so its card no longer offers it. Beside the password, the claim is refused `not-found` and no card offers
it: the live account signs in with its password and links Discord itself.
