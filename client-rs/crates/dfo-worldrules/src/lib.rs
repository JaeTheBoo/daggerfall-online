//! The src/world rules the drawing crates handed back: the parts of src/world the client shows or predicts and that
//! build no mesh, picture or sound. Each module names the JS file it ports and what it leaves out. The servers
//! referee every outcome; the rules the JS client still decides are listed in `crates/dfo-worldrules/README.md`
//! under CLIENT-DECIDES.

pub mod js;

// src/world/spawnedDungeons.js, src/world/dungeon/dungeonEnd.js, src/world/dungeon/dungeonLabel.js
pub mod dungeon_end;
pub mod dungeon_label;
pub mod spawned;
// src/world/locationEntrance.js, src/world/groundAlign.js
pub mod entrance;
pub mod ground_align;
// src/world/placeIds.js, src/world/etherPlaces.js (the ids)
pub mod place_ids;
// src/world/water/kernelSea.js (kernelLine)
pub mod kernel_line;
// src/world/deepWater/deepWaterRuntime.js
pub mod deep_water;
// src/world/interior/doorsToNowhere.js
pub mod doors;
// src/world/standingHorses.js (the yaw, the seed, the flat)
pub mod horses;
// src/world/staticBuildings.js
pub mod static_buildings;
// src/world/capitalCastles.js CASTLE_SEATS
pub mod castle_seats;
// src/world/pastBayPlaces.js
pub mod past_bay;
// src/world/gate/gateArena.js and src/world/ketch/ketchShip.js: the made places' records and the court's rules
pub mod made;
// src/world/merchantYards/merchantYardSites.js (all but YARD_FOOT, which dfo-scene holds)
pub mod yards;

// src/world/gate/gateClearance.js, src/world/gate/gateSpew.js
pub mod gate;
// src/world/ketch/ketchStates.js
pub mod ketch;
// src/world/arena/arenaUndercroft.js, src/world/arena/arenaFloor.js (location and rail)
pub mod arena;
// src/world/superDungeon/sdDungeon.js, src/world/superDungeon/sdSteps.js, src/world/superDungeon/sdHall.js (their rule parts)
pub mod sd;
// src/world/card/cardHand.js dragBet, src/world/card/cardTables.js leavesSeat, src/world/card/cardRegulars.js regularBark, src/world/gambitMotion.js
pub mod cards;
// src/world/witchesDecor.js (its rules)
pub mod witches;

// src/world/underwater/underwaterLoot.js, src/world/underwater/underwaterEnemies.js
pub mod underwater;
// src/world/passiveFish.js (its rules)
pub mod fish;
// src/world/interior/interiorShared.js, src/world/interior/interiorRoomLoot.js
pub mod interior;
// src/world/dungeon/curatedRecords.js
pub mod curated_records;
// src/world/dungeon/delveSites.js, src/world/dungeon/curatedLab.js
pub mod delve;
// src/world/urban/townLook.js
pub mod town_look;
