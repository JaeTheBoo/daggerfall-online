# Damage Affixes

The affixes that make a character hit harder or faster: a share of an attribute, attack speed, critical hits, wounds
that go on hurting, arrows that explode or poison, and the damage of one element. Found gear and crafted gear hold them.
They are part of the loot ladder (`Loot-Rarity.md`), so they sleep where the `loot-rarity` row is off. The ones that add
no damage are in `Support-Affixes.md`. Daggerfall Unity has none of them.

## How it works

**The kinds** (`src/systems/loot/damageAffixes.js`). `DAMAGE_RANGES` holds what each rolls, `DAMAGE_MOST` the most that
everything worn gives together. A value is a per cent, unless the table says otherwise.

| Affix | Magic | Rare | Legendary | Most | Gear | What it does |
|---|---|---|---|---|---|---|
| Percent attribute | 2-3 | 4-7 | 8-11 | 25 an attribute | weapons, armour, accessories; clothing for Personality | Raises one attribute by a share of itself |
| Flurry | 2-3 | 3-5 | 5-8 | 20 | weapons, gloves, gauntlets | Faster swings and shots |
| Venom Strike | 3-5 | 5-10 | 10-15 | 20 | weapons | That part of each hit again as poison over 6 seconds |
| Open Wound | 8-12 | 12-20 | 20-30 | 40 | weapons | A hit from behind bleeds for that part over 5 seconds |
| Brawn | 20 | 12 | 8 | the loot's room | weapons | 1% more damage for that many points of Strength |
| Ruthless | 10-15 | 15-30 | 30-50 | 75 | weapons, accessories | Points on what a critical hit multiplies by |
| Shield Counter | 10-15 | 15-25 | 25-40 | 40 | shields | More damage on the next hit after a block |
| Swift Technique | 5-8 | 8-12 | 12-18 | 40 | weapons, gauntlets, accessories | Weapon techniques recharge sooner |
| Thrifty Quiver | 5-10 | 10-20 | 20-30 | 50 | bows | The chance that a shot keeps its arrow |
| Blast Arrows | 10-15 | 15-20 | 20-30 | 30 | bows | That part of a hit as fire to the enemies near the target |
| Poison Arrows | 10-15 | 15-25 | 25-35 | 35 | bows | The chance that an arrow poisons for 60% of the hit |
| Outnumbered | 1 | 2 | 3 | 4 | accessories | More damage for each enemy within 8 m, up to five |
| Kindling, Hoarfrost, Stormcharge, Virulence | 4-8 | 8-12 | 12-18 | 40 an element | accessories | More fire, frost, shock or poison damage |
| Attunement | 3-6 | 6-10 | 10-15 | 30 | accessories | More magic damage |

**On a piece.** Percent attribute is a number line, half as likely as the flat one of the same attribute, and it names a
piece with that attribute's own words. The others are special affixes: a Magic or a Rare piece has one at most and a
Legendary up to five. The five element affixes are one kind with an element each. Attunement keeps the same points and
pays five sixths of them (`lineWorth.js`).

**The totals** (`damagePowers.js`). `damageFold` sums what the worn pieces give, holds each kind to its top, and puts it
on the entity's modifiers as `might`, or as `statPct` for an attribute. A formula reads one number with `entityMight`.
Brawn and a bow's three kinds are read off the weapon that struck. The others add up over both hands.

**An attribute's share** (`src/systems/statMods.js`). `liveStatTotal` adds the character's own points and every flat
bonus of its gear, its sets and its stars, and takes the share of that once. Spells and potions stay out of the total.
A point past 100 counts for less, as any other does (`04-Characters/Attributes.md`).

**A hit** (`src/systems/loot/lootPowers.js`, `lootBlow`). Brawn, Outnumbered and Shield Counter join the loot's part of
the blow, inside its room of +240% (`05-Combat/Power-Ceiling.md`). An element affix raises a weapon's own lines of that
element and the powers that deal it. Ruthless adds to the critical hit's own multiplier (`src/combat/criticalMight.js`):
200% with 30 points is 230%. Under the stock rules a critical only hits more often, and there Ruthless raises the damage
of that hit. A spell never crits, so it does nothing for one. A block arms Shield Counter until a hit lands, and a chip
beside the health shows it.

**Outnumbered** (`foesFighting.js`). It counts the enemies within 8 metres that hunt the player. A big boss the relay
runs counts as none.

**Wounds** (`foeWounds.js`, `damageWounds.js`). Venom Strike, Open Wound and an arrow's poison are a share of the hit as
it landed, and hurt once a second. A new one of a kind adds what the last had left and starts the time again. Poison
goes through the enemy's own resistance, and an immune one takes none. Only an enemy whose picture bleeds can bleed.
When an enemy dies, what its arrow poison had left jumps to the nearest enemy within 6 metres that poison can harm. It
can jump again and never grows. Venom Strike's does not jump.

**An explosion.** Every enemy near the struck one takes the fire, and the struck one none. Its reach follows its value:
2 metres, 2.5 from 15% and 3 from 20%. A shaft that goes through several enemies explodes on the first. No wound and no
explosion runs the attack formula, so none sets off a gem, a strike enchantment or another wound.

**Speed** (`attackSpeed.js`). Flurry is one more pace modifier of the swing's law (`05-Combat/Combat.md`). On a bow it
shortens the reload and the wait for a shot at full damage, closes the aim sooner and speeds the arrow. A gun keeps its
own clock. Swift Technique shortens the wait after a technique (`05-Combat/Weapon-Techniques.md`). A shot that Thrifty
Quiver spares flies as a conjured one, so nobody finds a second arrow (`05-Combat/Arrow-Supply.md`).

**Spells** (`lootSpellPower`). The spell's element and Outnumbered join Spell damage under one top of +50%.

**The game server.** It reads the same totals from the seat's record, and rolls the same hit. `seatWounds.js` keeps a
book of wounds for each seat and pays it once a step. `seatPowers.js` counts the enemies about a seat. It
holds a shot that kept its arrow to the bow's own share (`shots.js`).

**Bosses the relay runs.** Such a boss takes a wound whole at once. The relay reads no record, so it holds every fighter
to the most a kit can deal: `src/net/kitAffixes.js` counts these affixes for the account service's word on a kit
(`Elite-Gates.md`).

**The switch.** `newAffixes` on the staff page's Settings covers these as it does the support ones. While it is off, no
new piece, craft or reroll gives one. The ones players have keep working.

## Rules

- **In a fight between players none of them works** (the owner), and a swing there keeps its older limit of 0.45 s.
- **A player's damage is never cut against an enemy** (the owner). Each kind has a top for all worn gear, and enemies
  grow with the character instead (`05-Combat/Server-Combat.md`).
- Ruthless adds to a critical hit's bonus and never multiplies the whole hit (the owner).
- A bow's explosion and poison are the bow's in hand.
- A second worn copy of one Legendary counts for nothing, as with every other affix.
- A new top, or a higher one, needs the owner's approval (`05-Combat/Power-Ceiling.md`).

## Daggerfall Unity

DFU has no affixes. Each kind is read where DFU reads the same quantity: the live attribute, the swing's time, the
critical strike, a spell's magnitude and the damage door.

## Code and tests

- `src/systems/loot/damageAffixes.js` - the kinds, their ranges, gear, words, worth and tops
- `src/systems/loot/affixShape.js`, `newerAffixes.js`, `affixTotals.js` - what every newer kind shares
- `src/systems/loot/damageRules.js` - the numbers the page and the servers count alike
- `src/systems/loot/damagePowers.js`, `foesFighting.js`, `src/combat/criticalMight.js` - a hit and a spell
- `src/systems/loot/foeWounds.js`, `damageWounds.js`, `foeReach.js` - wounds and explosions
- `src/systems/loot/attackSpeed.js` - Flurry and Swift Technique
- `game-server/src/seatWounds.js`, `seatPowers.js`; `src/net/kitAffixes.js`, `kitPieces.js`
- `test/systems/loot/damagepowers.test.js`, `foewounds.test.js`, `attackspeed.test.js`,
  `test/server/gameserver_wounds.test.js`, `gameserver_attackspeed.test.js`, `test/net/kitaffixes.test.js`,
  `tools/mutants/damage_affixes.json`
