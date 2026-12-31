# Harder Enemies

From level 10 on a character meets bigger packs of enemies, and each enemy has more health. The answer to stronger gear
is a crowd to cut through, never a harder blow: no enemy hits harder for it. A pack's rewards are shared over it. It
stands while the loot ladder does (`06-Systems/Loot-Rarity.md`).

## How it works

**Health** (`HARDER_THREAT`, `src/systems/heroThreat.js`). Each level from 10 to 30 adds 6% to an enemy's health in
place of 4%, compounding. An elite or a champion has more over that: 1.2 times at level 20 and 2.5 times from 30, in a
straight line between (`wearMarkedHealth`, `src/systems/harderFoes.js`). A revenant, a raid's leader, a staff event's
boss, a foe of a tiered ground and an Abyss Dungeon's have scales of their own and take none of that second part. In a
far dungeon the larger of its raise and this one stands (`03-World/Far-Dungeons.md`).

**The size of a pack** (`src/systems/packGrowth.js`). A pack is as it was up to level 10, half as many again at 20 and
twice as many from 30 (`packSize`). Half an enemy is one more, half of the time.

**Whose level** (`leaderPackLevel`). A party's packs grow by its leader's level, whoever of the party stands them, and
by the group's while the leader mentors it. A player with no party has its own. Among strangers in one dungeon it is the
first one's. The game server asks the relay for the leader's level (`game-server/src/packLead.js`,
`server/src/gsLead.js`). With no answer in `LEAD_WAIT_MS` it takes the first player's own.

**In a dungeon** (`src/characters/foeCompanions.js`). An enemy brings a companion of its own family (`foeKin`), who
stands beside it. More and more of them do up to level 30, where each does. The companions stand after the layout's own
foes, in an order the dungeon's seed sets, so the count alone says which of them stand. A companion never has a mark. An
enemy placed to be left alone brings none.

**On two machines.** The game server sets the count as a dungeon's foes first stand, and keeps it with the room
(`roomKeep.js`). Its full foes frame says how many the layout stands. A page builds the ones it lacks or takes the last
ones down until it has the same (`src/scenes/dungeonPacks.js`). A saved dungeon keeps the packs it had
(`src/scenes/hostLayout.js`).

**Outdoors** (`src/scenes/wildPacks.js`). A camp, a pack, a band and a wanderer's company grow with more of their own
kinds, over the party's extra foes. A solitary kind stays alone. The pool's bound of eight and the relay's grants grow
with them (`11-Multiplayer/Spawn-Grants.md`), and a grown pack stands a little farther apart.

**A leader** (`PACK_LEADER_SIZE`). A grown pack of five or more in which no elite or champion stands gets a champion out
of its own foes. An enemy under level 3 is never one (`CHAMPION_MIN_LEVEL`), so a pack of rats has no leader.

**The rewards** (`packPay`). Each added enemy brings half of one enemy's pay, and the pack splits what it has evenly. So
a doubled pack pays one and a half times, three quarters each. Renown and a Tribute's gold are paid at that share
(`sharedReward`), at least 1. A plain enemy's body carries its whole loot as often as the share says, and nothing
otherwise (`bodyCarriesLoot`, `src/systems/foeLootCap.js`). An elite's, a champion's and a named foe's always does, and
a quest's item and the player's own arrows are always there. A pack that did not grow pays in full.

**Where packs do not grow.** Offline (`ownPackLevel`), where the player's own computer runs every enemy: a weak one
draws a large dungeon twice as full at about half the frame rate. Cyrodiil's tiers, the open sea and Elite Dungeons,
which have more foes already. Places that set their own difficulty (`setsItsOwn`,
`src/systems/dungeon/farDungeon.js`): a main quest's dungeon, an Abyss Dungeon, a capital's castle. And what a caller
counted itself: a bounty, a raid, a quest's foes, a delve's waves, a search, a grave, the watch and a rest's ambush.

**The switch.** `harderEnemies` on the staff page's Settings (`src/net/jewelParts.js`). While it is off, a new pack has
its older size and a new enemy its older health (`src/net/harderEnemiesSwitch.js`). What stands already keeps what it
was built with.

## Rules

- **More enemies first, a little more health, and no more damage** (the owner). Player damage is never cut to answer it.
- **The party's leader sets the pack, and among strangers the first one in** (the owner).
- The rewards of a whole pack grow by half of what its size does (the owner).
- The numbers are the first ones. The owner measures fights again before they are final.
- The added health answers the player, so an enemy teaches what it taught before (`notePlayerScale`,
  `src/systems/foeStrength.js`).

## Daggerfall Unity

DFU stands one foe at each marker and one at each encounter, whatever the player's level.

## Code and tests

- `src/systems/packGrowth.js`, `packLevel.js`, `heroThreat.js`, `harderFoes.js` - the rules
- `src/characters/foeCompanions.js`, `src/scenes/dungeonPacks.js`, `hostLayout.js` - a dungeon's packs
- `src/scenes/wildPacks.js`, `src/net/grantLaw.js` - the open world's
- `game-server/src/packLead.js`, `roomPacks.js`, `server/src/gsLead.js`, `src/net/gsLeadLaw.js` - the servers' side
- `test/characters/foecompanions.test.js`, `test/scenes/dungeonpacks.test.js`, `wildpacks.test.js`,
  `test/server/packlead.test.js`, `test/net/packgrant.test.js`, `test/systems/packshares.test.js`,
  `tools/mutants/grown_packs.json`
