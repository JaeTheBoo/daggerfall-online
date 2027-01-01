# Power Ceiling

The rule that keeps progression horizontal: no new content makes a character's gear obsolete by being bigger. There is
no item level and no gear score; each line is capped at the Legendary band's top, and the places where powers stack
have composite ceilings set at what the strongest legal kit reaches. The player meets it as gear that stays worth
wearing.

## How it works

- **Lines.** No line of any piece goes above the Legendary band's top (`AFFIX_RANGES`, `validAffix` in
  `src/systems/loot/lootRarity.js`). The tops by kind: damage 40, armour 20, attribute 15, resistance 50, skill 30,
  carrying capacity 50, elemental 10, leech 10, thorns 10, focus 10, slayer 30, standing 8, warmth 10, weatherproof 50,
  casting speed 15, potency 15, wellspring 10, unburdened 40, technique 50; a weapon's sigil 12. The affixes that add
  no damage have theirs in `06-Systems/Support-Affixes.md` and the newer ones that add it in
  `06-Systems/Damage-Affixes.md`, each with the most that all worn gear gives.
- **What a point pays.** The tops above are points, and points are what a piece keeps. Thorns, wellspring, slayer and
  resistance past the saving throw pay by a table (`src/systems/loot/lineWorth.js`, `Balance-Arc.md`). A higher worth
  is a stronger number, so it needs the owner's approval as a band does.
- **The ladder** has seven rungs: Common, Magic, Rare, Legendary, Aetheric, Artifact, Gilded. Three are rolled bands
  (Magic, Rare, Legendary); nothing has a band above Legendary.
- **Power numbers.** Every number a Legendary, Gilded or set power, a path or a Firmament channel carries has a role
  (`FIELD_ROLES`, `powerNumbers`, `pathNumbers`, `skyNumbers` in `tools/powerCeiling.mjs`), held to its band's top or
  to today's strongest power of its role. A number with no role fails until it is measured.
- **Composite ceilings** (`src/systems/powerCeiling.js`). Each registry asks for its room under its own name
  (`blowRoom`, `guardRoom`) before it adds its share; the runners (`weaponBlowMods` in `src/systems/entityMods.js`,
  `playerDamageMods` in `src/characters/playerEntity.js`) open the product for each blow and each hurt. A registry is
  cut at its own top, so a power that grows past it costs no other registry anything.
  - The blow (`BLOW_TOPS`): sigil +12%, sets +200%, loot +240%, Firmament +50%, mastery +400%, martial paths +40%;
    together `BLOW_MOST`.
  - The guards (`GUARD_TOPS`): loot 55% off, sets 50%, Firmament 15%, martial path 30%, arcane path 20%; together a
    hurt keeps at least `GUARD_LEAST` (about 10.7%) of what reached the guards.
- **Several damage effects in one spell** add less than their sum: the strongest lands in full and each other one
  at half (`src/systems/spell/damageEffectShares.js`, Balance-Arc.md).
- **The whole blow.** The Hourlock's third shot doubles the finished hit (`registerWholeBlowMod`,
  `WHOLE_BLOW_POWER`), once the critical strike, the backstab and the armour are in it. No other power does.
- **Outside the products**, each held by its own record: flat numbers, pools of points, blows turned aside whole,
  heals after a hit, death saves and second blows.
- **Going sideways costs less** (SET-CATCHUP). A set piece below the highest stage that set has reached for this
  character drinks `CATCH_UP_MULT` (3) times the Renown XP until it reaches that stage
  (`src/systems/sigil/setReach.js`); the set's card says so.

## Rules

- THE CEILING HOLDS (the owner, no exceptions and no band-aids): no line past the Legendary top; seven rungs; new
  content adds sideways (a set for another build, a power that changes play, a look, a way in), never higher numbers.
- A new rung, a higher band, a stronger number or a higher composite needs the owner's explicit approval, recorded
  under Approvals below before the change merges.
- Each top is a blow reachable in play, not a paper sum.
- `node tools/powerCeiling.mjs` prints the tables and each kit.

## Approvals

- The tamed Dwarven Dragon's pace (the owner chose: fly 25 m/s, travel 2x horse). A pace, not a power: no line, band
  or rung moves.
- The Realm Defender's Meridia's Preservation: +20% maximum health (maxHealth 20, a new role; the owner approved it).
  Its other numbers, and Retribution's Call's +8 fire a hit, sit at or under today's tops. No line, band or rung moves.
- Titanheart's Titan's Mending, in place of Unyielding's cap of 25% of maximum health a hit: an enemy hit of 30% of
  maximum health or more heals 30% over two magic rounds, then recovers 30 s (hitTrigger 30, a new role; the owner
  approved these numbers). Its heal, rounds and recovery sit at or under today's tops. The cap's role, hitCap, leaves
  the measure. No line, band or rung moves.
- Attributes past 100 (`04-Characters/Attributes.md`; the owner approved it): gear, Fortify Attribute and potions carry
  an attribute past 100, where each point counts a little less on the attribute's own curve. A bonus to Endurance adds
  health. Willpower restores magicka each round, with no cap on regeneration. No line, band or rung moves.
- Fortify Attribute's price and limit (`04-Characters/Attributes.md`; the owner approved them): 6 gold a point past 100
  in place of the square, and at most 30 points a level in place of 100. A high-end caster can cast a far larger one than
  the square let them. A critical roll reads a spell's Luck only up to 100. No line, band or rung moves.
- Softer curves for Strength and Endurance (`04-Characters/Attributes.md`; the owner approved them): the first point past
  100 is worth 0.8 of a point, in place of 0.5. A stat line pays more on both. No line, band or rung moves.
- Armour points cut damage: points / (points + 100) off a blow on their part, in place of their points off the chance
  to be hit (`Balance-Arc.md`; the owner approved it). The most one line gives, 20 points, takes a sixth. No line, band
  or rung moves.
- What a thorns, a slayer and a resistance line pay (`Balance-Arc.md`; the owner approved it): thorns 10 to 50% of a
  foe's hit, a slayer line double against the undead, Daedra and animals, and resistance past 45 up to 20% off what
  lands. No line's points, band or rung moves. The loot's top on a blow stays +240%, so a kit whose doubled slayer line
  would pass it is cut there.
- The Hourlock's third shot doubles the whole hit, its critical strike and backstab with it, in place of its share of the
  loot's part of the blow (wholeBlow 100, a new role; the owner approved it). No line, band or rung moves.

- The eight trade-offs a craft may give (`06-Systems/Gem-Crafting.md`; the owner approved the numbers, and two at once):
  15% more weapon damage, 15% more spell damage, twice the leech, a hit from 60 to 150%, and four that lessen or delay a
  hit. Each has a price the player pays with it. Their shares of a blow and of a hurt ask the loot's own room, so its
  tops of +240% and 55% stand. No line, band or rung moves.
- The affixes of a craft's gems (`06-Systems/Gem-Crafting.md`; the owner approved them): each strength is a part of the
  Magic and Rare bands, and a Master's work rolls inside the Rare one. An affix may be an enchantment of
  Daggerfall's own, which has no number. No line, band or rung moves.
- The sockets a jeweler makes (`06-Systems/Gem-Sockets.md`; the owner approved the limits): a weapon can have three,
  armour or a shield two and an accessory one, whatever its size and rarity. No gem goes in one online, so they add no
  power yet. Found gear has none, one or two, so a weapon's third is the jeweler's alone. Offline a found two-handed
  weapon has at most two gems and no longer three, and a found Rare or Legendary short blade or piece of armour can have
  two in place of one. No line, band or rung moves.
- Low metals of plate and mail stop more on a player (`Physical-Combat-Overhaul.md`; the owner approved the averages):
  Iron plate 28% of a blow in place of 14%, Steel and Silver plate 30% in place of 22%, Elven plate 33% in place of 27%,
  and mail of Iron to Dwarven 26 to 32% in place of 20 to 27%. The top, Daedric plate, did not move, and a foe's armour
  is as it was. No line, band or rung moves.
- The spell cost of worn plate and chain, and the Unburdened affix (`Armour-Spell-Cost.md`; the owner approved both).
  Plate adds 3% to a spell's magicka and chain 1.5% a piece, 21% at most, so a caster in armour is weaker than before.
  Unburdened, a new line of 10 to 40, takes off 75% of that cost at most and never the whole of it. No other line, band
  or rung moves.

The affixes that add no damage (`06-Systems/Support-Affixes.md`; the owner approved each value and each top). None works
in a fight between players. After each stand the most one Legendary line gives and the most all worn gear gives:

- All languages: 30, no top. It takes the place of nine lines of up to 30, one a language.
- Bracing: 20%, 30%, off the part of a hit above a quarter of the maximum health. It asks the loot's guards' room, so
  their top of 55% stands, as do Spellguard and Hold Fast.
- Spellguard: 10%, 25%, off enemy spell damage.
- Tempered: 20%, 50% of enemy critical hits.
- Guarding: 10%, with no top but the block's own limit, which does not move.
- Evasive: 4%, 10% more grazes. A graze leaves half of a hit, and 35% at the most Evasive.
- Vigour: 6%, 20% of the maximum health.
- Recovery: 15%, 30% of each enemy hit, over 10 seconds.
- Hold Fast: 1.5%, 3% off a hit for each enemy near, five at most, so 15%.
- Wearying: 6 points of fatigue a hit, on the weapon that strikes alone.
- Weakening: 3% off the enemy's damage a hit, five hits at most, so 15%.
- Deep Reserve: 6%, 20% of the maximum magicka.
- Lasting: 20%, 30% on helpful spells.
- Magic Find: 18, 40 points of Luck for an enemy's drops alone. The level gate and each chance's cap stand.
- Springstep: 40%, one pair. Long Stride: 10%, one pair. Neither works in an Elite Gate.
- Ward: 8%, 20% of the maximum health, whole again after 10 seconds without a hurt.
- Healing Hands: 18%, 40% on healing spells. Apothecary: 30%, 75% on potions.
- Sworn Might: 25%, 60% on a sworn Revenant's health and blows. Sworn Element: 15%, 30% of its hits, the three elements
  together. Sworn Bond: 35%, 60% off its rest and its losses of loyalty.
- Gatherer: 10%, 25% for one more material.

No older line, band or rung moves for them, and no composite ceiling.

- Regenerates Health on worn gear (`04-Characters/Class-Specials.md`; the owner approved it): 0.2% of the maximum health
  a round for each, 0.6% at most, in place of 1 point every four rounds, and never less than that.
- Five affixes on every found Legendary (`06-Systems/Loot-Rarity.md`; the owner approved it, and that each piece rolls
  its own). Three or four are numbers as a Rare has them, and special ones fill the rest. An Exalted has all five at the
  top of the Legendary band, in place of one line more from its top half. Each line stays inside the band, and each kind
  keeps its top for all worn gear.
- The item maker takes an identified Legendary, and Aetheric armour and shields but no Aetheric weapon
  (`06-Systems/Gilded.md` tells how it takes a Gilded piece; the owner approved all three), for the points of the piece's
  own make. Its rows are Daggerfall's own.
- Trade-offs and a chaos roll on what elites and bosses drop (`06-Systems/Loot-Rarity.md`; the owner approved the
  chances). Each result stays inside the bands. No line, band or rung moves.
- An Overcharged piece's 2,700 more enchantment points (`06-Systems/Gem-Crafting.md`; the owner approved the number), in
  place of a tenth of its base: about three Enhances Skill more a piece. Past ten enchantments it still takes one
  drawback or bound soul. No line, band or rung moves.

The affixes that add damage (`06-Systems/Damage-Affixes.md`; the owner approved each value and each top). None works in
a fight between players. After each stand the most one Legendary line gives and the most all worn gear gives:

- Percent attribute: 11%, 25% of one attribute's own points and flat gear bonuses, never of a spell's or a potion's.
- Brawn: 1% for each 8 points of Strength, on the weapon that strikes. It asks the loot's room of the blow, as Shield
  Counter (40%, 40%) and Outnumbered (3%, 4% an enemy, five at most) do. So the loot's top of +240% stands.
- Ruthless: 50%, 75% on a critical hit's own multiplier. It adds to it and never multiplies the hit.
- Venom Strike: 15%, 20% of a hit again as poison. Open Wound: 30%, 40% of a hit from behind.
- Blast Arrows: 30%, 30% of a hit to the enemies near its target. Poison Arrows: 35%, 35% for 60% of a hit.
- Kindling, Hoarfrost, Stormcharge and Virulence: 18%, 40% for each element. Attunement: 15%, 30%. For a spell they and
  Outnumbered share the loot's top of +50%.
- Flurry: 8%, 20% attack speed. Swift Technique: 18%, 40% off a technique's wait. Thrifty Quiver: 30%, 50% of shots.

No older line, band or rung moves for them, and no composite ceiling.

The special gems (`06-Systems/Special-Gems.md` has every number; the owner approved each). None is a line on gear, so no
line, band or rung moves. Three gems on weapons, three on armour and two on accessories work at once, and none works on
a player.

- **On the player's own hit**, outside the loot's top of +240%, since each takes one of the eight places: Pounce 40%
  after 3 s without an attack; Giant Form 40% for 8 s in 90; Twin Arts 20% on the hit after a spell; Two Moons 12% in
  all over both kinds; a Mind 1% for each 10 Intelligence. A Brand turns half the hit into an element and adds nothing.
  Rising Tempo gives 4% attack speed a hit, 20% at most, under the floor of 0.25 s a swing.
- **Harm of its own, on a hit** (shares of that hit): Storm Arc 40%, Skystone 60%, Ember Burst 40% to the nearest
  five, Seeking Wisps 20% each for three, Phantom Blades 60% and a bleed of 30%, Hailstorm 25% a second for 5 s, Carry
  Through 50% at most, Shared Fate 15%, Split Bolt 10%, Lingering Ground 5% a second. A gem's harm sets off no other
  gem's harm.
- **Harm by itself** (shares of the average hit): Static Charge 60% to the nearest five, Shatterward 80%,
  Constellation 60% for each of five, Restless Dead a whole one every 3 s for 8 s, Circling Stones 20%, Guardian Flame
  15% every 2 s, Fire Trail 10% a second.
- **Guards**, outside `GUARD_TOPS`, since each is paid for or waits: a stone 30% off one blow, one every 8 s; Arcane
  Skin 25% of a hit for 2 magicka a point; Overflow's shield 10% of maximum health; Bodyguard one blow in 30 s, which
  the sworn Revenant takes. Dust Veil adds a 20% miss for 3 s. Reflect sends back one spell in five.
  `test/combat/powerceiling.test.js` names the page's door for them (`PAID_FOR`).
- **What holds enemies**: Frostbite, Dazzle, Grasping Vines, Maelstrom, Frost Nova, Breakwater, Slipped Moment,
  Aftershock, Ringing Shield, Afterimage and Decoy. No boss is held or moved, and a slow works half as well on one.
- **What they give**: Soul Lantern 3% of maximum health a kill, Shared Draught 30% and Healing Light 20% of a heal to
  allies, Last Reserve 30% of magicka once in 45 s, Lucky Break 3% of fatigue, Clear Blood a cure once in 60 s.
  Wayfinder's run is 10% faster away from a fight, and Sky Step is one jump more. Contagion hands on what the player had
  laid, and Coin Draw brings gold that was theirs.
- **Technique gems**: 15% over a technique's base, where a Legendary line gives 50% at most. The six new techniques are
  in `Weapon-Techniques.md`.

- The fastest swing (`Combat.md`; the owner approved it): 0.25 s against an enemy in place of 0.45 s, for every bonus to
  swing speed. A fight between players keeps 0.45 s. A boss the relay runs takes five of a fighter's blows a second in
  place of four.
- What answers it (`11-Multiplayer/Server-Combat.md`; the owner approved it): from level 10 to 30 enemies gain 6% health
  a level in place of 4%, elites and champions up to 2.5 times that, and packs grow to twice their size. The numbers are
  the first ones, and the owner measures them again. No enemy hits harder.

## Code and tests

- `src/systems/powerCeiling.js` - the composite ceilings
- `src/systems/sigil/setReach.js` - set catch-up
- `tools/powerCeiling.mjs` - the measure and the roles
- `test/combat/powerceiling_walk.test.js` - the rungs, bands and tops; every record and honestly minted item walked
- `test/combat/powerceiling.test.js`, `test/combat/powerceiling_rooms.test.js` - the products by execution, every
  registry asks and spends its room
- `test/systems/sigil/setcatchup.test.js` - catch-up

## Open

- A line and its gems of one kind on one piece can sum past one line's top (each keeps its own law).
- What a sworn Revenant deals has no composite ceiling. Sworn Might and Sworn Element are held by their own tops.
- Spells compose under their own caps (loot 50, sky 30); no composite spell ceiling is measured yet.
- The offline bench (`src/scenes/exterior.js`) earns no Renown, so set catch-up never drinks there.
