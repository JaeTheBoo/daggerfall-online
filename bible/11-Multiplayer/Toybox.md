# Toybox

The staff's own tools in one window. A developer or a moderator types `/toybox` in the chat; offline play has no chat,
so there the `/` key opens a one-line command bar that takes the same line. Anyone else gets the chat's own "unknown
command", and offline the key does nothing for them. It is staff work: no player patch notes describe the
window itself, though players do meet its invasions and dragon attacks.

## How it works

**Who.** Online, the `dev` or `mod` glyph the account service signs (`server-account/src/titles.js` `glyphsOf`, from
`DEVELOPER_HANDLES` and the moderators), `TOYBOX_GLYPHS` in `src/systems/toybox/toyboxLaw.js`. Offline the toybox is self-contained and asks no server anything, so no service can say who is a
developer: it opens on a local build (`npm run dev`) alone, and a production page offline has none. Every act that
reaches another player is checked again by the relay or the account service. Losing the glyph closes the window and
turns Ghost and No-Clip off.

**Developers' tools.** Invincible, No-Clip, Ghost, Teleport, Summon and Create Item are a developer's alone
(`TOYBOX_DEV_ONLY`, `mayToyboxOption`). A moderator's window shows them greyed, with the tip "Developers only.", and a
press does nothing. The doors behind them refuse a moderator too. The account service refuses a moderator's grant, the
relay refuses a moderator's ghost, and Summon and To Player keep their own rules, which leave a moderator out.
Invincible, No-Clip and Open Map make no call to a server. They are this machine's, gated by the signed glyph, and a
moderator's frame turns No-Clip and Ghost off. A moderator keeps Invasion and Dragon Attack.

**The window** (`src/ui/toybox/toyboxWindow.js`). Semi-transparent, moved by its title bar, closed by its X or Escape.
Toggles stay lit while on. Summon is greyed offline, because no other player is there to bring.

| Option | What it does |
|---|---|
| Invincible | `/god`: no damage reaches the developer |
| No-Clip | flies through the world at `NOCLIP_RUN_MULT` times their running speed, no collision (`src/player/noClip.js`) |
| Ghost | unseen by every player but developers and moderators; drawn faint on their own screen and to staff |
| Teleport | a popup: Open Map is the world map as a portal stone opens it, its button "Teleport" and the arrival instant; To Player goes to where a named online player stands (`/tp @player`'s path), greyed offline |
| Summon | brings a named online player in front of the developer (`/tpa`'s path); an admin's or the Shadow Fang's alone |
| Invasion | stages a siege of a city by a family of foes |
| Dragon Attack | calls the world's Dwarven Dragon down on a city |

**Ghost** (`server/src/staffGhost.js`). The developer's socket sends `ghost`; the relay takes it only from a `dev`
glyph. While on, its poses, its place in rosters and counts, and its joins and leaves reach only sockets whose glyphs
hold `dev` or `mod`. Everyone else sees a leave when it turns on and a join when it turns off. The hub's search and
World list, chat channels and friends' presence do not hide a ghost yet.

**Item Maker.** Not in the toybox: it is a page of the Staff Panel for Admins alone (a Moderator is refused)
(`server-account/src/staffItemMaker.js`). `/v1/staff/maker/catalogue` serves the form's tables from the game's own data
(`src/systems/toybox/toyboxMakerCatalogue.js`). `/v1/staff/maker/make` previews a piece, or with `confirm: true` sends it
to a player's post through `grantItem` (`server-account/src/devToybox.js`). Each grant is audited as `toybox-give`, door
`panel`, and a refusal is audited as failed. One maker mints every piece: `buildToyboxItem`
(`src/systems/toybox/toyboxItem.js`). It uses the game's own producers and holds the piece to the item law. A piece the
law finds is refused.


**Special Effects** (`src/systems/toybox/toyboxSpecial.js`) are laid as the loot doors lay them. Set bonuses: any set's
membership at a chosen stage; an Aetheric set whose record is this template makes that record. Special moves: the
family's techniques, and the Legendary and Gilded records the piece may be. Special effects: the bonuses a found Rare
of its group can roll, and a weapon's Sigil. A piece with them and no record is a Magic piece, or a Rare when asked.

**Ladder marks** (`src/systems/toybox/toyboxExtras.js`). A curse (a Rare or a Legendary) or Damned (a Legendary weapon)
brings a drawback and one extra number line. Exalted (a Legendary) brings one extra line. The extra line is in the top
half of its tier's band and never repeats a held line. An imprint (a Rare) is a Legendary's power the piece can use.
Sockets hold up to the piece's size, each empty or a gem. A sigil takes a party and xp inside the sigil law's bounds. A
Legendary's own lines may be set below their record's value.

**Invasion and Dragon Attack** are staff events the toybox stages through `/v1/dev/event`
(`server-account/src/devEvents.js`), or through the local runner offline (`src/systems/toybox/localToyboxEvents.js`).
A developer or a moderator stages them. Every screen is told, the city is marked on the map with a countdown, and nothing stands for `TOYBOX_EVENT_WAIT_MS`
online or `TOYBOX_EVENT_WAIT_OFFLINE_MS` (a minute) offline. An invasion's purple mark reads "Invasion in 0:42", then
"Invasion Active". Online the relay hosts the invasion as it hosts Dagon's Breach: its city's cell owns every foe's
health and judges every blow first. Offline this machine runs the same brain for the one player. Its waves, rising
boss and rewards are in `Staff-Events.md`. Near its city a side panel counts the waves left, as the Starfall's does.
The risen boss has the gate's bar with three phases, and its blows are telegraphed on the ground. They run whether or not the Raiding Parties mod is on.

**A moderator's allowance.** Each day a moderator may stage at most `INVASION_DEV_ALLOWANCE` invasions and
`DWEOMER_DRAGON_ALLOWANCE` dragon attacks. These are the service's variables in `server-account/wrangler.toml`, 5 and 2,
read by `toyboxEventAllowance`. The count is server-wide: every moderator's stagings of the kind since the UTC day began.
Past it the service answers `event-limit` (429) before it asks the relay, and the popup says "Limit has been reached
today." A developer has no allowance. A staging the relay did not take counts nothing.

**Who ran it.** Every staging, a developer's or a moderator's, is a row of `user_ran_events`: the event, the account,
its name, its role, its kind, its city, when, and `staged` or `failed`. Unlike `staff_events` and the staff audit, it is
kept for good. The allowance's count is read from it, in the same statement that writes the row, so two moderators at
once cannot both take the last place.

**No reward for the moderator who staged it.** A moderator's event names their account (`nr`). The hub keeps it and
strips it from every book a game hears (`staffEventForGame`). An invasion's earners leave that account out
(`staffEventEarned`), so it gets no receipt and holds no place on the board. A called dragon's fight keeps it, its cell
signs that account no receipt, and the hub signs it no party share. Without a receipt there is no hoard, no tame and no
kill counted. A relay that drops `nr` is treated as an old one: the event is ended there at once. A developer's event
names nobody, and a developer is paid as any fighter is.

**Dragon Attack** calls the world dragon, not a raid boss: at `go` a real Dwarven Dragon lands at the city, with its own
roost, fight, blows, receipt, hoard and tame (`Dwarven-Dragon.md`, "A called dragon"). Online the relay hosts it; offline
this machine runs the relay's own brain for the one player, and the hoard comes with no claim and no tame.

Its orange mark reads "Dragon Attack in 0:42", then "Dragon Attacking for 39:10". The event ends with its dragon: when
it falls, or the moment it leaves unslain. Its mark and Timers row go with it.

**The city's guards** treat both fights as a raid. While I stand at a live invasion (its side panel up), or a dragon's
fight is on my street, `raidHere` in `src/scenes/cityGuards.js` answers true. My blows pass the town's walkers and
guards by, so a stray swing is no Assault or Murder and calls no watch. A natural dragon fought in a town counts too.

## Rules

- Developers and moderators only; the relay and the account service each check the glyph again. A moderator has
  Invasion and Dragon Attack alone, within the day's allowance; Invincible, No-Clip, Ghost, Teleport and Summon are
  greyed for them (`TOYBOX_DEV_ONLY`). A moderator has no chat `/tp` or `/tpa` either (`isStaff`, `staffPullAllowed`).
- The moderator who staged an event gets no reward from it.
- Every staged event writes a staff audit row. Every item grant (Staff Panel only) writes one too, refusals included.
- A granted piece passes the item law; a piece the law finds is refused.

## Code and tests

- `src/systems/toybox/toyboxLaw.js` - the options, the gate, the constants and the lines
- `src/net/invasion/invasionBrain.js`, `server/src/invasionFights.js`, `src/systems/toybox/localInvasion.js`,
  `src/scenes/invasionField.js` - an Invasion's fight, hosted by the relay's cell or offline by this machine, and drawn
- `src/net/invasion/invasionBlows.js`, `src/scenes/invasionMarks.js`, `src/ui/toybox/invasionHud.js`,
  `src/ui/toybox/invasionTracker.js` - its boss's phases and telegraphed blows, its side panel and its bar
- `src/systems/dragon/calledDragons.js`, `src/systems/dragon/localDragonFights.js` - a Dragon Attack as the world dragon,
  and its fight offline
- `src/scenes/toyboxHost.js`, `src/scenes/toyboxWorld.js` - the window's host and its wiring into the world
- `src/ui/toybox/`, `src/ui/offlineCommandBar.js` - the window, popups and the offline bar
- `src/systems/toybox/toyboxItem.js`, `src/systems/toybox/toyboxSpecial.js` - the item maker and its special
  effects (`test/systems/toyboxitem.test.js`)
- `test/scenes/toyboxworld.test.js`, `test/scenes/toyboxhost.test.js`, `test/server/staffghost.test.js`,
  `test/server/devtoybox.test.js`, `test/server/toyboxevent_relay.test.js`, `test/server/toyboxunrewarded.test.js`, `test/systems/toyboxdragon_local.test.js`, `test/server/dragon_called_relay.test.js`
