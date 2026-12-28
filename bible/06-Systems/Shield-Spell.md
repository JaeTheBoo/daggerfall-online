# Shield Spell

The Shield spell (effect 35) raises a pool of points between the player and harm. Each hit gives the pool a share of
itself, up to a cap, and the rest of the hit lands. The pool, the share and the cap all grow, so a Shield is worth a
cast at every level, but it never turns a whole fight away. Daggerfall Unity's Shield (`Shield.cs` `DamageShield`)
takes every hit whole until its pool is spent. That is the departure.

## How it works

**The pool.** The cast's magnitude is the pool, as in Daggerfall Unity. It grows with the caster's level and, online,
with Alteration past 100 (`schoolPotency`, `Arcane-Specialisations.md`). A recast tops the pool up to its starting
size and renews its rounds. A pool that runs out ends the effect at once.

**The share and the cap** (`src/systems/spell/shieldRule.js` `shieldRuleOf`, `shieldTake`). Each hit, the pool takes
the rule's share of the hit. It never takes more than the cap or more than it holds. The share is 30% at Alteration 0,
50% at 100 and 70% at the top. The cap is 10, 20 and 30 points at those marks. Between two marks, each value grows in
whole steps.

**How the cap grows.** The cap is multiplied by the larger of two numbers. The first is the cast's level over 10, past
level 10 and up to the level cap. The second is how many times harder foes strike the caster for their level and Renown
(`foeDamageGrowth`, `src/systems/heroThreat.js`), so the cap never falls behind foes' blows. While mentoring, Renown
does not count. A foe's own Shield grows by its level alone, and so does every Shield with the loot ladder off.

| Alteration | Share of each hit | Level 1 to 10 | Level 20 | Level 30 | Level 30 at Renown 50 |
|---|---|---|---|---|---|
| 0 | 30% | 10 | 20 | 38 | 54 |
| 50 | 40% | 15 | 30 | 58 | 82 |
| 100 | 50% | 20 | 40 | 77 | 109 |
| 200 trained (140 in formulas) | 70% | 30 | 60 | 116 | 164 |

The caps are for Renown 15 or less where the table names none.

**Which Alteration.** The rule reads the caster's trained Alteration as a formula reads it (`fightingClimb`): mastery
past 100 where Master Skills is in force, softcapped so that trained 200 reads 140, and the mentored value while
mentoring. Gear does not count. Its points sit above the softcap, so past 100 one gear point would count as four
trained points. Alteration gear still makes the Shield cheaper to cast. The level is the cast's level, which is the
mentored level while mentoring.

**Where a Shield gets its rule.** The rule is written on the Shield's entry when the spell lands (`shieldShare`,
`shieldCap`, `src/systems/effects.js`):

- A player's own cast uses the caster's rule.
- A gift to a party mate or a companion uses the caster's rule. The cast frame carries it (`allyCastFrame`), and the
  wire checks it (`castShieldRuleOf`). A gift that arrives with no rule gets the lowest rule.
- The share of the Battlemage's Reprieve that goes to allies takes each hit whole (`SHIELD_WHOLE`). It lasts only
  seconds, so a share of each hit would leave most of it unspent.
- A power with no caster, such as a Revenant's Ward or a spell's rider, uses its wearer's rule.
- When two Shields merge, the pool keeps the stronger share and the stronger cap.
- An entry with no rule, from a save that kept none, uses its wearer's rule.
- A potion's Fire, Frost or Lightning Shield lands its pool here as a recast does, with the drinker's rule
  (`Potion-Effects.md`). The game server raises its pool the same way (`bottleShield`).

**The Shieldweaver Vestige** makes each pool point soak more damage. The share of the hit stays the same, so the
pool lasts longer.

**The status tip** says what the pool holds and how it splits each hit, for example "It takes 50% of each hit, up to
60 damage." (`src/ui/hud/statusTips.js`).

**The game server** (`game-server/src/seatGuards.js` `shieldRaised`, `shieldKept`). A page claims what its Shield
kept off each blow. The server allows the claim up to the pool of the casts it saw raised. It holds the claim to the
share and the cap that the caster's own record gives (`shieldRuleFor` on the seat's sheet, at its casting level and
the Renown laid on it), never to a rule the page sent. The share has one point of slack for the page's rounding (`GUARD_CARRY`). The server
keeps one pool for each seat, so it holds that pool to the strongest rule of the Shields it saw raised. A pool carried
from a server that kept no rule takes the blow whole.

**PvP** keeps its own Shield rule: a live Shield takes 25% off a swing and 35% off a shaft (`11-Multiplayer/PvP-Rework.md`).

## Rules

- A Shield never takes a whole hit unless its rule is the whole one.
- The game server never trusts a rule that a page sends. It reads the caster's own record.
- The share and the cap come from trained Alteration, never from gear.
- The cap grows at least as fast as foes' blows grow with the caster's level and Renown.

## Known gaps

The game server does not see the Shield that an Aegis Bolt rider raises, a Revenant's Ward or the Reprieve's share
for allies. It also does not know the Shieldweaver bonus. A claim on one of these is held to the pool of the casts the
server did see.

## Code and tests

- `src/systems/spell/shieldRule.js` - the rule, its numbers and what one hit gives the pool
- `src/systems/heroThreat.js` `foeDamageGrowth` - how many times harder foes strike the caster
- `src/characters/playerEntity.js` `damageShieldPool` - the pool on the one damage door
- `src/systems/effects.js` - the Shield's landing and the rule it keeps
- `src/systems/allyCast.js`, `src/net/wire.js` - a gift's rule on the cast frame
- `game-server/src/seatGuards.js`, `game-server/src/seatVitals.js` - the server's hold on a claim
- `test/systems/spell/shield_rule.test.js`
