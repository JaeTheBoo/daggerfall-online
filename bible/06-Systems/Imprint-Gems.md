# Imprint Gems

An imprint gem holds the power of one Legendary. The Reforge makes it out of the Legendary, and it goes in a socket of a
Rare piece or a Master's work, which has that power from then on. Daggerfall has nothing like it: this builds on the
loot ladder (`Loot-Rarity.md`) and on sockets (`Gem-Sockets.md`).

## How it works

**Making one** (`src/systems/loot/lootImprint.js` `makeImprintGem`). At a Mages Guild's Reforge, on the Imprint page,
anyone turns a known Legendary into a gem of its power for 20 Welkynd Shards, 5,000 gold and one Flawless or Perfect
gem of any kind (`IMPRINT_PRICE`). The gem may be in the pack or the Materials Bag. The Legendary is destroyed, so the
page asks first. One that is worn, locked, held by the realm, a quest's, not identified or set with a gem is refused,
and so is one with no power, such as a Legendary tool. The made gem shows in the finished-pieces window
(`src/ui/professions/madeShow.js`).

**Setting one** (`setImprintGem`). It is free, works anywhere and on a worn piece, and is for good: the gem never comes
out. The piece is a Rare of the power's own gear type, and one the power can work on: a bow or a gun for Chain Lightning,
a melee weapon for Earthshaker, a hood for Unseen (`powerFits`). A Rare takes one. The piece stays Rare, and `imprint`
holds the Legendary's record id, which the powers read as the Legendary's own.

**A Master's work** (`Professions-Arc.md`) takes one as well (`src/systems/loot/imprintHome.js` `takesImprint`). A new
one is a Rare. An older one is a Legendary with no power of its own, and it keeps its rarity and its affixes. It is a
Masterwork, so its sockets are harder to open (`Gem-Sockets.md`).

**Its socket.** The gem fills one of the piece's sockets and counts as one of the most it can have
(`src/systems/loot/socketGear.js` `imprintFillsSocket`, `lootRarity.js` `socketCount`). `sockets` lists the others only.
Online the piece needs an empty socket. Offline nobody makes sockets, so there the gem brings its own. A Rare garment has
one socket, which only an imprint gem goes in (`hasOpenClothSocket`), and so does a garment that is an older Master's
work. It is not a field: every such garment has it.

**Bound.** A bound Legendary makes a bound gem, and a bound gem binds the piece it is set in. Any other gem trades as its
Legendary did.

**The gem as an item** (`src/systems/loot/imprintGem.js`). Its template is 1946 and its `imprint` names the Legendary's
record. It weighs nothing and never stacks. No shop buys or stocks it, and players trade it by hand and on the Market.
The pack's Gems page holds it. It is a valuable piece (`src/systems/item/itemIds.js` `valuablePiece`), so it has an id
and the ledger follows it. The item law finds a fault in a gem whose record has no power, or that carries any other mark
of the ladder (`itemLaw.js`).

**Its picture** (`src/systems/gemArt.js`). Every imprint gem is one of Daggerfall's own cut stones in the colour of its
power (`IMPRINT_GEM_TINTS`). It is made from the player's files as it loads and never ships. Its ring is a Legendary's
orange.

**What breaks it.** A piece that is salvaged or disenchanted takes its imprint gem with it, and each of those questions
says so. A sweep of the batch salvage never takes an imprinted Rare: it is chosen by hand.

**Imprints from before** (`turnOldImprints`, `src/scenes/imprintTurnHost.js`). A character may still hold imprints as a
count (`imprintCharges`). Each becomes a bound gem in the pack, up to 32 at a time (`IMPRINTS_TURNED_MOST`), and the
player is told once. A save with no count starts with one imprint of each Legendary its codex found. A Rare imprinted
before keeps its power, now a gem in one of its sockets. If it has every socket it can have, an empty one is that socket.

**Where it is done.** The Imprint page (`src/ui/reforgeImprintPage.js`) makes and sets. In the enhanced pack, a Rare's
empty well lists the gems it can take, and a gem's own card offers "Set in..." for each piece
(`src/ui/enhanced/packGems.js`). Each asks first (`packQuestion.js`). The classic pack shows no wells, so there the
Imprint page sets them.

**Online** (`11-Multiplayer/Server-Character.md`, Crafts). `imprintMake`, `imprintSet` and `imprintTurn` are acts the
judge runs on the home's copy of the character. A page's own gem or power is refused.

**The switch.** `imprintGems` on the staff page's Settings (`src/net/jewelParts.js`). While it is off no gem is made, set
or turned, and gear with a power keeps it. A page hears it with its gathering tables (`src/net/regionalBook.js`), and the
threads of the game server's judge from its main thread (`game-server/src/gemWordPull.js`).

## Rules

- **A piece has one power at most**, so a Legendary with a power takes no imprint gem.
- **The same power counts once**, whether a Legendary, an imprint gem or both give it (`Loot-Rarity.md`).
- **Setting is free and for good.**
- **No imprint gem is found**: each one cost a Legendary.

## Daggerfall Unity

DFU has no Legendaries, sockets or imprints. The stone's picture is one of its miscellaneous items (TEXTURE.216).

## Code and tests

- `src/systems/loot/imprintGem.js`, `lootImprint.js`, `imprintGemWords.js` - the item, the law, the words
- `src/systems/loot/imprintHome.js` - which pieces take one
- `src/net/imprintGemSwitch.js` - whether they are open here
- `src/ui/reforgeImprintPage.js`, `src/ui/imprintTip.js`, `src/ui/enhanced/packGems.js` - the page, its hover card,
  the pack
- `test/systems/imprint_gems.test.js`, `imprintcharges.test.js` - making, setting, the item, the old count
- `test/server/homeheldcrafts.test.js` - the acts through a home
- `test/ui/reforge_imprint.test.js`, `pack_imprint.test.js`, `imprinttip.test.js` - the windows
- `tools/mutants/imprint_gems.json`

## Open

Nothing is open.
