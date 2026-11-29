# The staff page

The staff page is `/staff/` on the game's site (`staff/index.html`, `staff/app/`). It reads the account service the
game's page reads, with this browser's game sign-in. It has three tabs: Metrics, Events and Characters. It is staff work: no
player patch notes describe it. The service's side of the metrics is `Staff-Metrics-Service.md`.

## How it works

**Who gets in.** The page asks `GET /v1/metrics/now` first. A developer (`titles.js` `isDeveloper`; on the beta, the
Discord role Aedra) gets every tab. An account the metrics refuse with `staff-admin`, or a service that keeps no
metrics, gets the other tabs alone, which ask their own door. With no game sign-in the page shows one line and a
link to sign in.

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

**The map** (`staff/app/mapView.js`) draws Tamriel as the player's game draws it, from what the game kept in this
browser. Past the Bay it reads the game's own trace (IndexedDB `dfo-tamriel-boot`, read only; `continent.js`). It
draws the coast, the province borders and the names with the held map's own functions (`src/ui/tamrielTracedLines.js`),
and names a place past the Bay from the trace. Inside the Bay it reads `WOODS.WLD`, `CLIMATE.PAK` and `POLITIC.PAK`
from the game's store (`bayLand.js`): the game's water rule, and each region's dashed border and name. A browser that
never opened the game draws the authored shape, and the map says it is a sketch. Dots and rooms stand under the
servers' own fit either way. The region a POLITIC.PAK value names is `src/formats/politicRegion.js`, held to
`MapsFile.getRegionIndexAt` by a test, because the relay bundles `mapsFile.js`.

**The Characters tab** (`staff/app/charactersTab.js`, its models in `actionsModel.js`) lists the characters in play now,
and every other one behind its toggle, with a search by character or account name. A character's page reads:

| Part | Route | What it holds |
|---|---|---|
| Record | `/v1/staff/character` | owner, last online, playing, place, levels, class and race, gold, wealth, renown, the account's silver, strikes, standing, trade hold |
| Trends | `/v1/staff/character/trends` | gold and level by hour (the character's), renown by hour and silver by day (the account's), up to 30 days |
| Items | `/v1/staff/character/items` | every piece in every list, named, with its hover card, and the pieces on hold |
| Actions | the panel's own routes | Ban, Mute, Freeze and their lifts, Message, Sign out, Trade hold and its lift, Remove gold, Remove silver |

The list is `/v1/staff/characters { inactive?, q?, from? }`, 50 a page, on migration 0228's two indexes: the seated by
their seat, the rest by their last save. Silver is the account's Marks, so its graph and its removal are the account's.

**Hold, Release and Revoke** are Remove's own walk (`staffRealm.js`). Hold takes the piece out of the save, so it is
unequipped, and keeps it until Release (`HOLD_KEPT_UNTIL`, which no sweep reaches). Release puts it back unequipped,
and only a hold. Revoke shows the piece, then removes it for good: its row lapses at once, so no Put back finds it, and
its ledger row stays taken by staff. Revoke asks the trail Remove asks.

**Remove gold and Remove silver** (`staffCharacters.js`). Remove gold lowers the purse through the record's own write,
never below nothing, and writes a finding. Remove silver writes one `staff-remove` line to the Marks ledger, never more
than the balance. Every door here is an Admin's, asked on each request, and writes its audit row.

**The struck list.** `POST /v1/staff/struck { from? }` answers `{ players: [{ id, name, handle, strikes, lastAt,
lastKind, mutedUntil, bannedUntil, banForever, next }], next }`. It lists every account with a strike standing, as
`sanctions.js` `strikesOf` counts them: a mute or a ban inside the strike window, none voided. The account struck most
lately comes first, 25 a page, paged by `lastAt:id` as the Banned list is. Moderators and Admins read it.

## The game door

**The tab's staff session.** The tab opens a staff session at `POST /v1/staff/game-door`, with the game session in
`Authorization: Bearer` (`server-account/src/staffGameDoor.js`). The door is a path only while `STAFF_GAME_DOOR` is
`on`. Shut, it answers 404 as any unknown path does. The service answers it inside the game's ladder, so the ban,
freeze and Discord gates come first. An Admin (`staff.js` `staffRole`; on the beta, the Discord role Aedra) gets an
ordinary staff session: 30 minutes idle, 8 hours at most. A Moderator gets `staff-admin`, every other account and
Claude's own get `staff-login`, and `staffSession` refuses a door session the moment its account is no Admin.

**Its key row.** The session rides a `staff_keys` row labelled `game sign-in (staff page)`. Its `pub` is
`game-door:<account>:<handle>`, which is no key, so no extension signature ever opens it. An owner who forgets that
key in the panel shuts the door for that account and handle for good, as a forgotten extension key stays shut.
A rename makes a new row, as a new handle needs a new key.

**The page's side** (`staff/app/staffDoor.js`) keeps the token in the tab's session storage, so a closed tab forgets
it. A request the service answers `staff-session` opens the door once more and asks again. Sign out of staff ends the
session at the service.

**Why the beta alone opens it.** The staff panel's sign-in asks a password, a key its extension holds and an owner's
invite, because a game session lives a year in a browser. On the beta, Discord is the only way in and a Discord role
makes an Admin, so the door trusts that sign-in. `infra/beta/betaConfigs.mjs` writes `STAFF_GAME_DOOR = "on"` into
the beta's account config, and stops if the live config names it. Live never sets it.

## Tests

`staffgamedoor.test.js` holds the door and the struck list. `staffcharacters.test.js` holds the Characters routes,
Hold, Release and Revoke, and the gold and silver acts. `staffcharacters_page.test.js` holds the tab's view models,
its door against a made-up service, and its made-up answers. `model.test.js` holds Players online. `continent.test.js`
holds the map's reads, its lines and its names. The mutant records are `tools/mutants/staff-game-door.json` and
`tools/mutants/staff-characters.json`.
