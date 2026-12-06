# Carriages

A coaching stand waits outside every city gate: a caravan, its team of two and a driver. Talking to the driver opens
a map, and a ride goes to any town, village or tavern on it, for a fare by distance that pays the inns on the way. It is
the game's own; Daggerfall has no carriage service. The player meets it at a city gate, offline and online alike.
Online it is the way to fast travel over land.

## How it works

**The drivers.** Two of Daggerfall's Teachers of Dibella sprites (`src/systems/travel/carriageDriver.js`
`CARRIAGE_DRIVER_FLATS`): the standing "man in a blue coat" (TEXTURE.182 record 23, portrait 442) and the "elegantly
dressed lady" (182.27, portrait 446). The man waits at gate blocks `WALLAA08` and `WALLAA10`, a walled city's north and
south gates. The lady waits at `WALLAA09` and `WALLAA11`, its east and west gates (`carriageDriverFlatOf`). So every
walled city shows both.

**Their faction.** Carriage Drivers, id 1030, of the Merchants social group, is the game's own
(`CARRIAGE_DRIVERS_FACTION_ID`, `src/systems/travel/carriages.js` `CARRIAGE_DRIVERS_FACTION`). Its two flats are the
man and the lady, and it names no portrait, so each driver shows the portrait FLATS.CFG gives the sprite. A click on a
driver opens Daggerfall's merchant popup with Hire Carriage as its service (`installCarriages`). With enemies near, the
driver says the travel map's own refusal and nothing opens (`carriageService`). The first hire opens the Carriages
tutorial page.

**The stand** (`src/world/carriageStops.js` `stopRecords`, `STOP_LAYOUT`, `STOP_SPRITES`). In its gate's frame, on
the road's left as one walks out: the game's own Caravan (`STAND_CARAVAN`, the caravan of
`src/systems/wagon/wagonKinds.js`, model id 112492), 7.5 m along the wall and 6.8 m out, facing out of town. Its team
of two brown horses (TEXTURE.201 record 0) stands either side of its pole at its hitch, 7.7 m ahead (`TEAM.side`,
`src/world/wagonMeasures.js`). The driver stands outside the caravan's road side, beside its front. By the road stand
the arrow-board road sign (TEXTURE.212 record 6) and a lantern post (TEXTURE.210 record 29). Beyond the caravan are a
hay pile (212.1) and a water pump (212.8).

**The caravan model** (`src/world/carriageCaravanModel.js`). The Caravan's bake (`src/assets/wagons/caravan.json`) is
registered as a world model under the caravan's icon id: whole, its wheels on its origin, worn in any climate. Its
pictures (archive 38181) go on the texture door painted as the cart pool paints a player's caravan, so the two look
alike, and its windows are cut out. A bake that does not load is warned once, and the stand shows no caravan.

**The team faces the way it pulls.** A town horse's sprite stands as a 3D horse (`src/world/standingHorses.js`), which
faces the way its id hashes to. A team horse's record carries its own heading in its `Position`: `PLACED_HEADING_BASE`
plus the heading in YRotation's units (`src/world/rmbRecordSpace.js` `placedHeadingPosition`). `src/world/standFlats.js`
`standFlatRecord` reads it (`placedHeadingYaw`), and a stand moved to another gate turns it with the gate
(`turnPlacedHeading`). A classic record's Position is its offset in BLOCKS.BSA, far below the base, so it carries none.

**The exceptions.** At four of Beautiful Cities' gate-and-tavern composites, a tavern or stable stands on the left or in
the team's way, so the stand is the same on the right (`RIGHT_SIDE_GATE_FILES`: `WALLAA08.TVRNBS02`,
`WALLAA09.TVRNAS01`, `WALLAA10.TVRNAS00`, `WALLAA10.TVRNAS02`). At three whose tavern, stable or lantern stands close
behind it (`WALLAA08.TVRNBS01`, `WALLAA09.TVRNAS01`, `WALLAA09.TVRNBS01`), the stand is compact: no hay or pump
(`COMPACT_GATE_FILES`).

**Every gate.** A walled city's gates are Daggerfall's four gate blocks, `WALLAA08` to `WALLAA11`. The stop is a layer
on the world-data door (`installCarriageStops`, `src/formats/worldData/worldDataReplacement.js`
`registerWorldDataLayer`). It is laid onto every gate file the door serves, Beautiful Cities' own gates and the 52
composites built on them included. Marked `onClassic`, it is also laid onto Daggerfall's own gate block where no mod's
file is served, behind no door and no switch, as the game's own blocks are. A walled city past the Bay
(`src/world/townWalls.js` `gateFurniture`) and each provincial capital (`src/world/capitalCarriages.js`) stand the same
stop at their own gates, each piece moved to the nearest clear ground. The caravan is long, so the search also tries
four points along it (`clearanceProbesOf`). Where no clear ground outside fits the whole stand, it stands inside the
gate, as at Helstrom's north and south gates.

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
- A sprite the game places with a heading carries it in its record's `Position`, past any offset BLOCKS.BSA holds. In
  DFU a flat's `Position` is only that offset, and a flat has no heading.
- A layer is laid onto whichever file the door serves under a name, and onto Daggerfall's own block where none is.
  DFU serves one file a name, whole, and only through the door's switch.

## Code and tests

- `src/systems/travel/carriages.js` - the fare, the ride, the popup's toggles, the drivers' faction and service
- `src/systems/travel/carriageDriver.js` - who the drivers are, and which waits at which gate
- `src/world/carriageStops.js` - the stop's records and the gate layer
- `src/world/carriageCaravanModel.js` - the stand's caravan as a world model, and its pictures
- `src/world/wagonMeasures.js` - the wagons' measures, shared by the stand and the player's wagons
- `src/world/rmbRecordSpace.js` - a block record's place in metres and in a gate's frame, and a placed sprite's heading,
  shared with the walls and the capitals
- `src/world/standFlats.js` - a standing horse's heading, placed or hashed
- `src/formats/worldData/worldDataReplacement.js` - the layer laid onto Daggerfall's own block
- `src/world/townWalls.js`, `src/world/capitalCarriages.js` - the stop past the Bay and at the capitals
- `src/ui/travel/travelMapWindow.js`, `src/ui/travel/travelPopUp.js`, `src/ui/heldMap.js` - the driver's map and popup
- `src/systems/travel/journeyAct.js`, `src/scenes/journeyFares.js` - the fare online
- `test/world/carriagestops.test.js` - the stop, the layer and, with `ARENA2_PATH` set, a stop clear of every model
  and flat in all 60 gate files, the caravan by its own faces
- `test/world/carriagecaravanmodel.test.js` - the caravan model, its install and its pictures
- `test/world/rmbrecordspace.test.js` - the record law, a gate's frame and a placed heading
- `test/world/standflats.test.js` - a team horse's placed heading
- `test/world/baywalls.test.js` - the stop at a walled city's gates past the Bay
- `test/systems/travel/carriages.test.js` - the fare, the ride and the toggles
- `test/systems/carriage_classicmap.test.js`, `test/systems/travel/carriage_heldmap.test.js` - the driver's map on each
  skin
- `test/world/capitalcarriages.test.js` - the stops at the capitals' gates
- `test/systems/travel/journeyact.test.js` - the fare as a realm act
