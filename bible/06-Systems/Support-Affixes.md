# Support Affixes

The affixes that help a character without adding damage. They keep it alive, heal it, move it, find it better gear,
strengthen its sworn Revenants and help it gather. Found gear and crafted gear hold them. They are part of the loot
ladder (`Loot-Rarity.md`), so they sleep where the `loot-rarity` row is off. Daggerfall Unity has none of them.

## How it works

**The kinds** (`src/systems/loot/supportAffixes.js`). `SUPPORT_RANGES` holds what each rolls, `SUPPORT_MOST` the most
that everything worn gives together. A value is a per cent, unless the table says otherwise. A crafted piece's are part
of the same ranges (`Gem-Crafting.md`).

| Affix | Magic | Rare | Legendary | Most | Gear | What it does |
|---|---|---|---|---|---|---|
| All languages | 5-10 | 10-20 | 20-30 | | accessories | Points to all nine languages |
| Bracing | 5-10 | 10-15 | 15-20 | 30 | armour | Off the part of a hit above a quarter of the maximum health |
| Spellguard | 2-4 | 4-7 | 7-10 | 25 | armour | Off enemy spell damage |
| Tempered | 5-10 | 10-15 | 15-20 | 50 | armour | The chance that an enemy's critical hit is a normal one |
| Guarding | 2-4 | 4-7 | 7-10 | the block's own | shields | More chance to block |
| Evasive | 1-2 | 2-3 | 3-4 | 10 | armour | More chance that an enemy's hit only grazes |
| Vigour | 1-2 | 2-4 | 4-6 | 20 | armour, accessories | More maximum health |
| Recovery | 5-8 | 8-12 | 12-15 | 30 | accessories | That part of an enemy's hit comes back over 10 seconds |
| Hold Fast | 0.5 | 1 | 1.5 | 3 | accessories | Off each hit, for each enemy within 8 m, up to five |
| Wearying | 1-2 | 2-4 | 4-6 | 6 | weapons | Points of fatigue drained by a hit |
| Weakening | 1 | 2 | 3 | 15 | weapons | Off the enemy's damage for 6 seconds, up to five hits |
| Deep Reserve | 1-2 | 2-4 | 4-6 | 20 | accessories, clothing | More maximum magicka |
| Lasting | 5-10 | 10-15 | 15-20 | 30 | accessories | The wearer's helpful spells last longer |
| Magic Find | 4-8 | 8-12 | 12-18 | 40 | accessories, clothing | Points of Luck for how rare an enemy's drop is |
| Springstep | 10-20 | 20-30 | 30-40 | 40 | footwear | Higher jumps |
| Long Stride | 2-4 | 4-7 | 7-10 | 10 | footwear | Faster on foot |
| Ward | 2-3 | 3-5 | 5-8 | 20 | armour | A shield worth that part of the maximum health |
| Healing Hands | 4-8 | 8-12 | 12-18 | 40 | accessories | The wearer's healing spells restore more |
| Apothecary | 5-10 | 10-20 | 20-30 | 75 | accessories, clothing | Potions heal more and last longer |
| Sworn Might | 5-10 | 10-15 | 15-25 | 60 | accessories | More health and damage for sworn Revenants |
| Sworn Element | 3-5 | 5-10 | 10-15 | 30 | accessories | Fire, frost or shock added to a sworn Revenant's hits |
| Sworn Bond | 10-15 | 15-25 | 25-35 | 60 | accessories | Sworn Revenants rest less and lose less loyalty |
| Gatherer | 2-4 | 4-7 | 7-10 | 25 | clothing | The chance of one more material |

**On a piece.** All but the languages are special affixes: they roll in a door's last pass and never name a piece. A
Magic or a Rare piece has one at most and a Legendary up to five. A family of armour rolls the ones that suit it three
times as often: plate Bracing, chain Spellguard, both Tempered, and leather Evasive. The languages are a number line of
an accessory. No new line names one language, and an older one stays.

**The totals** (`supportPowers.js`). `supportTotals` sums what the worn pieces give, holds each kind to its top and
puts it on the entity's modifiers as `support`. A formula reads one number with `entitySupport`
(`src/systems/entityMods.js`). A weapon's two kinds are read off the weapon that struck.

**A hit on the wearer** (`supportGuards.js`, `src/combat/supportGuard.js`). Tempered and Evasive answer while the blow is
rolled. A graze takes half of a hit, and with the most Evasive it leaves 35% of it. At the door Bracing, Spellguard and
Hold Fast take their shares out of the loot's own room (`05-Combat/Power-Ceiling.md`). The Ward takes what is left after
every other loot guard, and stands whole again after 10 seconds with no damage. Recovery starts from what the hit truly
took. A hit that a death save turned gives nothing back, and a death ends what was owed.

**Spells and potions** (`src/systems/spell/spellHelp.js`). Healing Hands and Lasting count for a spell the wearer casts,
on itself or on an ally: the gift carries the caster's own share (`src/systems/allyCast.js`). Apothecary counts for what
the wearer drinks. Lasting and Apothecary lengthen only an effect that helps. A gift that a worn power gives takes
neither.

**Magic Find** (`src/systems/loot/magicFind.js`). An enemy's pieces are rolled before it dies, so each roll is kept with
its piece. As the enemy dies the same roll is read again with the affix added to Luck, and a piece that comes out rarer
is made anew. It never changes how many pieces there are, nor the chaos roll. It counts nothing for treasure.

**The sworn** (`src/systems/revenant/swornGifts.js`). Sworn Might scales a sworn Revenant's health and blows, and the
record keeps the health it would have without. Sworn Element goes through the struck enemy's immunities and resistances,
and the three elements share one top. Sworn Bond makes a rest and a loss of loyalty smaller. The bonus for being called
back shrinks with the rest.

**Gathering** (`src/net/gathererLaw.js`). The page names the affix in an act's report. The account service holds it to
the affix's most and rolls its own die. An equipped tool's own Gatherer adds to it, to 40% together
(`Gathering-Tools.md`). A gem vein gives no more by it. An Amber Tree's logs do.

**The game server.** It reads the same totals from the seat's record. `seatGuards.js` counts what the guards may keep
off a hurt, the Ward's points among them. `seatRecovery.js` credits what Recovery gives back. A hello may claim the most
that Springstep and Long Stride give and no more (`character.js`). A sworn Revenant's stand-in wears the same gifts.

**The switch.** `newAffixes` on the staff page's Settings (`src/net/jewelParts.js`). While it is off, no new piece, craft
or reroll gives one of these kinds (`src/net/newAffixSwitch.js`). The ones players have keep working.

## Rules

- **In a fight between players none of them works at first, good or bad** (the owner): not in a duel, an arena bout, or
  while a refereed open-world fight holds the player. An effect that landed before such a fight keeps its share.
- **None adds to the wearer's own damage.** A sworn Revenant's is the one damage any of them raises.
- Springstep and Long Stride do nothing in an Elite Gate, whose jumps are proven for the game's own fastest body.
- A second worn copy of one Legendary counts for nothing, as with every other affix.
- A new top, or a higher one, needs the owner's approval (`05-Combat/Power-Ceiling.md`).

## Daggerfall Unity

DFU has no affixes. Each kind is read where DFU reads the same quantity: the maximum health and magicka, the walk and
the run, the jump, the block, the to-hit roll, a spell's magnitude and duration, and the damage door.

## Code and tests

- `src/systems/loot/supportAffixes.js` - the kinds, their ranges, gear, words, worth and tops
- `src/systems/loot/supportPowers.js` - the totals and a weapon's own two
- `src/systems/loot/supportRules.js` - what the page and the servers count alike
- `src/systems/loot/supportGuards.js`, `src/combat/supportGuard.js` - a hit on the wearer
- `src/systems/loot/magicFind.js`, `src/systems/spell/spellHelp.js`, `src/systems/revenant/swornGifts.js`,
  `src/net/gathererLaw.js`, `src/net/newAffixSwitch.js`
- `game-server/src/seatGuards.js`, `seatRecovery.js` - the server's count
- `test/systems/supportaffixes.test.js`, `test/systems/loot/supportpowers.test.js`, `magicfind.test.js`,
  `test/systems/spell/spellhelp.test.js`, `test/systems/revenant/sworngifts.test.js`, `test/net/gathererlaw.test.js`,
  `test/server/gameserver_support.test.js`, `tools/mutants/support_affixes.json`

## Open

- What a player does to another player wakes none of them. The owner has yet to say which will count there.
