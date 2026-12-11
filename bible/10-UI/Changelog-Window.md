# Changelog window

The **Patch Notes** window tells players what each update changed, in the words of the pull requests that made it.
It opens by itself once after a new update, over the front door after the intro, in a browser and in the app alike.
The **Patch Notes** plaque in the front door's foot opens it again.

## How it works

**The file.** `scripts/patchNotesFeed.mjs` writes `patch-notes.json` into each page built for players, beside the
game's own page, and never into the tree. It reads the newest first-parent commits (at most `FEED_COMMITS_MAX`). Each
one that merged a pull request is an update: the build's own number (`scripts/updateNumber.mjs`) less one for each
commit back. Its notes are the pull request's `## Patch notes` sections, taken as the desktop release takes them
(`scripts/desktopRelease.mjs` `patchNoteSections` and `notedPullRequest`): merged, opened by one of `NOTES_AUTHORS`,
cut at `NOTES_MAX`. The file keeps at most `FEED_UPDATES_MAX` updates and `PATCH_NOTES_MAX_BYTES`.

**GitHub.** One request lists the newest pull requests with their descriptions, newest by when they were opened
(`PULLS_LISTED`): a merged pull request is often edited later, so newest by edit leaves recent merges out. A merge the
list does not hold is asked for alone, at most `SINGLE_ASKS_MAX` times. The repository is public, so the box needs no
token. The release sends its own.

**The shape.** `src/systems/patchNotesFormat.js` is the file's one table. The feed cuts each note's markdown into
blocks when the page is built (`noteBlocks`): headings, paragraphs, and lists nested by their indent to
`LIST_DEPTH_MAX`. Each is a list of text runs, strong where the note was bold. Links and code keep their words; the
other marks go. A first heading that only says the note's title again goes (`withoutTitleAgain`). The game reads
only `PATCH_NOTES_FORMAT`, passes over any part that is not the shape (`readPatchNotes`), and draws every word as
text, never as markup.

**Who writes it.**

- The box: `infra/realm/realm-page.sh --build` writes it into each page it builds. With no answer from GitHub it
  writes the served page's file again (`--keep`). The box keeps the served page when no file a page is built from
  changed, so its notes move with the client.
- The desktop release: the `version` job writes it once, when the client moved, and each `build` leg puts it beside
  the game's page before the bundled game is indexed. With no answer from GitHub the file holds no notes.
- A development build has no file. The game shows none, and nothing failed.

**The game.** `src/systems/patchNotesReader.js` reads the file beside its own page once a visit
(`readPatchNotesOnce`), past the browser's cache, for at most `PATCH_NOTES_WAIT_MS`. No file is no notes. Any other
failure, or a file past the cap, says the notes did not load. It shows the updates up to the game's own `UPDATE`
(`notesUpTo`), so an update that moved only the servers shows with the next client build.

**When it opens.** The device keeps the newest update the player read, under its own key (`dagger.patchNotesSeen`,
`PATCH_NOTES_SEEN_KEY`). At the front door, `openPatchNotesWhenNew` (`src/ui/enhanced/enhancedMenu.js`) has the visit
decided once (`patchNotesVisitOf`):

- Updates newer than the one read open the window, and each is marked **New**.
- A player new to this device has the current update recorded as read, and sees nothing: the notes so far are older
  than their first game. The test is the prefs shelf (`uiPrefs.js`), read as the reader loads at boot, before the door
  can write it (`playedOnThisDevice`).
- A player who played here before but has no record yet reads the newest update once.

The record is not kept on the prefs shelf. `uiPrefs.js` travels in the relay's bundle, so a change to it is a new relay.
- A development build (no `UPDATE`) opens nothing.

The window waits while the language offer or the account window stands, and while the player is on another page.
Then it opens over the door's first face. Drawing the notes records the newest one shown as read
(`markPatchNotesRead`), and the record never goes back.

**The window.** `src/ui/patchNotesPane.js` `patchNotesWindow` draws a dialog over the whole door, with its title,
**Close** and the notes, and the door under it out of reach. **Close**, Escape or a press outside it closes it. The
list shows a line at once, then a card for each update, newest first: **Update** and its number, its day in the
player's language, and each note's title and blocks. A window the menu replaced while the file was read draws
nothing. Once the file has answered, a repaint fills the list at once (`patchNotesReadSoFar`), so its scroll stays.
The front door's foot carries **Patch Notes** beside **Tutorials**. It is on no rail and not on the pause window.

**The launcher.** The app's launcher keeps its own **Patch notes** column, read from the releases
(`01-Overview/Desktop-App.md`). The two read the same pull requests' notes.

## Rules

- The changelog window shows once for each new update, and a button opens it again (the owner).
- It is a window over the front door, not a page of the menu (the owner).
- The file is written when a page is built and never committed: no path in the tree may look like a patch-notes file
  (`PATCH_NOTES_PATH_RE`).
- The notes are written in STE (`01-Overview/Desktop-App.md`, STE-NOTES) and never give the loot gate's numbers
  (LOOT-GATE, Dudey).
- The game draws the notes as text alone.

## Daggerfall Unity

Daggerfall Unity has no patch notes in the game. This page is Daggerfall Online's own.

## Code and tests

- `scripts/patchNotesFeed.mjs`, `test/tooling/patchnotesfeed.test.js` - the file and its two writers
- `src/systems/patchNotesFormat.js`, `src/systems/patchNotesReader.js`, `src/ui/patchNotesPane.js`,
  `test/ui/patchnotespage.test.js` - the game's window and when it opens
- `tools/mutants/patchnotespage.json` - the mutants
