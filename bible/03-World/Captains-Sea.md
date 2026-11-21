# The Captain's Sea

Reasons to sail: a crew that grows with its ship, a captain's log and standing with each crown, rewards for a boarding
beaten off, letters of marque, richer deep waters, the spyglass, the harbourmaster's board, a trade exchange (crew
included) and treasure charts. The player meets it at every port's harbour office and at sea. The Eltheric Ocean is its
own page (`Eltheric-Ocean.md`).

## How it works

- **A hand's service** (`src/systems/naval/shipCrew.js`). Every hand's fights and boardings (boardings count twice) rank
  him Green, Seasoned, Veteran or Old Salt (`VETERANCY`). Each of six posts (Gunner, Carpenter, Lookout, Cook, Bosun,
  First Mate) does one thing more by the rank of its best holder aboard (`POST_WORTH`, `crewWorth`).
- **The log and standing** (`src/systems/naval/captainLedger.js`, shown on `src/ui/captainPage.js`). Leagues sailed,
  the deepest water, ships sunk, taken and beaten off, prizes, plunder, contracts; a standing with each crown ranked
  Unsworn to Admiral (`CROWN_RANKS`), each rank bringing favours in that crown's harbours (`RANK_PERKS`): the
  shipwright's prices, the board's pay and offers, the letter of marque, the Admiralty's ship and seasoned hands.
- **Paid dead ends** (`src/systems/naval/navalLaw.js` `PIRATE_REWARD`). A pirate boarding beaten off is rewarded and
  logged.
- **Letter of marque** (`marque`, `setMarque`, `tearMarque`). A crown's letter makes a rival crown's lawful ships its
  prizes for its term: no grievance or witnesses of the signer's, standing with the signer for each. The rival still
  names it Piracy. Striking the signer's own ship tears it up.
- **Deep waters** (`src/systems/naval/navalDirector.js` `watersOf`). From `DEEP_PX` (12) map pixels off every port,
  pirates are more likely, bolder and higher level, and holds and casks richer.
- **The spyglass** (`src/systems/naval/shipKnowledge.js`, `src/ui/spyglassView.js`). No name over an unknown hull. Her
  colours and name are learned by the eye, a Lookout, the glass or her guns; the rest through the glass up close. A
  pirate may fly false colours.
- **The harbourmaster's board** (`src/systems/naval/harbourBoard.js`, `src/scenes/harbourOffice.js`). Contracts posted
  daily off the port's key and the world's day, the same for every client: a bounty on a named pirate, a hunt, a
  delivery to another port, a salvage of a sunk merchantman's casks, and the Admiralty's survey through the glass. The
  office also sells the letter of marque and the Admiralty's carrack, by the home's act where the server holds the fleet
  (`admiraltyCarrack`).
- **The exchange** (`src/systems/naval/tradeGoods.js`). Eleven goods: eight of the Bay (wine, grain, wool, iron, spices,
  silk, silver, ivory) and the Eltheric Ocean's three (ether-amber, starglass, voidsilk). Each crown's ports make some
  and want others, each port twists by one good, prices drift daily the same for every client, with a spread and a
  day's stock. Goods go into the hold. Sailors are also priced as a good (`src/systems/naval/crewTrade.js`): signed onto
  the ship at the quay and off her by the head.
- **Treasure charts** (`src/systems/naval/treasureCharts.js`). Now and then a chart among a pirate's papers, read and
  marked, its cache floated and raised.

**The exchange where the server holds the fleet** (`ownMode` `fleet:server`). At a port of the Bay or past it, a good
bought goes into the server's record and is paid by the home's change. A sale sells the record's part by the act, at a
price the judge holds between the port's least and most for the day, its crown the nearest capital's. The rest of the
sale (plunder, a prize's hold, an isle's goods) and the crew signed off are paid as the sea's gain. An Eltheric isle's
dealings stay the page's.

**Treasure charts where a home holds the character** (`src/systems/naval/seaActs.js`, `src/scenes/seaHeld.js`). A chart
is read by the home's act: the home takes the chart's piece off the character's lists and keeps its seed in the
record's `yardCharts`. A cache is raised by its act, once, and only off a seed the record holds unraised. The home pays
the chart's gold and rolls the two strongbox lots on its own seed, and the lots go into the pack: the record keeps a
boat's goods, not pieces. The page marks and pays nothing of its own; the pack's line says the chart is studied, and
the home's answer marks it. Under `claims on` a cache the page claims is refused (`server/src/homeCaches.js`); under
`claims log` it is paid and counted. A chart marked before these acts has no seed in the record, and nothing the
server holds proves it, so its cache is refused.

**Deliveries where the server holds the fleet** (`src/scenes/naval/heldDeliveries.js`). A cargo is taken by the home's
act at the port whose board posted it, into the record's `yardJobs`. The judge checks that the board posts a delivery
in that place on a day about today, that the port it names lies as far as a cargo goes, and that the pay is the
board's at some rank. A berth at its port in the boat that took it hands it over by its act: paid once where the seat
stands by that port, kept where it does not, and paid by the home the moment the character sits down there
(`server/src/homeSeaJobs.js`).

The judge keeps a delivery's term: the board's days for the way, from the last day the offer could be taken on. One
first handed over past it is refused; one kept within it is paid at the port. A wreck, a term run out or a contract
given up drops it.

A captain holds three contracts of any kind at once, the old game's limit (`src/systems/naval/seaContracts.js`).
Deliveries and the board's other contracts are counted together, each while its term can run, and the fourth is
refused whichever kind it is. Which pixel is a port is the page's word: the judge holds the Bay's ports, but not the
world's ports past it.

**The board's other contracts where the server holds the fleet** (`src/systems/naval/seaTasks.js`,
`src/scenes/naval/heldTasks.js`). A bounty, a hunt, a salvage or a survey is taken by its act at the port that posted
it, into the record's `seaFights` `c`. The judge checks the board's kind in that place on a day about today, the need
in its kind's range, the site within the board's ring and the pay at some rank; a bounty's quarry is a class the board
posts at the level.

The fights the server counts move a bounty and a hunt: a pirate met after the take and sunk or
taken by that count is one contract's deed, the bounty she is the quarry of (her class, near its site), else the hunt
due soonest whose crown's waters she was met in. A survey counts a ship the record met by her act in that crown's
waters, studied where the seat sails near her, each ship once; the glass's sighting meets her first. Her seed is the
page's word, held to a class those waters send. A salvage's cask is hauled by its act at the wreck. Within its term the home pays the
board's purse once, and the page ends the contract when the record says so. The page's own word of a deed moves none.

A paid row stays in `yardJobs` while its board can still be taken from, so no offer is paid twice. Once its board's
day is past, the next take lets it go. A record that holds 32 rows takes no more until then.

**Sea fights where the server holds the fleet** (`src/systems/naval/seaFight.js`, `src/scenes/naval/seaFightHeld.js`).
The first ball of mine that strikes a ship of the sea meets her by the home's act: a class the sea sends at the
server's level in the seat's waters, met by a pixel of the seat's cell, her hull, canvas and men her class's whole in
the record's `seaFights`. Each volley's balls are one act. The judge takes them from a ship of the record (`yardShips`)
from a battery she carries, no more balls than her guns there, and the battery's first ball no sooner than its reload
at the men the record holds aboard, at the quickest a drilled crew makes it. It rolls each ball's harm and fire on the
home's seed, with her refit and the page's stars held to the most a sky and the Captain's Due allow.

The waters are the map's, never the act's (`src/systems/naval/seaWaters.js`, `game-server/src/seaWatersSetup.js`). In
the Bay a pixel is sea where it or a pixel beside it is water on the game's map, and the deep where every port of the
Bay lies `DEEP_PX` or more away. Past the Bay the judge reads the land's picture: the deep lies `DEEP_PX` or more off
any coast. A pirate's class is held to the level, `DEEP_LEVEL` more only in the deep; a lawful ship to the level a
lane or a quay sends; a bounty's quarry to the captain who holds it. Her hold is her waters' tier. On land no ship is
met.

The page lays the judge's count on her through the host's own strike, so her state, the crew's cries and the law go
as before. A fire's harm is laid when it is set; her flames burn on for the eye. Another ship's blow lays nothing on a
ship the judge counts. Struck by that count she is taken once by the home's act, and her hold is rolled on the home's
seed into the pack, a lawful ship's goods marked as her owner's. Sunk by it, each of her casks is hauled once the same
way. A ship of the sea fought from a ship the record does not hold counts nothing, and says so. A ship the character
had before the server held the fleet is in the record, carried in once (`src/systems/fleetCarried.js`).

A ship taken by that count and claimed joins the record's ships by the home's act, once, on her prize deed's value
with no men aboard, so the yard buys her by the record. A legend is met only in her haunt in her band. Ended by the
count, sunk or taken, she pays her purse and rolls her piece of the Tidemail on the home's seed into the pack, once
until the aether raises her (`LEGEND_RISE_DAYS` on the judge's day). The page's own purse pays nothing of hers. A
prize's coin the page claims is still refused under the stock's law `prizes`: what a fight proved is paid by these
acts, not by a claim. Piracy at sea is not yet the law book's: the book keeps crimes in a town or a building.

## Rules

- Make the naval experience rewarding and deep without overcomplicating it; replace observable ship names with a
  spyglass that shows allegiance, cargo and more; add an open sea map to reach the Eltheric Ocean (the owner).
- Where the game has a law it is used: a hold is still DFU's loot roll (only its rarity tier moves), Piracy is still
  `Crimes.Piracy` through LowerRepForCrime, gold is gold pieces.
- A port past the Bay keeps the nearest Bay crown's office (`src/systems/naval/navalShips.js` `crownOf` over the three
  capitals): board, contracts in that crown's standing, letter of marque, carrack, favours, and that crown's trade with
  its own twist (the owner: every gap past the Bay addressed). The Eltheric freeports stay crownless with their own
  harbourmaster.
- Only the world host stands the sea. The glass comes down at a door; the Captain page is the pause menu's anywhere.

## Daggerfall Unity

Daggerfall has no sea fight. Veterancy, crown standing, letters of marque and the spyglass are the port's own departure
(CAPTAIN'S SEA).

## Code and tests

- `src/systems/naval/shipCrew.js`, `captainLedger.js`, `navalDirector.js`, `shipKnowledge.js`, `harbourBoard.js`,
  `tradeGoods.js`, `crewTrade.js`, `treasureCharts.js` - the laws
- `src/scenes/harbourOffice.js` - the board, exchange and crew deals; `src/ui/captainPage.js` - the Captain page
- `test/systems/naval/captcrew.test.js`, `captlog.test.js`, `captwaters.test.js`, `spyglass.test.js`,
  `captboard.test.js`, `capttrade.test.js`, `crewtrade.test.js`, `auditcaptsea.test.js`
- `test/world/worldWide/bayleftsea_harbour.test.js` - a harbourmaster at every port past the Bay
