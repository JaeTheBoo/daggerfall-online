# Menu order: pictures before words

How the enhanced trade and crafting surfaces show what a thing is before they say it: a glyph a kind, a picture a
press, tiles where columns of lines would stand. It covers the decorator's panel and placing bar, the shop counter,
the Professions page and the crafts' stations, the Notice Board's Market and Vendors, the Reforge, the shipmaster's
window and a merchant's presses. No price, fee or refusal is decided here: each surface reads the same producers as before.

## How it works

**Glyphs** (`src/ui/menu/menuGlyphs.js`). A 12x12 pixel glyph each for the decorator's kinds, views and sizes, the
stations and the presses, typed as rows of `#`. Jewelcrafting's and the gathering professions' are found art, at the
size their artists drew them (22 and 24). An element asks for one with `data-dficon`; `DFICON_CSS` draws it as a CSS
mask over `currentColor`, so it takes the word's color in every theme and state.

**Item pictures** (`src/ui/menu/menuPicture.js` `materialPicture`, `itemPicture`). A Market row, a supplier's row, a
trader's piece and a Stores card show the game's own item picture before the name. The tabs read no game law, so the
host hands the picture over through the provider; with no data the row is its words.

**The decorator** (`src/ui/decorPanel.js`). The catalogue, the room's pieces, built-in pieces and "Your things" lay as
tiles (`DECOR_GRID_MODES`): picture, name, price and badges for what a piece does. **Pictures / List** switches the
lay. Filters stand under their names (Sort, Type, Size, Show only); on a phone they fold behind **Filters**, which
counts what it hides (`decorFiltersText`). A placed piece's presses are tiles in named groups (`DECOR_ACT_GROUPS`),
Remove alone in the warn role. The placing bar's keys are folded behind **Keys** (`decorBarKeys`). A model's tile
shows its own picture once drawn (`modelPicture`): `src/scenes/decor/decorTool.js` `drawThumbs` renders a few a frame
(`DECOR_THUMBS_A_FRAME`) through `src/scenes/panelPicture.js`, in the room's own textures, and gives up after
`DECOR_THUMB_WAIT_MS`, leaving the glyph.

**The shop counter** (`src/ui/enhanced/enhancedTrade.js`). Every row carries its price (`rowPrice`, the same quote a
click gives). **List / Pictures** lays both lists as tiles. The player's column is named "Your pack", the footer's
figures each stand under a name (`TRADE_COST_WORD`), Steal is set apart in the warn role, and a magic-only counter is
titled "Sell magic items" (`TRADE_TITLE`).

**Identify all** (`src/ui/identifyAll.js` `identifyAllLot`). In Identify mode one press puts every unidentified piece of
the pack on the counter and asks the counter's own price and Yes or No. The enhanced footer's button counts the pieces;
the classic panel has an ALL button over IDENTIFY, and its key is A. Both hide with nothing to identify. Worn, summoned
and quest pieces stay, and so does a piece the realm has no id for yet, as one has the whole lot refused. The Identify
spell's window has the press too: it casts at once, one pass over the lot. DFU stages one piece a click
(`DaggerfallTradeWindow`), so this is a departure.

**Professions and stations** (`src/ui/professions/professionsPage.js`, `craftWindow.js`). The professions are tiles,
each its glyph, its name and its rank out of 100. A craft's window has a pictured tab for each of its stations, dimmed
where the player is away from it. The goods it refines and the gear it makes are cards in a grid, and the box of the one
picked stands under them. The Enchanting Station's cards are chosen any number at a time, with their totals and the one
button under them (`src/ui/professions/disenchant/disenchantBench.js`).

**The rest.** The Market's views are pictured chips (`MARKET_VIEW_ICONS`, `src/ui/marketTab.js`). The Reforge's pages
(`REFORGE_PAGE_ICONS`), the shipmaster's tabs (`SHIPYARD_TAB_ICONS`) and a merchant's presses (`MERCHANT_ICONS`) wear
glyphs. A ship's card shows the ship drawn at her size: `src/scenes/shipPortraits.js` renders each hull once a session
from the boat pool's `portrait`.

**A refused press says why** (`src/ui/brokerWindow.js` `refusePress`). The Reforge's and Sigil Broker's refused
presses are `aria-disabled`, not `disabled`: hover shows the reason, and a press writes the whole reason in the note
line and does nothing else, so a touch screen gets it too. A press in flight stays `disabled`.

**A press leaves the view where it was** (`src/ui/brokerPanes.js`). The Reforge, the Sigil Broker, the Wyrd's shop and
the Wardrobe hold two panes: the rows, and the card of the row picked. On a wide screen each scrolls alone, so the card
is in sight however far down the rows are. In one column (720px or less) the card opens under its row, and the row holds
its place as the last card closes above it; only at the head of the list, with nothing left to scroll, does it rise. A
pane that shows another page or item starts at its top (`shows`). The row pressed keeps the keyboard's focus. A window
that draws its scrolled pane again on every press goes through `src/ui/domRepaint.js` `repaintKeepingScroll`. It
skips what a closed `<details>` hides: asked for its scroll, the browser lays all of it out again.

**The picked piece stands beside the Reforge.** On the Reforge, Imprint and Sockets pages the card is in a box of its
own, to the right of the window, and follows the piece picked (`createBrokerPanes`' `shell`, `CARD_APART_PAGES` in
`src/ui/reforgeWindow.js`). The window makes room for the box only while a card is in it (the shell's `card-apart`),
so a page without one has the window in the middle of the screen. Another piece never moves it: the box's height has no
part in the window's. A screen under 900px wide or 500px high (`CARD_APART_SCREEN`) has no room for the box, so the
card stays in the window.

**A held imprint gem says what it does** (`src/ui/imprintTip.js`). Each row of "Imprint gems in your pack" opens the
HUD's hover card (`src/ui/hud/hudTip.js`) with its power, its Legendary and the power's whole text: under the pointer,
on focus and on a tap. The card follows its row through a redraw and a scroll. The page has one hover card, and the HUD
that a window hides closes it only when it speaks for something in the HUD (`hideHudTipIn`). The classic skin has no
hover card of its own, so the Reforge lays the rules there (`reforgeSkinCss`).

## Rules

- Organize the decoration, store and crafting menus so they are readable; text lists are too much, so pictures come
  first and words only where a picture cannot say it (the owner).
- A kind, a view and a press show a picture before their words; the words stay for readers and hover.
- The glyphs are ours, typed in `menuGlyphs.js`. A piece's own picture is made from the player's data at runtime,
  never a committed raster.
- A price stands on its own row or tile and equals what a click quotes.
- What is not here waits one press away (an away station, the bar's keys, a phone's filters); nothing is dropped.
- The classic windows (DFU's trade window, potion maker and item maker) keep DFU's own layout; no pictures are added
  there. The trade window's ALL button stands on stone its Identify panel leaves bare.

## Code and tests

- `src/ui/menu/menuGlyphs.js` - the glyphs and `DFICON_CSS`
- `src/ui/menu/menuPicture.js` - item and material pictures
- `src/ui/decorPanel.js`, `src/scenes/decor/decorTool.js` - the decorator and model pictures
- `src/ui/enhanced/enhancedTrade.js` - the counter
- `src/ui/identifyAll.js` - which pieces Identify all takes, for both skins' counters
- `src/ui/professions/professionsPage.js`, `src/ui/professions/craftWindow.js` - the professions' tiles, the stations' tabs
- `src/ui/professions/disenchant/` - the Enchanting Station's cards, what is chosen, and the press that takes them apart
- `src/ui/gridWalk.js` - the arrow keys' walk through a grid of tiles
- `src/ui/brokerPanes.js` - the rows and the card of the Broker's windows, held in place, and the card's box
- `src/ui/imprintTip.js` - what a held imprint gem does, in a hover card
- `src/scenes/shipPortraits.js`, `src/scenes/panelPicture.js` - ship and model portraits
- `test/ui/menuorder.test.js` - glyphs, tiles, prices, stations, refused presses, portraits
- `test/ui/professions/disenchantbench.test.js` - choosing cards, their totals, the press and its refusals
- `test/ui/identifyall.test.js` - Identify all on both skins, and the realm's limits on its lot
- `test/ui/brokerpanes.test.js` - a press leaves the view where it was, and the box beside the Reforge
- `test/ui/imprinttip.test.js` - a held imprint gem's hover card
- `tools/noticeBoardProbe.mjs` - the board's tabs in Chromium at desktop and phone sizes

## Open

- A ship's crew and lantern flames are billboards and stand in no portrait.
- Model and ship pictures are tested over fakes; they have not been photographed on a real install.
- A shipyard's climate swap goes through the pinned upload door; its preview's own handling is not done.
