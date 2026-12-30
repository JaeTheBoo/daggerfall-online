# Weapon Techniques

A weapon found on the loot ladder (or a pair of Gauntlets, for bare hands) may carry a technique: one line naming one
of twelve techniques its weapon family knows, done by its own key. A Technique gem gives a weapon one of the twelve or
one of six more (`06-Systems/Special-Gems.md`). A Volley of arrows on an aimed disc, a Leap Strike
onto a foe, a Shadowstep behind one, a Whirlwind all round. Each costs fatigue, has a cooldown, and is a real blow
resolved by DFU's damage formula. The player meets it as a line on found gear and the **Weapon technique** key.

## How it works

- **The roster** (`TECHNIQUES`, `src/combat/technique/techniqueRoster.js`). The multiplier is `base * (1 + value/100)`
  (`techniqueMult`), applied to DFU's damage for the weapon in hand. Each plays a DFU swing state, so its swing
  modifiers ride along.

  | Technique | Family | Does | Base | To hit | Fatigue | Cooldown |
  | --- | --- | --- | --- | --- | --- | --- |
  | Volley | bows | six arrows fall on an aimed disc | 0.5 each | the shot's | 6 | 16 s |
  | Piercing Shot | bows, Thunderlock | one fast shot through up to five foes | 1.2 | the shot's | 4 | 10 s |
  | Leap Strike | long blades | leap onto an aimed foe, strike all near the landing | 1.4 | +20 | 5 | 12 s |
  | Whirlwind | long blades | strike every foe all round | 1.0 | +15 | 5 | 10 s |
  | Shadowstep | short blades | dash behind an aimed foe and strike | 1.2 | +20 | 4 | 9 s |
  | Lunge | short blades | dash along the look, strike every foe in the lane | 1.1 | +15 | 4 | 8 s |
  | Cleave | axes | strike every foe in a half-arc ahead | 1.2 | +15 | 5 | 9 s |
  | Headsman's Chop | axes | one blow, harder the more wounded the foe | 1.2 | +20 | 5 | 11 s |
  | Ground Slam | blunt | strike every foe all round | 0.9 | +15 | 6 | 12 s |
  | Skull Crack | blunt | one heavy blow on the nearest foe in view | 1.6 | +30 | 5 | 10 s |
  | Flying Kick | bare hands | leap onto an aimed foe, from the ground or the air | 1.3 | +20 | 4 | 10 s |
  | Haymaker | bare hands | one heavy blow on the nearest foe in view | 1.8 | +30 | 4 | 9 s |

- **The six that a gem alone gives** (`gemOnly`, `techniqueGem.js`). They act by themselves for a time
  (`src/systems/specialGems/zones.js`). Their hits wear no weapon and spend no poison. Only the first on each enemy sets
  off what a hit sets off. A burn passes armour.

  | Technique | Family | Does | Base | To hit | Fatigue | Cooldown |
  | --- | --- | --- | --- | --- | --- | --- |
  | Tornado | any melee | 12 hits in 3 s within 4 m, and goes with the player | 0.12 each | +15 | 7 | 15 s |
  | Dragon's Breath | any | a cone of fire ahead, 8 m, then a burn over 5 s | 0.6, burn 1.0 | +15 | 6 | 14 s |
  | Fire Tornado | any melee | fire spreads to 8 m in 2 s, then a burn over 4 s | 0.4, burn 0.8 | +15 | 8 | 18 s |
  | Basalt Wave | any melee | leap up to 10 m, then pillars to 3, 6 and 9 m | 1.4, 1.0, 0.6 | +15 | 8 | 18 s |
  | Stone Gaze | any | enemies ahead within 8 m turn to stone for 4 s, the strong for 2 s | none | none | 6 | 20 s |
  | Smokescreen | any | 5 s of smoke within 5 m: hits from in it are from behind | none | none | 5 | 30 s |

- **A technique from a gem** hits 15% harder than its base (`GEM_TECHNIQUE_POWER`), its burn too. A piece holds one
  technique in all, rolled or set. Hand Wraps carry a gem for bare hands and go before the Gauntlets' line.
- **In the smoke** enemies that fight the player go where it was made, a boss for 2 s only. No boss turns to stone, and
  no enemy does again within 10 s.
- **Families** are the skill a piece swings with (`techniqueFamily`). The Thunderlock is a family of its own (Piercing
  Shot, never a Volley). Arrows take none. Bare hands ride Gauntlets (`GAUNTLETS_TEMPLATE`, 103) worn while unarmed, and
  a werebeast's claws are bare hands: they use the Gauntlets' line, and a held path's Hand-to-Hand signature.
- **The line** (`AFFIX_KINDS.technique`, `src/systems/loot/lootRarity.js`) is rolled in its own pass, last at every
  loot door, so earlier draws are unchanged. Bands (`TECHNIQUE_BANDS`): Magic 5-15, Rare 15-30, Legendary 30-50.
  Chance a piece (`TECHNIQUE_PER_MILLE`): 120, 300, 450 per mille. Never on a Common, an Aetheric set piece or a Gilded
  record. It has no slot and never changes the piece's name. The Reforge turns it only into another of its family;
  the Hone walks its value to the band's top. The item law (`src/systems/item/itemLaw.js`) allows at most one.
- **The keys** (`src/systems/inputActions.js`). **Weapon technique** (`WeaponTechnique`), default `Mouse3` (the mouse's
  back side button), answers the line on the lead weapon, else the line on a pair's off hand, else a held martial
  path's signature (`techniqueInHand`). With a line on each weapon, **H** picks whose answers. **Martial technique**
  (`SignatureTechnique`, unbound) always answers the path's signature. Phones and pads have buttons for both. A
  technique that aims shows its mark while held and goes on release; a tap goes at once.
- **The runner** (`stepTechnique`, `src/combat/techniques.js`): one state for the player (cooldowns, aim, act in
  flight), stepped by the weapon rig ahead of its gesture. The blow (`src/combat/technique/techniqueBlow.js`) gives
  `resolveHit` in `src/combat/playerWeapon.js` its reach and multiplier; shafts go through `playerArrowHitFoe`.
- **Backstab and cancel.** A foe whose back is to the player at the press is a backstab for the blow
  (`backsAt`); a Shadowstep that lands behind takes it from behind. A swing in flight and the attack cooldown do not
  block the key: the strike cuts them, and the cut swing's hit is lost. A gun's shot or reload still holds the key.
- **The feel** (`src/combat/technique/techniqueFx.js`): code-driven bursts, camera shake and sound for each technique.
  The card shows the line as its own block with a glyph (`src/ui/techniqueCard.js`, `src/ui/techniqueGlyph.js`).

## Rules

- The formula decides: a technique is a multiplier on DFU's own damage, never a flat number, and a miss is a miss.
- The hand whose weapon carries a technique strikes it, on that hand's terms: an off hand's is an off hand's blow
  (`Two-Hands.md`). A path's signature is the lead hand's.
- Found, never chosen or trained (the owner's design). Shops and quest rewards do not roll one.
- With the loot ladder off nothing rolls one and a found line sleeps; the key says why. A martial path's signature
  needs no ladder.
- Never at a player: a technique's blow on a player's body takes a plain swing's test and number, and its shaft passes
  them by (`playerBody`). In a duel or bout between players the key refuses.
- A Piercing Shot strikes each body once and flies on, up to its number (`techniquePierces`). Its shaft remembers the
  bodies it struck (`StruckBodies`): a foe by its record, and a body the relay runs (a boss, a crystal or a
  tuning-fork, one of a boss's host) by its stand-in, since the dungeon makes that body's record anew each time it asks.
- Nothing outruns the referee: a leap or dash moves at most `TECHNIQUE_MAX_SPEED` (12 m/s); a Volley's shafts fall
  0.27 s apart.
- Paid like a swing: fatigue through the host's drain, one arrow a shaft, a skill tally a shaft, then the cooldown.
  Swift Technique gear shortens the cooldown, a signature's too (`techniqueCooldown`,
  `src/systems/loot/attackSpeed.js`; `06-Systems/Damage-Affixes.md`).
  The key refuses a price that would leave the body exhausted.
- One runner, every host: `src/scenes/exterior.js`, `src/scenes/world.js`, `src/scenes/worldModes.js` and
  `src/scenes/dungeonContext.js` hand the rig a door (motor, arrows, fatigue, facing, effects); none performs a part
  of it itself.
- A werewolf and a wereboar use techniques in beast form (the owner), as bare hands do.
- In a dungeon whose foes the game server runs, the server judges a Volley and a Piercing Shot by this rule and
  flies their shafts (`Server-Combat.md`, Shots). A Volley's fall is `volleyShafts`, which the runner and the server
  share.

## Daggerfall Unity

DFU has no second verb on a weapon and no key for one. Techniques are the port's own departure, hung off the loot
ladder's switch.

## Code and tests

- `src/combat/technique/techniqueRoster.js` - the roster, bands, chances, families
- `src/combat/techniques.js` - the runner
- `src/combat/technique/volleyFall.js` - a Volley's fall, the runner's and the game server's
- `src/combat/technique/struckBodies.js` - the bodies a Piercing Shot has struck
- `src/combat/technique/techniqueBlow.js`, `techniqueFx.js` - the blow, the feel
- `src/combat/technique/zoneBlow.js`, `src/systems/specialGems/zones.js` - the six that act by themselves
- `src/ui/techniqueCard.js`, `src/ui/techniqueGlyph.js` - the card's block
- `test/systems/tech1_roster.test.js`, `tech1_runner.test.js`, `tech1_audit.test.js` - roster, line, runner, laws
- `test/combat/offhandtechnique.test.js` - a pair's off hand: which technique answers, its blow, its shot, the server
- `test/scenes/tech1_hosts.test.js` - the four hosts, the keys
- `test/systems/specialGems/zones.test.js`, `techniquegem.test.js` - the six, and a technique from a gem
- `test/scenes/pierceonce.test.js` - a Piercing Shot through every kind of body, in the dungeon's own lane
- `test/systems/techfx1.test.js`, `test/ui/techcard1.test.js` - the feel, the card

## Open

- A peer sees the six that a gem gives (`src/net/gemPose.js`), but not a Volley's falling shafts or the aim marks.
- No foe has a technique; no spell has one; no armour but Gauntlets carries one.
- The classic HUD has no technique chip; the message line reports readiness and refusals.
