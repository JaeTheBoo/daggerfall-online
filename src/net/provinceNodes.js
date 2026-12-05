// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE PROVINCES' GROUND (bible/03-World/World-Wide.md): what each province past the Bay is rich in, so each is home to its
// own abundant harvesting resources with others sprinkled in.
//
// A province's ground stands its climate's nodes (net/nodeLaw.js NODE_COUNTS) - the resources sprinkled in - and of
// the kinds it is rich in, its RICHNESS times as many; a province with an ore of its own stands it on PROVINCE_ORE_SLOTS
// veins beside them, as a Bay crown's signature stands (nodeLaw.js regionSignature). A province with no row here
// (Cyrodiil) stands its climate's nodes alone, as a Bay region does.
//
// ON WITNESSED GROUND ALONE, as a crown's signature is (AUDIT 29 A6, UNWITNESSED-ORE): the service knows a pixel's
// province only from the clients that derived it - the border is the player's own traced picture
// (world/tamriel/tamrielLand.js), and the service holds none - so the province is the claim a lie is worth most on,
// and ground no three witnesses have confirmed stands its climate's alone.
//
// Pure: tables in, answers out. Both ends read it through nodeLaw.js.
// ═══════════════════════════════════════════════════════════════════
import { CLIMATES, regionOfTheatre } from '../formats/mapsTables.js';

/** A node kind a province can be rich in (nodeLaw.js NODE_COUNTS' four). */
export const RICH_KINDS = Object.freeze(['tree', 'herb', 'vein', 'boulder']);
/** How many veins of its own ore a confirmed pixel of a province stands a day (a Bay crown's Daggerfall's two). */
export const PROVINCE_ORE_SLOTS = 2;

/** @typedef {{ climate: number, rich: Readonly<Record<string, number>>, ore: string|null }} ProvinceGround */
/** @returns {ProvinceGround} */
const ground = (climate, rich, ore = null) => Object.freeze({ climate, rich: Object.freeze(rich), ore });
/** Each province's ground (theatres 1..8, by region; Cyrodiil has none of its own): its climate
 *  (world/tamriel/tamrielGeography.js PROVINCES' - pinned), the kinds it is rich in and how many times its climate's count
 *  of each, and its own ore. */
export const PROVINCE_GROUND = Object.freeze({
  [regionOfTheatre(1)]: ground(CLIMATES.Woodlands, { tree: 3, herb: 2 }, 'ore:mithril'), // High Rock: the Breton woods; Wayrest's Mithril
  [regionOfTheatre(2)]: ground(CLIMATES.Desert, { vein: 3, boulder: 2 }, 'ore:dwarven'), // Hammerfell: the Alik'r's ore, the Dwemer's ruins
  [regionOfTheatre(3)]: ground(CLIMATES.Mountain, { vein: 3, boulder: 2 }, 'ore:orichalcum'), // Skyrim: the mountains' mines
  [regionOfTheatre(4)]: ground(CLIMATES.MountainWoods, { vein: 2, herb: 2 }, 'ore:ebony'), // Morrowind: Red Mountain's Ebony
  [regionOfTheatre(5)]: ground(CLIMATES.Subtropical, { herb: 3, tree: 2 }, 'ore:moonstone'), // Sumurset Isle: the Altmer's Moonstone
  [regionOfTheatre(6)]: ground(CLIMATES.Rainforest, { tree: 4 }), // Valenwood: the forests - the jungle's forty-eight
  [regionOfTheatre(7)]: ground(CLIMATES.Desert2, { herb: 3, vein: 2 }, 'metal:gold'), // Elsweyr
  [regionOfTheatre(8)]: ground(CLIMATES.Swamp, { herb: 4, tree: 2 }), // Black Marsh: the Hist's swamp
});

/** How many times its climate's count of `kind` a CONFIRMED pixel of `region` stands: a province's richness; 1 for a kind
 *  a province is not rich in, for a province with no ground of its own, and for every Bay region. */
export function richness(region, kind) {
  return PROVINCE_GROUND[region]?.rich[kind] ?? 1;
}
/** The ores a CONFIRMED pixel of `region` stands beside its climate's veins, one a slot: a province's own,
 *  PROVINCE_ORE_SLOTS times; none for a Bay region (its crown's is nodeLaw.js regionSignature's) or a province with no
 *  ore of its own. */
export function provinceOres(region) {
  const ore = PROVINCE_GROUND[region]?.ore ?? null;
  return ore ? Array(PROVINCE_ORE_SLOTS).fill(ore) : [];
}
