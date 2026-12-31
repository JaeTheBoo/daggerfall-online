# Gathering Tools

The Wood-Axe, Pick-Axe, Sickle, Basket, Fishing-Net and Skinning Knife are pieces of equipment. Each has a slot, a
rarity and affixes, and gives its affixes only from its slot. Daggerfall Unity has none of this. It builds on the
professions (`Professions-Arc.md`), Foraging's tools (`Foraging.md`) and the loot ladder (`Loot-Rarity.md`).

## How it works

**The slots** (`src/characters/gatheringSlots.js`). The equip table has five more, 27 to 31:

| Slot | Takes | Works |
|---|---|---|
| Axe | Wood-Axe | trees and Amber Trees |
| Pick | Pick-Axe | ore, stone and gem veins |
| Herbs | Sickle or Basket | herbs and other plants |
| Net | Fishing-Net | fish |
| Knife | Skinning Knife | hides and body parts |

A tool in the pack still gathers, and gives no affix. The equipped tool is used first. A tool changes no look, armour or
attack. One whose slot is wrong for it is put back in the pack by the item law (`src/systems/item/itemLaw.js`).

**The affixes** (`src/systems/loot/toolAffixes.js`). `TOOL_RANGES` holds what each rolls. A value is a per cent, unless
the table says otherwise. A share raises the odds from what they are: 20% on a chance of 3 in 100 makes 3.6 in 100.

| Affix | Magic | Rare | Legendary | Tools | What it does |
|---|---|---|---|---|---|
| Yield | 3-6 | 6-12 | 12-20 | all but the Pick-Axe | More from each node |
| Rare Finds | 5-10 | 10-20 | 20-35 | all but the Pick-Axe | Resin and Amber, a second and rarer herb, pearls and scales, clean pelts and rare parts |
| Gatherer | 8-12 | 12-20 | 20-30 | all | The chance of one more material |
| Rare spawns | 5-10 | 10-20 | 20-35 | all | Rare nodes stand more often |
| Steady Hand | 10-15 | 15-25 | 25-40 | all | Wider timing in the act |
| Quick Work | 5-10 | 10-20 | 20-30 | all | Less time at a node |
| Long Wear | 25 | 50 | 100 | all | More uses before a repair |
| Keen Eye | 50 m | 100 m | 150 m | all but the Knife | The compass marks nodes farther away |
| Ore Yield | 3-6 | 6-12 | 12-20 | Pick-Axe | More ore and stone |
| Deep Veins | 10-15 | 15-25 | 25-40 | Pick-Axe | More ore from a dungeon's veins |
| Gem Yield | 8-15 | 15-25 | 25-40 | Pick-Axe | More ordinary gems from gem veins |
| Gem Quality | 5-10 | 10-20 | 20-35 | Pick-Axe | Flawless and Perfect gems come more often |
| Unknown Gem Find | 10-15 | 15-30 | 30-50 | Pick-Axe | Unknown Gems come more often |
| Find of one gem type | 10-20 | 20-40 | 40-60 | Pick-Axe | One of the four types comes more often. A tool has one such line |
| Regrowth | 3-5 | 5-8 | 8-12 | Wood-Axe, Sickle, Basket | The chance to harvest the same node again |
| Shoal | 20-30 | 30-50 | 50-80 | Fishing-Net | The chance of one more fish |
| Butcher's Cut | 10-20 | 20-40 | 40-60 | Skinning Knife | The chance of one more Raw Meat |

**On a tool.** A Magic tool has up to two affixes, a Rare up to four and a Legendary five, as other gear does. The four
that ease the work roll half as often as the rest. A tool holds no enchantment, socket or imbue, and no combat affix.
Six Legendary tools have a name of their own, one for each kind (`TOOL_LEGENDARIES`).

**Where they come from.** Any loot may hold a tool beside its other pieces, always Magic or better
(`src/systems/loot/toolFinds.js`). Each kind is as likely, and the rarity follows the loot's source. A crafted tool takes
up to three gems: one place from the first, two at rank 25 and three at rank 55 (`TOOL_PLACE_RANKS`,
`src/net/recipeLaw.js`). A tool's gem has a list of its own for each kind (`src/systems/loot/gemAffixes.js`). A place
with no gem gives a random Minor affix. There is no Master's work for tools.

**The home's word** (`src/net/realm/toolWord.js`, `server/src/homeTools.js`). What a tool gives is read from the save the
character's home holds, never from the page. At a harvest the page asks its home for a signed word on the tool in the
node's slot, and the account service counts that word alone (`server-account/src/harvestTool.js`). A word is good for a
short time and for one slot. With no word the harvest goes on, and the tool adds nothing. A change of tools saves the
character at once.

**Rare spawns.** A home's roll of a pixel keeps what three tools gave as it was made: the axe, the pick and the herb
tool. In that pixel a region's own ores and woods, its Rare and rarer herbs and the two richer gem veins are that share
more likely (`src/net/nodeLaw.js`, `regionalNodes.js`, `gemVeins.js`), and the count of nodes stays. A net's stands a
third school by a chance of twice its share (`schoolCount`). A knife's makes the lone foes of the wild rare animals more
often, those whose hide is of tier 4 or more (`src/systems/hunt/rareAnimals.js`). A node of a roll with more Rare spawns
than the tool in use has takes no affix of that tool, so a swap gains nothing.

**At the harvest.** A tool's share and a specialisation's own raise add, and neither multiplies the other. Where Rare Finds has no odds to raise, a second
herb or a clean pelt, a quarter of it is the chance (`FIND_WITHOUT_ODDS`). A Gatherer on clothing and one on the tool
add, to 40% (`src/net/gathererLaw.js`), and neither gives a second gem of a vein. A hide of tier 5 or more still counts to
the day's three. A Motherlode takes no affix but the two that ease the act.

**Regrowth.** The account service rolls it at a tree's or a patch's first harvest. The node stands again after 2.5
seconds (`src/scenes/nodeRegrowth.js`) and gives a full harvest once more. The second never grows back, and an Amber Tree
never does.

**The acts.** `actHelp` (`src/systems/gatheringGear.js`) gives an act the two that ease it. Steady Hand widens the glint,
the ring, the hand's turn, the net's tug and the cut's line. Quick Work takes its share off swings, waits and lengths,
and never off the part the player must time. Keen Eye adds to a node's own compass range, and past a Prospector's 500 m
the longer of the two counts. The compass then marks 32 nodes at most.

**Wear and repair.** A tool with affixes loses a use as a plain one does, and Long Wear leaves some uses unspent
(`src/systems/foraging/foragingInstall.js` `wearLasting`). At nothing it stays in its slot, gives nothing and works no
node. One Repair Kit of any metal makes it whole, and so does a smith. A kit goes to a tool only when the player names it.
Worn gear with Repairs Objects mends a tool too, and one in its slot as early as any worn piece
(`src/systems/enchantments.js` `repairsObjectsTarget`). A plain tool breaks for good, and no kit mends it.

**On screen.** The enhanced pack has a row of five sockets under the accessories, a named one for each slot
(`src/ui/gathering/gatheringShelf.js`). A tool there is a worn piece: a press shows its card, with Take off and Repair,
and it can be dragged off. An empty slot shows a dim picture of what it takes. A press on it lists the pack's tools for
that slot, and a press on one of those equips it (`gatheringWindow.js`). The classic pack has the word "Tools" in the
corner of the figure, which opens the same slots as Daggerfall's lists (`src/ui/native/gatheringPickers.js`).

**The switch.** `toolAffixes` on the staff page's Settings (`src/net/jewelParts.js`). While it is off no tool is found or
made with affixes. The ones players have keep working.

## Rules

- **A tool counts only from its slot** (the owner), and the server decides: it reads the tool when it places the nodes and
  again when it confirms the harvest.
- **Bonuses add up** (the owner): neither the affix nor the skill multiplies the other.
- **No tool is a part of a fight.** Its affixes touch no enemy and no player.
- **One second harvest a node**, whatever the tools.

## Code and tests

- `src/characters/gatheringSlots.js`, `src/systems/gatheringGear.js`, `gatheringPanel.js`, `gatheringWords.js` - the slots
- `src/systems/loot/toolAffixes.js`, `toolFinds.js`, `gemAffixes.js` - what a tool rolls
- `src/net/toolGifts.js`, `src/net/realm/toolWord.js`, `spawnLaw.js`, `server/src/homeTools.js`, `homeSpawns.js` - what a
  tool gives, and the home's word on it
- `server-account/src/harvestTool.js`, `professions.js` and migration `0256` - the harvest's side
- `src/systems/mineAct.js`, `chopAct.js`, `herbAct.js`, `fishAct.js`, `traceAct.js` - the acts
- `src/ui/gathering/`, `src/ui/native/gatheringPickers.js` - the row of slots, its lists, and the classic pack's
- `test/characters/gatheringslots.test.js`, `test/systems/toolaffixes.test.js`, `gatheringgear.test.js`,
  `gatheringgear_acts.test.js`, `test/net/toolgifts.test.js`, `toolcraft.test.js`, `test/server/harvest_tools.test.js`,
  `test/ui/gathering/gatheringwindow.test.js`, `tools/mutants/gathering_tools.json`
