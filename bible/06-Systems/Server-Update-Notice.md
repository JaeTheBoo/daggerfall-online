# Server Update Notice

When we push an update, an online player is told in chat. There are three kinds of word. A deploy that restarts the
relay or the game server tells every player before the restart and again once it is done. The relay (`server/`)
restarts when its version changes, which drops every socket at once. The build (the client on GitHub Pages) changes
on every merge to main, and a tab left open keeps running replaced code until a deleted chunk breaks it. The player
meets a line in each chat tab that shows system messages, and with **Automatic updates** on, a one-minute warning
and then a reload screen.

## How it works

### A restart told ahead and told done

`realm-stack.sh` names what it is about to restart: the relay is the Relay; the game server and the account service
are the Server; both together are both. After the relay's hold, it asks the relay's door `/v1/restart` with
`{ s, w }`: `s` the seconds ahead (`RESTART_TELL_S`, 60 by default) and `w` what restarts. When anyone is on, it waits
those seconds, then restarts. Once every service answers again, it asks the door with `{ done: true, w }`.

The door takes the vault's key, which only the box holds (`server/src/restartNotice.js`). It hands each word to the
hub, which sends every named socket `{ t: 'restart', s, w }` or `{ t: 'restarted', w }`. A restarted relay dropped
every socket, so the hub keeps the done word for `RESTART_DONE_HELD_MS` and sends it to each socket that joins.

### What the page says

The link turns each frame into a red line in each chat tab that shows system messages, in the player's language
(`src/net/restartSoon.js`):

- before: "The Server is being updated, there may be a disruption in service." (or the Relay, or the Server and Relay)
- after: "The Server has been updated." (or the Relay, or the Server and Relay)

The checkpoint clock saves a realm character at once on the first word and shows both lines on the HUD
(`onlineCheckpointClock.js`). A page says the done line once, and only if it heard the first word within
`RESTART_TOLD_KEEP_MS`. So a page that opened after the restart, or rejoined in the hold, says nothing more.

### The relay's version

Live's relay restarts only when its code moves (`Hosting.md`, What a deploy restarts), and its code moves only with
`RELAY_VERSION` in `src/net/wire.js` (`test/net/relayversion.test.js`).

The relay puts its version (`v`) on both welcomes, the place room's and the chat channel's, so every socket hears it.
`relayVersionSeen` (`src/net/updateNotice.js`) remembers the versions heard in a set (`RELAY_SEEN_MAX`). The first
version a page hears is a baseline; only a later, different one is news, and the line is `relayRestartText`. A set
means several sockets re-welcomed by one deploy never notify twice. On a page told a restart ahead, a new version is
`ahead` and silent: the done word says it.

### The build

`BUILD_TAG` is stamped into the bundle and into every built page's `<meta name="build-tag">`. While online, the client
polls the live page every `BUILD_POLL_MS` (`fetchLiveBuildTag`, `buildTagOf`) and compares it directly
(`buildUpdateSeen`). Every page in a browser also asks on that rhythm from its start, online or not, for the Update
button (below). One request answers both inside `BUILD_ASK_KEPT_MS` (`askLiveBuildTag`). `tools/verify-deploy.mjs`
reads the tag with the same `buildTagOf`.

- **Automatic updates off** (the default; `uiPrefs` `autoUpdates`): a new build is said once in chat, the Update
  button shows, and nothing reloads until the player presses it.
- **Automatic updates on**: `src/ui/updateScreen.js` gives a chat line and a banner for `UPDATE_WARN_MS`, then a screen
  that cannot be closed covers the game, the character is checkpointed, and the page reloads after `UPDATE_SCREEN_MS`.
  A death screen or a duel holds it for at most `UPDATE_HOLD_MAX_MS`.

The desktop app plays its own copy and updates through its launcher, the Update button or File > Restart to Update. A
lazy chunk deleted by a deploy still reloads the page (`src/systems/staleChunk.js`).

### The Update button

The button shows only while an update is downloaded and ready to put in place (`src/systems/updateReady.js`). In a
browser that is a build on the site other than the page's own. A rollback to the page's build takes the button away.
In the desktop app it is an update the app holds whole and can apply itself, told with its `kind`: `game` (a version
of the game), `code` (the shell's code pack) or `installer` (an installer or a swap). An update the player downloads
by hand shows no button.

A press goes through `applyReadyUpdate`:

- A fight, a death screen or the Succession holds it, the same hold as the forced update (`updateHeld` in the world).
- The game saves first, through what the world registered (`registerUpdateSave`). Online that is the checkpoint, waited
  on for at most `UPDATE_SAVE_WAIT_MS`. Offline it is the QuickSave slot F9 writes, which is the newest save, so the
  front door's Continue loads it after the reload. Where the game cannot save, nothing reloads.
- The unload guard stands down. A browser reloads the page. The app's `applyUpdate` reloads the page onto a game
  version and restarts for the rest (`restartForUpdate`). A shell without `applyUpdate` restarts for every kind.

The plaque's words follow the press: Saving, then Reloading or Restarting, or why it did nothing
(`src/ui/enhanced/enhancedUpdate.js`).

### A notice is a line nobody sent

A notice is drawn with no name and no tag, as a system line or as the server's red line. The flag never travels on the
wire: the session builds each chat line field by field, and a red line is known by its frame type alone. So a relay or
a player cannot forge a notice by a name like "Server". The notice is one line, in each tab that shows system messages.

### The chat's receiving gate

A client also gates the chat lines it receives, at the rate an honest relay spends on one room (`CHAT_ROOM_HZ_MAX`), so
a hostile relay cannot flood away the chat history (`CHAT_KEEP` lines). A restart's first word takes its line from the
same budget.

## Rules

- A server restart notice in chat whenever we push server updates (Mac).
- A restart of the server or the relay is told before it and when it is done, in the owner's words (the owner).
- Automatic updates are off by default; players are not forced out of the game (the owner).
- The Update button is hidden while the client is up to date, and shows only when an update is downloaded and ready
  to apply (the owner).
- On the front door the Update button stands left of the profile mark, 14px clear of its frame (the owner).
- A version first heard is a baseline, never news.
- Pins about the relay's version ask `relayVersionAtLeast(n)` (`test/relayVersion.mjs`), never an exact version, so a
  later bump does not break them.

## Code and tests

- `src/net/updateNotice.js` - the version and build detectors and their notice text
- `src/net/restartSoon.js` - the restart's two words, their lines, and the page's memory of the first
- `server/src/restartNotice.js` - the relay's door and the hub's two frames
- `src/ui/updateScreen.js` - the warning and the reload screen
- `src/systems/updateReady.js` - the update ready to put in place, and the Update button's press
- `src/ui/enhanced/enhancedUpdate.js` - the Update button's plaque on the front door and the pause face
- `src/systems/staleChunk.js` - reload on a deleted chunk
- `infra/realm/realm-stack.sh` - the box's deploy: what restarts, and the two words around it
- `test/server/restartnotice.test.js` - the door, the hub's hold, the page's lines and their order
- `test/net/srvn_updatenotice.test.js` - the detectors, the system line, the receiving gate
- `test/ui/updatescreen.test.js` - the update screen and the switch
- `test/ui/updatebutton.test.js` - what makes an update ready, the press, the plaque on both faces, the app's door
- `test/relayVersion.mjs` - the monotonic version check
