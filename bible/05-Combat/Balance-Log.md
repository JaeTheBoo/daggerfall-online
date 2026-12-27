# The balance log

The game server's record of what each fight costs both sides and what it pays, for tuning the game's numbers. It
follows every blow from its roll to the health it took, on players and on foes, and names each step that raised or cut
it on the way. It also sums what kept a player going and what the player earned. It only reads the fight: no roll,
blow or reward changes because of it. Players never see it. It is read in Grafana,
from Loki, which keeps it 30 days as it keeps every log (`09-Testing/Box-Watch.md`).

## How it works

**Seven lines.** The game server (`game-server/src/balanceLog.js`) writes a line when a room's foes stand (`room`), when
they rise to stand for a larger group (`group`), when a foe dies (`kill`), when a fallen Troll's body burns (`burn`),
when a player dies (`death`) and when a player who fought or died leaves a room (`visit`). Each thing that hurt that
player then gets a line of its own (`harm`). Each line that names a player names its realm character by `id`, as the
relay's lines do. Each is `balance: ` and one JSON object, in the game server's unit (`dfo-live-gs`, `dfo-beta-gs`).
Blows are summed into these lines, never written one by one: a busy room's blows would pass the room worker's 50 lines
a second, and lines past it are dropped.

**A blow's path.** Each blow carries what it `rolled`, its `steps` and what `landed`. A step is named and holds what
it changed: below 0 a cut, above 0 a raise. What landed is what reached the target's health. The attack formula
notes its own steps as it rolls (`noteBlowStep`, `src/combat/formulas.js` and `src/combat/pcaao.js`), and hands them
to its listeners with the blow (`registerAttackResolutionListener`). The game server notes the steps it takes after.

**The steps.** In the roll: `heavyRoll` (the part of a foe's blow past 30 points, `Balance-Arc.md`),
`backstab` (a player's blow at a foe's back), `critical`, `material` (a weapon under the foe's metal), `condition` (a worn weapon),
`armour` (armour, a shield's block and the body's own resistance together), `armourPoints` (an affix's or a set's
armour points), `offHand`, `scale`, `mentor`,
`stagger` (a staggered target takes more), `enchantment` and `graze` (a foe's blow a player's Dodging grazed). After the roll: `technique` (a seat's swing or shot),
`shape` (a companion's), `partyAndTelegraph` (a foe's blow weighed by its fighters and its telegraph), `foeScale`
(the foe's place, hero threat, elite and champion scales), `blowLimit` (the most one hit of a dungeon's foe takes,
`Balance-Arc.md`), `oneHitGuard`, `boss` (a boss's resistance, curb and ward), `fewestHits` (the most one hit takes from
a strong foe far from a city, `03-World/Far-Dungeons.md`), `staffBoss` and `revenant`.

**A spell's steps** are `save` (the target's saving throw on its damage effects) and `spellScale` (the caster's scales,
the target's stagger and the half a spell's weaker damage effect lands).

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

**A page's own harm.** Some harm lands on the player's page and never on the server's count: a foe's spell under
`GS_FOE_SPELLS=page` and its rounds, a held caster's spell that page leads, the blow of a foe the page runs, a
Thorned foe's payback, a foe's bleed, a fall and a trap. The page's damage door names each one in its next vitals
report (`ph`, `src/net/gsPageHarms.js`): its kind, the health it took, and the foe's type, level, damage scale, spell,
element and server id where the page knows them. A foe's harm is a blow taken, with `via` `page` and `how` `spell`, `spellRound`,
`blow`, `thorns` or `bleed`. It names the room's own foe when the id and type match, and otherwise the foe as the page
described it. What it `rolled` is what landed, with no steps, since the page does not say them.

**A harm no foe dealt** has `how` `other` and a `cause`, by the name `game-server/src/harmCauseNames.js` gives it: `Fall`, `Trap`,
`Drowning`, `Exhaustion`, `Sunlight`, `Holy ground`, `Poison`, `Disease`, `Cold, heat or thirst`, `Drained attribute`,
`Worn item`, `Own or lingering spell`, `Another player`, `Bleeding`, `Dragon`, `Sea serpent` and `Invasion`. The code
that lands the harm names its cause, in `hurtPlayer`'s `cause` or around it with `withHarmCause` or `landHarmAs`. A
harm with no cause comes from an older page or from code that does not name it, and the lines call it `Not named`. A
cause this server does not know yet keeps its number.

**A tally.** Each source's sum holds `blows`, `hits`, `misses`, `crits`, `rolled`, `steps`, `landed`, `most` (the
biggest blow as counted, before the guards) and `kills`, and `outcomes` where some were turned aside (`resisted`,
`reflected`, `absorbed`, `shieldBlocked`, and a seat's `dodged` and `grazed`). `backstabs` counts the blows that took a backstab, where there was one.

**A blow on a felled foe.** A weapon's strike spell, and a follow-up such as Quick Cut, ride a seat's roll. So they
can take the foe's last health before the blow itself lands (`foes.js` `blowOnFelledFoe`). The blow still counts in
the seat's visit, with what it rolled and its steps, and a `felledFirst` step that cuts it to 0. Its tally counts
such blows in the outcome `felledFirst`. The foe took none of it, so the kill's line leaves it out, and its
`killedBy` names what took the last health.

**A room** names its place terms, how far from a city its dungeon stands (`far`, the grade of
`03-World/Far-Dungeons.md`), the level its foes stood at, the `group` they stood for, the player they stood for with
that player's hero threat and standing, and its roster by kind, level and marks: how many, how many lie dead from
before, and their health and blows' scale on the average. It shows what players walk into, not only what they kill.

**A group** names the room, its place terms, its grade and level, and the size its foes now stand for (`group`;
`11-Multiplayer/Server-Combat.md`, A group's dungeon).

**A kill** names the room, its place terms, the foe (kind, type, marks, level, most health, `damageScale`, its
`fewestHits` and the `group` it stood for where it has them, place, hero threat), the seconds from its first blow to
its death, the killer (id, name, level, Renown, most health), the source that killed it, every seat that fought it,
what it took by source and what it dealt by attack. `pays` is what the kill told the killer's home: its Renown with
the party's bonus, before the home's caps, the Tribute's gold and whether it was a hunter's mark.

**A burn** names the room, the Troll, the player its kill went to (`killer`), the one whose spell burnt the body
(`burner`) and what the kill paid. A Troll that can still rise writes a `kill` line at each fall with nothing in `pays`, so its falls
and its burns are counted apart (`11-Multiplayer/Server-Combat.md`, A Troll's body).

**A death** names the character with its build (career, attributes, skills, worn pieces with metal and rarity), why
it died, what its count held, and every blow on it in the 10 seconds before, each with its foe, roll and steps. The
page's own harm is among them, a fall's and a trap's too. What took the most health of those blows stands beside them
in single fields, as a `harm` line has them: `source`, `attack`, `rank` and `landed`, with `where` and `playerLevel`.

**A visit** names the character with its build, the seconds from its first blow, its time in the fight (blows less
than 5 seconds apart), its kills and the Renown they paid, and what it dealt and took by source. `damageTaken` holds
every foe's harm, the page's own among it; `otherDamageTaken` is the health no foe took, and `otherTaken` sums it by
cause.

**A harm** is one thing that hurt a visit's player, summed over the visit. Its fields are single values, so Grafana can
add the lines up, which it cannot do with a visit's lists. `source` is the foe's kind or the cause. `attack` is the
`how` above, and `rank` is `plain`, `elite`, `champion`, `boss` or `no enemy`. `where` is `dungeon`, `open world`,
`Cyrodiil`, `sea zone` or `building`. It holds the `hits`, `blows`, `landed` and `most` of a tally. `share` and
`mostShare` are the same damage in the player's own full health bars, so players of every level weigh alike. `visits`
is 1 on a source's first line of a visit and 0 on its others, so its sum counts the visits that source hurt. A visit
writes at most 20 (`HARM_LINES_MOST`), the most damage first.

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

**Reading it.** Grafana's Combat dashboard ranks what hurts players most, from the `harm` and `death` lines
(`09-Testing/Box-Watch.md`). For anything else, in Grafana's Explore, on Loki:
`{unit="dfo-live-gs.service"} |= "balance: " | regexp "^balance: (?P<line>.*)$" | line_format "{{.line}}" | json`.
Then filter by a field, for example `| kind="death"`. For sums over many lines, take the lines out and read them
with a script.

## Rules

- The log reads the fight and never changes it: a step is noted where it happens, and nothing reads it back.
- Only fights the game server runs are in it: the dungeons it serves and the held foes. A body the relay keeps (a
  gate's lord, an Elite Breach's, the Remnant) and a duel are not, nor the gold a death takes, which the
  character's home on the relay takes.
- A page's own harm is the page's word. The log keeps it as the page said it, and nothing on the server checks it.
  A harm the server counted is never named again.
- A harm's cause changes no damage. New harm the player can take names its cause where it lands, or the log calls it
  `Not named`. A cause's code goes on the wire, so it is never reused.
- A drop's rarity is logged as data. What the log shows of drop chances is never published (LOOT-GATE).

## Code and tests

- `game-server/src/balanceLog.js` - the tallies, the lines and the hooks; `notePageHarms` - the page's own harm;
  `noteBodyBurnt` - a burnt body's kill; `writeHarmLines` - the `harm` lines; `tierFoes.js` `roomTier` - Cyrodiil and
  the sea zone, for `where`
- `game-server/src/foes.js` `_land` - every blow on a foe, `blowOnFelledFoe` - a blow whose foe fell inside its
  roll, `_stand` - the room; `seatVitals.js` `harm`, `_claims`,
  `_die` - every blow on a seat, the guards allowed, the death; its `report`, `heal`, `spent` - the upkeep;
  `spells.js` - a spell's landing as one blow; `seatEvents.js` `tellKill`, `tallyUse` - what a kill pays and the
  skill uses; `loot.js` `_grant` - the loot; `seats.js` - the visit
- `src/combat/formulas.js`, `src/combat/pcaao.js` - the roll's steps; `src/systems/effects.js` - a magnitude
  before and after its save (`setMagnitudeListener`)
- `src/net/gsPageHarms.js` - a page harm's entry; `src/scenes/gsVitalsHost.js` - the damage door's listeners that
  name each one, told by `src/characters/playerEntity.js` `registerPlayerHarmWitness`;
  `src/systems/harmMark.js` `withFoeHarmLanding` - whose spell or round is landing;
  `src/systems/foeThorns.js` `foeThornsLanding` - whose thorns are;
  `src/systems/harmCause.js` - the causes, and which one is landing; `game-server/src/harmCauseNames.js` - their names
- `infra/ops/dashboards/combat.json` - the Combat dashboard
- `test/server/gameserver_balancelog.test.js`, `test/server/gameserver_pageharms.test.js`,
  `test/server/gameserver_strikes.test.js` - a blow on a felled foe; `test/systems/harmcause.test.js` - the causes;
  `test/tooling/opscombat.test.js` - the dashboard asks only for fields a line has
