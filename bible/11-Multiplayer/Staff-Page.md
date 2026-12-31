# The staff page

The staff page is the root of a site of its own, `staff.beta.daggerfalljs.dev` on the beta (`staff/index.html`,
`staff/app/`). It reads the account service the game's page reads, with a staff session its own Discord sign-in
opens. It has ten tabs: Metrics, Events, Characters, Reports, Settlements, Create Item, Audit log, Bestiary, Gathering
and Settings. It
is staff work: no player patch notes describe it. The service's side of the metrics is `Staff-Metrics-Service.md`.
A toast (`staff/app/toast.js`) says each act done, and stays up when the member changes tabs.

## How it works

**Who gets in.** With no staff session in the tab, the page shows one line and Sign in with Discord (below). Signed
in, it asks `/v1/staff/me` who the member is now, and shows only the tabs their grants name (Staff positions,
below). An Admin (on the beta, the Discord role Project Lead or Lead Developer) gets every tab. A member who holds
Metrics also asks `GET /v1/metrics/now`. A service that keeps no metrics (`STAFF_METRICS` off) answers it 404. The
Metrics tab then stays, says the setting is off, and, to a member who holds Settings, where to turn it on
(`staff/app/metricsOff.js`). The page opens on the next tab.

**Cards fold.** Every card folds: the chevron at the head of its header, or its title, hides the rest of the card
(`staff/app/folds.js`). The page adds the chevron as each card appears, so no tab builds its own. This browser keeps
the folded cards' titles, their counts taken out, under `dfo-staff-folded`.

**Hints.** An action button names what it does with `h()`'s `hint` (`dom.js`), which a screen reader also reads.
One floating line shows it while the pointer rests on the button or the keyboard is on it, until a press or Escape
(`staff/app/hints.js`). A native title would wait a second and show nothing to the keyboard.

**The Metrics tab's tiles.** Each tile reads the newest settled minute (`staff/app/metricsTab.js`, `model.js`).

| Tile | What it counts |
|---|---|
| Players online | the characters the relays' homes hold (`homes`), one a player in play |
| In dungeons | the players the game server seats (`seats`), and it seats a player only inside a dungeon |
| Dungeon rooms | the dungeon rooms the game server has open (`rooms`) |
| Main thread busy | the game server's main thread (`main.busy`) |
| Tick p99 | a dungeon room's slowest ticks (`tick.p99`), or `idle` while no room is open |
| Game server told, Homes told | how long ago each source last sent a batch |

**Players online goes to 0 when the homes go quiet.** A home sends its batch only when it has a turn, and a playing
character's home has one every minute or few. So a homes' batch older than `PLAYERS_FRESH_MS` (5 minutes) means no
one is on, and the tile shows 0. Homes that never sent show `-`.

**The map** (`staff/app/mapView.js`) draws Tamriel as the player's game draws it, on the Metrics, Events and Gathering
tabs alike. Past the Bay it draws the lore land the game ships (`src/world/tamriel/loreLandData.js`), loaded as a chunk of
its own, with no Bay seamed in (`continent.js`, `loreTrace.js` `loreTraceAlone`). So it needs none of the player's
files for it. It draws the coast, the province borders and the names with the held map's own functions
(`src/ui/tamrielTracedLines.js`). Inside the Bay it reads `WOODS.WLD`, `CLIMATE.PAK` and `POLITIC.PAK` (`bayLand.js`):
the game's water rule, each region's dashed border and name, and each land pixel's region, read once a page load for
every map. Until each part loads, it draws the authored shape, and the map says it is a sketch. A tab may lay its own
pictures over the land.

**The game's files on the staff site.** The game's own store in a browser is its site's alone, so the top bar offers
Set ARENA2 folder, and the map Choose ARENA2 folder (`arena2Pick.js`). The Bay's four files the page reads are kept in
the staff site's own store (`dfo-staff`) and never leave the browser. The page then loads again, so every tab reads
them. It reads the game's store first, then that one. Dots and rooms stand under the servers' own fit, the lore land's
(`worldFrame.js` `SERVERS_FIT`). The region a POLITIC.PAK value names is `src/formats/politicRegion.js`, held to
`MapsFile.getRegionIndexAt` by a test, because the relay bundles `mapsFile.js`.

**The Characters tab** (`staff/app/charactersTab.js`, its models in `actionsModel.js`) shows World chat at the top. Under
it is the list of the characters in play now, and every other one behind its toggle, with a search by character or
account name. Its header says how many are in play. Below the list stand the member's watchlist, the trade holds, and
the struck and banned accounts (below). A character's page reads, in this order:

| Part | Route | What it holds |
|---|---|---|
| Direct chat | `/v1/staff/chat` and the thread's doors | while the player is online: lines only they read |
| Record | `/v1/staff/character` | owner, last online, playing, place, levels, class and race, gold, wealth, renown, the account's silver, strikes, standing, trade hold |
| Trends | `/v1/staff/character/trends` | gold and level by hour (the character's), renown by hour and silver by day (the account's), up to 30 days |
| Actions | the panel's own routes | Ban, Mute, Freeze and their lifts, Message, Sign out, Trade hold and its lift, Remove gold and silver, Give Aurum, Rename, Transfer, Watch |
| Staff notes | `/v1/staff/notes`, `notes/add` | the account's staff notes, and Add |
| Items | `/v1/staff/character/items` | every piece in every list, named, with its hover card, and the pieces on hold |

The list is `/v1/staff/characters { inactive?, q?, from? }`, 50 a page, on migration 0228's two indexes: the seated by
their seat, the rest by their last save. Its `inPlay` counts every character in play, whatever the page lists. Silver is
the account's Marks, so its graph and its removal are the account's. Each card, fact and act above stands only where
the member's grants name it, and the page never asks a door they lack.

**The list stays current.** While the list is shown, the page reads its first page again every `CHARACTERS_POLL_MS`
(15 s), as a poll, with the search last sent. It draws the list again only when it changed, so players appear and go
as they sign in and out. Once More has added pages, a read changes only the count, so the member keeps their place.
Back to characters reads the list at once.

**Hold, Release and Revoke** are Remove's own walk (`staffRealm.js`). Hold takes the piece out of the save, so it is
unequipped, and keeps it until Release (`HOLD_KEPT_UNTIL`, which no sweep reaches). Release puts it back unequipped,
and only a hold. Revoke shows the piece, then removes it for good: its row lapses at once, so no Put back finds it, and
its ledger row stays taken by staff. Revoke asks the trail Remove asks. Where the ledger marks this character with a
copy of the piece and no trail check stands (`actionsModel.js` `trailNeeded`), the Revoke form asks what the trail
showed and writes it through `/v1/staff/contested/trail` before it revokes.

**Remove gold and Remove silver** (`staffCharacters.js`). Remove gold lowers the purse through the record's own write,
never below nothing, and writes a finding. Remove silver writes one `staff-remove` line to the Marks ledger: what the
balance held of the ask when read, taken only while it still does (`marks-moved` otherwise). Every door here is an
Admin's or a full-access position's, asked on each request, and writes its audit row in the batch that makes the
change. An act on a
character in play sends its player to the title screen at once, so their game holds the record as the act left it
(`Character-Home.md`, A staff act lets the character go at once). The answer's `live` says so, and the page says it.

**The chat box** (`staff/app/chatBox.js`, `chatModel.js`) sits at the top of both of the tab's views. It reads World
chat's recent lines every `CHAT_POLL_MS` (6 s) through `/v1/staff/chat/world`, sent as a poll so it never keeps an idle
session alive. Send in red, or Enter, first shows the line as everyone will read it. A second press, Enter included,
says it through `/v1/staff/chat/red` to everyone online, red and with no name, as the game's own /red does. Escape,
or a change to the words, takes the question back (`redPress`). Both doors are an Admin's, asked in the route
(`server-account/src/staffChat.js`), or a position's whose grants name them. Without `red-line` the box reads World
chat only. A line too long is refused, never cut. Only World chat shows: every other channel is a room the hub never
hears.

**The chat keeps its place.** A box moved in the page loses its scroll, and the tab moves this one at every change of
view. So the box keeps how far above the newest line its reader stands, and puts them back after each move, and when
it is shown again after a fold or another tab. A reader at the newest line follows the new lines.

**A red line's audit row**, its words included, is written before it goes out, and the same statement keeps the
`STAFF_RED_GAP_S` (5 s) gap, so two lines sent at once cannot both pass. A line the relay did not take gets a second
row, `chat-red-unsaid`, and holds no gap. How the relay says and keeps the lines is in `Chat-Safety-Arc.md`.

**The struck list.** `POST /v1/staff/struck { from? }` answers `{ players: [{ id, name, handle, strikes, lastAt,
lastKind, mutedUntil, bannedUntil, banForever, next }], next }`. It lists every account with a strike standing, as
`sanctions.js` `strikesOf` counts them: a mute or a ban inside the strike window, none voided. The account struck most
lately comes first, 25 a page, paged by `lastAt:id` as the Banned list is. Moderators and Admins read it.

**The Trade holds card** (`staff/app/tradeHoldsCard.js`, `tradeHoldsModel.js`) stands under the watchlist, with the
`trade-hold` grant. It lists every character a hold stands on now, the latest held first, `HOLDS_PAGE` (10) a page with
Previous and Next. A line shows the hold's kind, the account, since when, and how the account stands. The hold explains
itself on hover: what the server found, who laid it or how far past its allowance it is, and what ends it. The name
opens the character's page.

**Its buttons.** Lift hold lifts it as the character's Actions do. Strike lays the strike ladder's next rung on the
account: a mute that names its length first, or a 30-day ban past the last mute. It sends `keepLonger`, so it never
cuts short a mute or a ban that stands longer. Ban asks how long. An account banned already offers neither. Each needs
its own grant and asks first.

**The held list.** `POST /v1/staff/trade-holds { held: true, sort: 'newest', size?, from? }` answers `{ characters,
next, total }`. Without `held` it also ranks the characters only flagged for review. A dead character whose timed hold
ran out is held no more (`realm.js` `holdStandsSql`). Each row carries `found`, the judge's findings by piece, and
`standing`: the account's strikes, the next strike, and its mute or ban now.

**The moderation cards** (`staff/app/moderationCards.js`, `moderationModel.js`). Struck and Banned stand side by side
below the list: `/v1/staff/struck` and `/v1/staff/banned`, each paged, Banned with Unban. A name in either, or in the
watchlist, searches the list for that account. The watchlist reads `/v1/staff/watch` and `/v1/staff/watch/events`
every `WATCH_POLL_MS` (60 s) as a poll: each watched player, playing or not, and the last day's reports, findings, big
trades and sales. Watch and Stop watching on a character's Actions change it.

**Direct chat** is the staff chat a freeze opens (`staffFreeze.js`), opened for any player online. The first line
opens the thread (`/v1/staff/talk`) and the player joins on it. The player reads each line in their own Staff chat
tab, drawn pink (`src/net/chat.js` `staff`, `ui/chatPanel.js` `staffline`); no one else sees it. The card reads the
thread every `DIRECT_CHAT_POLL_MS` (5 s) as a poll, and Close chat ends a thread a freeze did not open.

**A message's OK.** After Message, the page reads `/v1/staff/messages` for that player every `MESSAGE_POLL_MS`
(10 s), as a poll, whatever tab is shown. When the player presses OK, a toast says so. It stops after
`MESSAGE_WAIT_MS` (30 minutes), or at once when their game is too old to show the box.

**Rename** (`/v1/staff/player/rename`) changes the character's name or the account's handle. The service refuses a
name the game does not take, one another account holds, and any staff or title name.

**Transfer** (`/v1/staff/character/transfer`, `staffCharacterTransfer.js`) moves a realm character to another
account. Staff name the account by name or id. The door first answers a preview without changing anything: both
accounts, the new account's room, every reason it would refuse, and the rows that would move, by table. Confirm sends
`confirm: true`, the record's `seq` staff looked at, and a note. Only an Admin holds its grant, `transfer-character`.

**What moves.** The character's saves are copied into the new account's folder first, because deleting an account
walks its folder. Then one batch moves the character's row and every row in `TRANSFER_MOVES`, each a pair of an
account column and a character column. These cover its homes, guild place, Renown, professions and Stores, pieces,
standing, sea and wild records, and its history. A crafted piece it carries becomes the new account's in `products`.
Its homes, rooms, guild place and notes show the new account's name (`TRANSFER_NAMES`); a guild hall keeps its
guild's.

**What stays.** The account's silver, its offline characters, and its records for a day, a week or a season stay
with the old account (`TRANSFER_STAYS`): serpents, stars, raids, town seats, chapter backing, writs. The old
account's Discord card forgets the character. A character in play goes to the title screen.

**When it waits or refuses.** The transfer waits for open market business, a card stake, a waiting trade, a home
offer, and goods at a trader in its homes. The service refuses a guest or banned account, one with no room, the same
account, a dead character, one of a family line, one never saved, a union with the new account, and a customs
character the new account already holds. A test holds every migration's tables to the two lists.

**Give Aurum** (`/v1/staff/aurum/give`, `staffAurum.js`) adds Aurum to the account of the character shown. Staff give
an amount, and the door first answers a preview without changing anything: the account, the amount, and the balance
before and after. The page shows these with a warning that Aurum buys at once and the page cannot take it back.
Confirm sends `confirm: true`, a note and a one-time click id.

**A gift is one ledger line.** It is one Aurum ledger line of kind `staff`, ref `<member>:<click>` (`Aurum.md`),
written in one batch with its audit row, so a press sent twice gives once. The service refuses a guest account, an
amount that is not a whole number of 1 or more, and one past `AURUM_GIVE_MOST` (50,000) or past the most a balance
holds (`AURUM_MAX`). Only an Admin holds its grant, `give-aurum`.

## The Reports tab

`staff/app/reportsTab.js`, `reportsModel.js`. The open chat cases from `/v1/staff/cases`, most urgent first or newest
first, each with its level and why, read again every 30 s as a poll. A case opened (`/v1/staff/case`) shows its
lines with the reported player's and the AI check's flagged line marked, the reporters' reasons and notes, the AI
verdict and the account's strike record. Claim and Let go hold the case; Mute, Ban and Dismiss are `staffCases.js`'s
acts on that case, a Mute or Ban with its one-time click id. The ladder's next mute is chosen first.

## The Settlements tab

`staff/app/settlementsTab.js`, `settlementsModel.js`, and the service's `staffSettlement.js`. The search offers the
Bay's towns from MAPS.BSA in this browser (`eventPlaces.js`, now with each town's map id) and every town a player's
game has named (`/v1/staff/settlement/find`). The game builds the towns past the Bay itself, so the service learns
their names only from the players' games: the first board the service answers in a town, the game sends its name and
pixel once a page (`/v1/board/place`, `boardPlaces.js`). The newest word stands. A town nobody has stood in since is
not found by name.

**One town** (`/v1/staff/settlement { map, px?, py? }`) shows its live notes, hidden ones first, with Remove and
Restore (`/v1/staff/board/moderate`); the notes removed in the last 30 days, with who removed them; and the open
listings and auctions posted at its board's pixel, with Pull and Remove (`/v1/staff/market/pull`, `market/remove`).
A removed note is kept in `board_notes_removed` (migration 0230) for `REMOVED_NOTE_KEEP_S`, by every moderator's
Remove, the game's included. The next removal lets a copy past its days go, and no read shows one.

## The Create Item tab

`staff/app/itemTab.js`, `itemModel.js`. It reads the item list once (`/v1/staff/item/catalogue`). The member picks a
character by name (an autocomplete over `/v1/staff/characters { q }`), an item by name, and its group, material,
count or a letter's value where the item takes one. Enchantments come in two lists, powers and negative effects,
up to the item maker's cap. Preview asks `/v1/staff/item/give` without `confirm`: the piece, its worth, its cost
against its power, and the item law's findings. A piece the law finds is never given. Give sends the same body with
`confirm`, a reason, a note and the `seq` the preview read; any change to the form asks for a new preview.

## The Audit log tab

`staff/app/auditTab.js`, `auditModel.js`. `/v1/staff/audit { act?, target?, actor?, before? }`, 50 a page, newest
first: each row's time, act in plain words, target, who acted and their role, outcome, and a short detail line. It is
an Admin's door (`staff.js` `auditPage`), which a signed order never opens (`staff-owner`, as in `Claude-Staff.md`);
the team, invites and cuts stay an owner's.

## The Bestiary tab

`staff/app/bestiaryTab.js`, its numbers in `bestiaryModel.js`. Every enemy the game stands, the base game's and Enemy
Expansion's: its group (its loot family), how hard it is, what its body drops in each place, how good, and the metals.
Look up an enemy at a Luck, level and Renown, online or offline. Loot shows its drops. Stats shows its health,
attacks, armour, resistances and spells in a place, with an elite's, a champion's or a boss trait's modifiers. Below
stand the bestiary by group, a sortable table of every enemy, and how the place and Luck change the drop. Its grant,
`bestiary`, is an Admin's until a position names it.

**Quality as level and Luck change.** Loot also shows the chosen enemy's Magic or better, Rare or better and
Legendary chances across Luck, and, for a foe whose level is the player's, across the player's level
(`bestiaryModel.js` `qualityAcross`). The member's own Luck and level stand in each table, marked. Any other foe has
a level of its own, so the player's level does not move its rates, and the panel says so.

**Where the numbers come from.** `npm run bestiary:build` (`tools/bestiary/buildBestiary.mjs`, with `ARENA2_PATH`)
rolls every enemy through the game's own loot code many thousand times: in each place, at every ten Luck, at a dozen
levels for a foe whose level is the player's, and at each Renown stage. It reads each foe's stats off a foe built as
the game builds one, and the rules (the elite's, the champion's, the threats') from their own modules. It writes
`server-account/src/staffBestiaryData.json`, which the tab reads through `/v1/staff/bestiary` (`staffBestiary.js`).
Build again after a change to loot, foes or their rules. The rates are a grown character's: the build holds the
rarity gate open, so the tab never shows it.

**The sprites** (`bestiarySprites.js`, `bestiaryViewer.js`). The base game's come from the member's own ARENA2:
Choose ARENA2 folder on the tab keeps its palette and the enemies' TEXTURE files in the staff site's store, as the
map's files are kept. Enemy Expansion's come from the art the staff site serves for this (`public/art`,
`infra/realm/realm-page.sh`), or from the base-game record `derived.json` names. The animations, angles and frame
orders are the game's (`mobileUnit.js` `stateAnims`). Elite foe draws the look the game's shaders give an elite
(`bestiaryElite.js`, after `hitFlash.js`).

**On a developer's machine.** `npm run bestiary` (`tools/bestiary/bestiaryPage.mjs`) serves the same view with no
sign-in, on the build's file, with the sprites read straight from `ARENA2_PATH`.

## The Gathering tab

`staff/app/gatherTablesTab.js`, its view models in `gatherTablesModel.js`. The regional tables say where the rare
ores and woods and each region's own herbs grow, and how often (`Professions-Arc.md`). The tab shows the version in force
and the one that waits, an edit, what the edit changes, and the change log. Its grant, `gather-tables`, is an Admin's
until a position names it.

**The world map**, under In force, is the page's map with a region's tables beside it (`gatherMap.js`). A click on a
region, or a pick from the list, lights the region and its name and lists its ores, trees and herbs in three tables:
each resource's tier, spawn chance as a percent and as one in N, climates, and Main source, highest tier first. A herb
has its rarity and weight in place of a tier and chance. On the Bay a click reads the Bay's own regions from
POLITIC.PAK, so it needs the ARENA2 folder; past the Bay each province is one region, read as the world's grid reads
it (`regionMap.js`).

**Which tables.** The map shows the version in force: the newest saved, the code's own, or an older version from the
version door. A switch shows the edit, which follows each change. Under each kind's table come its common draws. Under
the herbs come those a patch draws there, the climate's with the region's own.

**Common draws** are what an ore or tree node takes where it draws none of its region's own: its climate's common
ores and trees, and the herbs a patch draws with the region's own (`src/net/commonNodes.js`, drawn by `commonDraws.js`), as the version in force holds them. The world
map lists them for the region's climates, each with its tier and its share on each climate. Gold is one, on the Mountain, the Rainforest and the
deserts. A Bay region's climates are read from CLIMATE.PAK over its land, so they need the ARENA2 folder. A province's
are its own zones' (`tamrielBiomes.js`); near a border a neighbour's zone reaches a little way in, on a climate the
list leaves out. A share holds on ground the game server read; elsewhere a vein stops at Silver and a tree at tier 2.
A herb's share counts every herb as in season.

**An edit** starts from the newest saved version the code takes, else from the code's own tables. Reset from Code, or
Edit from this on a version in the log, starts it again. It holds the Ore Surveyor's raise and a section for each region,
which opens to list what the region holds: its ores, trees and herbs. A region past the Bay says so. Save opens when
the edit is whole, changes something and has a note.

**A region's section** lists each resource with a box for each climate it grows on, and Take out. An ore or tree has
its spawn chance as a percent, and an ore at its tier's full chance or more is marked Main source. A herb has its
rarity and a weight from above 0 to 100. It may stand at two rarities, never twice at one. A select adds what the
region does not hold yet on no climate: an ore or wood at 0%, a herb at weight 1.

**Show only**, a box above the sections, filters them by name: each shows only the resources whose names hold its
words, case aside. A region that holds one opens, one that holds none is hidden, and a line says how many hold a match
(`gatherTablesModel.js` `regionsShown`).

**Common tables**, a card under the edit (`gatherCommonEdit.js`), edits each climate's common ores, trees and
herbs. Each entry has its tier, a weight, its share of its kind on that climate, and Take out. The weight multiplies
the entry's part of its tier's weight, from above 0 to 100: Gold at 0.5 draws half as often as another tier 4 ore. A
herb has a rarity in place of a tier, and weighs its rarity's weight times its own. A select adds a raw ore or log of
tier 1 to 4, or any herb. A table keeps one entry at
least, and a kind keeps the climates the code's own tables hold. Where a forest holds no tier 1 wood, Pine stands in
40% of its trees first, and the section says so. A version saved with no common tables draws by the code's own.

**Gem veins and Amber Trees**, a card under the common tables (`gatherGemEdit.js`, `gatherGemModel.js`), edits the gem
table (`06-Systems/Gem-Veins.md`): how many gem veins a square of each climate stands, from 0 to 4, a dungeon's chance of
its own vein, and a section for each region. A section lists its gems, each with a weight from above 0 to 100, its share
of the region's veins on each climate, and its climates. Its Amber Trees have their share of the region's trees as a
percent. A select adds a gem the region does not hold, or Amber Trees. The world map lists a region's gems under its
herbs.

**Every climate**, a panel at the top of the card (`gatherCommonAcrossModel.js`), edits one entry in every climate's
table of its kind at once, as Every region does for a region's resources. Its select names each ore, tree and herb
and how many climates hold it; a line gives its weights there and a herb's rarities. Each climate that holds it is a
bubble whose hint names its weight and share there. Set where held puts one weight in each, and Scale multiplies each
weight, refusing a result past 100. Set rarity where held moves a herb. Add where missing gives every other climate with
a table of its kind the entry, at the panel's weight. Take out everywhere keeps it where it is a table's only entry,
and says where.

**Every region**, a panel above the sections, edits one resource in all regions at once. Its select names each
resource and how many regions hold it; a line gives its chances there and the climates they share. Under it, each
region that holds it is a bubble, drawn from the edit as it stands, whose hint names its climates and chance there.
For a herb these are weights. Set where held puts one chance in each region that holds it. Scale multiplies each, so a
main source stays above a lesser one; it refuses a result past 100%. Set climates where held puts the ticked climates
in each. Add where missing gives every other region the resource at the panel's chance and climates. Take out
everywhere removes it. Each changes only the edit: the status says how many regions moved, and nothing is kept until
Save.

**The doors** (`server-account/src/staffGatherTables.js`). The read, `/v1/staff/gather-tables`, answers the change log
with who saved each version, the version the game draws by now, the code's own tables and what the tables may name:
each material and herb the bounds take, a herb with its rarity (`regionalNodes.js` `regionalTablesToSave`), found by
asking them, and each tier's chance at a main source. It lists what a common table may hold, found the same way, and
each province's climates. `/v1/staff/gather-tables/version` answers one version's tables as the code reads them.

**A save** needs a note of at most 200 characters and tables inside the bounds, and is refused where the newest
version holds them already. A herb row with a chance in place of a rarity and weight is refused at a save and dropped
at a read. Its body may be up to 512 KiB, where other staff doors keep 4 KiB. It is the next version, in force at the
first half hour 5 minutes or more after it, and writes a `gather-tables-save` row in the audit log.

## The staff site's sign-in

**Why a site of its own.** A script on the game's pages could read a staff session kept beside them. On its own site
the staff page shares nothing with the game: no game session opens it, and none of the game's scripts runs there.
The game's `/staff/` sends a browser on to the staff site (`Hosting.md`).

**Signing in** (`server-account/src/staffDiscordDoor.js`, `discordLogin.js` `staffDiscordSignIn`). The page sends
`POST /v1/staff/discord/start { challenge }` and keeps the state and its verifier in the tab. Discord sends the
browser to the service's callback, which sends it on to `STAFF_DISCORD_PAGE` with the state and a one-time pass in
the fragment. The page forgets the fragment and sends `POST /v1/staff/discord/finish { state, verifier, pass }`
once. A sign-in the game began is never taken here, and one begun here never opens a game session.

**Who it lets in.** The door is a path only where Discord signs players in and its roles are read, its settings are
whole and `STAFF_DISCORD_PAGE` is an https page; else it answers 404. Each sign-in reads Discord's word on the role anew. An
Admin (`staff.js` `staffRole`; here Discord's admin role alone, since no handle list grants a role), or a member who
holds a staff position, gets an ordinary staff session: 30 minutes idle, 8 hours at most. Here a Moderator is the
Moderator role, which is a position, and `staff_mod` makes none. Anyone else, a banned account, the suggestions
account and a Discord account no game account stands behind get `staff-login`: the door makes no account. Discord's own refusals pass
through. Every staff door asks Discord again once its word is 15 minutes old (`STAFF_DISCORD_FRESH_S`), and so does
the game for an account with a staff power.

**In the game.** A staff power holds there only in a game session a Discord sign-in opened, never one a password or
recovery code opened (`Accounts-And-Cloud-Saves-Arc.md`, A staff power needs a Discord session).

**Each act asks Discord.** An act runs on Discord's word on the role at most a minute old (`staff.js` `staffActs`,
`STAFF_ACT_FRESH_S`): any door `STAFF_READ_ROUTES` does not name, and a preview only once it is confirmed. A minute,
because Discord stops answering a member's roles for a while when asked a few times in a few seconds. A role gone
refuses the act (`staff-session`). Discord not answering refuses it as `discord-wait`: the token is kept and asked
again after a minute, and the page says to try again, not to sign in.

**The open page renews the word.** Every `STAFF_RENEW_EVERY_MS` (5 minutes) while it holds a session, the page asks
`/v1/staff/renew` as a poll (`staffDoor.js` `keepRenewed`). The service renews Discord's word with the kept token once
it is `STAFF_RENEW_AT_S` (10 minutes) old, so it never reaches the 15 past which a request waits on Discord. The poll
keeps no idle session awake: 30 minutes with no act still end it.

**Its key row.** The session rides a `staff_keys` row labelled `Discord sign-in (staff site)`. Its `pub` is
`discord-door:<account>:<handle>`, which is no key, so no extension signature opens it. An owner who forgets that key
shuts the door for that account and handle for good. `staffSession` refuses a door session the moment its account
is no Admin and holds no position, and any session on a `game-door:` key row.

**The page's side** (`staff/app/staffDoor.js`) keeps the token in the tab's session storage, so a closed tab forgets
it. A request the service answers `staff-session` forgets it, and the page asks the member to sign in again. Sign out
of staff ends the session at the service.

**Signing in again without leaving** (`staff/app/signInAgain.js`). The door tells the page when the session lapses
(`onLapse`): an answer of `staff-session` or `discord-again` (`LAPSE_ERRORS`), or a session past its 8 hours, at a
request or at the renewal. Signing out on purpose is no lapse. A red bar then stands at the top of the page, and its
Refresh opens Discord's sign-in in a small window (`begin` with `goTo`). The tab keeps the state and verifier, as
for a sign-in in the page. The Metrics read takes `discord-again` as a sign-in too (`data.js` `gateOf`).

**The window hands its pass back.** Discord sends the window to the staff page with its pass. That window began no
sign-in of its own (`pendingFor`), so it posts the pass on the `dfo-staff-sign-in` channel, which only this site's
tabs hear (`handBack`). The tab that began the sign-in says it took it (`hearBack`), trades it for a new session and
puts the bar away. Each tab that had given way to a sign-in line is made again, and the one shown reads again. The
page keeps its place and every word typed in it. With no taker within `HAND_BACK_WAIT_MS` (1.5 s), the window
finishes the sign-in itself, as a sign-in in the page does. A browser that blocks the window is told to allow it.

## Staff positions

**What a position is.** A Discord role the config names as one (`DISCORD_STAFF_ROLES`, `position:roleId` pairs). It
opens parts of the staff page. Two are powers in the game as well: `moderator` moderates and `events` is Dungeon
Master (`titles.js` `holdsDiscordPosition`). One table says what each position may see and do
(`src/net/staffGrants.js`): the service reads it to let a request through, and the page to draw only what the session
may use. A part no grant names is shut. Where Discord is the only way in, each position's role must also be one
that gets in (`DISCORD_LOGIN_ROLES`).

| Position | Its grants |
|---|---|
| Manager, Developer | Metrics, Events, Reports, Settlements, and the whole Characters tab but Transfer and Give Aurum |
| Moderator | Metrics; World chat (read), Watchlist, Struck, Banned, the list; a character's basic record and staff notes; Mute, Ban, Rename, Freeze, Sign out |
| Event Team | Metrics, Events; the Moderator's Characters cards and facts; Sign out |

**The basic record** is a character's owner, last online, playing, location, level and created. Without
`full-record` the service cuts the record to these, and the list to each character's name, level, account, playing
and created (`staffAccess.js` `answerForGrants`). The standing it keeps is only what the member's own acts ask
about, such as a ban's end for Ban. Watch and Stop watching come with the watchlist, since they change only the
member's own list. Unban, Lift mute, Unfreeze, Send in red, Add a note and Direct chat each need their own grant.

**How a request is let through** (`staff.js` `staffRoute`). A position's session opens `/v1/staff/me`, the renewal
and signing out, and every other door only where one of its grants names it (`staffAccess.js` `grantsOpening`). A
door the table does not name is shut, so a door added later stays shut to every position until it is named. A
refusal answers 403 `staff-grant` and writes a denied `refused` row. Inside a door let through, the door's own
checks see the member as a Moderator on the reports' doors (`staffCases.js`) unless they hold Reports, and as an
Admin on the rest (`actAsGranted`), on a copy of the account that is never written back. So a Moderator's Ban is a
Moderator's, never an Admin's. Every audit row names the positions, such as `moderator`.

**Where Discord's word is kept.** Each sign-in and renewal through Discord writes the position roles the account
holds to `players.discord_staff` (migration 0231), as it writes `discord_admin`. A renewal Discord refuses clears
both. The positions are read from that column against the config's pairs, so a pair moved to another role counts at
once. The column counts only where Discord signs players in.

## The Events tab

**What it shows** (`staff/app/eventsTab.js`, `eventsModel.js`). The map holds every staff event live or starting from
`/v1/staff/events`, each a marker in its kind's colour. Each has a timer: a toybox event counts to its start (`go`), an
event with an end counts to it (`ue`), and one with none runs until it is ended. The list under the map holds the same
events. A click on either shows the event: its kind, place, state, kills against its meter, an invasion's wave, its
monsters and mini boss, the boss's state, who fights and who started it. End event and Call mini boss each ask first,
then post `end` and `boss`. The list is read again each 20 seconds as a poll, so it keeps no idle session alive.

**Starting one.** The side lists Staff event, Invasion and Dragon Attack. A staff event's options are the event law's
fields, bounded as `staffEventLaw.js` bounds them: up to 12 monster kinds by name (`monsterKinds.js`, made by
`tools/eventKinds.mjs` and held to it by a test), the total, the kill meter, the mini boss, its size and its health,
whether its fall ends the event, and the minutes. The page checks the form with the law's own `staffEventFault` before
it lets Start Event, which then names the event and its place and starts it on a second press. An invasion takes a
monster family and a dragon attack takes nothing. Both post `op: 'toybox'`
(`Staff-Events.md`) and come down on a town of the Bay alone.

**Where.** The Location box searches the Bay's towns, read from the game's own MAPS.BSA in this browser
(`eventPlaces.js` `bayTownsOf`, held to `net/staffPlaces.js` by a test). Names that begin with the typed word come
first. A click on the map stands at the nearest town within `SNAP_PIXELS`. Farther from every town it is a bare spot
(`loc` -1), and the page warns that a player must stand on that exact pixel for it to run. A town past the Bay keeps its
location index in the game alone, so its authored city stands as a bare spot, with the same warning. A marker shows
the place before Start Event. The tests are `staffevents.test.js` and `staffeventtoybox.test.js`, and the mutant
records `tools/mutants/staff-events-tab.json`.

**The world's other events** (`staff/app/worldEvents.js`). The look the hub answers carries a `world` block
(`server/src/staffWorld.js`), and `/v1/staff/events` hands it to the page as `world`, with the seats' battles as
`seats`. The page may not load the relay's laws, so the hub reads each clock-run event's instants from its own law:
each lane's Dagon's Breach, the Sea Serpent, each station's ketch and the festival's starfall. It adds what only it
knows: each lane's Abyss Dungeon, the sites players agree a gate or the serpent stands at, whether either fell, and the
Elite Breaches live. A filter a kind shows or hides it on the map and in the list, and a click shows its details. Staff
watch these events and end none of them.

**Where each one stands.** A gate or the serpent stands at the site players agree on, and is listed with no place
until two agree. A ketch stands over her station's city, found among the towns the page has. A risen Abyss Dungeon
stands at the middle of its region's towns, since the hub names its region and each game finds its site. A wild
Dwarven Dragon is in the look only from its landing (the dragon law's `dragonSeedTold`), at its map cell's middle, and
the page drops one the hub said early. A town raid stands at its town where the operator pinned the raids' towns table,
and is left out where none is pinned. A seat's battle stands at its witnessed seat. Starfall says when no star falls,
and the Elite Breaches have no place: each is instanced. The lanes at rest from Abyss Dungeons are one line.

**Raising an Abyss Dungeon.** Abyss Dungeon in the side list posts `{ op: 'abyss', lane, region }`: a lane, and the
census's pick (-2), its great cities (-1) or a region of that lane's own (`Staff-Events.md`). It rises now, with no
rest or province's turn to wait for. It is refused while one stands on that lane, in a region with no town to rise by,
or off the lane's regions. The tests are `staffworld_relay.test.js` and `staffworld_page.test.js`, and the mutant
records `tools/mutants/staff-world-events.json`.

## The Settings tab

**What it shows** (`staff/app/settingsTab.js`, its model `settingsModel.js`). `POST /v1/staff/config`
(`server-account/src/staffConfig.js`) answers five groups it changes and three it only shows. Each setting comes with
its value, where that value comes from, and the input it takes. Under each row the page shows what it controls, then a
line for each value saying what that value does, the one in force marked, then what it does unset (`valueLines`). The
words are the service's: `server-account/src/staffSettingDocs.js` for the relay, the realm, Jewelcrafting and the limits,
`restartSettings.js` for the settings read at start, and the `shown*.js` lists for the rest.

| Group | Kept by | Changed by |
|---|---|---|
| Relay | the hub's settings (`src/net/relayCfg.js`), over each one's Worker var | an `rcfg` order through the law door (`server/src/relaySettings.js`) |
| Realm | `realm_config` rows `budget`, `progress` and `dungeons` (the day's dungeon odds, `03-World/Dungeon-Day-Rolls.md`) | `setBudgetConfig`, `setProgressConfig` and `setDungeonOdds`; the developers' realm doors use the first two too |
| Jewelcrafting | `realm_config` rows `jewel:<part>`, one a part an Admin has changed (`src/net/jewelParts.js` names the parts and where each starts) | `setJewelPart` (`server-account/src/jewelParts.js`) |
| Status limits | `staff_limits`, one row a status metric | the status page's own limit setter |
| Needs a restart | the box's env files and each server's config, read at start | the box's settings door (`infra/realm/settingsDoor.mjs`), which restarts the servers that read it |
| Read only: account service, relay, game server | the same files, units and configs, read at start | nothing on the page: a redeploy |

**The Jewelcrafting switches.** Each part of the Jewelcrafting release has one. It is `on` for everyone, `dev` for
developers and Admins only, or `off` for everyone. The gems that enemies drop have a share instead, from 0 to 100 per
cent of the odds before the release. A part reads its own switch where it decides something, so a change works at once
and with no restart. Each special gem has a switch of its own, `on` or `off`: one that is off stays in its socket and
does nothing. The move to the Jewelcrafting
profession has no switch, because it changed saved characters once.

**What the read-only groups hold** (`server-account/src/shownSettings.js`). Every other value the three servers read
from their environment: addresses, ports, process counts, folders, keys, the staff and title lists, Discord, Patreon
and the shop. Each sits in the group of the server that reads it first, with its value as that server runs it. The
account service reads its own; the box's settings door reads the rest (`Hosting.md`). A row has no input and no
button, and the service refuses a save to one (`config-locked`).

**Secrets stay on the box.** A secret's row says only set, unset, or not readable here. The service never puts its
value in an answer, and the door never sends it. A name set on the box that no list describes still gets a row, with
its value hidden, since it may be a secret. Without a door, the relay's and the game server's groups read
`unread`.

**Every name is listed.** `shownsettings.test.js` holds each name the servers read, their Worker configs hold or
`realm-stack.sh` sets to some list on the tab, or to `NOT_SETTINGS` (a binding or a tool's switch). A name added
later fails it until it is described.

**What needs a restart holds.** The account service's switches: how players sign in, the value groups' modes, the
chat reviewer and Claude as staff with their daily calls, the sign-in line's pace, customs, the census backfill, the
towns, and each feature opened off, dev or on. The relay's: the homes, the hand-over law, what a home keeps unproved
and the chat shards. The game server's: who runs a dungeon's monsters, a foe's spells and a held foe's swings, how far
its rooms reach, the health count and its bank, rises, spawn grants, a page's own numbers, far stands, placements, the
cell pace, its room memory, event asks and the movement leeway. The game server stops its start on a value it cannot
read, so each value the page offers is held to its server's own reader.

**Saving.** `POST /v1/staff/config/set { system, key, value }` is an Admin's alone, asked in the route as well as at
sign-in, for every group. The page asks nothing of the service unless its session is an Admin's. A value is
checked by its setting's own law. Every save is written in the staff audit log: `config-set`, or a limit's own
`limit-set`, and a refused save as a failed `config-set` with why. A relay or restart save's row is written before the
far side is asked; one it refused or never answered gets a second row, `config-set-unsaid`. A relay setting the hub
refuses comes back as `{ ok: false, refused }` in the hub's own words. A relay setting's `null` hands it back to its
var, after the page asks.

**A setting read at start.** Save first shows which servers it restarts and what that does to the players online.
Only Save and restart sends it, with `restart: true`; without it the service answers `config-restart`, and a signed
order is refused (`config-order`). The service
asks the box's settings door (Hosting.md), which writes the value into each env file that holds it, answers, then
restarts those servers, one save at a time (`config-busy`). `null` takes the line out again, back to the deploy's
word. While the door restarts, the group reads `restarting` and stays read only. The page asks every five seconds
until the service answers and the restarts are done.

**What stays read only.** A box without the door, a door that does not answer, and two locked settings stay read
only, each saying why: `DISCORD_LOGIN` could shut the Admin out of this page, and the relay's config follows
`GS_FOES` only at a deploy. A setting no file on the box holds shows the deploy's value under the file, such as
`GS_FOES` from the game server's unit.

**The relay's order** is `{o:'rcfg', s, rw, rk?, rv?}` (`src/net/identityToken.js` `mintRelayCfgOrder`). `look`
answers each setting the hub holds and the var beneath it. `set` keeps one through `setRelayCfg`, the walk the
`/relay` frame takes too. A value is bounded by its bytes in the order (`RELAY_CFG_ORDER_VALUE_BYTES`), so the order
fits the law door. A set's replay is refused, and the hub takes `RELAY_CFG_SET_BURST` sets at once, then one a second.
A relay that knows no such order answers 403, which the page shows as a relay a version behind.

**Two settings live twice.** `ownMode` and `eventKills` are the relay's, and the account service reads its own
`OWN_MODE` and `EVENT_KILLS` at start. Both rows say to change both.

## Tests

`staffconfig.test.js` holds the Settings routes, the real settings door behind them included,
`relaysettings_relay.test.js` the relay's order and its refusals, `staffsettings_page.test.js` the tab's view models,
`settingsdoor.test.js` the door's key, files, restarts and look, `restartsettings_law.test.js` each restart setting's
values against its server's reader, and `shownsettings.test.js` that every name is listed. `staffdiscorddoor.test.js` holds the sign-in, and
`staffstruck.test.js` the struck list and a Strike's length, and `staffpanel3realm.test.js` the holds standing now.
`stafftradeholds_page.test.js` holds the Trade holds card. `staffcharacters.test.js` holds the Characters routes,
Hold, Release and Revoke, and the gold and silver acts, and `staffaurum.test.js` Give Aurum. `staffcharacters_page.test.js` holds the tab's view models,
its door against a made-up service, and its made-up answers. `model.test.js` holds Players online. `continent.test.js`
holds the map's reads, its lines and its names, and `arena2pick.test.js` the chosen files. The mutant records are
`tools/mutants/staff-discord-door.json` and
`tools/mutants/staff-characters.json`, `tools/mutants/staff-settings.json` and `tools/mutants/staff-sign-in-again.json`.

`staffpositions.test.js` holds the positions: their table, the door, the grant gate, the cut record and a role
taken away, and `staffpositions_page.test.js` the page's side. `staffportal.test.js` holds the per-act Discord check,
the audit log's Admin door, the town naming and the Settlements doors; `boardplace_client.test.js` the game's naming and the pink staff line. The page's tabs are held by
`staffmoderation_page.test.js`, `staffreports_page.test.js`, `staffaudit_page.test.js`,
`staffsettlements_page.test.js` and `staffitem_page.test.js`. `staffcards_page.test.js` holds the folds, where a hint stands and
the Metrics tab with no metrics; `staffchat_page.test.js` the chat box's Enter and kept place; `staffsignin_page.test.js`
signing in again without leaving the page.

`staffgathertables.test.js` holds the Gathering doors, `staffgathertables_page.test.js` the tab's view models and
made-up answers, and `gathergems.test.js` its gem table. Their mutant records are `tools/mutants/staffGatherTables.json`
and `tools/mutants/gem_veins.json`.
