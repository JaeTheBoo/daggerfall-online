# The Open Zone

The Eltheric Ocean past Veilhaven's peace is the open PvP zone online. Foes are four times as strong and loot pays more
the deeper a player sails; strangers are marked red on the Overworld; a death at another player's hand can cost a worn
piece or gold. Settlements are safe streets. A player meets it sailing out of Veilhaven's peace, with a line said and a
tile on the HUD. Offline the sea is the world's own. How the fights between players work is `PvP-Rework.md`.

## How it works

**Where** (`src/systems/wild/wildZone.js`, `src/systems/wild/etherWild.js`). Every pixel of the sea's box but
Veilhaven's peace is the zone's: the peace is the Veil, the water within `ETHER_PEACE_PX` of Veilhaven and the way
between them (`etherInPeace`). The world host sets the zone flag each frame from the pixel under the player
(`etherWildRingAt`); an isle's dungeon reads its own pixel at its build (`wildRingAtPlace`). The sea registers the
zone's words (`registerZoneWords`), so the zone's leaf imports nothing of the sea.

**Rings and foes.** The sea's depth bands are the zone's four rings: the Shallows, the Reaches, the Deep Aether and the
Abyss, paying `WILD_RING_LOOT` (+25% to +100%). A zone foe has `WILD_FOE_HEALTH_MULT` health and `WILD_FOE_DAMAGE_MULT`
damage over whatever it is (elites and champions too), times its ring's share more (`applyWildFoe`, `wildTierMult`).
Cyrodiil's tiers use the same law with half the blows (`CYRODIIL_FOE_DAMAGE_MULT`).
Encounter packs are `WILD_PACK_MULT` times the usual cap (`src/scenes/exteriorFoes.js`). Loot's drop chances, rarity
odds and gold run at the ring's multiplier; a dungeon pile rolls the ring's share of a second roll.

**Death.** Only a death at another player's hand takes anything: one random uninsured worn piece, else one policy's
gold, else a tenth of coin and letters (`PvP-Rework.md`). A death to a foe, a ship or the sea drops nothing and pays the
usual death penalty at the rise. Potions, lights, camp kit, food, ammunition, the wallet, the spellbook, vehicles,
deeds and quest pieces are never taken (`src/systems/wild/wildDropLaw.js`); the horse, the wagon and companions' packs
are storage no death takes (`WILD_NEVER_GROUPS`). The referee's signed fall (`src/net/wild/wildReceipt.js`, `f1`) is the
only kill; the account service takes the reward off the fallen's record (`server-account/src/wild.js`). A zone death
rises at the nearest freeport (`etherRiseSite`).

**Insurance** (`src/systems/wild/wildInsureLaw.js`, `server-account/src/wildInsure.js`, `/v1/wild/insure`). Any piece of
gear (`WILD_GEAR_GROUPS`) a kill could take may be insured for a fifth of its worth (`WILD_INSURE_DIVISOR`), plus the
gold its maker-laid powers cost. A policy is in force `WILD_INSURE_SETTLE_S` after it is written, is written only
outside the zone, and keeps its piece at a kill, spent only when it saved the piece. A character holds `WILD_INSURE_MAX`;
a policy whose piece is gone lapses. A villain holds no insurance.

**The same hand twice.** A kill by the same killer within `WILD_REPEAT_S` of the last takes nothing and spends no policy
(`wildShielded`).

**Safe passage.** For `WILD_GRACE.ms` after a fighter enters from away and quiet, no player's blow lands on it; its own
blow or a take from remains ends it. A rise grants none; only a crossing in from the peace does
(`src/systems/wild/zoneEdge.js`). Ships' guns keep it too.

**Combat lock on storing** (`src/systems/wild/wildStoreLock.js`). For `WILD_STORE_LOCK_MS` after a player's blow, nothing
may be stored away.

**The remains** (`src/net/wild/wildLaw.js`, `src/net/wild/wildRemains.js`). The room keeps them `WILD_REMAINS_MS`, an
ordinary ground pile in whatever host they lie in. The first take of a record wins it. A fallen's own remains wear a
red line and a map mark (`src/systems/wild/wildRemainsWaypoint.js`). A fallen's party and guild cannot take them.

**Safe streets** (`src/systems/wild/zoneSafe.js` `settledAt`). In an isle town's streets (`SETTLEMENT_TYPES`, within the
location rect widened one block) no player's blow lands and none struck from there lands - except that a non-villain
there may strike a red villain. Banks work in settlements (`zoneBankOpen`).

**Teleports.** No teleport - Recall, a guild's, a party's journey to its leader - goes into, out of or about the zone
(`src/scenes/world.js` `wildTeleportRefused`), and the Veil refuses every teleport across it (`veilRefused`).

**Strangers.** Every player outside my party and guild is a stranger: a red great helm on the Overworld within
`WILD_STRANGER_SEE_M`, said within `WILD_STRANGER_M`, and holding a journey within `WILD_STRANGER_SLOW_M`. The nearest
stranger sets the journey's pace (x10 at 600 m down to x1 at 100 m), and within 100 m both drop to 3D. On the Overworld a
stranger's name is hidden; in 3D it shows.

**The vaults** (`src/systems/sea/seaVaults.js`, `03-World/Eltheric-Ocean.md`). Each day the relay's clock makes some
ruin isles of the Deep Aether and the Abyss vaults of the deep: elite dungeons whose foes are their ring's high tiers
(`src/systems/wild/wildDungeons.js` `wildHallFoes`). The hub keeps a vault's hour-long lock on whoever leaves it, the
crows over it while a body lies inside, and its reset (`WDUN_KEY`). Every other ruin of the sea stays open.

**Other laws.** At most `WILD_REVENANTS_MAX` revenant, no `/unstuck` outdoors, and a party left is no fight for
`WILD_PARTY_TRUCE_MS`. Towns post their watch `ZONE_WATCH_SCALE` times as strong.

## Rules

- The Eltheric Ocean past Veilhaven's peace is the open PvP zone (the owner). Cyrodiil has tiers without PvP
  (`03-World/Cyrodiil-Tiers.md`).
- Foes four times stronger; loot twice the gold, drop chance and rarity at the heart, less in the outer rings (the owner).
- Only PvP deaths drop; a foe's death pays the usual tenth (the owner).
- No one loses the wagon, the horse or anything stored at death (the owner).
- Insurance keeps the piece at a fifth of its worth; the policy is spent only when it saved the piece (the owner).
- A repeat-kill shield and entry grace; any take ends passage (the owner).
- Every settlement is a safe zone (the owner); banks work in settlements (the owner).
- Only parties and guilds see each other on the maps (the owner); a guildmate is never hittable (Mac).
- A stranger within 100 m brings both players into 3D (`wildStrangersFrame`).

## Daggerfall Unity

DFU has no other players and no zone; every rule is a departure. The settlement test is DFU's location rect
(`PlayerGPS.PlayerLocationRectCheck`) with three town kinds; DFU's `IsPlayerInTown` also counts farms, manors, inns and
temples, which here stay open country.

## Code and tests

- `src/systems/wild/` - the zone's laws: rings, drops, insurance, the vaults' foes, safe streets, grace, the sea's ground
- `src/net/wild/` - the relay's referee, remains, receipts, linger
- `server-account/src/wild.js`, `server-account/src/wildInsure.js` - falls, rewards, policies
- `test/systems/wild/` - the zone's tests: foe keeps, insurance, safe streets, the sea's ground
