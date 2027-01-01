# Special Gems

Seventy-six gems, each one of a kind, that online sockets take. A jeweler opens an **Unknown Gem** to get one.
Fifty-eight have an effect of their own and eighteen give a weapon a technique. Daggerfall has none of this.

## How it works

**Where they come from.** Unknown Gems come from gem veins and Amber Trees (`Gem-Veins.md`), and 1 in 100 elites and
champions holds one (`src/systems/specialGems/leaderGem.js`), each type as likely. The game server alone rolls that,
with no Luck and no Magic Find.

**Opening one** (`src/net/specialGemLaw.js`, `server-account/src/gemRefine.js`). At a jeweller's bench, from
Jewelcrafting rank 25, for 2 Gold and 50 Arcane Essence. Gold that the player carries goes into the Stores first, before
the gem leaves the pack: no save goes while an act holds the character's record. It pays 100 experience. The service
picks the gem from its type's list by weight, so neither rank nor skill changes it:

| Type | Common | Uncommon | Rare | Very rare |
|---|---|---|---|---|
| Weapon | 40% | 32% | 24% | 4% |
| Technique, Armour, Accessory | 55% | 28% | 13% | 4% |

**The chipping game** (`src/net/chipStone.js`, `src/scenes/refineBenchHost.js`). The gem goes into the pack before the
first blow, so nobody can lose it. The player then chips the rock off with a mallet and a chisel. An opening with no
slip gives its Arcane Essence back. The page sends its blows and the service plays them again on the same stone.

**Three for one.** Any three special gems make one Unknown Gem of a type that the player picks. It uses nothing else and
pays no experience.

**The record.** Each gem has a row in `gem_records`. Its id stays with it in the socket's own word, so a copied gem is
found out by the save's check (`gemRecords.js`). A gem found a moment ago can reach a save before its row does. It then
has a short wait, counted once from the save that first showed it (`gem_waits`), and after that it is a finding. While a
gem, loose or set, has no row, it cannot be sold, traded or stored for others (`gemRefusal`).

**A lost answer.** The page keeps a work it asked for until the service speaks of it, and asks again when the bench's
tab opens (`src/net/profBook.js`). One work gives one gem to the one character that asked for it. A refusal names the
gems that are used up, and only those leave the pack.

**Setting one** (`src/systems/specialGems/gemFit.js`, `setGems.js`). A gem goes only in gear of its type, in the pack or
at a bench, for nothing and for good. A piece takes no second gem of the same kind, one technique in all, one Brand and
one Mind. A Technique gem asks a weapon whose family knows it.

**Eight at once** (`workingGems.js`, `gemPicks.js`). Three gems on weapons work, three on armour and two on accessories.
Past that the player chooses on the equipment page. With a place full, a gem turned on puts the one turned on longest
ago to sleep. Two gems of one effect count once. Technique gems stand outside this limit.

## The effects

`src/systems/specialGems/effectNumbers.js` holds every number. "The hit" is the hit that set an effect off. "Your
average hit" is a running mean of about twenty hits (`gemState.js`).

| Gem | Rarity | Effect | What it does |
|---|---|---|---|
| Blue Topaz | Common | Frostbite | Each hit slows the enemy for 3 seconds: its movement by 20% and its attacks by 10%. |
| Heliodor | Common | Dazzle | Your first hit on each enemy makes its next attack miss. |
| Moss Agate | Common | Grasping Vines | 10% chance on a hit to root the enemy for 2 seconds. It can still attack. |
| Tourmaline | Uncommon | Storm Arc | 20% chance on a hit to arc to 3 enemies within 6 meters, for 40% of the hit as shock. |
| Tektite | Uncommon | Skystone | 10% chance on a hit to drop a burning rock a second later. It does 60% of the hit as fire within 2 meters. |
| Carnelian | Uncommon | Carry Through | Damage beyond what killed an enemy passes to the nearest one within 5 meters, up to 50% of the hit. |
| Pyrope | Uncommon | Firebrand | 50% of the weapon's damage becomes fire. Armor does not stop that part. |
| Cryolite | Uncommon | Frostbrand | 50% of the weapon's damage becomes frost. Armor does not stop that part. |
| Fulgurite | Uncommon | Stormbrand | 50% of the weapon's damage becomes shock. Armor does not stop that part. |
| Adamite | Uncommon | Venombrand | 50% of the weapon's damage becomes poison. Armor does not stop that part. |
| Charoite | Uncommon | Spellbrand | 50% of the weapon's damage becomes magic. Armor does not stop that part. |
| Fire Opal | Rare | Ember Burst | An enemy you kill explodes, for 40% of the killing hit as fire to the nearest 5 enemies within 4 meters. |
| Labradorite | Rare | Seeking Wisps | 15% chance on a hit to release 3 wisps. They home in on enemies within 10 meters, for 20% of the hit each as magic. |
| Bloodstone | Rare | Phantom Blades | 10% chance on a hit to pierce the enemy with 6 phantom blades. Each does 10% of the hit, and the bleed 30% over 3 seconds. |
| Zircon | Rare | Mind of Fire | Each hit does extra fire damage: 1% of the hit for every 10 Intelligence. |
| Aquamarine | Rare | Mind of Frost | Each hit does extra frost damage: 1% of the hit for every 10 Intelligence. |
| Lapis Lazuli | Rare | Mind of Storms | Each hit does extra shock damage: 1% of the hit for every 10 Intelligence. |
| Dioptase | Rare | Mind of Venom | Each hit does extra poison damage: 1% of the hit for every 10 Intelligence. |
| Amethyst | Rare | Mind of Magic | Each hit does extra magic damage: 1% of the hit for every 10 Intelligence. |
| Kunzite | Rare | Rising Tempo | Each hit in a row gives 4% attack speed for 4 seconds, up to 20%. A miss ends it. |
| Celestite | Very rare | Hailstorm | 10% chance on a hit to start a 5-second hailstorm within 3 meters. It does 25% of the hit as frost each second. |
| Black Opal | Very rare | Maelstrom | 10% chance on a hit to pull enemies within 6 meters to your target, once in 10 seconds. |

| Gem | Rarity | Effect | What it does |
|---|---|---|---|
| Tiger's Eye | Common | Aftershock | Landing from a jump staggers enemies within 3 meters, once in 15 seconds. |
| Desert Rose | Common | Dust Veil | 10% chance when you are hit to raise sand for 3 seconds. Enemies within 3 meters miss 20% more often. |
| Aventurine | Common | Lucky Break | When an enemy misses you, you get back 3% of your fatigue. |
| Hemimorphite | Common | Static Charge | Each blow you take adds a charge. Charge 5 sets off a shock wave, for 60% of your average hit to the nearest 5 enemies within 4 meters. |
| Sardonyx | Common | Ringing Shield | A blow you block staggers enemies within 3 meters, once in 8 seconds. For a shield alone. |
| Snowflake Obsidian | Uncommon | Frost Nova | Dropping below 50% health freezes enemies within 5 meters for 2 seconds, once in 30 seconds. |
| Larimar | Uncommon | Breakwater | When 3 or more enemies are within 3 meters, a wave pushes them back 4 meters, once in 20 seconds. |
| Serpentine | Uncommon | Clear Blood | Poison or paralysis on you ends after 2 seconds, once in 60 seconds. |
| Blue Chalcedony | Uncommon | Sky Step | You can jump once more in mid-air. |
| Mahogany Obsidian | Uncommon | Shatterward | A magic shield on you that breaks bursts, for 80% of your average hit as magic within 4 meters, once in 8 seconds. |
| Fire Agate | Rare | Fire Trail | Running leaves flames for 3 seconds. They do 10% of your average hit as fire each second. |
| Iceland Spar | Rare | Afterimage | When you dodge a blow, that enemy attacks a copy of you for 4 seconds, once in 20 seconds. |
| Ocean Jasper | Rare | Circling Stones | A stone rises every 8 seconds, up to 3. It makes a blow 30% lighter, then hits the attacker for 20% of your average hit. |
| Chiastolite | Rare | Slipped Moment | A perfect dodge slows enemies within 8 meters by 50% for 2 seconds, once in 15 seconds. |
| Sodalite | Rare | Arcane Skin | Magicka pays for 25% of each hit you take, at 2 magicka a point, while you have any. |
| Phantom Quartz | Very rare | Decoy | Below 30% health, a copy of you draws attacks for 5 seconds, once in 60 seconds. |
| Pyrite | Very rare | Reflect | 20% chance to send an enemy's spell back at its caster at full power. You take none of it. |
| Titanite | Very rare | Giant Form | After you lose your full health in damage, you grow for 8 seconds, once in 90: 40% more damage, 1 meter more reach, no stagger. |

| Gem | Rarity | Effect | What it does |
|---|---|---|---|
| Selenite | Common | Soul Lantern | A kill leaves an orb that heals you or an ally for 3% of max health. |
| Rhodonite | Common | Shared Draught | When you drink a healing potion, allies within 8 meters get 30% of the healing. |
| Iolite | Common | Wayfinder | After 5 seconds without fighting, you run 10% faster. |
| Staurolite | Common | Bodyguard | Your sworn Revenant within 10 meters takes a blow meant for you, once in 30 seconds. |
| Apatite | Common | Last Reserve | Below 20% magicka, you get 30% of it back, once in 45 seconds. |
| Pyrrhotite | Common | Coin Draw | Gold from enemies you kill within 15 meters comes to you. |
| Hydrophane Opal | Uncommon | Overflow | Healing past full becomes a shield, up to 10% of max health. |
| Alexandrite | Uncommon | Twin Arts | After a damage spell, your next weapon hit does 20% more as magic. After a weapon hit, your next damage spell costs 10% less. |
| Angelite | Uncommon | Healing Light | Your healing spell leaves a circle of light for 4 seconds. It heals allies in it for 20% of the spell. |
| Benitoite | Uncommon | Split Bolt | A damage spell that hits one enemy also hits 2 others within 8 meters, for 10% each. |
| Ammolite | Uncommon | Lingering Ground | Your area damage spells stay on the ground for 4 seconds, for 5% of the spell each second. |
| Cat's Eye | Uncommon | Pounce | After 3 seconds without attacking, your next hit or damage spell does 40% more. |
| Sunstone | Rare | Guardian Flame | A flame burns an enemy within 3 meters every 2 seconds, for 15% of your average hit. |
| Orpiment | Rare | Contagion | When an enemy dies, your poison, burns, bleeds and lasting spells on it jump to the nearest enemy within 6 meters. |
| Star Garnet | Rare | Constellation | Each kill lights a star above you. Star 5 drops them all on enemies near you, for 60% of your average hit each. |
| Adularia | Rare | Two Moons | The full moon gives 12% spell damage and the new moon 12% weapon damage. In between, you get a part of each. |
| Ametrine | Very rare | Shared Fate | Your hit links up to 3 enemies near the target for 5 seconds. Each takes 15% of the damage the others take. |
| Jet | Very rare | Restless Dead | 10% chance that an enemy you kill rises as a ghost and fights for you for 8 seconds. |

The eighteen techniques are in `05-Combat/Weapon-Techniques.md`.

## How an effect works

**Who does what** (`gemStage.js`). An effect asks its scene for the player's body, the allies, the enemies and the
harm. The page answers for the enemies it runs (`src/scenes/specialGemHost.js`) and the game server for its own
(`game-server/src/gemMeans.js`, `seatGems.js`). Each end keeps its own state and acts only on its own enemies. What
hangs on the player's body alone (stones, stars, flames, the giant) runs at one end: the server's in its rooms, else the
page's. A page never harms an enemy that a server holds.

**The words between them** (`src/net/gemWire.js`). The server sends what to show in a `gem` frame. The page says a few
things only it knows: a perfect dodge, a broken shield, a cure, a landing, where a sworn Revenant stands and that a
technique was used. Each is held to what the server can see and to the gem's own wait. An arrow or a spell that only the
page saw land counts for the gems no quicker than the enemies near can strike (`seatGems.js`), and Reflect turns spells
no oftener than its chance, past a few in a row (`heldCasts.js`).

**From room to room.** A gem's waits, charges and counts go with the character to its next room (`gemState.js`
`packGemState`). What was still to come, such as a rock in the air, stays behind.

**Harm.** A gem's harm is a follow-up of its own, with the gem's name on it. It sets off no other effect that asks a
hit, and a kill by it sets off no other kill gem, but Contagion and Coin Draw always count. An element's part goes by
the enemy's resistance and the player's own element affixes. A Brand's part passes armour by, and stays the weapon's own
on an enemy that resists it.

**Holds** (`foeHolds.js`). Slow, rooted, frozen, stone and fooled are kept on the enemy. A boss, a colossus and an enemy
Revenant are slowed half as much, and are never held, shoved or turned to stone. A copy fools them for 2 seconds.

**Guards** (`guardGems.js`). They stand after armour and outside the guards' composite ceiling, in this order:
Bodyguard, a stone, Arcane Skin, Overflow. The first two never answer a spell.

**Enemies that the relay runs** (the great bosses). Weapon gems and the new techniques land on them whole with the blow
(`game-server/src/bossBlows.js`). A hold does nothing to them.

**Other players.** No gem does anything to another player. In a duel of sets every gem sleeps, and Wayfinder and Sky
Step also rest in any fight with a player and in an Elite Gate. The others near see a giant and the six new techniques, through three pose fields: `gi` (a giant), `zk` (how many techniques) and `zi` (which)
(`src/net/gemPose.js`, `src/net/peer/peerGems.js`). The "Others' effects" setting holds for them.

## What the player sees and hears

**The looks** (`src/render/gemFx/`). They are made on the page from the player's own Daggerfall files: spell effects,
sprites and bodies, cut and coloured at load. Nothing of the game's data ships. One picture ships, the dragon's head,
drawn from a free photograph. They move twelve times a second. Past 18 metres half the pieces are drawn, past 45 none,
and the less-motion setting halves them again. An enemy that a gem holds wears the hold's colour
(`src/scenes/gemFoeColours.js`).

**The sounds** (`gemFxSounds.js`) are found recordings (`public/sfx/SOURCES.md`) and the game's own spell hits.

**The status row** (`gemChips.js`) has a tile for an effect with a count or a time, and for three seconds one for an
effect with no look of its own.

**A giant** (`giantSize.js`) grows in half a second. In the first person the eye stays at its height, and a body still
fits through every door. Nobody grows in the saddle.

**The switches** (`src/net/specialGemSwitch.js`, on the staff page). `unknownGems` closes the finds, opening
and trading in. Staff can also switch off a single gem: it then does nothing in any socket, and its card says so.

## Rules

- **A gem is one of a kind and set for good.**
- **Rank and skill never change which gem comes out.**
- **No gem's harm sets off another gem's harm.**
- **No gem caps a player's damage.** Each has an entry in `05-Combat/Power-Ceiling.md`.
- **No art or sound is made by AI** (the owner).

## Daggerfall Unity

DFU has no sockets and no such gems. Reflect uses its Spell Reflection's own path, Healing Light its heal's, and
Contagion hands on its lasting spells as they are.

## Code and tests

- `src/net/specialGemLaw.js`, `chipStone.js`, `gemShapes.js`, `specialGemSwitch.js` - the gems, the stone, the switch
- `src/systems/specialGems/` - fitting, choosing, and the effects by the moment they answer: `strikeGems.js`,
  `blowGems.js`, `killGems.js`, `spellGems.js`, `guardGems.js`, `tickGems.js`, `bodyGems.js`, `zones.js`
- `game-server/src/seatGems.js`, `gemMeans.js`, `seatZones.js`, `bossSmoke.js` - the server's side
- `src/scenes/specialGemHost.js`, `gsGemHost.js`, `gemFxHost.js`, `refineBenchHost.js` - the page's side
- `test/systems/specialGems/`, `test/server/gameserver_gems.test.js`, `gameserver_zones.test.js`,
  `bossblows_zones.test.js`, `gemhandover.test.js`, `test/net/gemrefine_service.test.js`, `gemwire.test.js`,
  `gempose.test.js`,
  `test/render/gemfx.test.js`, `gemfxsounds.test.js`; `tools/mutants/special_gems.json`

## Open

- A crafted piece that has a gem set in it can no longer be listed on the Market.
- An enemy that another player's page runs takes a gem's harm but not its hold.
- A copy of the player is drawn as their class's own body from Daggerfall, not in their gear.
- A held enemy that is drawn as a Morrowind body shows no colour.
