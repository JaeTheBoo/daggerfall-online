# The staff page

The staff page is `/staff/` on the game's site (`staff/index.html`, `staff/app/`). It reads the account service the
game's page reads, with this browser's game sign-in. It has two tabs, Metrics and Actions. It is staff work: no
player patch notes describe it. The service's side of the metrics is `Staff-Metrics-Service.md`.

## How it works

**Who gets in.** The page asks `GET /v1/metrics/now` first. A developer (`titles.js` `isDeveloper`; on the beta, the
Discord role Aedra) gets both tabs. An account the metrics refuse with `staff-admin`, or a service that keeps no
metrics, gets the Actions tab alone, which asks its own door. With no game sign-in the page shows one line and a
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

**The Actions tab** (`staff/app/actionsTab.js`) lists, each row with the acts it offers (`actionsModel.js`):

| Card | Route | Acts | Who |
|---|---|---|---|
| Find a player | `/v1/staff/strikes` | Mute, Ban, Unban, Lift mute | staff |
| Players with strikes | `/v1/staff/struck` | Mute, Ban, Unban, Lift mute | staff |
| Banned | `/v1/staff/banned` | Unban | staff |
| Copied items | `/v1/staff/contested` | Check trail, Remove | Admins |
| Characters on hold | `/v1/staff/trade-holds` | Lift hold | Admins |

Each act is the staff panel's own route, so the service checks it and writes it in the staff audit log. Remove
shows the piece first, then takes it with a reason and a note. The service keeps it 30 days. Remove is offered only
after a trail check is written, as the service asks.

**The struck list.** `POST /v1/staff/struck { from? }` answers `{ players: [{ id, name, handle, strikes, lastAt,
lastKind, mutedUntil, bannedUntil, banForever, next }], next }`. It lists every account with a strike standing, as
`sanctions.js` `strikesOf` counts them: a mute or a ban inside the strike window, none voided. The account struck most
lately comes first, 25 a page, paged by `lastAt:id` as the Banned list is. Moderators and Admins read it.

## The game door

**The tab's staff session.** The tab opens a staff session at `POST /v1/staff/game-door`, with the game session in
`Authorization: Bearer` (`server-account/src/staffGameDoor.js`). The door is a path only while `STAFF_GAME_DOOR` is
`on`. Shut, it answers 404 as any unknown path does. The service answers it inside the game's ladder, so the ban,
freeze and Discord gates come first. An account the staff lists name (`staff.js` `staffRole`) gets an ordinary staff
session: the role asked again on every request, 30 minutes idle, 8 hours at most. Every other account gets
`staff-login`, and so does Claude's own account.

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

## The Events tab

**What it shows** (`staff/app/eventsTab.js`, `eventsModel.js`). The map holds every staff event live or starting from
`/v1/staff/events`, each a marker in its kind's colour. Each has a timer: a toybox event counts to its start (`go`), an
event with an end counts to it (`ue`), and one with none runs until it is ended. The list under the map holds the same
events. A click on either shows the event: its kind, place, state, kills against its meter, an invasion's wave, its
monsters and mini boss, the boss's state, who fights and who started it. End event (after a confirm) and Call mini boss
post `end` and `boss`. The list is read again each 20 seconds as a poll, so it keeps no idle session alive.

**Starting one.** The side lists Staff event, Invasion and Dragon Attack. A staff event's options are the event law's
fields, bounded as `staffEventLaw.js` bounds them: up to 12 monster kinds by name (`monsterKinds.js`, made by
`tools/eventKinds.mjs` and held to it by a test), the total, the kill meter, the mini boss, its size and its health,
whether its fall ends the event, and the minutes. The page checks the form with the law's own `staffEventFault` before
it lets Start Event. An invasion takes a monster family and a dragon attack takes nothing. Both post `op: 'toybox'`
(`Staff-Events.md`) and come down on a town of the Bay alone.

**Where.** The Location box searches the Bay's towns, read from the game's own MAPS.BSA in this browser
(`eventPlaces.js` `bayTownsOf`, held to `net/staffPlaces.js` by a test). Names that begin with the typed word come
first. A click on the map stands at the nearest town within `SNAP_PIXELS`. Farther from every town it is a bare spot
(`loc` -1), and the page warns that a player must stand on that exact pixel for it to run. A town past the Bay keeps its
location index in the game alone, so its authored city stands as a bare spot, with the same warning. A marker shows
the place before Start Event. The tests are `staffevents.test.js` and `staffeventtoybox.test.js`, and the mutant
records `tools/mutants/staff-events-tab.json`.

## Tests

`staffgamedoor.test.js` holds the door and the struck list. `staffactions.test.js` holds the tab's view models, its
door against a made-up service, and its made-up answers. `model.test.js` holds Players online. `continent.test.js`
holds the map's reads, its lines and its names. The mutant records are
`tools/mutants/staff-game-door.json`.
