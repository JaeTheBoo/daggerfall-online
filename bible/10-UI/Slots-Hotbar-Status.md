# Slots, the hotbar and the status widget

How the enhanced skin draws item pictures in slots, what the hotbar holds and does, the status widget of effect
tiles at the left edge, the XP numbers in the Renown bar, and the pack's armor figures and wear comparison. The
classic skin keeps DFU's inventory paper, its HUD's spell icon rows and no hotbar.

## How it works

**The fit law** (`src/ui/iconFit.js`, pure). A picture is fitted to its slot's box in device pixels. The record is
trimmed to its opaque pixels; its longest side is scaled to the box, never past `ICON_CAP` (4) CSS pixels a source
pixel, so a gem does not become a boulder. A whole-number scale is drawn nearest-neighbour, and a scale is snapped down
to a whole number when that keeps `SNAP` (three quarters) of the size. Other scales over one are nearest-neighbour up
then smooth down; a scale under one is a smooth reduction. The picture is made at the exact device size it is drawn
at (`src/ui/textureCanvas.js` `requestFittedPicture`, `fittedImg`), so the page resamples nothing. Each surface's box
is in `SLOT_BOX`.

**The slot is the frame.** A pack grid slot's border is the rarity tier's frame, with the sprite standing on the slot's
ground. Corners: the hotbar key top left, a sigil or set rune top right, tier pips bottom left, the stack count bottom
right, the wear bar along the foot. Worn panels, shelf sockets, hotbar slots and the drag ghost follow the same law;
only list rows (loot, shop, player trade) keep the frame on the picture.

**The hotbar** (`src/ui/enhanced/enhancedHotbar.js`, model `src/systems/quickslots.js`). Ten slots on keys 1 to 0.
- A spell's slot shows its ICON00I0 icon (`src/ui/enhanced/enhancedArt.js` `spellIconPicture`), fitted whole. The
  entry stores the icon, so a spell that left the book keeps its picture, dimmed.
- Any item goes on the bar (`hotbarKindOf`); the press is the pack's own primary act. A consumable is used, a weapon
  readied, a light lit, a shield strapped on. Armor, clothing and jewelry are worn or taken off, unless the piece has
  Cast When Used, in which case it is used (cast). A piece worth wearing as well (armor, another power) is put on
  first and cast once worn (`wornForMore`). Anything else is used through the host's quick use; an item with no use
  says so.
- A spell's slot keeps the spell's index and name (`slotSpellOf`). The entry at that index with that name is the
  slot's spell. If no entry matches both, the one entry in the book with that name is, and the slot takes its new
  index. Else the first entry at the index is, as for a renamed spell, and the slot takes its name. Two spells under
  one index each keep a slot and cast their own. While stock spells wait for their records, the index alone counts.
- The lycanthrope's Lycanthropy spell readies free from the bar, as from the book (`freeReady`).
- With the pack or spellbook open, a slot key puts the item or spell under the mouse on that slot, else the window's
  selection (`setHotbarPick`).

**Quick slots row** (Features `quick-slots`, pref `quickbarStyle`, default `hotbar`): Hotbar, Diamond (the same bar
showing slots 1 to 4 in d-pad order at the bottom left; `HOTBAR_STYLES`), Diamonds (the ten-slot bar with
diamond-clipped slots, `hotbarShape: 'diamond'`), and Off (hidden, keys still work). Rim colors are variables each
dress sets on `.hb`.

**The status widget** (`src/ui/hud/hudStatus.js`, drawn by `src/ui/enhanced/enhancedHud.js`). Square tiles at the left
edge, standing on the quick slots block's caption and growing up. One tile an effect:
- a spell: its own icon, framed green when cast on self and red when by another, dashed for an item's held magic,
  rounds at its foot, blinking as it ends (DFU's `HUDActiveSpells` laws);
- a set power: its sigil rune in the set's color (`src/ui/sigilRune.js` `sigilRuneTileSrc`);
- a Climates & Calories need: a pixel glyph framed amber when felt, red when it costs, its stage at the foot
  ("2/3"); a boon is a green tile;
- poison: one "Poisoned" tile; a disease: a tile named by its contracted message once incubation is over, and one
  unnamed "Unwell" tile while it incubates (`src/systems/diseases.js` `diseaseIncubating`).

**The widget's two lists** (`src/ui/hud/statusLists.js` `splitStatus`). The buffs are the first list, the debuffs, needs
and warnings the second, to its right with a wider space between.
- Every buff is in the **Buffs box** (`src/ui/enhanced/statusBox.js`), one tile at the foot of the first list. It shows
  the first four buffs' pictures and how many buffs there are.
- A buff with `ENDING_SOON_SECONDS` (60) or less left stands beside the box as well, the soonest to end first. Held
  magic and other buffs with no countdown never do.
- The weapon technique's tile and the mentor's always stand beside the box and are not counted in it: they are
  readouts, not buffs that run out.
- Debuffs, poisons, diseases, needs, the zone and an event's rules are always listed.
- The player can turn the box off (Settings, Interface, HUD, **Buffs box**; `src/ui/enhanced/buffsBoxSetting.js`, on by
  default). Off, every effect is a tile of its own in one list, buffs and debuffs together. It takes effect at once. The
  choice has its own shelf, `dagger.buffsBox.v1`: `uiPrefs.js` is in the relay's bundle, and what one screen draws is no
  reason to deploy the relay.

**Pointing at the widget.** With the mouse freed, and no window up or pad in hand, the widget takes the pointer
(`ending`). Pointing at the box opens its list: every buff as a whole tile with its name. A tile says what it is in the
hover card, and a right-click ends a spell the player may end (`endingGesture`), in the box or out of it. The list stays
`SHUT_DELAY_MS` after the mouse leaves, so a hand that cuts the corner between box and list does not shut it. On a touch
screen a tap on the box opens and shuts it, and a tap elsewhere shuts it. The Status box (I) and the sheet say every
effect in words.

**The widget's room** is measured twice a second, up to whatever stands above (the chat, an escort's portraits, touch
presses). Where the band is too short it stands beside the diamond, or steps aside (`stat-side`, `stat-tight`,
`stat-noroom`). The debuffs have the columns first (`fitLists`): debuffs that do not fit fold into "+N", and buffs that
do not fit are still in the box. The open list keeps to the widget's rows while its columns fit the screen, then grows to
the screen's edge, then scrolls (`panelPlace`).

**The Renown bar** is the vitals' height and shows the level's XP inside it ("5,420 / 13,800 XP", "Highest" at the
cap). On a phone the vitals show their numbers alone.

**Armor at a glance** (`src/ui/armourCard.js`). Each worn panel carries its body part's armor number, the classic
doll's own label. A plaque shows the armor a blow meets on average: each part's number weighted by the struck-part
table of the combat core in force (`src/combat/formulas.js` `struckBodyPartTable`). The item card shows what a wear
would replace (`src/systems/equip.js` `wearLeavers`, the same list `equipItem` runs), a weapon's damage against the one
it replaces, and each affected part before and after, green for better and red for worse.

**Under a window in a dungeon**, the HUD's hide door (`src/ui/hud/hud.js` `hideHudTextSurfaces`) calls
`hideEnhancedHud`, so the bar gives the digit keys to the window.

## Rules

- Inventory slots wear the rarity frame with sprites enlarged properly; the rarity outline is the slot's own border
  (Mac).
- The hotbar shows sprite icons and holds spells and any item (Mac).
- Effects move to their own widget of square glyph tiles, climates and calories included, freeing the bar for XP
  numbers (Mac).
- Buffs are collapsed into one box that lists them while the mouse is on it; only those about to end are listed outside
  it. Debuffs are listed as normal, beside the buffs, as a list of their own. The player can turn this off; it is on by
  default (the owner).
- The hotbar is the default quick slots style (Mac).
- A disease incubating shows one unnamed "Unwell" tile (Mac); the classic skin keeps DFU's (no disease icon).
- A sprite is never rotated to fit a slot.
- Poison minutes and disease days are not shown, as DFU shows neither.

## Daggerfall Unity

- DFU draws spell effects as icon rows (`HUDActiveSpells`); we keep its icons and blink rule and move them to tiles.
- DFU's armor is seven per-part numbers on the paper doll (`PaperDoll.cs` `RefreshArmourValues`) with no total. Our
  plaque is a weighted average, because each blow meets one part drawn from `FormulaHelper`'s struck-part table.
- DFU names a disease only once incubation is over (`CreateHealthStatusBox`) and hides classic disease icons
  (`ShowSpellIcon = false`). The "Unwell" tile is our departure.
- No DFU spell icon pack (`SpellIconCollection`) is read; the 69 classic icons alone.

## Code and tests

- `src/ui/iconFit.js` - the fit law and slot boxes
- `src/ui/enhanced/enhancedHotbar.js`, `src/systems/quickslots.js` - the hotbar
- `src/ui/hud/hudStatus.js` - the status widget's tiles and its room
- `src/ui/hud/statusLists.js` - its two lists, and where the open box lists its buffs
- `src/ui/enhanced/statusBox.js` - the Buffs box
- `src/ui/enhanced/buffsBoxSetting.js` - its switch and settings row
- `src/ui/armourCard.js` - armor figures and comparison
- `test/ui/enhanced/ui1_slots.test.js` - the fit law and slots
- `test/ui/enhanced/ui3_status.test.js` - the status widget
- `test/ui/hud/statuslists.test.js`, `test/ui/enhanced/statusbox.test.js`,
  `test/ui/enhanced/buffsboxsetting.test.js` - its two lists, the Buffs box and its switch
- `test/ui/enhanced/diamondhb_hotbar.test.js` - Diamond, Diamonds, hover + key
- `test/systems/hb_lycfree.test.js` - the free lycanthropy cast and the default
- `test/systems/fb0929d_accompare.test.js` - armor figures and wear comparison
- `test/ui/hud/fb1018f_dungeondigits.test.js` - dungeon windows get their digits
- `test/ui/fb1019f_unwell.test.js` - the Unwell tile
- `tools/uiSlotsProbe.mjs`, `tools/uiHotbarProbe.mjs`, `tools/uiStatusProbe.mjs`, `tools/renownBarProbe.mjs` - Chromium
  probes

## Open

- Between a key that opens a window and the next frame, the bar still holds the last frame's paused state.
- The dungeon context's own HUD reads its own overlay slot alone, so a street-slot window over the world's dungeon arm
  leaves the bar its keys.
- An unidentified piece's affixes are left out of its comparison; DFU's Strengthens / Weakens Armor channels are read
  as they stand, not re-run for the wear. The shop and player trade draw no comparison.
