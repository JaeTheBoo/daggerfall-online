# Carriages

A coaching stand waits outside every city gate: a carriage, two horses and a driver. Talking to the driver opens his
map, and a ride goes to any town, village or tavern on it, for a fare by distance that pays the inns on the way. It is
the game's own; Daggerfall has no carriage service. The player meets it at a city gate, offline and online alike.
Online it is the way to fast travel over land.

## How it works

**The driver.** Daggerfall's standing "man in a blue coat" (TEXTURE.182 record 23, portrait 442), in a faction of the
game's own: Carriage Drivers, id 1030, of the Merchants social group (`src/systems/travel/carriageDriver.js`
`CARRIAGE_DRIVERS_FACTION_ID`, `src/systems/travel/carriages.js` `CARRIAGE_DRIVERS_FACTION`). A click on him opens
Daggerfall's merchant popup with Hire Carriage as its service (`installCarriages`). With enemies near, the driver says
the travel map's own refusal and nothing opens (`carriageService`). The first hire opens the Carriages tutorial page.

**The stand** (`src/world/carriageStops.js` `stopRecords`, `STOP_LAYOUT`, `STOP_SPRITES`). In its gate's frame, on
the road's left as one walks out: Daggerfall's wagon (model 41214) 7.5 m along the wall and 9 m out, facing out of
town, its brown horse (TEXTURE.201 record 0) at the wagon's own hitch 3.1 m ahead (`src/systems/horse/horseCartLaw.js`
`HITCHED_HORSE_LOCAL_Z`), and the driver beside it on the road's side. By the road stand the arrow-board road sign
(TEXTURE.212 record 6) and a lantern post (TEXTURE.210 record 29); beyond the wagon a grey horse (201.1) at a hay pile
(212.1), and a water pump (212.8). Every piece is Daggerfall's own art.

**Two exceptions.** At Beautiful Cities' two gate-and-tavern composites whose tavern or stable stands on the left
(`WALLAA09.TVRNAS01`, `WALLAA10.TVRNAS00`), the stand is the same on the right (`RIGHT_SIDE_GATE_FILES`). At three
whose tavern, stable or lantern stands close behind it (`WALLAA08.TVRNBS01`, `WALLAA09.TVRNAS01`, `WALLAA09.TVRNBS01`),
the stand is compact: no hay, grey horse or pump (`COMPACT_GATE_FILES`).

**Every gate.** A walled city's gates are Daggerfall's four gate blocks, `WALLAA08` to `WALLAA11`. The stop is a layer
on the world-data door (`installCarriageStops`, `src/formats/worldData/worldDataReplacement.js`
`registerWorldDataLayer`). It is laid onto every gate file the door serves, Beautiful Cities' own gates and the 52
composites built on them included. Marked `onClassic`, it is also laid onto Daggerfall's own gate block where no mod's
file is served, behind no door and no switch, as the game's own blocks are. A walled city past the Bay
(`src/world/townWalls.js` `gateFurniture`) and each provincial capital (`src/world/capitalCarriages.js`) stand the same
stop at their own gates, moved to the nearest clear ground.

**The ride.** The driver's map is the travel map, on either skin (`src/ui/travel/travelMapWindow.js`,
`src/ui/heldMap.js`), every place shown, the Bay's and past it. A pick of a city, hamlet, village or tavern opens the
driver's popup (`carriageGoesTo`, `CARRIAGE_DESTINATION_TYPES`). Any other place gets his words, "The carriage only
goes to towns, villages and taverns.", over the classic map or on the held map's card. The popup
(`src/ui/travel/travelPopUp.js`)
bills the ride with `carriageTrip`: Daggerfall's travel time by road as on horseback, shortened by the Temple of
Akatosh's blessing, and the fare. Only the speed toggle changes. A press on the transport pair says "The carriage goes
by road. It does not sail." A press on the sleep pair says "Your fare pays for the inns on the way."

**The fare** (`carriageFare`): 10 gold to board (`CARRIAGE_BOARDING_FARE`) and half a gold for each map pixel of the
straight line from the driver to the place (`CARRIAGE_FARE_PER_PIXEL`), rounded. A ride of 100 map pixels costs 60
gold. The fare covers the inns, so none is billed apart. It is the same offline and online, never scaled or halved.

**Online.** The page pays no fare itself. The realm's `journey` act bills the same ride by its carriage way
(`src/systems/travel/journeyAct.js` `journeyTrip`, `src/scenes/journeyFares.js` `journeyWayOf`), judged from the seat
the relay told the home, and the held clock moves by its minutes (`06-Systems/Travel-Options.md`, a journey's fare
online). The driver's list of places is the page's, not judged: the game server keeps no registry of the places past
the Bay. Every player sees the same stands.

**Where carriages show.** A town with a carriage at its gate is a carriage town (`src/scenes/mapPlacesHost.js`
`carriageTown`): the Overworld and the held map draw a wheel beside it (`src/ui/carriageWheel.js`).

## Rules

- **A driver waits at every city gate** (the owner): every gate block of every walled city, in every layout, and at
  the gates of the walled cities and capitals past the Bay.
- **The fare is by distance** (the owner), and it pays the inns.
- **A ride goes to towns alone** (the owner): a city, a hamlet, a village or a tavern, in any region, on the Bay's map
  or past it; never a home, a temple or a dungeon.
- **Offline and online alike** (the owner), at the same fare.
- **Instant travel online is an option with a cost: the carriage** (the owner). The travel map's own trips online are
  walked (`06-Systems/Travel-Options.md`).
- **How travel works in the Bay is how it works everywhere** (the owner).
- A hired carriage is the hirer's: a party is not asked to ride along.

## Daggerfall Unity

Daggerfall's: the travel map and its popup (`DaggerfallTravelMapWindow`, `DaggerfallTravelPopUp`), the travel time
(`TravelTimeCalculator.CalculateTravelTime`, horse speed), the Temple of Akatosh's blessing (`GuildManager.FastTravel`),
the merchant popup's custom service (`Services.RegisterMerchantService`), a custom faction
(`FactionFile.RegisterCustomFaction`) and the world-data door (`WorldDataReplacement`). Departures:

- DFU has no carriages, drivers or stops; they are the game's own.
- The fare is the game's own, by distance. DFU's `CalculateTripCost` is not asked.
- The popup's transport and sleep toggles are fixed for a ride.
- A layer is laid onto whichever file the door serves under a name, and onto Daggerfall's own block where none is.
  DFU serves one file a name, whole, and only through the door's switch.

## Code and tests

- `src/systems/travel/carriages.js` - the fare, the ride, the popup's toggles, the drivers' faction and service
- `src/systems/travel/carriageDriver.js` - who the driver is
- `src/world/carriageStops.js` - the stop's records and the gate layer
- `src/world/rmbRecordSpace.js` - a block record's place in metres and in a gate's frame, shared with the walls and the
  capitals
- `src/formats/worldData/worldDataReplacement.js` - the layer laid onto Daggerfall's own block
- `src/world/townWalls.js`, `src/world/capitalCarriages.js` - the stop past the Bay and at the capitals
- `src/ui/travel/travelMapWindow.js`, `src/ui/travel/travelPopUp.js`, `src/ui/heldMap.js` - the driver's map and popup
- `src/systems/travel/journeyAct.js`, `src/scenes/journeyFares.js` - the fare online
- `test/world/carriagestops.test.js` - the stop, the layer and, with `ARENA2_PATH` set, a stop clear of every model
  and flat in all 60 gate files
- `test/systems/travel/carriages.test.js` - the fare, the ride and the toggles
- `test/systems/carriage_classicmap.test.js`, `test/systems/travel/carriage_heldmap.test.js` - the driver's map on each
  skin
- `test/world/capitalcarriages.test.js` - the stops at the capitals' gates
- `test/systems/travel/journeyact.test.js` - the fare as a realm act
