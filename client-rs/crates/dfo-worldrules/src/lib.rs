//! The src/world rules the drawing crates handed back: the parts of src/world the client shows or predicts and that
//! build no mesh, picture or sound. Each module names the JS file it ports and what it leaves out. The servers
//! referee every outcome; the rules the JS client still decides are listed in `crates/dfo-worldrules/README.md`
//! under CLIENT-DECIDES.

pub mod js;

// world/spawnedDungeons.js, world/dungeon/dungeonEnd.js, world/dungeon/dungeonLabel.js
pub mod dungeon_end;
pub mod dungeon_label;
pub mod spawned;
// world/locationEntrance.js, world/groundAlign.js
pub mod entrance;
pub mod ground_align;
// world/placeIds.js, world/etherPlaces.js (the ids)
pub mod place_ids;
// world/water/kernelSea.js (kernelLine)
pub mod kernel_line;
// world/deepWater/deepWaterRuntime.js
pub mod deep_water;
// world/interior/doorsToNowhere.js
pub mod doors;
// world/standingHorses.js (the yaw, the seed, the flat)
pub mod horses;
// world/staticBuildings.js
pub mod static_buildings;
// world/capitalCastles.js CASTLE_SEATS
pub mod castle_seats;
// world/pastBayPlaces.js
pub mod past_bay;
// world/gate/gateArena.js and world/ketch/ketchShip.js: the made places' records and the court's rules
pub mod made;
// world/merchantYards/merchantYardSites.js (all but YARD_FOOT, which dfo-scene holds)
pub mod yards;

// world/gate/gateClearance.js, world/gate/gateSpew.js
pub mod gate;
// world/ketch/ketchStates.js
pub mod ketch;
// world/arena/arenaUndercroft.js, world/arena/arenaFloor.js (location and rail)
pub mod arena;
// world/superDungeon/sdDungeon.js, sdSteps.js, sdHall.js (their rule parts)
pub mod sd;
// world/card/cardHand.js dragBet, cardTables.js leavesSeat, cardRegulars.js regularBark, world/gambitMotion.js
pub mod cards;
// world/witchesDecor.js (its rules)
pub mod witches;

// world/underwater/underwaterLoot.js, underwaterEnemies.js
pub mod underwater;
// world/passiveFish.js (its rules)
pub mod fish;
// world/interior/interiorShared.js, interiorRoomLoot.js
pub mod interior;
// world/dungeon/delveSites.js, curatedLab.js
pub mod delve;
// world/urban/townLook.js
pub mod town_look;
