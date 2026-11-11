# The interface

DFO draws its interface two ways. The **classic skin** reproduces Daggerfall's own windows from the player's ARENA2
art on Daggerfall Unity's layouts. **Enhanced Plus** (the default) is DFO's own DOM interface over the same game law,
in one of several color themes or in the DFO Grimoire dress. This page holds how windows, the HUD, text, input and the
brand work across both. The section's other pages hold single systems (see `10-UI/UI.md`).

## How it works

**The skin** (`src/systems/uiSkin.js`). `uiSkin()` answers `enhanced` or `classic`: the URL's `?skin=` for one page
load (never stored), else the stored choice, else enhanced. Every surface asks `isEnhanced()`; nothing compares the
string itself. The player chooses on the Overhauls screen's UI card (`10-UI/Overhauls.md`). The skin is a prefs value,
not a DFU settings key. Online, the skin is the player's; online panels mount on either skin. The answer is kept until
the page's search string or the stored choice changes.

**Windows and the stack** (`src/ui/windowStack.js`, a port of DFU's `UserInterfaceManager`). One window is on top and
takes input; a push lays a window over what is open; a pop returns to the one beneath. Each host keeps one overlay
slot as the mirror of the top. Windows open through shared doors (`src/ui/inventoryDoor.js`, `src/ui/charSheetDoor.js`,
`src/ui/pauseDoor.js`, the spellbook, rest, map, talk and trade doors), so every host opens them the same way. Keys go
through one dispatch table (`src/ui/input.js` `routeKey`), DFU's `GameManager.Update` chain, so windows work in the
street, in a building and in a dungeon alike. The four hosts are `src/scenes/world.js`, `src/scenes/exterior.js`,
`src/scenes/worldModes.js` and `src/scenes/dungeonContext.js`.

**Message boxes and notices.** DFU's click-to-close message box is `src/ui/actionText.js` `ActionTextBox` and the
no-option `ChoiceWindow` (`src/ui/talkWindow.js`); boxes are offered through `src/systems/notify.js`'s presenters. On
the enhanced skin such a notice slides in from the right edge as a panel (`src/ui/enhanced/enhancedNotice.js`
`drawEnhancedNotice`, `NOTICE_SLIDE_MS`); a box with buttons, a picker or a text field is a decision and keeps its own
window on both skins. A covered keyed menu takes no pointer (`windowCovered`).

**The classic skin.** Native windows draw DFU's IMG and CIF art on DFU's rects (`src/ui/native/nativePanel.js`, with
native inventory, talk and trade), text through the classic FNT fonts (`src/ui/text.js`), and the classic HUD
(`src/ui/hud/hud.js`, the large HUD `src/ui/hud/hudLarge.js`, active spell icons `src/ui/hud/hudActiveSpells.js`).
Character creation (`src/ui/chargen.js`) follows DFU's wizard order.

**Enhanced Plus.** The front door, the pause window and its tabs (`src/ui/enhanced/enhancedMenu.js`), the
character wizard (`src/ui/enhanced/enhancedChargen.js`), the character sheet, the pack, the talk panel, books, the
spellbook and the level-up (the Ascension, `src/ui/enhanced/enhancedLevelUp.js`) are DOM windows. One kit dresses
them: `src/ui/enhanced/enhancedFrame.js` `FRAME_ROLES` names every surface's role (window, panel, tile, chip, button,
warn, rail and so on), and a theme or dress paints roles, not windows. Themes (`PLUS_THEMES`): Slate (default), Stone,
Iron, Ember, Forest, Night. The front door stands on the pixel night ground (`src/ui/pixelGround.js`). Long lists
draw only the rows on screen (`src/ui/virtualRows.js`). The pause face carries the hourglass (shared timers, in
groups, `src/ui/enhanced/enhancedTimers.js`), the mailbox (developer messages and item grants, with private reports,
`src/ui/enhanced/enhancedPost.js`) and the season laurel (`src/ui/enhanced/enhancedSeason.js`).

**Sort.** One **Sort** press puts the pack in one order: its pages in the spine's order, then rarity high to low, then
the row's own name, then value high to low (`src/ui/packSort.js` `sortedItems`). Quest items stay first in their own
order, and a tie keeps the list's order. Horses tie, so the one ridden stays first. The records of one quickslot kind
keep their order, so a slot still uses the same record. The press sorts `entity.items` in place, so the save, a later
drag and the classic skin (which draws no control) read the same order. The side window offers it on the player's own
wagon, Materials Bag and storage (`SORT_STORE_KINDS`), never on a container, a body, the ground or a shared chest
(`chestActRefusal`, `settlesOwnPieces`). On a touch phone the press moves to the end of the tab strip.

**Text.** The enhanced skin's words can be drawn in a face the player picks (`src/ui/textFont.js` `TEXT_FONTS`: Game,
Sans, Monospace, Dyslexic, or their own installed font). Player text follows `10-UI/Voice.md` and
`10-UI/Plain-Words.md`.

**The HUD.** On the enhanced skin the HUD is DOM pieces (`src/ui/enhanced/enhancedHud.js`). Under Enhanced Plus each
piece in `src/ui/hud/hudLayout.js` `HUD_PIECES` (compass, vitals, hotbar, quick slots, status, chat, tracker, party,
notices, loot banners, event board, saddle and helm panels, and more) can be moved, sized or turned off in the HUD
editor (`HUD_EDITOR_KEY`, Alt+U); a piece not standing shows a preview while the editor is open. Every class the HUD
writes is its own, so window sheets never style it. Slots, the hotbar and the status widget are in
`10-UI/Slots-Hotbar-Status.md`.

**Input devices.** Touch (`src/ui/touch/touch.js`): swipe to look, tap to act, on-screen presses, the pixel dial. One
module decides whether the device is touch (`src/ui/touch/touchDevice.js` `isTouchDevice`: a finger as primary pointer,
`?touch=` to force). Gamepads (`src/ui/gamepadInput.js`) press real registry keys; Enhanced Plus has its own pad
layout and cursor (`src/ui/plus/plusPad.js`). Keys are in `10-UI/Controls.md`.

**The brand** (`src/ui/brandMark.js`). The product is **DFO Online**, DFO where a label is short. The logo is the DFO
Online wordmark - red D, F and O in gold edges over a parchment scroll reading Online -
`src/assets/branding/dfo-online.png`, 1232 x 699, drawn by the front door, the masthead, the intro film, the landing
page and the desktop launcher from that one file. Every box that draws it keeps its height: the door
`min(347px, 53.9vw)`, a short landscape screen `min(253px, 35.9vw)`, the masthead `64.2%`, the film `min(61vw, 880px)`
and `min(52.5vw, 709px)`, the landing page `min(347px, 69.1vw)`; a phone's film box is held to `90vw`. A centred mark is
drawn back by `BRAND_LOGO_OPTICAL_SHIFT` (LOGO-CENTRE, Mac), how far its paint's centre stands from the file's: the
wordmark weighs on the file's own centre, so the shift is 0, which `test/ui/brand.test.js` measures.

**The intro film** (`src/ui/intro/`). The front door opens on a film of the game's own Imperial City at its own scale,
cut to the main theme (`src/assets/intro/theme.ogg`, with an MP3 of it for a browser that cannot play Vorbis -
`src/systems/introTheme.js`). The film starts with the music and is cut on the owner's phrase marks (`introCue.js`,
checked against the decoded recording by `tools/introAudioCheck.mjs`). The theme enters at 16.941 s, with no white
flash. The camera climbs the White-Gold Tower, holds on its crown to 33.882 s, orbits it and dives over the Arena
District. At 50.824 s it pulls back from the coast to all of Tamriel. Nine narrated lines (`INTRO_NARRATION`) follow
the shots, the first as the fade from black ends. The wordmark lands at 67.765 s and holds a second before the menu.

**The film's city.** The landmarks are the game's own meshes and Daggerfall's arena its vendored model. The streets,
ground and trees are the game's laws baked into `src/assets/intro/imperialSet.bin` by `tools/introSet.mjs`: masses where
the camera flies high, each building where it flies low.

**The film's map** (`src/ui/intro/introTamriel.js`). The continent the film pulls back to is the game's own map where the
player has one: the trace of Daggerfall's map a game kept on this machine (`src/world/tamriel/tamrielBootCache.js`
`latestTrace`), its land and nine provinces smoothed between the picture's pixels. On a first visit, before any game files
are picked, the land is the owner's heightmap above its waterline and the provinces the authored rings, spread over that
land. The heights are the heightmap's either way, and the map's words stand where that land puts them.

Without a trace, an island takes only an island ring's province (Summerset's isles stay Summerset's), and land no ring
names takes its nearest named land's. Near a border the terrain decides: each province spreads from its ring's core, and
a step costs more the higher it climbs, so a border settles on the ridge between two provinces. A sea's name starts
where the game names that water (`src/world/tamriel/tamrielWaters.js`), then moves over its own water to a spot where it
covers no land and no province's name.

**No credits** (CREDITS-OUT, the owner; `01-Overview/Port-Doctrine.md`). No screen credits a work or names its author:
there is no About pane card, no logo card in the intro and no "by" on a Features row, which carries the mod's name
alone. The site's last section is Legal: the trademark notice and the licence. The notices the MIT and OFL licences
require ship in the build as plain files, shown and linked nowhere (`vite.config.js` `licenceFiles`).

## Rules

- Enhanced is the default skin (Mac). The URL override never persists.
- The native-window rule (`bible/Home.md`): a window that keeps DFU's layout cites DFU's source for every drawn
  element; a window redesigned on purpose cites its own design page.
- The one construction seam (`bible/Home.md`): a thing two hosts build gets one constructor; hosts call it.
- Notices on the enhanced skin slide in from the right and work for every mod that raises one (Mac).
- The product is DFO Online, DFO where short (Mac). The original game is named only where it must be: the copy a
  player brings, the trademark notice, mods by their own names and the Iliac Bay's places. No player string names
  Daggerfall Unity, DFU, Interkarma or Nexus (CREDITS-OUT, the owner; `test/systems/credits.test.js`). Elsewhere a
  player reads "the original game" or "classic". `test/ui/brand.test.js`
  reads the producers (Features rows, Overhaul cards, mod settings and others) so a new line naming the old game fails.
- Keys other systems hold keep their old spelling: the relay's and account service's worker addresses, the D1
  database name, the Patreon key-derivation salt, the repository, the domain, the appId, the userData folder and the
  storage keys.
- The DFO Online wordmark is the logo on the website, the intro and the main menu (Mac).
- The intro is the game's own Imperial City at its own scale and render, to the main theme, every cut on its phrase marks
  (Mac).
- The player's choice of words face covers every enhanced surface; the default must be readable without it.

## Daggerfall Unity

DFU's `UserInterfaceManager` window stack, `DaggerfallMessageBox`, `GameManager.Update` dispatch, native windows and
HUD are ported for the classic skin. DFU has no enhanced skin, no notice panel, no HUD editor and no theme kit; those
are DFO's own. DFU shows a message box in the middle of the screen; on Enhanced Plus it is a side panel. DFU's inventory window lists a
collection in the order `ItemCollection` holds it and offers no sort; the Sort press is DFO's own.

## Code and tests

- `src/systems/uiSkin.js` - the skin choice
- `src/ui/windowStack.js`, `src/ui/input.js` - the stack and the one dispatch
- `src/systems/notify.js`, `src/ui/actionText.js`, `src/ui/enhanced/enhancedNotice.js` - message boxes and notices
- `src/ui/native/nativePanel.js`, `src/ui/text.js` - classic windows and text
- `src/ui/enhanced/enhancedMenu.js`, `src/ui/enhanced/enhancedFrame.js` - Enhanced Plus screens and kit
- `src/ui/hud/hudLayout.js` - HUD pieces and the editor
- `src/ui/packSort.js` - the Sort press's order
- `src/ui/brandMark.js` - the brand
- `test/ui/roadb_window_stack.test.js` - the stack
- `test/ui/enhancedNotice.test.js` - the notice panel
- `test/ui/packsort.test.js`, `test/ui/fb1031iii_items.test.js` - the Sort press, the quickslots' records
- `test/ui/hud/audit39_uicore.test.js`, `test/ui/hud/audit64_hud.test.js` - HUD and native core
- `test/ui/brand.test.js`, `test/ui/intro.test.js` - the brand, the intro's logo and its theme
- `test/ui/intro4_film.test.js`, `test/ui/intro5_set.test.js` - the intro film and its baked set
- `test/ui/pad1.test.js`, `test/ui/font3_readable.test.js` - the pad pass and readable type
