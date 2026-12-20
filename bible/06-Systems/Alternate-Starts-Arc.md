# Starts

Every new character begins in Privateer's Hold, as in Daggerfall Unity. They wake in the Hold after a shipwreck, and the
Emperor's sealed commission lies somewhere inside. The main quest begins only when the player opens that letter and
reaches the city of Daggerfall, so the story starts on the player's watch.

## How it works

### The registry and the contract

`src/systems/starts/starts.js` holds `BAY_START_QUEST` (`_STARTIB`), `HAND_START_QUEST` (`_STARTHD`),
`RETIRED_START_QUESTS`, `START_QUESTS` and `MAIN_QUEST_OPENER` (`_BRISIEN`). Each start is a quest in DFU's text form
under `src/systems/starts/quests/`, run by DFU's machine. Every start keeps one contract:

1. It ends with the commission, a quest letter whose use is watched however it reached the pack.
2. Opening it is the player's act, at any time. Nothing of the main quest runs before it; a start runs no clock.
3. Opened, it orders the player to the city of Daggerfall. There it starts `_BRISIEN` and ends, and `_BRISIEN` runs
   as DFU wrote it.

The commission belongs to the main quest: it is filed on the main rail, never shared with a party, and protected from
being set aside or restarted.

### The two starts

**The Hold's start** (`_STARTIB`) wakes the player in Privateer's Hold after a shipwreck. The commission lies at the
Hold's quest item marker. The compass and the Quests page point back to it if the player walks out without it. Its
letter is to be opened in the Iliac Bay and carries no writ.

**The commission in hand** (`_STARTHD`) is for a character born outside the Hold: a family heir at the family seat,
the fixed city's bench, or a dev boot. The letter is in the pack from the first moment. Opened, it is also a writ of
passage: a friendly master at any harbour sails the player to Daggerfall free (`src/scenes/naval/passageHost.js`;
`bible/03-World/Passage.md`). Long voyages from a port past the Bay follow planned sea lanes
(`src/systems/travel/travelRoute.js` `planSeaLanes`).

### The start host

`src/scenes/startsHost.js` begins the story once a character. Where the boot stood the Hold (`?classic`) it starts the
Hold's quest; anywhere else it hands over the commission. It also answers the writ, and it checks each restored save.

### Saves

A save made before the story began is handed the commission and the curse on load. A save that holds a start quest,
`_BRISIEN`, the curse, the backbone, the backbone's record or a court step has begun, and goes on as it was.

A save may hold one of the seven province starts the game no longer offers (`RETIRED_START_QUESTS`). The save holds the
whole quest, so it restores, and then its load takes it away quietly, with no journal entry. Its letter leaves the
pack. The commission in hand takes its place, its seal broken if the old one was, so the writ to Daggerfall still holds
(`src/systems/starts/retiredStarts.js`).

The backbone starts when the opener does, not before: while a start quest stands, the curse beside it is no sign that
the opener began (`src/systems/quest/mainSpine.js` `spineOwed`).

### A quest's place past the Bay

A quest site keeps its world pixel (`src/systems/quest/place.js` `siteWorldPixel`), so the held map, the compass, the
tracker and the journal's find-place box can show any quest place past the Bay, where MAPS.BSA has no row.

### Online

The start is each character's own, begun at birth and refused to and from a party. Online the Hold is an instance,
the character's own (`bible/11-Multiplayer/Instances.md`), and the commission stands in it. At an older relay it stands
in the Hold's public room, and a player who left without it returns through their own instance.

## Rules

- Every new character begins in Privateer's Hold, as in DFU (the owner).
- Keep Privateer's Hold and give it a new quest (the owner).
- The main quest begins with a letter the player opens (the owner).
- A family heir is born at the family seat with the commission in hand (the owner).
- The Hold's letter is "to be opened in the Iliac Bay and nowhere else" and carries no writ.
- No fast travel past the Bay; portal stones, the overworld and passage by sea (the owner).
- The hosts do not grow: the start is a quest, mounted and clicked as every quest's items are.

## Daggerfall Unity

DFU's `StartGameBehaviour` starts `_TUTOR__` and `_BRISIEN` on a new character in Privateer's Hold, and `_BRISIEN`
starts the main quest's clock at once: a player who explores for two months is reported a traitor. The place is DFU's;
the departure is the quest. The Hold runs a start quest in `_BRISIEN`'s place (`GAME_START_QUESTS` in
`src/scenes/quest/questBridge.js`) and runs `_BRISIEN` unchanged once the commission is opened in Daggerfall. Its
remote tavern is then drawn in Daggerfall's region, as DFU's start draws it.

## Code and tests

- `src/systems/starts/starts.js`, `src/systems/starts/quests/` - the registry and the two start quests
- `src/systems/starts/retiredStarts.js` - a retired province start, on load
- `src/scenes/startsHost.js` - the start, the writ, restored saves
- `src/systems/quest/place.js` - a site's world pixel past the Bay
- `test/systems/starts/start1_bay.test.js` - the contract for every start, and the Hold's start
- `test/systems/starts/start2_hand_writ.test.js` - the commission in hand, the start host, the writ and the sea lanes
- `test/systems/starts/start3_pastbay_marks.test.js` - quest places past the Bay on the map
- `test/systems/starts/auditstarts.test.js` - the edge cases: a quest place past the Bay, saves made before the story,
  retired starts
