# dfo-rulesy

The world's roll past the Bay that dfo-scene still reads from a JS bake (the countryside's places and the capitals'
pixels), the own foes' loot chain and what the page tells the game server of damage it resolved on a held foe. `conformance/dfo-rulesy.fixture.mjs` runs each `conformance/dfo-rulesy/<part>.mjs`
against the real JS and writes `fixtures/dfo-rulesy/<part>.json` as `[name, args, answer]` cases; `cargo test -p
dfo-rulesy` holds every case to it. No fixture reads ARENA2: the climates, heights and template lists are made off
hash32, the traces are made from the authored province rings, and the foes' loot never reads MAGIC.DEF (the tables'
magic items roll nothing on either side).

| Module | Ports | Conformance part |
|---|---|---|
| `country` | src/world/tamrielCountry.js: the ids (`countryOrdinal`, `countryPlaceId`, `countryPixelOfId`, `isCountryPlaceId`, `countryLocationIndex`, `countryNameSeed`, `LAIR_LANE`), the Bay's count (`countryCounts`, `bayLand`, `countryRates`), the roll (`countryRoll`, `countryPick`, `countryStandsAt`, `countryMayStandAt`) and `countryName` for every kind; src/world/buildingNames.js `tavernsA`, `tavernsB` (DFU's English) | `a_country` |
| `foe_loot` | src/scenes/hostCombat.js `spawnEnemyLoot`, `equipEnemy`, `rollRoomBonus`, `plainFoeLootKeep`, `eliteLooted`, the loot constants; src/combat/enemyEquipment.js `equipmentVariantFor`, `rollEnemyEquipment`, `assignEnemyEquipment`, `enemyArmorValues`, `equipmentItems` (ItemHelper's arm) | `c_foe_loot` |
| `gs_told` | src/scenes/gsToldHost.js: the causes (`toldFall`, `toldQuestKill`, `toldCharge`, `toldPower`, `toldCause`) and `createGsTold`'s `tell`, own companions' `ally` branch included | `d_told` |
| `capital_pixels` | src/world/tamrielCapitals.js: `capitalPixel`, `capitalPixels`, `capitalOnPixel`, `capitalCentrePixel`, `capitalSpanPixels`, `imperialOutskirts`, `spanSideBytes`, `capitalDims` (the placing fields of CAPITALS); src/world/tamriel/tamrielLand.js `provinceKeyBeyondBay` with the canal cut out | `b_capitals` |

The pixels each part checks stand past the Bay: the countryside's roll on the continent's frame west, east, north and
south of the Bay and round the Ghostfence; the capitals on three traces (the whole continent, its east erased, a sea
cut south of the Imperial City so its Waterfront canal stands) under three fits.

## Each JS file's end

DONE
- src/world/tamrielCountry.js: everything above (`country`).
- src/scenes/hostCombat.js: the loot chain (`foe_loot`). The rest of the file was ported before: dfo-rulesm
  `tell_cues` and `served_swings`, dfo-combat `technique::runner`, dfo-app `hosts::combat::fight` (the voices).
- src/combat/enemyEquipment.js: ItemHelper's arm (`foe_loot`). `randomMaterial`, `randomArmorMaterial`,
  `createWeapon`, `weaponOfMaterial` are dfo-loot `generate::Gen`'s; `armorOfMaterial` is dfo-loot `abyss`'s;
  `shieldProtectedBodyParts`, `materialArmorValue` dfo-items `armor`; `bowDamageArrow` is dfo-loot's arrow mint.
- src/scenes/gsToldHost.js: all of it (`gs_told`). dfo-app `hosts::gs::told` is the dungeon pool's narrower wiring.

PARTLY DONE (the rest is not this item's)
- src/world/tamrielCapitals.js: the capitals' pixels (`capital_pixels`). The plans, blocks, slices' names, gates,
  harbour and canal word are PORTED ELSEWHERE: dfo-scene `places` (`CAPITALS`, `capital_grid`), dfo-scene
  `makers::capital_blocks`, dfo-ruleso `capital_carriages`, dfo-rulesn `capital_keep`, dfo-rulesr `tamriel_roads`.
- src/world/tamriel/tamrielLand.js: `provinceKeyBeyondBay` with the canal (`capital_pixels::ProvinceBeyond`). The
  land law is dfo-terrain `tamriel_land::LandLaw`; `waterfrontCanal` is dfo-terrain `deepwaters::rumare`.
- src/world/buildingNames.js: `tavernsA`, `tavernsB` (`country::TAVERNS_A`, `TAVERNS_B`), English only.

PORTED ELSEWHERE (used, not redone)
- src/world/tamrielCountry.js `countryTemplates`, `synthesizeCountryLocation`: dfo-scene `places::Templates` and
  `place_at` (the location's clone). `COUNTRY_GRID` is also dfo-rulesc `systems::travel::lairs`.
- src/world/tamriel/ghostfence.js `insideGhostfence`: dfo-rulesj `ghostfence::GhostfenceFrame::inside` (comes in as
  `CountryRoll::inside_ghostfence`).
- src/world/tamrielPlaces.js and tamrielGeography.js `CITIES`: dfo-rulest `places`.
- src/scenes/gsFoeCasts.js (`ownCompanion`, `companionNumber`, the `ally` frame): dfo-rulesg `gs_foe_casts`
  (`own_companion`, `companion_number`, `ally_frame`), which `gs_told` calls.

WIRING (no rule)
- src/world/tamrielCountry.js `createCountryGround`: a per-pixel cache over spawnedDungeons.js `plateauDry`, which reads
  the terrain's woods (dfo-worldrules README: left to the terrain); it comes in as `CountryRoll::ground`. `COUNTRY_SOURCE`
  is the world registry's provider name.

NOT REACHED
- src/combat/enemyEquipment.js `setEnemyEquipmentAssigner`'s mods: Roleplay & Realism: Items' class arm
  (src/combat/rriEnemyEquipment.js `assignRriEnemyEquipment`, on while realisticEnemyEquipment is on - online's
  default) and Enemy Expansion's copy (src/systems/enemyExpansion/dexEquipment.js). The pure picks of the first are
  dfo-actors `combat::rri`; its mint is not ported, so `foe_loot` runs ItemHelper's arm, as the JS does with the module
  off.
- The other systems' extras on a looting foe (restItems.js, smithItems.js, healingSupply.js, lockpickItem.js) and
  EnemyEntity.OnLootSpawned's subscriber (ohLootHost.js ohUpgrade) come in as closures: their bodies are their own
  crates'.

## CLIENT-DECIDES

- src/scenes/hostCombat.js:158 `spawnEnemyLoot`, :237 `equipEnemy` and :193 `rollRoomBonus`
  (`foe_loot::spawn_enemy_loot`, `equip_enemy`, `roll_room_bonus`): the client rolls its own foes' kit and loot on its
  dice; the server would roll them at spawn.
- src/scenes/gsToldHost.js:54 `tell` (`gs_told::tell`): a `hit` frame carries the page's own number for a held foe,
  checked by the server only by its why (`wy`) and its proof (`fl`, `qk`); the server would roll each blow itself.

The countryside's roll and the capitals' pixels decide nothing: they are pure functions of the trace, the fit and the
player's files, the same on every client and server.
