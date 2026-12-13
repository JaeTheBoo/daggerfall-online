# The balance log

The game server's record of what each fight costs both sides and what it pays, for tuning the game's numbers. It
follows every blow from its roll to the health it took, on players and on foes, and names each step that raised or cut
it on the way. It also sums what kept a player going and what the player earned. It only reads the fight: no roll,
blow or reward changes because of it. Players never see it. It is read in Grafana,
from Loki, which keeps it 30 days as it keeps every log (`09-Testing/Box-Watch.md`).

## How it works

**Four lines.** The game server (`game-server/src/balanceLog.js`) writes a line when a room's foes stand (`room`),
when a foe dies (`kill`), when a player dies (`death`) and when a player who fought or died leaves a room (`visit`).
Each line that names a player names its realm character by `id`, as the relay's lines do. Each is `balance: ` and one JSON object,
in the game server's unit (`dfo-live-gs`, `dfo-beta-gs`). Blows are summed into these lines, never written one by
one: a busy room's blows would pass the room worker's 50 lines a second, and lines past it are dropped.

**A blow's path.** Each blow carries what it `rolled`, its `steps` and what `landed`. A step is named and holds what
it changed: below 0 a cut, above 0 a raise. What landed is what reached the target's health. The attack formula
notes its own steps as it rolls (`noteBlowStep`, `src/combat/formulas.js` and `src/combat/pcaao.js`), and hands them
to its listeners with the blow (`registerAttackResolutionListener`). The game server notes the steps it takes after.

**The steps.** In the roll: `critical`, `material` (a weapon under the foe's metal), `condition` (a worn weapon),
`armour` (armour, a shield's block and the body's own resistance together), `offHand`, `scale`, `mentor`,
`stagger` (a staggered target takes more) and `enchantment`. After the roll: `technique` (a seat's swing or shot),
`shape` (a companion's), `partyAndTelegraph` (a foe's blow weighed by its fighters and its telegraph), `foeScale`
(the foe's place, hero threat, elite and champion scales), `oneHitGuard`, `boss` (a boss's resistance, curb and
ward), `staffBoss` and `revenant`. A spell's: `save` (the target's saving throw on its damage effects) and
`spellScale` (the caster's scales and the target's stagger).

**A player's guards.** The player's page applies its guards and claims each one, and the server allows a claim only
as far as the record reaches (`seatGuards.js allow`). Each allowed guard is a step: `lootPowers`, `sigilSets`,
`martialPowers`, `firmament`, `arcanePowers`, `shieldSpell`, `evade` and `deathSave`. A guard's step is what it kept
off the blow as rolled; `landed` falls by the health the claims gave back. Claims come with the page's next report,
so a death's line may come before them.

**Sources.** A seat's blows are summed by what struck: `melee` and `arrow` with the weapon's kind and metal
(`Hand-to-Hand` bare), `spell` with its name, element, effects and `via` (`cast`, or `strike` for a weapon's Cast
When Strikes), `spellRound`, `companion`, `power` (a loot or set power by name), `rider`, `reflect`, `charge` and
`told` (a number a held foe's page told). A foe's blows at a seat are summed by `how` (`melee`, `arrow`, `spell`)
and the foe's kind and marks (`elite`, `champion`, `held`, `boss`, `staff boss`, `quest`).

**A tally.** Each source's sum holds `blows`, `hits`, `misses`, `crits`, `rolled`, `steps`, `landed`, `most` (the
biggest blow as counted, before the guards) and `kills`, and `outcomes` where some were turned aside (`resisted`,
`reflected`, `absorbed`, `shieldBlocked`).

**A room** names its place terms, the level its foes stood at, the player they stood for with that player's hero
threat and standing, and its roster by kind, level and marks: how many, how many lie dead from before, and their
health and blows' scale on the average. It shows what players walk into, not only what they kill.

**A kill** names the room, its place terms, the foe (kind, type, marks, level, most health, `damageScale`, place,
hero threat), the seconds from its first blow to its death, the killer (id, name, level, Renown, most health), the
source that killed it, every seat that fought it, what it took by source and what it dealt by attack. `pays` is
what the kill told the killer's home: its Renown with the party's bonus, before the home's caps, the Tribute's gold
and whether it was a hunter's mark.

**A death** names the character with its build (career, attributes, skills, worn pieces with metal and rarity), why
it died, what its count held, and every blow on it in the 10 seconds before, each with its foe, roll and steps.

**A visit** names the character with its build, the seconds from its first blow, its time in the fight (blows less
than 5 seconds apart), its kills and the Renown they paid, and what it dealt and took by source.

**A visit's upkeep.** `healthRegained` is what the count took back at the page's reports, whatever gave it. `heals`
names the causes the server saw, each as far as the count lacked it: `leech`, `onKill`, `weapon`, `vampiric`,
`mending`, `path`, `potion`, `server spell`, a heal spell by name, `rest`, `collapse`, `healers` and `service`. What is left
of the health regained is the body's own regeneration. `used` counts the potions and items drunk or used, `spent`
the magicka and fatigue, and `skillUses` the uses each skill earned, weighed as the home weighs them.

**A visit's loot.** What the player was granted from each body or pile, by the foe's kind and marks: gold, pieces,
their worth and the pieces by rarity. A body's loot is rolled when a player opens it, at that player's level, so it is
counted when taken and never at the kill.

**After a death.** A visit lists each death: when in the visit it came, how the player rose in the room (the
starting dungeon's rise, a mate's Resurrect, a page that came back) and at what health, how long it lay, and how soon
it fought again; and the seconds from its last death to leaving. A death elsewhere sends the player out of the room,
so what came next is read from the player's next lines by `id`.

**Reading it.** In Grafana's Explore, on Loki:
`{unit="dfo-live-gs.service"} |= "balance: " | regexp "^balance: (?P<line>.*)$" | line_format "{{.line}}" | json`.
Then filter by a field, for example `| kind="death"`. For sums over many lines, take the lines out and read them
with a script.

## Rules

- The log reads the fight and never changes it: a step is noted where it happens, and nothing reads it back.
- Only fights the game server runs are in it: the dungeons it serves and the held foes. A body the relay keeps (a
  gate's lord, an Elite Breach's, the Remnant) and a duel are not, nor the gold a death takes, which the
  character's home on the relay takes.
- A drop's rarity is logged as data. What the log shows of drop chances is never published (LOOT-GATE).

## Code and tests

- `game-server/src/balanceLog.js` - the tallies, the lines and the hooks
- `game-server/src/foes.js` `_land` - every blow on a foe, `_stand` - the room; `seatVitals.js` `harm`, `_claims`,
  `_die` - every blow on a seat, the guards allowed, the death; its `report`, `heal`, `spent` - the upkeep;
  `spells.js` - a spell's landing as one blow; `seatEvents.js` `tellKill`, `tallyUse` - what a kill pays and the
  skill uses; `loot.js` `_grant` - the loot; `seats.js` - the visit
- `src/combat/formulas.js`, `src/combat/pcaao.js` - the roll's steps; `src/systems/effects.js` - a magnitude
  before and after its save (`setMagnitudeListener`)
- `test/server/gameserver_balancelog.test.js`
