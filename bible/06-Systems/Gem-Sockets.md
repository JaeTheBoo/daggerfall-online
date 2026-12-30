# Gem Sockets

Weapons, armour and accessories can carry sockets, shown as wells on the item card and pips on its tile. Some gear is
found with them, and online a jeweler makes more. Offline a socket takes any of DFU's eight gems in five grades. Online
no socket takes these ordinary gems, and a Rare's takes an imprint gem (`Imprint-Gems.md`). Daggerfall has no sockets:
this builds on the loot ladder (`06-Systems/Loot-Rarity.md`).

## How it works

**Sockets** (`src/systems/loot/lootRarity.js`). An item's `sockets` is a list of values, each `'empty'` or the id of the
gem set in it; the older single `socket` field is still read (`socketsOf`).

**What gear is found with** (`socketCap`). None, one or two: a weapon, a piece of armour or a shield two at most, and an
accessory one. A weapon's third comes only from a jeweler. The ladder's own pass gives a Rare a socket 150 times in a
thousand and a Legendary 300, any group. Then the second pass (`moreSocketsPass`) gives a weapon with none a socket
(Magic 120, Rare 250, Legendary 400 in a thousand). It gives a weapon or a piece of armour with one a second (Rare 300,
Legendary 450). A Magic weapon is found with one at most.

**The most a piece can have** (`src/systems/loot/socketGear.js`), found and made together, whatever its rarity: a weapon
three, armour or a shield two, an accessory one. Hand Wraps are a weapon. An artifact, a quest item, a conjured piece,
clothing and ammunition take none. A craft's Open Setting counts as one of them, and so does the socket an imprint gem
fills (`socketCount`). Rare clothing has one socket of its own, for an imprint gem alone.

**Making a socket** (`src/net/socketLaw.js`, `socketCraft.js`). Online, a jeweler tries for the piece's next socket at a
jeweller's bench. The rank opens the try and does not change its chance:

| Socket | Rank | First try | Added by each failed try | Uses up | Experience |
|---|---|---|---|---|---|
| Weapon, armour: first | 10 | 40% | 5 | 3 Silver, 1 Chipped gem | 20 |
| Weapon, armour: second | 40 | 10% | 2 | 3 Gold, 1 plain gem, 50 Arcane Essence | 60 |
| Weapon: third | 70 | 2% | 0.5 | 3 Platinum, 1 Adamantium, Ebony or Orichalcum Ore, 1 Flawless gem, 100 Arcane Essence | 120 |
| Accessory | 25 | 25% | 3 | 2 Gold, 1 plain gem | 60 |

The gem can be of any kind. A Masterwork, a Master's work and an Aetheric piece have half the chance, and half of what a
failed try adds. A try uses its goods and pays its experience whether it works or fails, asks no fee, and never harms
the piece. The failed tries are on the piece (`socketFails`), its card says them, and a socket that opens clears them. A
Lapidary's failed try keeps its gem.

**Socket Kits** (`src/systems/socketKitItems.js`). Six kits, one for each row above, each made from the goods of the try
it holds and at its rank. One press makes one, or up to ten. A kit weighs nothing and has no quality and no first craft.
It can be stored, traded, sold on the Market and ordered by commission. No shop buys one and no craft writ asks for one.
Anyone uses it on their own piece at a jeweller's bench, at any rank, and it is used up. A kit pays its maker its
experience and its user none. A Lapidary's kit gives its gem to the player whose try fails.

**Who decides** (`server-account/src/sockets.js`). The account service rolls a try and writes it in `prof_sockets`. It
cannot see the piece, so the page names the kind of gear, the socket, the failed tries and whether the piece is hard to
work. The answer carries those, signed (`11-Multiplayer/Server-Character.md`, Made goods), and the character's home lays
it on its own copy only where they match. A kit leaves the character's record in the same batch. The page's side is
`src/scenes/socketBenchHost.js`, and the bench's Sockets and Socket Kits tabs are in `src/ui/professions/gemCraft/`.

**The gems** (`src/systems/loot/gemGrades.js`, `src/systems/gems.js`). DFU's eight are the plain grade. Four more grades
of each are the game's own rows 1900-1931: Chipped, Flawed, plain, Flawless, Perfect. Offline each gives its line to the
piece it is set in:

| Gem | In a weapon (chipped / flawed / plain / flawless / perfect) | In anything else |
|---|---|---|
| Ruby | +1 / 2 / 3 / 4 / 6 Fire damage | +4 / 7 / 10 / 15 / 20% Fire resistance |
| Sapphire | the same, Frost | the same, Frost |
| Emerald | 1 / 2 / 3 / 5 / 7% life leech | the same, Poison resistance |
| Diamond | +2 / 4 / 6 / 9 / 12% damage | the same, Magic resistance |
| Amber | +1 / 2 / 4 / 6 / 8 Speed | +1 / 2 / 3 / 4 / 6 Luck |
| Jade | +1 / 2 / 4 / 6 / 8 Willpower | the same |
| Turquoise | +1 / 2 / 4 / 6 / 8 Agility | +1 / 2 / 4 / 6 / 8 Personality |
| Malachite | +1 / 2 / 4 / 6 / 8 Strength | +1 / 2 / 4 / 6 / 8 Endurance |

**In the world** (`rollGemFind`, `GEM_FIND`). Every door the ladder rolls at (a corpse, a pile, a tavern's or guild's
marker) may find one graded gem: 10 in a thousand, 2 more a tier of the source, at most 50; a pile 1.3 times, a boss
2.5, times the finder's Luck multiplier, and a third of that (`enemyGemShare.js`). The grade follows the source's tier
(`GEM_GRADE_BANDS`; a boss reads four tiers deeper) and is never Perfect. The kind is even over the eight. Most gems
come from gem veins and Amber Trees (`06-Systems/Gem-Veins.md`). World bosses' spoils run the socket passes over their
pieces and add gems at the top band: the Oblivion Gate's Warden one, the Old Coil one to a ship that dealt, the Brass
Remnant two. No counter stocks a graded gem.

**Setting and taking out, offline.** In the pack, pressing an empty well offers every loose gem with the line it would
give that piece; pressing a set well shatters its gem after asking. A gem's own card offers "Set in..." for every piece
with an empty socket. Setting is free and works on a worn piece. At the Reforge's Sockets page a gem comes out whole for
gold by grade (`src/systems/reforge.js` `EXTRACT_PRICE`: 50, 100, 200, 400, 800). A stone a counter sold keeps its
counter mark through the socket (`socketBought`).

**Ordinary gems go home, online** (`src/scenes/gemReturnHost.js`). `socketsTakeGems` is false on an online page: no well
takes a gem, no card offers to set one, and the Reforge has no Sockets page. A piece in the pack that still holds
ordinary gems is emptied into the pack whole, for nothing, with its sockets left open. Where acts go through a home it
is the act `gemReturn`. Anything in the wagon or a store is emptied when it comes to the pack.

**In a craft.** Every grade also goes into crafted gear, where it gives the piece an affix for good
(`06-Systems/Gem-Crafting.md`). That is not a socket: such a gem cannot come out. An Open Setting is a chaos result of
such a craft, and starts the piece with one empty socket.

**In the pack.** The Gems page holds the eight gems in every grade, Unknown Gems, imprint gems and Socket Kits
(`src/ui/packPages.js`). The wagon, the bank and the stores filter by the same pages.

**On the wire and in the save.** `sockets`, `socketFails` and a kit's `gemBack` are declared item fields; `validSocket`
is the one law both lanes read: only on a piece that takes sockets, never past the most it can have, its failed tries no
more than the next socket can have, and each gem line exactly its gem's line for that piece. Gem lines stay in
`affixes`, marked with their gem. No crafted or bound piece holds an ordinary gem. A crafted piece with a socket made
since is no longer as its record says, so it trades by hand and is not listed on the Market.

**The switch.** `sockets` on the staff page's Settings (`src/net/jewelParts.js`). While it is off, nobody can try for a
socket, or make or use a kit. The return of ordinary gems has no switch.

## Rules

- **No ordinary gem goes in a socket online**, and a gem set in one never comes out.
- **Rank never changes a socket's chance.** It opens the try.
- **A failed try never harms the piece.**
- **Every grade goes into a craft.**
- **A piece's gems give at most one Rare line of a kind**: gems of one kind together read no more than the top of that
  kind's Rare band (fire 6, leech 7, damage 25, an attribute 10). The card shows each gem's number and says when the cap
  bites.
- **Shops do not roll** graded gems; **off is DFU exactly** (with the `loot-rarity` row off there are no sockets and no
  graded finds); **a seed's draws stay its seed's** (every new draw comes after the old).

## Daggerfall Unity

DFU's eight gems are plain ingredients found in its loot tables and sold at its counters, untouched here. Sockets, the
tries and kits, grades, the find and the bosses' gems are the game's own. A graded gem is a DFU-style ingredient, so the
potion maker lists it; no potion recipe takes one.

## Code and tests

- `src/net/socketLaw.js` - the tries, their chances and goods, the six kits
- `src/systems/loot/socketGear.js`, `socketCraft.js`, `lootRarity.js` - the pieces, a try's answer, the passes,
  `validSocket`
- `server-account/src/sockets.js` - a try as the service decides it
- `src/scenes/socketBenchHost.js`, `gemReturnHost.js` - the player's hand at the bench, the ordinary gems' return
- `src/systems/loot/gemGrades.js`, `src/systems/gems.js` - grades, lines, the world's find
- `src/systems/reforge.js` - setting, extracting and giving back
- `test/systems/loot/socketlaw.test.js`, `test/net/sockets_service.test.js`, `test/net/socketkit_trade.test.js`,
  `test/scenes/socketbench.test.js`, `gemreturn.test.js`, `test/ui/sockettabs.test.js` - the craft, the kits, the bench
- `test/systems/gem1_sockets.test.js`, `loot20_sockets.test.js` - what gear is found with, grades, the find
- `test/net/clothgems_gems.test.js` - grades at the bench; `tools/mutants/gem_sockets.json`

## Open

- Online a socket takes only an imprint gem until the special gems made for sockets are in the game.
- Sockets show on the card and tile only; the 3D weapon models carry no socket mesh.
- Setting a gem changes a quickslot weapon's key, so its hotbar slot goes to a ghost.
