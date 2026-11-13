# Professions

Online play has ten life skills: five that gather (Mining, Logging, Herbalism, Hunting, Fishing) and five that craft
(Smithing, Building, Outfitting, Provisioning, Enchanting). The player gathers at nodes in the world with Foraging's
tools, refines and crafts at stations in town shops, homes and guild halls, and trades on the Notice Board's market in
Marks, the server's own currency (shown to the player as silver). Offline play has none of it.

## How it works

**Tracks and ranks.** Each track runs rank 0 to 100 on 10 x rank squared XP (Novice 0, Apprentice 25, Journeyman 50,
Expert 75, Master 100). Seven material tiers open at ranks 0, 10, 25, 40, 55, 70 and 90. A harvest gives 15 XP a tier,
half again for a clean act, a quarter for a node more than two tiers below the rank's top. Most crafts give 20 XP a tier
on the same quarter rule; the first make of each pattern at each tier pays the track's own first-make share
(`FIRST_MAKE_SHARE`). A character may take at most two crafts above Journeyman. There is no daily cap on gathering;
each node is worked once a character a UTC day.

**Disciplines.** The five crafts hold eight disciplines: Smithing (smithing, jewelcrafting), Building (carpentry,
masonry), Outfitting, Provisioning (alchemy, cooking) and Enchanting. A recipe raises its craft's track.

**Specialisations.** At rank 50 and rank 100 a track takes one choice (a merged craft offers its disciplines' four).
A new choice is free and immediate for a day after it is made; after that a change costs 1,000 Marks, takes effect at
once and locks the track's next paid change for seven days. Two choices (Couturier, Saddler) are shown but not yet
choosable.

**Nodes.** Which nodes stand on a map pixel today is a hash of the pixel and the UTC day, so every client sees the same
herb patches, veins, boulders, trees, fishing schools and bodies. The service rolls every yield. It holds no map: it
learns a pixel's climate and region from clients, and a pixel is confirmed once three accounts at least a week old
agree. On unconfirmed ground herbs and trees stay at tier 2 and veins at tier 3, and a region's signature ore waits for
witnesses. Each province past the Bay is rich in some node kinds and may stand its own ore; Cyrodiil is rich in all
(`src/net/provinceNodes.js`).

**Witnessed ground on the map.** Online, the held map washes confirmed ground in copper, the legend's "Witnessed
ground", with a Ground switch in its key that is on by default and kept in the save (`src/ui/witnessMapMark.js`). The
farthest zoom draws none, and the switch there says to zoom in. Once a UTC day the service lays the day's confirmed
ground as tiles of 64 x 64 map pixels keyed by the world pixel, so a province and the sea past the Bay show as the Bay
does (`server-account/src/witnessTiles.js`). The map reads the tiles in view (`POST /v1/prof/ground`) through the
professions' book (`src/net/profBook.js` `askGround`). A pixel the player's own reads hear confirmed shows at once.
Ground other players confirm today shows the next UTC day.

**The acts.** Every harvest is worked with its tool on the thing itself, and a clean act yields and pays more within a
fixed bound. Of the gathering acts only fishing has a contest; the rest ask for care, never timing. A blow lands where
the look meets the work (`src/scenes/gatherContact.js`), and a swing at the air counts nothing and wears nothing. Only
a step harms a patch: where the feet stood as the act began counts for nothing (`HERB_ACT.stepM`).

| Profession | Tool | Act |
|---|---|---|
| Herbalism | Sickle | reap the plants nearest the look; a step among the uncut plants bruises the patch |
| Herbalism | Basket | take the finds on the patch's ground, the one looked at or the nearest; a step crushes one |
| Mining, quarrying | Pick-Axe | strike the rock; a strike in its spreading crack counts double and may free a gem |
| Logging | Wood-Axe | chop the trunk; a blow in the cut deepens it and counts double; the tree falls |
| Hunting | Skinning Knife | hold the knife to open the hide neck to tail; moving the feet tears it |
| Fishing | Fishing Rod | cast, wait out the nibbles, strike at the bite, tire a fighter and reel it in |

**The rod.** The cast flies 3 to 12 m along the look, by how long the key was held. A strike at a nibble spooks the
fish for longer. A strike within the bite's window hooks it (`tugWindow`). A small fish comes straight in. A fighter
runs across the water, darting and resting as its species does, and is held in the catch zone with the look while the
reel is held (`fishZone`, wider with rank). That tires it, and a tired fish is reeled in from where it tired. Reeling
off the zone strains the line, and so does a dart; full strain slips the hook, heard as the line letting go. Letting
go eases the strain but gives the fish its strength back, and snatching at the reel gives it more.

**The fish's fight** comes from its Deep Waters species, its size and rarity (`src/scenes/fishHost.js` `fishFight`); a
school's fights harder. A fight past `FISH_ACT.haulS` comes in plain.

Each station has its own act too: heat at the anvil, plane at the workbench, stitch at the loom, chisel at the mason's
bench, facet at the jeweller's bench, the pan at a fire.

**Motherlodes.** Three tier-6 veins rise each UTC day on confirmed ground (mountains and deserts first), one in each
third of the day. Each stands two hours or until 20 characters have struck it; each striker gets ore and 10 Marks, once an account a
day. Warnings come 10 minutes ahead (30 with Motherlode Sense).

**Where materials go.** A harvest lands in the Materials Bag, else the pack, as an ordinary item. A skinned body's
meat goes to the Stores, for a client that asks it so (`butcheryStores`, `server-account/src/professions.js`
`harvestNode`). The service counts what it handed out, and only counted units can go into the **Stores**, a
per-character inventory the account service keeps (5,000 of a material at most). At a station the Crafting page draws
Put everything in and Your Stores over the station worked there. A station draws from the Stores, the bag and the pack.
A unit the service never counted is **loose**: a station may use it, but nothing made from it reaches a writ, guild
Stores or the market.

**Stations.** A station is a shop counter (paid in gold), a station placed in the player's home or guild hall (free),
or a caravan's station for its visitor:

| Station | Shop | Work |
|---|---|---|
| Forge, anvil | Weaponsmith, Armorer | smelt, burn charcoal, smith, temper |
| Jeweller's bench | Pawn Shop, Gem Store | jewellery |
| Workbench | Furniture Store | saw planks, staves, bows, arrows, furniture |
| Loom | Clothing Store | cure, weave, spin, leather, garments, temper |
| Mason's bench | General Store | cut, mortar, stone decor |
| Alchemy | Alchemist, Mages Guild hall | brew, transmute |
| Enchanting | Mages Guild hall | disenchant, reforge |
| Fire | any hearth or campfire | dishes |

**Crafting.** The station lists patterns (Longsword, Cuirass, Ring...) and the player picks the material from what is
held. If an input is missing, the station plans the refining chain from what is held and runs those works first
(`chainPlan`), never down a tier. A craft rolls a quality (Crude, Standard, Fine, Superior, Masterwork) by the margin of
rank over recipe; a clean act, a matching rank-50 choice, and Warforged, Heartwood or Hardened Leather each add a step.
Superior is Magic and Masterwork is Rare in Loot Rarity. A crafted piece carries a provenance id the service signed.

**The anvil's weapons.** The anvil makes every DFU melee weapon but the Staff (a carpenter's), and Roleplay &
Realism: Items' Light Flail and Archer's Axe, in every metal (`src/net/recipeLaw.js` `WEAPON_PRODUCTS`). The Light
Flail takes the Flail's 3 ingots, Copper and Cured Leather. The Archer's Axe takes 2 ingots, Copper and an Oak Plank.
The anvil lists the two only while the mod's `newWeapons` class is registered (`src/ui/professions/profPages.js`
`anvilMakes`), and online play always registers it (`src/systems/online/onlineLane.js`).

**Temper and reforge.** Tempering raises a piece of Rare or below one quality step, up to Superior, for half its
recipe's materials. Reforging (Enchanting 50) replaces one property of a Magic or Rare piece for 2 or 5 Arcane Essence,
doubled for each earlier reforge of that piece.

**A Master's work.** A Master may make one Legendary piece a UTC day of a wearable kind. The crafter chooses its three
lines (at most one that procs); the service rolls their values inside the Legendary band. It spends the recipe's goods
plus 2 Heartwood, 3 Pearls and 10 Arcane Essence. A catalyst counts only if the character gathered it or bought it on
the market with silver (`own` or `bought`, `src/net/masterLaw.js`). One traded, looted or bought with gold never counts,
from the pack or the Stores. The Master box names how many such units the character holds (`masterNeeds` `walled`).
A Pearl jewel's own Pearl is a good, not a catalyst, and may be any Pearl.

**Marks.** Only the account service holds Marks, and it mints them only for acts a server witnessed: Court writs,
crafting writs, gate, raid, serpent, Elite Breach and fallen-star receipts (together at most 150 a day), Siege
Honours, guild deeds, Motherlodes. Two small faucets are capped by the day instead of witnessed: a find while gathering
and a find in loot. A Bank of the Empire counter buys Marks at 8 gold each, 300 a day; gold never buys Marks.

**The Notice Board.** Every rumour board in a town is one board for that town. It holds up to 30 player notes and 20
server notices. An account may have three notes pinned (1, 3 or 7 days); three reports from established accounts hide
a note until a moderator decides. The board also opens the Work tab and the Market.

**Writs.** Court writs ask a region's materials from the Stores and pay Marks (units x value x 1.2), XP and Renown,
three an account a day. Crafting writs ask potions, dishes or Repair Kits the character made, from the guild that
would want them, three an account a day. Guild writs and commissions move Marks a guild or player already holds,
standing seven days.

**The Market.** A listing is a Stores material or a crafted piece, in Marks (or a realm character's gold, walled off
from anything that earns Marks), for 72 hours on every board. A buyer in the listing's region takes it at once;
elsewhere the courier's fee is paid by the road between region hubs. Buy orders stand seven days. A sale pays 5% tax.
Masterworks may go to a 24-hour auction (5% least raise; a bid in the last two minutes adds two). Every province past
the Bay has a market hub: its capital, else its largest city (`src/systems/region/marketHubs.js`).

**Seeing nodes.** Nodes near the player show on the compass in their profession's colour. In the world they glint, show
an outline, or both, by the Resource highlights setting.

**The tool on its work.** The tool in the hand is moved onto the point its blow lands on. The Wood-Axe's edge stops
at the trunk's near side, so a thick trunk takes the blow earlier in the swing. Its first blow opens a cut where it
lands, drawn on the bark and deepening blow by blow; each blow shudders the tree away from the player and throws
chips from the struck point (`src/scenes/treeShake.js`). The tree creaks at half its chops.

**A tree falls** (`src/scenes/treeFall.js`). On the last chop the tree itself, its 3D tree or its picture, turns about
its root away from the player, slowly and then all at once (`renderer.setFell`), its shadow falling with it. Where it
lands it breaks apart: its trunk into logs that bounce and lie along its line, its crown into leafy clumps and branches,
under a cloud of dust. Then its stump stands. The logs lie until walked over or a while passes; the rest settles and
sinks away. A harvest refused stands the tree again, its pieces gone.

**The rest.** The Pick-Axe's crack spreads from the rock's heart as the eye sees it (`src/systems/veinCrack.js`), and
chips fly from each strike. The Sickle reaps the patch's plants nearest the look first, each going under as its stems
are drawn back (`src/scenes/plantCut.js`) and throwing its leaves; an act ended before its last plant stands them
again. The Basket's finds lie on the patch's ground (`src/scenes/gatherMarks.js`), and its free hand reaches for each,
closes on it and lays it in; a find stepped on is crushed and lost. An Apothecary's Friend never bruises a patch. The
knife's line lies along the body's top. The debris is the gathering's own art: the sprite forge's renders of models of
its own (`tools/sprite-forge/items/gather.py`), each in a canvas of its size's aspect, worn through
`src/systems/gatherDebrisArt.js`.

## Rules

- **Online only; DFU's makers untouched** (Mac). The potion maker, spellmaker and item maker stay Daggerfall's; offline
  play earns nothing toward a profession.
- **Daggerfall's items first** (Mac). A material or product is DFU's own template wherever DFU has one; new templates
  only in the reserved range 600-699, registered by `src/systems/professions/profTemplates.js`. The tools are
  Foraging's but two: the Skinning Knife (603) and the Fishing Rod (604), fishing's tool in the Fishing-Net's place.
  The rod is shelved and looted where the net was and woven at the loom of a Linen Bolt and a Pine Plank; a net
  already owned still casts. Each tool shows in the hand while its act plays (`07-Rendering/First-Person-Forge.md`).
- **The Stores are the server's.** Only the service's own harvests, crafts, purchases, writ returns, counters and
  spoils enter them; a pack item the service never counted never does (`src/net/bagLaw.js`).
- **The nodes are the clock's; yields are the service's** (`src/net/nodeLaw.js` `NODE_SALT`).
- **The hands do the work** (Mac): every harvest and craft is an act the player plays.
- **Crafting does not retire loot** (Mac): a craft reaches Rare (Masterwork), a Master's work Legendary; Aetheric,
  Artifact and Sigil pieces are never craftable (`src/net/masterLaw.js`).
- **Marks, not gold** (Mac): everything priced between players is in Marks, and gold never buys Marks
  (`src/net/marksLaw.js` `MARKS_BANK`).
- **No day's cap on life skills** (Mac). Two bounds stand against a modified client: four unconfirmed dungeon veins an
  account a day (`DEEP_UNCONFIRMED_PER_DAY`) and Hunting's rare hides (`HIGH_HIDES_PER_DAY`).
- **A perk is tried before it is kept** (the owner): the day's free trial and the seven-day lock (`RESPEC`,
  `SPEC_TRIAL_S`).
- **Resource highlights are the player's choice** (the owner): Glint, Outline or Both (`src/systems/features.js`
  `resource-highlights`).
- The switch is `PROFESSIONS_OPEN` in `server-account/wrangler.toml` (`off`, `dev`, `on`); it is `on`.

## Daggerfall Unity

DFU has no crafting skill, no gathering and no player market. Its three makers (`DaggerfallPotionMakerWindow`,
`DaggerfallSpellMakerWindow`, `DaggerfallItemMakerWindow`) are kept as they are, and Alchemy and Enchanting are layers
beside them online. The professions are this game's own: online play needed a skill path the service can witness.
The rod's contest takes Destiny: Rising's fishing as its model: nibbles, a bite, a catch zone held with the look, and a
line that strains.

## Code and tests

- `src/net/professionLaw.js` - tracks, ranks, tiers, specialisations, materials, works, Court writs
- `src/net/recipeLaw.js` - every recipe, quality, craft XP, first makes, station acts
- `src/net/nodeLaw.js`, `src/net/provinceNodes.js` - nodes, yields, the witnessed world, province richness
- `src/net/chainLaw.js`, `src/net/temperLaw.js`, `src/net/masterLaw.js` - the chain, temper and reforge, a Master's work
- `src/net/marksLaw.js`, `src/net/boardLaw.js`, `src/net/marketLaw.js` - Marks, the board, the market and auctions
- `src/net/writLaw.js`, `src/net/craftWritLaw.js` - guild writs and commissions, crafting writs
- `src/net/motherlodeLaw.js`, `src/net/trophyLaw.js`, `src/net/bagLaw.js` - Motherlodes, trophies, carried counts
- `src/systems/herbAct.js`, `src/systems/mineAct.js`, `src/systems/chopAct.js`, `src/systems/traceAct.js`,
  `src/systems/fishAct.js` - the gathering acts
- `src/scenes/gatherHost.js`, `src/ui/professions/profPages.js`, `src/ui/professions/craftHall.js` - gathering in the
  world, the station pages, the Crafting page
- `src/ui/nodeMarks.js`, `src/render/nodeGlint.js` - compass marks and the glint
- `src/scenes/gatherContact.js`, `src/scenes/gatherMarks.js` - where the look meets the work, the marks in the world
- `src/scenes/treeShake.js`, `src/scenes/treeFall.js`, `src/scenes/plantCut.js` - the struck tree's shudder, its fall
  and breaking, the Sickle's cut plants; `src/systems/gatherDebrisArt.js` - the cut, chips, logs, branches, leaves,
  dust, the Basket's finds and the Sickle's leaves; `tools/sprite-forge/items/gather.py` - their models
- `src/scenes/treeHost.js`, `src/scenes/mineHost.js`, `src/scenes/herbHost.js`, `src/scenes/huntHost.js`,
  `src/scenes/fishHost.js` - each profession's kind in the gathering host
- `test/combat/toolforge.test.js`, `test/scenes/gathercontact.test.js` - the tools on their work, the look on the work
- `test/systems/prof1_client.test.js`, `test/net/prof2_client.test.js`, `test/systems/prof4_client.test.js`,
  `test/systems/prof7_client.test.js`, `test/world/terrain/prof8_client.test.js` - each kind's act and host
- `test/systems/gatherfeel.test.js`, `test/systems/profreticle.test.js` - the acts' sounds and marks
- `test/systems/gather_debris_art.test.js` - the debris's renders and their door
- `server-account/src/witnessTiles.js`, `src/net/witnessTileLaw.js`, `src/ui/witnessMapMark.js` - the witnessed ground's
  tiles, their law and the held map's wash
- `server-account/src/professions.js`, `server-account/src/market.js`, `server-account/src/marks.js` - the service
- `test/net/prof1_service.test.js` .. `test/net/prof12_service.test.js` - each profession's law and service
- `test/net/craft1_chain.test.js` .. `test/net/craft5_consumables.test.js` - the chain, patterns, five crafts, temper,
  consumables
- `test/net/masterart_law.test.js`, `test/net/perktrial.test.js`, `test/net/craftwrits_law.test.js`,
  `test/net/prof2b_motherlode.test.js`, `test/net/marks1.test.js`, `test/net/notice1.test.js`
- `test/scenes/nodemarks.test.js`, `test/scenes/nodeglint.test.js`, `test/ui/professions/crafthall.test.js`
- `test/net/smithrri.test.js`, `test/net/butcherstores.test.js`, `test/ui/professions/fb1029_benchstores.test.js`,
  `test/ui/fb1031_witness.test.js`, `test/ui/witness_map.test.js` - the anvil's mod weapons, the meat to the Stores, the
  bench's Stores bar, the witnessed ground

## Open

- Couturier (two-colour dyes) and Saddler (a wagon upgrade) wait for their systems and cannot be chosen.
