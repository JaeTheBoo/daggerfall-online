# Balance

The port's difficulty laws: where a foe's threat comes from, one rule for every striker, what the curses and the loot
may do, and how the world answers a growing hero. Mac asked to raise the difficulty without a band-aid: no flat
multiplier on every foe's health. Each law below removes a measured cause or extends a law the port already keeps.

## How it works

- **The sharp edge rides the wear.** In the Physical Combat overhaul (`src/combat/pcaao.js`), a weapon or armour
  piece above 75% condition strikes or reduces at its own value unless the mod's equipment wear
  (`equipmentDamageEnhanced`) is on; the bands below 76% (the cost of worn gear) always stand. Both condition functions
  take a `sharpEdge` flag their callers set from the module.
- **One rule for every striker.** Every striker's to-hit takes its weapon skill at x1.5, every striker's crit is
  rolled at `crit / (4 - luckTerm)`, a spell's Luck counted only up to 100 (`steadyLuck`), and a landed crit multiplies the blow by `1 + floor(crit / 5) * 0.05` and adds
  `floor(crit / 4)` to hit. Without the crit module every striker rolls the classic `crit / 3`. The armour term stays
  the mod's.
- **Worn Critical Strike has a limit** (`criticalGear`, `src/systems/skills.js`). The points a player's gear gives count
  whole up to +100 (`CRITICAL_GEAR_WHOLE`), then a quarter each, as a trained point past 100 does. Critical Strike raises
  both the chance of a critical hit and its size, so worn points alone could multiply a blow nine times over. All gear is
  one total: the Enhances Skill enchantment, a piece's lines and gems, and a set's bonus. A fold that reads worn pieces is
  registered as `gear` (`registerEntityFold`, `src/systems/entityMods.js`). Training, a star, a blessing, a curse and an
  event are not gear and count whole. Every formula reads the counted value, in PvP too. The sheet prints every point and
  says what the gear counts for (`src/ui/criticalGearText.js`).
- **The place sets the threat** (`PLACE_THREAT`, `placeVeteran`, `wildernessThreat` in `src/systems/skillSoftcap.js`).
  The loot ladder's dungeon tier (`DUNGEON_RARITY_TIER`, `src/systems/loot/lootRarity.js`) also scales a dungeon's
  foes: nothing at tier 4 (a town, a mine, a cave), the whole veteran row at 18 (a Dragon's Den): x2 health, x1.25
  damage, +10 skill for a full-share foe. A monster's share grows with its base level, so a rat stays a rat. The wilds
  stand at tier 5 by day and 7 at night. Towns, interiors and the port's own stages never scale. With Master Skills,
  the greater of the place's and the player's veteran layer applies.
- **Offline defaults.** Elites stand offline wherever the loot ladder stands (`elitesAllowed`,
  `src/systems/eliteFoes.js`) and compound with the place. The Enhanced AI (`enhanced-ai`, pref `enhancedAI`) is on by
  default and forced on online. A death that respawns, online or offline, takes a tenth of the gold carried, rounded
  down (`deathGoldLoss`, `src/net/realm/deathToll.js`); a death with no rise takes nothing (Mac). Online the
  character's home takes it where it holds the rules (`Server-Character.md`, A death's toll).
- **The hero's threat** (`HERO_THREAT`, `heroThreat`, `heroThreatOf` in `src/systems/heroThreat.js`). Each level past
  10, to 30, a foe's blows land x1.07 and its health x1.06; each Renown past 15, to 50, x1.01 and x1.005, compounding.
  Elites and champions have more health over that, and packs grow with the level (`Harder-Enemies.md`).
  It answers three quarters of the hero's measured growth, mostly in the blow. It stands while the loot ladder does; a
  mentor's Renown is not read; a puppet takes the blows only.
- **The hero's accuracy** (`HERO_THREAT.level.missCut`; `hitChanceWithHeroAccuracy`, `src/combat/heroAccuracy.js`).
  Each of those levels also cuts 1.5% of a foe's chance to miss the player, summed, so 30% at level 30. Renown cuts
  none. The cut comes after the 3..97 clamp, and the hit chance stays at most 97. It cuts a share: a foe that missed
  50 blows in 100 misses 35, and one at the 3 floor misses 68. The player's Dodging rolls after it and takes no cut.
  Both combat cores cut it. A foe's blow at a foe or an ally, and a player's blow, keep their chance. The game server
  rolls a served foe's blow at the struck seat's own cut (`Server-Combat.md`).
- **Dodging rolls after the clamp** (`src/combat/dodgeRoll.js`). A foe's blow at a player takes no Dodging off its
  sum. After the clamp and the hero's accuracy, its one roll is split into bands: a share of its hits is dodged, and
  a share of what lands grazes for half its damage, at least 1, before the gear wears. Each point of live Dodging
  dodges 0.25% and grazes 0.15% up to 140, trained Dodging's most: 25% and 15% at 100, 35% and 21% at 140. Past 140
  each point adds less, toward 50% and 30%: 200 dodges 42.5% and grazes 25.5%. Evasive armour grazes more
  (`06-Systems/Support-Affixes.md`). With neither a blow lands as before. Both combat cores and the game server roll it. The enhanced HUD says Dodge or Graze, and the Stats card
  shows both chances. A player's blow and a blow between foes keep DFU's Dodging term.
- **Heavy harm takes less of a foe's scale** (`src/combat/foeHeavyHarm.js`). A foe's scale is its elite, champion, place
  and hero multipliers together (`damageScale`). At a player, a blow's roll takes the whole scale up to 30 points
  (`HEAVY_ROLL_FROM`). The part past 30, and all of a foe's spell, take 40% of it (`HEAVY_SCALE_SHARE`), and never less
  than their own roll. So a foe whose scale is 2.5 or less casts at its plain strength, and one at 3.9 casts at 1.55
  times it. Health grows slower than the scale, no armour meets a spell, and only a few foes strike past 30: the Liches,
  the Daedra Lord and their like. A critical strike counts in the roll: both combat cores cut after it and before the
  armour. A foe's harm at an ally or another foe takes the whole scale.
- **No one hit kills from full health** (`foeHitAtFull`, `src/characters/playerEntity.js`). A foe's hit that would take a
  player at full health to dead leaves them at 1, and spends no death save. A hit is a blow, a shot, a spell, or one
  round of what a spell left. A spell of two harms is one hit. The next hit at 1 kills. A fall, a trap, a poison's
  round and a world boss's strike are no such hit. The game server's count of a seat keeps the same rule
  (`11-Multiplayer/Server-Combat.md`).
- **Armour points cut damage** (`pcaaoArmorPointsReduction`, `src/combat/pcaao.js`). The port's armour points are an
  armour affix's, a set's, an heirloom's and the Firmament's. They take points / (points + 100) off a blow on their own
  part, after the armour's own cut: 20 points take a sixth. They never change the chance to be hit. The cut rounds up
  or down by chance, as a blow behind good armour is often 2 or 3 points before the foe's scale. A blow that hurt keeps
  at least 1. With the overhaul off, the points come off the chance to be hit, as DFU's armour does. A world
  boss strikes for a share of health, and armour takes half its usual cut off its plain blows (`World-Bosses.md`,
  Armour against his blows).
- **The screen says what armour stopped** (`showArmourStopped`, `src/ui/hitNumbers.js`). When a foe's blow lands on the
  player, the enhanced HUD shows under the reticle how many points of it the armour stopped, at the foe's own scale. The
  number takes in the armour, its points, a shield's block and the body's natural resistance (`beforeArmourTimes`,
  `src/combat/hitBeforeArmour.js`). Blows within `ARMOUR_JOIN_MS` are one sum. A blow the game server rolled carries
  its share (`ar`, `Server-Combat.md`), and a plain blow of a breach boss or the Sky Ketch says its own cut. A spell
  meets no armour and says nothing. The classic HUD shows no numbers.
- **That number counts only health the blow could take** (`healthArmourSaved`, `src/combat/armourSaved.js`): what the
  blow would take without the armour, less what it takes with it. A blow that leaves a player at full health at 1 either
  way says nothing. The guards that come after the armour, a Shield among them, are not counted.
- **Life steal has a limit** (`stealLife`, `src/systems/lifeSteal.js`). Every strike that lands heals at once. A
  weapon's leech, a Vampiric Effect that strikes and the Berserker's leech together give back at most 5% of the player's
  maximum health a strike, at least a point. Each foe a swing hits is a strike of its own, and no time stands between
  two heals. A kill's heal, a set's and a spell's are outside it. The game server holds its own count to the same limit
  (`Server-Combat.md`).
- **A strong foe teaches a high skill** (`foeMarkStrength`, `src/systems/foeStrength.js`). Past 100, a combat skill counts
  a use only against a foe near it: 5 times the foe's challenge level, plus 30 (`challengeTier`,
  `src/systems/skillSoftcap.js`). That level is multiplied by the foe's strength, the square root of its health
  multiplier times its blows multiplier. Every mark counts: a tiered ground, an elite, a champion, a boss, a Greater
  Giant. The place, the climb and the hero's threat do not, as they follow the player. A puppet reads its owner's
  marks and the game server its own build's, so every copy of a foe teaches alike.

## Rules

- No band-aid: every change removes a cause or extends an existing law (Mac).
- **A player's attack is never limited** (PLAYER-DAMAGE) (the owner). No rule caps what a player's blow, shot or spell
  does to an enemy, by the hit, by the second or by the kind of attack. A fight that is too short or too easy is
  answered on the enemy first: its health. A source of a player's damage may be made weaker where it is needed. An
  enemy's own armour, resistances, immunities and saving throws still count.
- **The older limits that still stand.** No new one joins them:
  - The Curbing trait: one blow takes at most `CURB_SHARE` (5%) of the foe's health (`Boss-Traits.md`).
  - A staff event's mini boss: a spell lands a tenth, and one hit takes at most `STAFF_BOSS_HIT_SHARE` (1%) of its
    health, split among its fighters (`11-Multiplayer/Staff-Events.md`).
  - The world bosses and invasions: a player's damage a second and one blow each have a limit by level
    (`BUCKET_RATE_X`, `HIT_CAP_X`, `src/net/gate/gateBrain.js`; the Sea Serpent has its own).
  - A spell's weaker damage effects land at half, and worn Critical Strike counts a quarter past +100 (both on this page).
- **A blow paid back never kills.** Thorns and Spite never take a foe's last point (`paidBack`,
  `src/systems/playerDoor.js`); the kill is the player's (Mac: make the best balancing decisions). Nor do a foe's
  thorns take the player's, and all of them together take at most 5% of the player's maximum health a second
  (`src/systems/foeThorns.js`, `Boss-Traits.md`) (the owner).
- **A line's worth** (`src/systems/loot/lineWorth.js`). A piece keeps the points it rolled. What a point pays is one
  table, so a change of worth moves no band, no roll and no made piece. The next four kinds pay other than their points
  (the owner: nerf Wellspring, buff the rest).
- **Thorns** give back a share of a foe's hit as it was before the player's armour: 10 to 20% on a Magic piece, 20 to
  35% on a Rare, 35 to 50% on a Legendary. All the thorns worn give back at most the hit itself
  (`THORNS_SHARE_MOST`). The armour's cut is noted on the blow (`src/combat/hitBeforeArmour.js`).
- **Wellspring** pays half a per cent of maximum magicka a point on a kill, 5% at most from all of it.
- **Slayer** pays double against the undead, Daedra and animals. Class foes are about half of all kills, so a line
  against humanoids pays its points.
- **Resistance** past the 45 points the saving throw uses cuts what still lands of its element: 1% for each 5 points,
  20% at most (`resistPastCut`).
- A weapon's leech sums to at most `LEECH_CAP` (10)
  (`src/systems/loot/lootPowers.js`), and one strike's life steal gives at most 5% of maximum
  health (the owner).
  Troll's Blood and Vampiric Effect are retired from the Rare draws; pieces that
  drew them keep them. Open Hand's second blow lands for half.
- **The curses.** A lycanthrope's DFU advantages apply only while transformed (`lycanthropeAdvantages`), and one change
  a day heals (`morphHeals`, `src/systems/lycanthropy.js`) (the owner).
- The beast's claws meet no metal gate, as DFU's bare hand (the owner reverted the silver claws).
- Worn plate gauntlets add their metal's damage modifier to a beast's claw hit, never below the bare claws, with no
  to-hit or gate (`clawMetalDamage`, `src/combat/clawMetal.js`) (the owner).
- A vampire's stats move by a quarter of each of its own: down bare in the street's sun, not at all hooded there, and
  up out of the sun, hood or not (`vampireStatSign`, `src/systems/vampirism.js`) (Mac). The quarter replaces DFU's
  flat 20, which the 100 cap mostly ate at high stats while the day took all of it. The night's gain may carry a
  stat past 100, where it counts on the stat's curve (`vampireStatAmount`, `04-Characters/Attributes.md`) (the owner). In the sun it also burns as Damage from Sunlight does, half under a
  hood (`src/systems/passiveSpecials.js`) (the owner).
- A spell notes its foe, so a school past 100 learns by the foe it fights; online, Destruction's climb past 100 lands
  its damage-health effects harder (`src/systems/spell/spellPower.js`) (the owner: Destruction needs a buff).
- **A spell's weaker damage effects land at half.** In a spell with more than one Damage Health or Continuous Damage
  Health effect, the strongest lands in full. Each other one lands, costs gold and magicka, and is absorbed at
  `EXTRA_DAMAGE_EFFECT_SHARE` (0.5) (`src/systems/spell/damageEffectShares.js`), at every target. The strongest has
  the most middle magnitude, times its rounds for a continuous effect; a tie goes to the earlier slot. A second
  continuous effect only renews the first, so it is always an extra. The spellbook and the spellmaker mark an extra
  effect (half) (the owner: casters stood near three times melee at high levels; the aim is 1.5).
- A player's bare-handed blow reads the port's blow modifiers (`weaponBlowMods`, `src/systems/entityMods.js`) as a
  weapon's blow does, in both cores (the owner).
- Every short blade handles as a dagger in the swing law (`SWING_SHORT_BLADE`) (the owner).
- Both bows are one point higher at each end (Short Bow 5-17, Long Bow 5-19, `src/characters/weapons.js`); a bow takes
  the overhaul's two-handed strength term; a shaft flies at `ARROW_FLIGHT_SPEED`, 1.35 times a spell's
  (`src/systems/spellcast.js`) (the owner).
- No backstab is read off an arena rival or a gate body: their stand-ins carry no facing.
- A player's Dodging is its own roll after the clamp, with no ceiling: past 140 each point adds less, never nothing.
  The hero's accuracy never cuts it (the owner).

## Daggerfall Unity

Departures from DFU and the vendored overhaul: the shared to-hit and crit rule, the condition bands' gate, the place and
hero scaling, the hero's accuracy, Dodging's roll after the clamp (DFU's `CalculateSkillsToHit` takes a quarter of the
target's Dodging off the sum), the share of a foe's scale its heavy harm takes, the armour points' cut, the limit on
life steal (DFU's Vampiric Effect heals the whole of a blow), the share resistance past the saving throw takes off a
spell, a foe's strength in what it teaches, offline elites, the curse changes, the gauntlet claws, the vampire's hood,
the bows' damage, the shaft's speed and a spell's weaker damage effects at half (DFU lands and prices each in full).
DFU's foes never scale past their row.

## Code and tests

- `src/combat/pcaao.js` - the overhaul's hit, crit and condition laws
- `src/systems/skillSoftcap.js` - place threat and Master Skills layers
- `src/systems/heroThreat.js`, `src/systems/eliteFoes.js` - hero threat, elites
- `src/systems/harderFoes.js`, `src/systems/packGrowth.js` - an elite's added health, and bigger packs
- `src/combat/heroAccuracy.js` - the share of a foe's misses at the player that the hero's threat cuts
- `src/combat/dodgeRoll.js` - Dodging's curves, the bands of a foe's roll at a player, the graze and its words
- `src/combat/foeHeavyHarm.js` - the share of its scale a foe's spell and the heavy part of its blow take
- `src/systems/lifeSteal.js` - life steal and its limit a strike
- `src/systems/foeStrength.js` - a foe's strength, which the level it teaches at is multiplied by
- `src/systems/loot/lootPowers.js`, `src/systems/playerDoor.js` - loot caps, paid-back blows
- `src/systems/spell/damageEffectShares.js`, `src/systems/spell/effectRolls.js` - a spell's weaker damage effects
- `src/systems/loot/lineWorth.js` - what a line's points pay: thorns, wellspring, slayer, resistance past the save
- `src/combat/hitBeforeArmour.js` - how much larger a hit was before armour, which the thorns read
- `src/systems/lycanthropy.js`, `src/systems/vampirism.js`, `src/combat/clawMetal.js` - the curses
- `test/systems/bal_arc.test.js` - the first four laws by execution
- `test/systems/bal5_blowback.test.js`, `bal6_curses.test.js`, `bal7_loot.test.js`, `bal9_destruction.test.js`,
  `bal11_hero.test.js` - the later laws
- `test/systems/spell/damageEffectShares.test.js` - the weaker damage effects: the rule, the damage, the rounds, the
  price and the marks
- `test/combat/heroAccuracy.test.js` - the hero's accuracy: its table, its writer, the cut and both cores
- `test/combat/dodgeRoll.test.js`, `test/server/gameserver_dodging.test.js` - Dodging's curves, bands, graze and
  words, in both cores, on the HUD and on the server's frame
- `test/combat/foeHeavyHarm.test.js` - heavy harm: the share, both cores, the spell door and the game server's roll
- `test/systems/sigil/fb1011b_fullguard.test.js` - the hit from full health: a blow, a spell, its rounds, the server's
- `test/systems/lifesteal.test.js`, `test/server/gameserver_pools.test.js` - life steal's limit on the page and on the
  server's count
- `test/systems/lineworth.test.js`, `test/combat/hitBeforeArmour.test.js` - what a line's points pay, and the hit before
  armour
- `test/systems/foestrength.test.js` - a foe's strength: its marks, the player's layer left out, a puppet's
