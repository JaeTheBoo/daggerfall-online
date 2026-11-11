# Shipyards, Crew Halls and Lighthouses

Every port town on the open sea has a shipyard with a shipmaster who sells and buys every hull, repairs and refits
ships, a crew hall with a daily roster of named sailors to sign on, and a beacon tower with a keeper that the player can
climb. They are found on the town map, on the Overworld and by asking townsfolk. The piers are dressed with timbers and
fittings.

## How it works

- **Which towns** (`src/systems/portPlaces.js` `isPortTown`). A city, town or village that is a port by its data
  (Travel Options' harbours, `src/systems/travel/travelPorts.js` `hasPort`, or Daggerfall's port byte) and that the
  open sea bears on: a pixel of sea reaching the map's border within two pixels (`src/world/portSites.js`
  `portTownOnSea`, `openSeaOf`). Past the Veil the Eltheric Ocean's water counts as open sea.
- **Where** (`src/world/portSites.js`). On the town's own open ground at its seaward edge, placed on the ground the
  Stables and Wagon Yard leave (`Merchant-Yards.md`), before the Joinery. Like the yards, a port's places take no
  building record, deed or quest place.
- **At the water** (`src/world/portShore.js` `shorePortSites`, run at the pixel's build by
  `src/scenes/portShoreStand.js`). A place with no water within 10 m behind it is looked for again within 180 m of the
  town's blocks: the shipyard on the shore with its back to the sea and the water within 6 m of its slipway's head, the
  lighthouse on the coast's most open point, 30 m at least from the yard. Neither stands on a road, a camp, a grown
  town, a town wall or the town's held ground (its buildings, fields, yards and roads). A town with a pinned row never
  moves.
- **Never on dry ground.** A shipyard or a lighthouse neither at the water nor taken by the shore does not stand there.
  A shipyard its shore cannot take is looked for in a harbour hamlet, with its lighthouse where that is dry too. A dry
  lighthouse beside a yard that stands stands nowhere. Where no hamlet takes the yard, the port stands no yard and no
  dry light, as at Sentinel, Wayrest and Daggerfall, whose coasts lie farther off.
- **A harbour hamlet** (`src/world/portHamlet.js`, `src/scenes/portHamletStand.js`). A town whose blocks stand within
  180 m of an edge of its pixel lost that ground to the edge (an 8 x 8 city fills its pixel). Its dry places are looked
  for on each neighbour sharing such an edge, within 420 m of its blocks: the harbour's own reach, where its berths may
  lie (`HARBOUR_REACH`). Each neighbour lays them on its own ground in the town's frame by the same laws: platforms,
  stairs, lanes, lamps, plaza, quarter and keep, clear of its own town and port. Its quarter is the port's: a light at
  the town's own shore takes none.
- **Which hamlet stands.** Once every neighbour has filed its plan, the one whose yard stands nearest the town's blocks
  stands. Only its pixel draws it, so every client stands the same hamlet whichever pixel builds first; a pixel built
  before what it should have read is built again.
- **The hamlet's road.** It leaves the town from its gate nearest that edge (a town with no wall: its street nearest the
  edge), crosses the seam square out from there, and runs on the town's side to its road or street. On the hamlet's
  side it runs from the plaza's rim to the seam. Its places join the town's: its directory, its Overworld marks and the
  harbour's keep, which holds a town's own shore and its hamlet apart.
- **The platform** (`src/world/portPlatform.js`). A moved place stands on a stone floor at the highest ground under it,
  never more than 3.6 m over the lowest, walled in sea stone down into the land on its low sides, with a coping where a
  wall stands high. The shipyard's ways run on from its back down into the sea on sleepers and piles. A lane runs from
  each gate, round the town's buildings and fields, on to a road or a street (a patch of 8 tiles or more of the town's
  paving or dirt), else to the edge of its blocks, stamped into the ground's lines; the place's footprint keeps its trees off, and the
  harbour keeps its ships and quays off it and off the yard's ways, as far out as a slipway runs
  (`src/systems/naval/harbourKeep.js` `registerPortKeep`).
- **The platform's stair and sea face.** Where the floor stands 0.2 m or more over the ground before the gate, a stone
  stair of 0.2 m steps runs down to it (`PORT_GATES`, `stairRun`). Where the sea face stands a metre or more high, an
  iron ladder runs down it and mooring rings hang along it, clear of the ladder and the ways.
- **A harbour quarter** (`src/world/harbourQuarter.js` `planHarbour`, laid by `src/scenes/portShoreStand.js`). A port
  whose shipyard stands 30 m or more from its town's blocks (else its lighthouse) is its own little harbour, built round
  a round cobbled plaza of 7 m radius (5.5 m or 4 m where no wider one fits) on free, dry ground before the yard's
  gate. Lanes run out from its rim, up to 32 m, but not toward the town, whose way is the town's lane.
- **The quarter's buildings.** A fish market, a tavern, a warehouse, a chandlery, two net sheds, a smokehouse and five
  fishermen's cottages (a lone light: a net shed, a smokehouse and two cottages) each face the plaza or a lane. Each
  stands on free shore ground on its own platform, apart from the others and off the plaza, the lanes and the strip
  before the yard's gate, where its stair runs. None stands more than 2.4 m over the land, and the way from the plaza
  to the town is kept clear.
- **Everything meets at the plaza.** A cobbled path runs from each door to the plaza or a lane, short, through no house
  and over no water. The yard's gate has its path to the plaza, and so does the lighthouse where it stands within 60 m.
  The lane to the town leaves from the plaza's rim; a lighthouse linked to the plaza takes no lane of its own.
- **The quarter's plaza and folk** (`src/world/harbourModels.js`, `src/scenes/portHost.js`). The well stands at the
  plaza's heart. Lamps ring its rim, never in the mouth of the town's lane, and line its way to the town, lit in the lanterns' hours with the tavern's and the
  chandler's lanterns. Boats are drawn up on the beach, their bows to the water, off every path. A fishmonger keeps the
  market, a fisher a net shed and a porter the warehouse. The houses are not entered: their doors stay shut. Their roofs
  and cobbles take the winter as the port's do.
- **The shipmaster's window** (`src/ui/shipyardWindow.js`, host half `src/scenes/shipyardHost.js`). Rows: **Ships for
  sale**, **Your fleet**, **Shipwright**, **Refits**. Ships for sale (`src/systems/shipyards.js` `SHIPYARD_HULLS`): the
  Rowboat (sold as parts into the pack), the Large Boat, the Small Ship, the Carrack and the Large Galley (sold as deeds
  entered in the Fleet's book at this port), at Come Sail Away's prices (`HULL_PRICES`). A purchase asks a second press.
  With Come Sail Away off nothing is sold.
- **The price** is a yard's counter (`YARD_QUALITY`, `YARD_PRICE_INDEX`), haggled by the counter's one law. Online a
  sale is capped at half the least ask, so buying and selling back never pays.
- **Your fleet.** Every ship of the player's, where she lies, her worth (`shipWorth`: what she was bought for, never
  more than a new hull, by her state) and the offer. Bring her here, lay her up, rename, sell. The shipmaster buys only a
  ship that is here, empty of cargo and cabin goods, not at her helm, fighting or crewed by another player, and never
  one that came into the realm through customs (`src/systems/realmCustoms.js`).
- **The crew hall** (`src/systems/crewHall.js` `recruitsOf`). `RECRUITS_A_DAY` (6) sailors a day, seeded on the town's
  map id and the day so every client meets the same roster: a name, a class of the crews', a grade (Green, Able,
  Seasoned, Veteran) and a trade (the post he signs on for). The fee is his grade's times his trade's premium, never
  under a shipwright's hand. The player picks who joins which ship at which post (`enlistPlan`).
- **The beacon tower** (`src/world/lighthouseModel.js`). A medieval tower of grey ashlar with string courses, slit
  windows in leaded panes, a corbel table carrying a battlemented parapet, and an open eight-arched lantern under a slate
  cone with a fire on its head. The keeper lets the player climb to the gallery. Its foot is battered in sea stone with
  two buttresses on the sea side; each window has jambs, a sill and a lintel; the door has stone jambs under a
  relieving arch, an iron-strapped leaf and a ring; spouts throw the rain clear under the gallery.
- **The keeper's yard.** A woodshed with split logs, a raised bed of greens, an upturned boat on trestles with lobster
  pots, a net drying on its rack, gate piers with ball finials and open leaves. The cottage has shutters, sills,
  lintels, a framed door over a stone step, chimney pots, ridge capping and bargeboards. A davit on the gallery's
  parapet hauls the beacon's fuel up on a rope from a basket at the tower's foot; the fuel is stacked under a weighted
  cloth by the east wall; a signal mast flies two flags from its yard (`portArt.js` `BUNTING_FLAGS`); a washing line
  stands by the garden; a chopping block with its axe stands by the woodshed (`KEEPER_WORK`).
- **The yard at work** (`src/world/shipyardModel.js`). Ribbands and deck beams on the hull's frames; a shipwrights'
  bench with a vise, a plane, a mallet, an auger and chisels, and a rack of hung tools on the fence; a grindstone in
  its frame over a trough; horses with a frame timber and an adze in it; spare spars between the office and the hall;
  the caulker's box and oakum; a hawser's coil and a pitch bucket by the capstan; a flag over the office.
- **The hull, the office and the crew hall** (`src/world/shipyardModel.js`). The hull carries a tarred wale, two transom beams and a fresh strake held in clamps, with boards stacked on the scaffold. The
  office stands on a stone footing with corner posts, wall plates, battens on its boards, framed and shuttered windows,
  a framed door over a step, rafter tails, bargeboards, a ridge board and a stone chimney. The crew hall shows its
  rafters and knee braces, a lantern on a chain, rope coils on its far wall and crates in a corner.
- **Winter** (`src/world/portWinter.js`, `src/scenes/portHost.js` `portTable`). Each place wears its pixel's season:
  in winter, outside a desert, its shingle and slate roofs are snow over all and its cobbles, sawdust and bed of
  greens snow in patches (`PORT_WINTER_ARCHIVE`, painted from the summer pictures by `src/world/winterArt.js`).
- **The lamp** (`src/scenes/portHost.js`). In the town's lantern hours (17:00 to 08:00) the beacon's fire is a scene
  light, and two beams sweep a circle every `BEAM_PERIOD_S` (14 s), seen from 2.6 km at sea. Each lighthouse's phase is
  off its key and the wall clock, the same on every client. By day, nothing.
- **The piers** (`src/systems/naval/quays.js` `pierDress`, `src/world/quayModel.js`). Timbers under the decks and small
  fittings drawn but not collided, kept out of the gangway's lane.
- **Found.** Each place is a row of the town's talk directory, drawn and lettered on the town map and marked on the
  Overworld, as the yards are. The town map draws only the town's blocks, so a place moved to a shore outside them is
  marked on the Overworld and named in the directory but not drawn on the town map.

## Rules

- Ports get the same treatment as wagons and horses: a detailed shipmaster and crew recruitment, ship upgrading and
  buying, an overhaul of piers and a new lighthouse, all on the map and Overworld and askable of NPCs (Mac).
- Mac's choices: at the town's seaward edge; ship sales at the shipyard only (no shop shelf sells Come Sail Away's deeds or
  parts); pick named recruits; a climbable lighthouse with a keeper.
- The lighthouse fits Daggerfall's lore, not the age of steam (Mac): bare stone with a fire on its head.
- A port by its data alone is no coast: a town must bear on the open sea. A seat's members' harbour stands no shipyard,
  so every client stands the same one.
- Tamriel: every port town on the open sea, on the Bay, past it and in the Eltheric Ocean.
- A shipyard or a lighthouse never stands on dry ground (the owner). A port whose own shore and whose hamlet's take no
  yard stands neither, and keeps the rest of the town.

## Daggerfall Unity

Daggerfall has no ships for sale and no lighthouses; Come Sail Away sells a hull off a shop's shelf. The places, their
move to the shore, their platforms, a harbour quarter and a harbour hamlet are the port's own departure (SHIPYARDS,
SHIPYARDS-FOUND, THE PIER'S DRESS).
Their winter follows Daggerfall's own swap to a climate's winter set (`ClimateSwaps.ApplyClimate`).

## Code and tests

- `src/systems/portPlaces.js`, `src/world/portSites.js` - which towns and where
- `src/world/portShore.js`, `src/world/portPlatform.js`, `src/scenes/portShoreStand.js` - at the water, the platforms
  and the lanes; `src/world/harbourQuarter.js`, `src/world/harbourModels.js` - the harbour quarter;
  `src/world/portHamlet.js`, `src/scenes/portHamletStand.js` - the harbour hamlet
- `src/systems/shipyards.js`, `src/ui/shipyardWindow.js`, `src/scenes/shipyardHost.js` - the shipmaster
- `src/systems/crewHall.js` - the roster and signing on
- `src/scenes/portHost.js` - the places' pool, lamp and beams
- `src/world/shipyardModel.js`, `src/world/lighthouseModel.js`, `src/world/portArt.js`, `src/world/portRecords.js`,
  `src/world/quayModel.js` - models and art; `src/world/portWinter.js` - the winter pictures
- `test/systems/shipyards1.test.js`, `test/systems/shipyards1_host.test.js`, `test/systems/shipyards1_found.test.js`,
  `test/systems/shipyards1_audit.test.js`, `test/systems/shipyards1_audit_port.test.js` - sales, fleet, hall, found and
  audit
- `test/world/shipyards1_place.test.js` - placement
- `test/world/beacontower.test.js` - the beacon tower
- `test/world/portshore.test.js` - at the water, the platforms, the lanes, the keep and the winter
- `test/world/harbourquarter.test.js`, `test/world/harbourmodels.test.js` - the harbour quarter's plan and models
- `test/world/porthamlet.test.js` - never on dry ground, and the harbour hamlet
