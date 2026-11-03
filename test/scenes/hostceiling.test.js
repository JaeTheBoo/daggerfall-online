// HOST-SPLIT (2026-10-15, bible/01-Overview/Host-Split.md) - THE HOSTS DO NOT GROW.
//
// Each host keeps its whole state in ONE function's scope, and that scope grew
// faster than anyone could take it apart: world.js went from 8,897 lines to
// 36,374 in the month to 2026-10-14, nearly all of it bootWorld. Moving code out
// of a scope that grows ~850 lines a day is a race that cannot be won, so the
// hosts get ceilings: new behaviour goes into a module the host wires (fishHost.js,
// merchantYardsHost.js - a module that owns its state, constructed once), and the
// host's own function does not lengthen. Measured with tools/hostScope.mjs's own
// finder, so the ceiling and the map read the same function.
//
// AUDIT HOST-SPLIT 0 (2026-10-15), two laws of the ceiling's own:
// - IT COUNTS CODE. A line of comment is no weight - a third of bootWorld is the
//   bible's own explanation, and a ceiling on raw lines made deleting it the
//   cheapest way to make room.
// - IT GATES A CHANGE, NEVER A DEPLOY. Every open pull request is measured
//   against the base it last saw, so two that each fit can land together and
//   overflow; on the push that deploys them that is no reason to hold the
//   deploy (deploy.yml and relay-deploy.yml run the suite). The ceiling holds
//   on a pull request (GITHUB_EVENT_NAME pull_request*) and on a contributor's
//   own machine (no GITHUB_EVENT_NAME) - an overflow on main is the next pull
//   request's to fix, by moving code out or by a raise with its reason.
//
// LEGIBLE 1 (bible/01-Overview/Readability-Arc.md) added a third:
// - IT IS BLIND TO LAYOUT. The ceiling counts LOGICAL lines (tools/hostScope.mjs
//   logicalLines: statements, object and class entries, switch cases and the
//   implicit returns of expression arrows), not physical ones. Counting physical
//   lines made splitting a crowded line cost room and joining two lines free it,
//   so the cheapest way to fit a change was to cram it. Every ceiling and ROOM
//   were converted on 2026-10-19 with the room each host had then, so the
//   conversion gave no host room it did not already have.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseModule, findHostFunction, logicalLines } from '../../tools/hostScope.mjs';

const ROOT = join(fileURLToPath(new URL('..', import.meta.url)), '..');
const EVENT = process.env.GITHUB_EVENT_NAME;
const GATED = !EVENT || EVENT.startsWith('pull_request');
const SKIP = GATED ? false : `the ceiling gates a change, never a deploy (${EVENT})`;

/** The room a ceiling leaves above its host, in logical lines - a fix's worth, not a feature's (250 code lines before
 *  LEGIBLE 1, at the 1.6 logical lines per code line the hosts measured then). */
const ROOM = 400;
/** Where new code goes instead, by the host's shape. */
const MODULE = 'a module the host wires (src/scenes/fishHost.js is the shape)';
const METHOD = 'a Room method of its own (the SCALE5 arms\' shape)';
/** Each host's one-scope function and its ceiling in logical lines: its length when measured plus the room it had.
 *  A slice that moves code OUT lowers its ceiling in the same change (the second test makes it). Raise one only with
 *  the reason written beside it: the ceiling is the line between wiring a module in and growing the knot. Each row's
 *  history, and the code-line ceilings these replaced, are in bible/01-Overview/Host-Split.md and Readability-Arc.md. */
const CEILINGS = [
  ['src/scenes/world.js', 'bootWorld', 33_804, MODULE],   // 33,804 measured: main's host with World 2.0's towns and the settlements' host wired (made, framed, drawn, dropped at a re-anchor and a load, its doors), and its yards drawn in the ground's pass after each pixel with that pixel's own snow and ecotone - one call, the pass's text pinned by the systems that share it; and the town layout editor mounted on the POI editor's bag, the terrain client and the swap in it (one call, two entries).
  ['src/scenes/worldModes.js', 'createWorldModes', 10_982, MODULE],   // FOLD-1031 (2026-10-31): 10,980 -> 10,982 measured - PORTAL-BOOK's portalBookHere, the interior's house read for the book (scenes/portalBookHost.js bookHouseOf), which fit under main's ceiling alone and meets MUSIC-BOX's lines at the fold. MUSIC-BOX (2026-10-31): 10,976 -> 10,980 measured - a placed music box pressed (scenes/musicBoxPress.js openMusicBox) and the room's word for the world host's music chain (musicBoxHere): a piece's press and a room's pieces are this host's alone. GUILD-SHOP (2026-10-30): 10,977 -> 10,976 measured - the hall's board and the Guild Banker pressed through one call (scenes/guildHallPress.js hallPiecePress). THE MERGE OF MAIN AT c9169e3fb INTO #1421 (2026-10-30): 10,977 measured on the merged host. NOTICE-PANEL (2026-10-29): 11,018 -> 10,984 measured - the board's press, its ray targets and its plaque out. THE FOURTH MERGE OF MAIN INTO #1184 (2026-10-27): 11,020 measured on the merged host (main's own). THE SECOND MERGE OF MAIN INTO #1184 (2026-10-27): main's own 2 logical lines since the first merge (11,025 -> 11,027 measured on main, past main's own ceiling there) on the merged host, 11,027 measured. TESA x MAIN (the merge of main into TESA, 2026-10-26, bible/01-Overview/audits/Audit-Release-R3.md "Merging main"): 11,025 measured on the merged host (TESA 11,048, main 11,025) - the ceiling at the host as it stands. TESA: POTION-DOOR (2026-10-25; bible/06-Systems/Professions-Arc.md 52): 22 logical lines out, 11,039 -> 11,017 on its branch, 11,070 -> 11,048 at the merge with main (DECOR-USE x MAIN's 11,070) - the potion maker's hooks (M2's pack, cart and bag, the carried recipes, the one minter, the walk's spend, MakePotionService's scan) to scenes/potionMakerHost.js potionMakerHooks, where the brew's door through the maker lives beside them; in, the Mages Guild hall an alchemy station (alchemyHere, enchantHere's own test of the hall). DECOR-USE x MAIN (2026-10-25, the merge): 4 logical lines (DECOR-USE's 2 and AUDIT DECOR-USE D2's 2, below) on main's 11,066 -> 11,070. AUDIT DECOR-USE D2 (2026-10-25): 2 logical lines, 11,041 -> 11,043 - the cooking station's Stores door handed to the one statement (an arrow: the page offered, focused on The Fire and opened - the forge's own door). DECOR-USE (2026-10-24, Discord: "Make bed decor and firepit decor actually funtional"; bible/06-Systems/Online-Arc.md DECOR-USE): the wiring alone, 2 logical lines, 11,039 -> 11,041 - a placed piece's own use pressed before a station's craft (one statement: systems/decor/decorUse.js useDecorPiece decides bed or fire and opens the room's own doors), the room's placed fires handed to its camps in the entry that already stood. DECOR x MAIN (2026-10-25, the merge): 44 logical lines, 11,022 -> 11,066 - the decorator's wiring on a host main had already filled to its ceiling. PORTAL-BULK (2026-10-24; bible/06-Systems/Portal-Stone.md, The counter): 17 logical lines out, 11,039 -> 11,022 - the Portal Stone's question and sale (askPortalStone, buyPortalStoneNow) moved to scenes/portalCounter.js createPortalCounter, the host keeping its row and the one construction. KETCH x MAIN (2026-10-24, the merge): the Ketch's wiring, 35 logical lines (KETCH's 36 and KETCH-LOOK KL3's one out, below), on main's 11,004 -> 11,039. KETCH-LOOK KL3 (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 16): 1 logical line out, 11,040 -> 11,039 - the ship's late pass no longer handed her look's fog record (mode 'exp' with no range or eye: it fogged none of the passes), so it takes the renderer's own. KETCH (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 11): the wiring alone, 36 logical lines, 11,004 -> 11,040 - the deck host built (scenes/ketch/ketchDeckHost.js createKetchDeckHost, on one view of the mode machine shared with the Spire's circle), the door up (its record the module's - ketchShipHit), the ship stood and faced, its room's identity, its frame's look and sun, its sky, its telegraphs, its presses, and its four reads out (enterKetch, ktShip, ktLeave, ktPlace). GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room MAIN: FIELD BUGS 2026-10-25i x MAIN (the merge): CHEST-DRAFT's lines out on main's count - 11,025 measured. AUDIT FB1025i CHEST-DRAFT E1/E8 (2026-10-25; bible/01-Overview/bugs/Field-Bugs-2026-10-25i.md CHEST-DRAFT): 22 logical lines out, 11,048 -> 11,026 - the owner's own things' doors (decorHome, decorPackTake, decorPackGive) to systems/decor/decorPack.js createDecorPack, so the decorator's rig stands on the producer's own (test/decorFakes.mjs); in, one statement at a save's room's restore - what its record kept under pieces it no longer stands back to the pack, and said (decorPack.js returnUnstood). POTION-DOOR (2026-10-25; bible/06-Systems/Professions-Arc.md 52): 22 logical lines out, 11,039 -> 11,017 on its branch, 11,070 -> 11,048 at the merge with main (DECOR-USE x MAIN's 11,070) - the potion maker's hooks (M2's pack, cart and bag, the carried recipes, the one minter, the walk's spend, MakePotionService's scan) to scenes/potionMakerHost.js potionMakerHooks, where the brew's door through the maker lives beside them; in, the Mages Guild hall an alchemy station (alchemyHere, enchantHere's own test of the hall). DECOR-USE x MAIN (2026-10-25, the merge): 4 logical lines (DECOR-USE's 2 and AUDIT DECOR-USE D2's 2, below) on main's 11,066 -> 11,070. AUDIT DECOR-USE D2 (2026-10-25): 2 logical lines, 11,041 -> 11,043 - the cooking station's Stores door handed to the one statement (an arrow: the page offered, focused on The Fire and opened - the forge's own door). DECOR-USE (2026-10-24, Discord: "Make bed decor and firepit decor actually funtional"; bible/06-Systems/Online-Arc.md DECOR-USE): the wiring alone, 2 logical lines, 11,039 -> 11,041 - a placed piece's own use pressed before a station's craft (one statement: systems/decor/decorUse.js useDecorPiece decides bed or fire and opens the room's own doors), the room's placed fires handed to its camps in the entry that already stood. DECOR x MAIN (2026-10-25, the merge): 44 logical lines, 11,022 -> 11,066 - the decorator's wiring on a host main had already filled to its ceiling. PORTAL-BULK (2026-10-24; bible/06-Systems/Portal-Stone.md, The counter): 17 logical lines out, 11,039 -> 11,022 - the Portal Stone's question and sale (askPortalStone, buyPortalStoneNow) moved to scenes/portalCounter.js createPortalCounter, the host keeping its row and the one construction. KETCH x MAIN (2026-10-24, the merge): the Ketch's wiring, 35 logical lines (KETCH's 36 and KETCH-LOOK KL3's one out, below), on main's 11,004 -> 11,039. KETCH-LOOK KL3 (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 16): 1 logical line out, 11,040 -> 11,039 - the ship's late pass no longer handed her look's fog record (mode 'exp' with no range or eye: it fogged none of the passes), so it takes the renderer's own. KETCH (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 11): the wiring alone, 36 logical lines, 11,004 -> 11,040 - the deck host built (scenes/ketch/ketchDeckHost.js createKetchDeckHost, on one view of the mode machine shared with the Spire's circle), the door up (its record the module's - ketchShipHit), the ship stood and faced, its room's identity, its frame's look and sun, its sky, its telegraphs, its presses, and its four reads out (enterKetch, ktShip, ktLeave, ktPlace). GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room MAIN: FIELD BUGS 2026-10-29f (bible/01-Overview/bugs/Field-Bugs-2026-10-29f.md, The four hosts): 7 logical lines out, 11,020 -> 11,013 - questFlatTargets to systems/quest/sceneMount.js and the room's list stood by decorBase.js standRoomHidden; in, the housing thread's wiring (HOME-MUTE's rows, REST-GUEST's bag, DECOR-ROOMY's caps). THE FOURTH MERGE OF MAIN INTO #1184 (2026-10-27): 11,020 measured on the merged host (main's own). THE SECOND MERGE OF MAIN INTO #1184 (2026-10-27): main's own 2 logical lines since the first merge (11,025 -> 11,027 measured on main, past main's own ceiling there) on the merged host, 11,027 measured. TESA x MAIN (the merge of main into TESA, 2026-10-26, bible/01-Overview/audits/Audit-Release-R3.md "Merging main"): 11,025 measured on the merged host (TESA 11,048, main 11,025) - the ceiling at the host as it stands. TESA: POTION-DOOR (2026-10-25; bible/06-Systems/Professions-Arc.md 52): 22 logical lines out, 11,039 -> 11,017 on its branch, 11,070 -> 11,048 at the merge with main (DECOR-USE x MAIN's 11,070) - the potion maker's hooks (M2's pack, cart and bag, the carried recipes, the one minter, the walk's spend, MakePotionService's scan) to scenes/potionMakerHost.js potionMakerHooks, where the brew's door through the maker lives beside them; in, the Mages Guild hall an alchemy station (alchemyHere, enchantHere's own test of the hall). DECOR-USE x MAIN (2026-10-25, the merge): 4 logical lines (DECOR-USE's 2 and AUDIT DECOR-USE D2's 2, below) on main's 11,066 -> 11,070. AUDIT DECOR-USE D2 (2026-10-25): 2 logical lines, 11,041 -> 11,043 - the cooking station's Stores door handed to the one statement (an arrow: the page offered, focused on The Fire and opened - the forge's own door). DECOR-USE (2026-10-24, Discord: "Make bed decor and firepit decor actually funtional"; bible/06-Systems/Online-Arc.md DECOR-USE): the wiring alone, 2 logical lines, 11,039 -> 11,041 - a placed piece's own use pressed before a station's craft (one statement: systems/decor/decorUse.js useDecorPiece decides bed or fire and opens the room's own doors), the room's placed fires handed to its camps in the entry that already stood. DECOR x MAIN (2026-10-25, the merge): 44 logical lines, 11,022 -> 11,066 - the decorator's wiring on a host main had already filled to its ceiling. PORTAL-BULK (2026-10-24; bible/06-Systems/Portal-Stone.md, The counter): 17 logical lines out, 11,039 -> 11,022 - the Portal Stone's question and sale (askPortalStone, buyPortalStoneNow) moved to scenes/portalCounter.js createPortalCounter, the host keeping its row and the one construction. KETCH x MAIN (2026-10-24, the merge): the Ketch's wiring, 35 logical lines (KETCH's 36 and KETCH-LOOK KL3's one out, below), on main's 11,004 -> 11,039. KETCH-LOOK KL3 (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 16): 1 logical line out, 11,040 -> 11,039 - the ship's late pass no longer handed her look's fog record (mode 'exp' with no range or eye: it fogged none of the passes), so it takes the renderer's own. KETCH (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 11): the wiring alone, 36 logical lines, 11,004 -> 11,040 - the deck host built (scenes/ketch/ketchDeckHost.js createKetchDeckHost, on one view of the mode machine shared with the Spire's circle), the door up (its record the module's - ketchShipHit), the ship stood and faced, its room's identity, its frame's look and sun, its sky, its telegraphs, its presses, and its four reads out (enterKetch, ktShip, ktLeave, ktPlace). GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room MAIN: FIELD BUGS 2026-10-25i x MAIN (the merge): CHEST-DRAFT's lines out on main's count - 11,025 measured. AUDIT FB1025i CHEST-DRAFT E1/E8 (2026-10-25; bible/01-Overview/bugs/Field-Bugs-2026-10-25i.md CHEST-DRAFT): 22 logical lines out, 11,048 -> 11,026 - the owner's own things' doors (decorHome, decorPackTake, decorPackGive) to systems/decor/decorPack.js createDecorPack, so the decorator's rig stands on the producer's own (test/decorFakes.mjs); in, one statement at a save's room's restore - what its record kept under pieces it no longer stands back to the pack, and said (decorPack.js returnUnstood). POTION-DOOR (2026-10-25; bible/06-Systems/Professions-Arc.md 52): 22 logical lines out, 11,039 -> 11,017 on its branch, 11,070 -> 11,048 at the merge with main (DECOR-USE x MAIN's 11,070) - the potion maker's hooks (M2's pack, cart and bag, the carried recipes, the one minter, the walk's spend, MakePotionService's scan) to scenes/potionMakerHost.js potionMakerHooks, where the brew's door through the maker lives beside them; in, the Mages Guild hall an alchemy station (alchemyHere, enchantHere's own test of the hall). DECOR-USE x MAIN (2026-10-25, the merge): 4 logical lines (DECOR-USE's 2 and AUDIT DECOR-USE D2's 2, below) on main's 11,066 -> 11,070. AUDIT DECOR-USE D2 (2026-10-25): 2 logical lines, 11,041 -> 11,043 - the cooking station's Stores door handed to the one statement (an arrow: the page offered, focused on The Fire and opened - the forge's own door). DECOR-USE (2026-10-24, Discord: "Make bed decor and firepit decor actually funtional"; bible/06-Systems/Online-Arc.md DECOR-USE): the wiring alone, 2 logical lines, 11,039 -> 11,041 - a placed piece's own use pressed before a station's craft (one statement: systems/decor/decorUse.js useDecorPiece decides bed or fire and opens the room's own doors), the room's placed fires handed to its camps in the entry that already stood. DECOR x MAIN (2026-10-25, the merge): 44 logical lines, 11,022 -> 11,066 - the decorator's wiring on a host main had already filled to its ceiling. PORTAL-BULK (2026-10-24; bible/06-Systems/Portal-Stone.md, The counter): 17 logical lines out, 11,039 -> 11,022 - the Portal Stone's question and sale (askPortalStone, buyPortalStoneNow) moved to scenes/portalCounter.js createPortalCounter, the host keeping its row and the one construction. KETCH x MAIN (2026-10-24, the merge): the Ketch's wiring, 35 logical lines (KETCH's 36 and KETCH-LOOK KL3's one out, below), on main's 11,004 -> 11,039. KETCH-LOOK KL3 (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 16): 1 logical line out, 11,040 -> 11,039 - the ship's late pass no longer handed her look's fog record (mode 'exp' with no range or eye: it fogged none of the passes), so it takes the renderer's own. KETCH (2026-10-24; bible/11-Multiplayer/Sky-Ketch.md section 11): the wiring alone, 36 logical lines, 11,004 -> 11,040 - the deck host built (scenes/ketch/ketchDeckHost.js createKetchDeckHost, on one view of the mode machine shared with the Spire's circle), the door up (its record the module's - ketchShipHit), the ship stood and faced, its room's identity, its frame's look and sun, its sky, its telegraphs, its presses, and its four reads out (enterKetch, ktShip, ktLeave, ktPlace). GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room GUILD-HALL-SALE (#653, on main at the fold of STAFF-PANEL 0.2.3): 10,998 -> 11,004, main's own six - the hall's sale door built (scenes/hallSaleDoor.js createHallSaleDoor), its two reads named and its two turns at the door; main stood over the ceiling at the fold, and the ceiling stands at main's count, not one line of room
  ['src/scenes/dungeonContext.js', 'buildDungeonContext', 8_470, MODULE],   // 8,470: a load inside the same dungeon tells restorePlayer the outdoors stand as they are (`{ outdoors: false }`, the owed carve kept) - an argument of the call, no new statement. Before it: THE MERGE OF MAIN AT b793e26e1 INTO STOREFRONT (2026-10-30): 8,467 -> 8,469 measured on the merged host - STOREFRONT's kill telling its place (`fx: killFxOf(...)` on the two kill reports, entries in an object), under its own ceiling on its branch, beside DELVE II's. THE MERGE OF MAIN INTO DELVE II (2026-10-30): 8,460 -> 8,467 measured - from their base's 8,433, main's own 8 lines (8,441) and DELVE II's 26 (8,459: the encounters' host wired, `scenes/delve/delveHost.js` holding the rest), each under the ceiling on its own branch. AUDIT TAMRIEL-WIDE C3 (2026-10-28): 8,463 -> 8,460, profIdentity's law out (scenes/dungeonIdentity.js); FIELD BUGS 2026-10-19f STAND-IN-WHOLE: 8,601 -> 8,463, its four spell doors out (scenes/gate/standInSpell.js)
  ['src/scenes/exterior.js', 'bootExterior', 5_430, MODULE],   // WATER-LEVEL (2026-10-31): 5,435 -> 5,430, the town's sheet its bed's (5,063 -> 5,058 measured). NOTICE-PANEL (2026-10-29): 5,441 -> 5,435, the bench's six lines of boards out (5,074 -> 5,068 measured)
  ['src/scenes/naval/navalHost.js', 'createNavalHost', 6_125, MODULE],   // AUDIT PROVINCE-FOLK A3 (2026-10-28): 6,124 -> 6,125, a sea ship's crew entry names her waters' people (`home`) for the crew module the host wires (navalCrew.js) - the one place her area and region meet her crew. THE FOURTH MERGE OF MAIN INTO #1184 (2026-10-27): main's own lines since the third merge (AUDIT HORIZONTAL's C4/C10 and RPT1026-WORLD's) on the merged host, 6,076 -> 6,124 measured. THE THIRD MERGE OF MAIN INTO #1184 (2026-10-27): HULL-PASS's 10 logical lines out (main's; FIELD BUGS 2026-10-26d) on the merged host, 6,086 -> 6,076 measured. THE SECOND MERGE OF MAIN INTO #1184 (2026-10-27): main's own 41 logical lines since the first merge (RAM-RETURN; 6,046 -> 6,087 measured on main, inside main's ceiling of 6,259) on the merged host, 6,045 -> 6,086 measured. a *Host.js grown into a knot of its own (HOST-SPLIT NAVAL); TAMRIEL FOLD x PVP-EASE (2026-10-26): 6,045 measured on the merged host - main's BOARD-MAGNET (the ram and the grapples' haul out, 177 and 1 logical lines) over the fold's 6,222, the ceiling down to it from TESA's 6,434; AUDIT TESA II K7 (2026-10-25): 3 logical lines out - WW3's ship names by her waters' people (the bank and the region's object) to the module's own watersShipNames beside watersFolk, where WORLD-WIDE had grown the host by one (6,224 on main, 6,225 merged, 6,222 now), the ceiling down by them (6,437 -> 6,434); AIM-ENDS (2026-10-24): 18 logical lines out - the broadside camera (aimEye) to scenes/naval/aimCamera.js createAimCamera, where it goes over the bow and the stern too, the ceiling down by them (6,455 -> 6,437); AUDIT SEA VENTURES D12: 15 logical lines out - the Captain's Due and a legend's Tidemail to scenes/naval/navalSeaSet.js, the ceiling down by them (6,470 -> 6,455)
  ['src/systems/comeSailAway/comeSailAway.js', 'createComeSailAwayRuntime', 2_780, MODULE],   // the Come Sail Away runtime, one scope (AUDIT HOST-SPLIT NAVAL); BOAT-OWN (FIELD BUGS 2026-10-21c): 3 logical lines out - her boats' Animators and particle systems to scenes/comeSailAway/farLife.js createBoatLives - 2,783 -> 2,780
  ['server/src/index.js', '_message', 2_046, METHOD],   // the relay's Room is 473 methods already - its knot is the one dispatcher
  // knots the code-line count missed because their lines are crowded (createFpArm stood at 1,999 code lines against
  // KNOT's 2,000); held from LEGIBLE 1 at their length plus ROOM
  ['src/scenes/exteriorFoes.js', 'createExteriorFoes', 3_343, MODULE],
  ['src/combat/fpArm.js', 'createFpArm', 3_252, MODULE],
  ['src/scenes/eliteGates/egClient.js', 'createEgClient', 3_175, MODULE],
  ['src/scenes/decor/decorTool.js', 'createDecorTool', 3_014, MODULE],   // DECOR (2026-10-25): the decorator's tool, the module the host wires, crossed KNOT at 2,614 - the ceiling is that length plus ROOM
];

const sizes = new Map();
/** A host function's logical lines (each file parsed once for both tests). */
const measure = (file, fn) => {
  const key = `${file}#${fn}`;
  if (!sizes.has(key)) {
    const host = findHostFunction(parseModule(readFileSync(join(ROOT, file), 'utf8')), fn);
    assert.ok(host, `${file} has no function ${fn} - renamed or taken apart: move or remove its ceiling in test/scenes/hostceiling.test.js`);
    sizes.set(key, logicalLines(host.fn));
  }
  return sizes.get(key);
};

test('HOST-SPLIT THE HOSTS DO NOT GROW: bootWorld, createWorldModes, buildDungeonContext, bootExterior, navalHost\'s createNavalHost, Come Sail Away\'s createComeSailAwayRuntime and the relay\'s _message each stay under their ceiling in logical lines - new behaviour goes into a module the host wires (a Room method, on the relay), not into the host\'s own scope; on a pull request and on a contributor\'s machine, never on a deploy (mutants: a ceiling under its host)', { skip: SKIP }, () => {
  const over = [];
  for (const [file, fn, ceiling, instead] of CEILINGS) {
    const n = measure(file, fn);
    if (n > ceiling) over.push(`${file} ${fn}: ${n} logical lines, over its ceiling ${ceiling} by ${n - ceiling}. Put the new code in ${instead} (bible/01-Overview/Host-Split.md, THE HOSTS DO NOT GROW) - or, for a fix that cannot live elsewhere, raise its ceiling in test/scenes/hostceiling.test.js with the reason beside it`);
  }
  assert.deepEqual(over, []);
});

test('HOST-SPLIT A CEILING COMES DOWN WITH ITS HOST: no ceiling stands more than twice ROOM over its host - a slice that moves code out lowers the ceiling in the same change, or the room it freed becomes room to grow back into (mutants: a ceiling left high)', { skip: SKIP }, () => {
  const slack = [];
  for (const [file, fn, ceiling] of CEILINGS) {
    const n = measure(file, fn);
    if (ceiling - n > 2 * ROOM) slack.push(`${file} ${fn}: ${n} logical lines under a ceiling of ${ceiling} - lower it to ${n + ROOM} in test/scenes/hostceiling.test.js`);
  }
  assert.deepEqual(slack, []);
});

// Every kind of logical line, each once, and every look-alike that is not one: 20 logical lines, however laid out.
const SAME_CODE_CROWDED = 'function host() { let a = 1; for (let i = 0; i < 3; i++) a += i; const o = { x: 1, y: () => a }; const { x } = o; '
  + 'switch (a) { case 1: a++; break; default: a--; } class K { m() { return 1; } f = 2; } return () => a; }';
const SAME_CODE_SPREAD = `function host() {
  // a comment is no weight
  let a = 1;
  for (let i = 0; i < 3; i++) {
    a += i;
  }
  const o = {
    x: 1,
    y: () => a,
  };
  const { x } = o;
  switch (a) {
    case 1:
      a++;
      break;
    default:
      a--;
  }
  class K {
    m() {
      return 1;
    }

    f = 2;
  }
  return () => a;
}`;

test('LEGIBLE 1 THE CEILING IS BLIND TO LAYOUT: a host is measured in logical lines - statements, object and class entries, switch cases, the implicit returns of expression arrows - so the same code crowded onto one line or spread over twenty-six measures the same, and splitting a crowded line for its reader costs no room (bible/01-Overview/Readability-Arc.md) (mutants: a loop head counted; a destructuring entry counted; object entries not counted; class members not counted; expression arrows not counted; braces counted)', () => {
  const sizeOf = (src) => logicalLines(findHostFunction(parseModule(src), 'host').fn);
  assert.equal(sizeOf(SAME_CODE_CROWDED), 20, 'each kind of logical line counted once, and no look-alike counted');
  assert.equal(sizeOf(SAME_CODE_SPREAD), 20, 'the same code spread out, with a comment and a blank line, measures the same');
});

/** A function this long is a knot of its own, whatever wires it (HOST-SPLIT NAVAL). In logical lines: 2,000 code lines
 *  before LEGIBLE 1, set where every knot that line held is still held - Come Sail Away's runtime, the least crowded,
 *  measures 2,484. */
const KNOT = 2_400;

/** Every source file under a folder. */
const sources = (dir) => readdirSync(join(ROOT, dir), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? sources(`${dir}/${e.name}`) : /\.m?js$/.test(e.name) ? [`${dir}/${e.name}`] : [])).sort();

/** A module's OUTERMOST functions, in any shape - a declaration, an arrow, a method, async or not - named as
 *  tools/hostScope.mjs names them. (A function inside another is the outer one's: its host's ceiling holds it.) */
const outermost = (ast) => {
  const out = [];
  const isFn = (n) => /^(FunctionDeclaration|FunctionExpression|ArrowFunctionExpression)$/.test(n.type) && n.body?.type === 'BlockStatement';
  const visit = (n, name) => {
    if (!n || typeof n.type !== 'string') return;
    if (isFn(n)) { out.push({ fn: n, name: n.id?.name ?? name }); return; }
    const nm = n.type === 'VariableDeclarator' ? n.id?.name
      : (n.type === 'MethodDefinition' || n.type === 'Property' || n.type === 'PropertyDefinition') && !n.computed ? n.key?.name : undefined;
    for (const k of Object.keys(n)) {
      if (k === 'loc') continue;
      const v = n[k];
      if (Array.isArray(v)) v.forEach((c) => visit(c, nm)); else if (v && typeof v.type === 'string') visit(v, nm);
    }
  };
  visit(ast);
  return out;
};

/** The outermost functions in a module's source past KNOT logical lines, as `{ fn, name, size }`. */
const knotsOf = (src) => {
  // a logical line takes at least two characters (`a;`), so a source shorter than that cannot hold a knot - a bound on
  // characters, not lines: a crowded file can hold more logical lines than it has physical ones
  if (src.length < 2 * KNOT) return [];
  return outermost(parseModule(src)).map(({ fn, name }) => ({ fn, name, size: logicalLines(fn) })).filter((f) => f.size > KNOT);
};

test('HOST-SPLIT NAVAL A MODULE THAT BECOMES A HOST GETS A CEILING: every function in src/ and the relay\'s server/src/ past KNOT logical lines - a module the host wires that grew into one scope of its own, as navalHost\'s createNavalHost did unnoticed to 4,865 lines and Come Sail Away\'s runtime to 2,065 code lines - stands in CEILINGS; found by walking src/ and reading every outermost function, whatever its name or shape, not by a list (mutants: the naval ceiling dropped; the sail runtime\'s ceiling dropped; the knot never reached; the walk by the first create* export alone; the walk by declarations alone; a crowded file skipped by its line count)', { skip: SKIP }, () => {
  // AUDIT HOST-SPLIT NAVAL, the second read: every shape the walk claims to read, read - the held knots are all
  // declarations, so a walk narrowed to declarations passed on them; a fixture of each shape holds the rest
  const shapes = 'function decl() {\n\n}\nasync function* gen() {\n\n}\nexport const arrow = async () => {\n\n};\nconst expr = function () {\n\n};\n'
    + 'class C {\n  method() {\n\n  }\n  field = () => {\n\n  };\n  #hidden() {\n\n  }\n}\nexport const o = {\n  objMethod() {\n\n  },\n  prop: function () {\n\n  },\n};\n'
    + 'export default function named() {\n\n}\n';
  assert.deepEqual(outermost(parseModule(shapes)).map((x) => x.name), ['decl', 'gen', 'arrow', 'expr', 'method', 'field', 'hidden', 'objMethod', 'prop', 'named'], 'the walk reads every shape a function takes');
  // LEGIBLE 1: and a knot crowded onto one physical line is still a knot
  assert.deepEqual(knotsOf(`function crowded() {${' a();'.repeat(KNOT + 1)} }`).map((x) => x.name), ['crowded'], 'the walk skips no file by its line count');
  const held = new Set(CEILINGS.map(([file, fn]) => `${file}#${fn}`));
  const loose = [], knots = [];
  const files = [...sources('src'), ...sources('server/src')];   // the relay's Room too (AUDIT HOST-SPLIT NAVAL, the second read)
  for (const file of files) {
    const src = readFileSync(join(ROOT, file), 'utf8');
    for (const { fn, name, size: n } of knotsOf(src)) {
      knots.push(`${file}#${name}`);
      if (!name) loose.push(`${file}: an unnamed function at line ${fn.loc.start.line}, ${n} logical lines - name it (a declaration or a const) and give it a ceiling in CEILINGS`);
      else if (!held.has(`${file}#${name}`)) loose.push(`${file} ${name}: ${n} logical lines and no ceiling - add ['${file}', '${name}', ${n + ROOM}, MODULE] to CEILINGS in test/scenes/hostceiling.test.js`);
    }
  }
  assert.ok(files.length >= 1000, `only ${files.length} source files under src/ - the walk is reading the wrong tree`);
  assert.ok(files.includes('server/src/index.js'), 'the walk reads the relay, whose Room is the next knot\'s home');
  // and the line reaches a function in the tree: a KNOT so high it reached none would hold nothing (when the last knot
  // is taken apart, this is the assertion to drop - say so in the change that does it)
  assert.ok(knots.length > 0, `KNOT (${KNOT}) reaches no function in src/ - drop this assertion if the last knot was taken apart`);
  // and the walk sees every knot the ceilings already hold, whatever its shape (an async declaration, a const arrow) -
  // a walk that read only one shape would pass on the knots it never met
  const unseen = CEILINGS.filter(([file, fn]) => (file.startsWith('src/') || file.startsWith('server/src/')) && measure(file, fn) > KNOT && !knots.includes(`${file}#${fn}`)).map(([file, fn]) => `${file}#${fn}`);
  assert.deepEqual(unseen, [], 'a held knot the walk did not reach');
  assert.deepEqual(loose, []);
});
