// @ts-check
// Where each herb grows: its rarity, the climates it grows on, its provinces and what winter does to it. A patch draws
// one herb by its rarity's weight (commonDraws.js drawHerb). An everywhere herb grows on its climates in every land. A
// province's own grows on its read ground, past the Bay at NATIVE_WEIGHT times; the Bay keeps Daggerfall Online's own
// plants and gains its natives as equals (regionalNodes.js). The rows follow UESP's lore for where each plant grows.
// Pure: data and lookups, with no imports but the map's tables.
import { CLIMATES } from '../formats/mapsTables.js';

const { Woodlands: WOOD, MountainWoods: MTWD, Mountain: MTN, HauntedWoodlands: HAUNT, Swamp: SWAMP } = CLIMATES;
const { Rainforest: RAIN, Subtropical: SUBT, Desert: DES, Desert2: DES2 } = CLIMATES;
/** A herb's year: it stands all year, or winter bares it and spring (a flower's) or autumn (a berry's) gives more. */
export const ALL_YEAR = 'all-year';
export const BLOOM = 'bloom';
export const FRUIT = 'fruit';
/** A herb grown in every land, on its climates. */
export const EVERYWHERE = 'everywhere';
/** A native of both of the Bay's sides, High Rock's regions and Hammerfell's. */
export const BAY_LAND = 'bay';
// The provinces past the Bay by their theatre (formats/mapsTables.js regionOfTheatre)
const [HR, HF, SK, MO, SU, VW, EL, BM, CY] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
/** Past the Bay a province's own herb counts this many times an everywhere herb of its rarity. */
export const NATIVE_WEIGHT = 3;

/**
 * A herb's land: its template, its rarity (1 Common to 5 Fabled), its year, its climates, and its homes (theatres,
 * EVERYWHERE or BAY_LAND). `dfu` marks Daggerfall's own plants, which the Bay draws by its own tables.
 * @typedef {{ herb: number, rarity: number, season: string, climates: readonly number[], homes: readonly (number | string)[], dfu: boolean }} HerbLand
 */
/** @param {boolean} dfu */
const landOf =
  (dfu) =>
  /** @param {number} herb @param {number} rarity @param {string} season @param {number[]} climates @param {(number | string)[]} homes
   *  @returns {HerbLand} */
  (herb, rarity, season, climates, homes) =>
    Object.freeze({ herb, rarity, season, climates: Object.freeze(climates), homes: Object.freeze(homes), dfu });
const dfu = landOf(true);
const herb = landOf(false);

/** Every herb a patch may grow, by template: Daggerfall's 25 plants, Forestry's Resin, the 77 new herbs and Foraging's
 *  four foods. */
export const HERB_LANDS = Object.freeze([
  dfu(8, 1, ALL_YEAR, [DES, DES2, MTN, HAUNT], [EVERYWHERE]), // Twigs
  dfu(9, 1, ALL_YEAR, [SWAMP, WOOD], [EVERYWHERE]), // Green Leaves
  dfu(10, 1, BLOOM, [RAIN, WOOD], [EVERYWHERE]), // Red Flowers
  dfu(11, 1, BLOOM, [SUBT, WOOD], [EVERYWHERE]), // Yellow Flowers
  dfu(12, 1, ALL_YEAR, [SWAMP, MTWD, HAUNT], [EVERYWHERE]), // Root Tendrils
  dfu(13, 1, ALL_YEAR, [MTN, SWAMP], [EVERYWHERE]), // Root Bulb
  dfu(14, 1, ALL_YEAR, [MTN, MTWD], [SK, HR]), // Pine Branch
  dfu(15, 1, FRUIT, [RAIN, MTWD], [EVERYWHERE]), // Green Berries
  dfu(16, 1, FRUIT, [WOOD], [EVERYWHERE]), // Red Berries
  dfu(17, 1, FRUIT, [WOOD], [EVERYWHERE]), // Yellow Berries
  dfu(18, 1, ALL_YEAR, [MTWD, WOOD], [HR]), // Clover
  dfu(19, 2, BLOOM, [WOOD, SUBT], [HF, HR]), // Red Rose
  dfu(20, 2, BLOOM, [WOOD], [HR]), // Yellow Rose
  dfu(21, 3, BLOOM, [HAUNT, MTWD], [MO]), // Black Rose
  dfu(22, 2, BLOOM, [RAIN, MTWD], [HR, CY]), // White Rose
  dfu(23, 2, BLOOM, [WOOD, SUBT], [HF, CY]), // Red Poppy
  dfu(24, 3, BLOOM, [SWAMP, HAUNT, MTN], [HF, BM]), // Black Poppy
  dfu(25, 3, BLOOM, [DES, DES2, SUBT, WOOD], [HF, SU, EL]), // Golden Poppy
  dfu(26, 2, BLOOM, [MTN, WOOD], [HF]), // White Poppy
  dfu(27, 2, ALL_YEAR, [RAIN, HAUNT, SUBT], [HF, CY, SU]), // Ginkgo Leaves
  dfu(28, 2, ALL_YEAR, [RAIN, SWAMP, SUBT], [BM]), // Bamboo
  dfu(29, 2, ALL_YEAR, [DES, DES2, SUBT, RAIN], [HF, BM]), // Palm
  dfu(30, 2, ALL_YEAR, [DES, DES2, SUBT], [HF]), // Aloe
  dfu(31, 2, ALL_YEAR, [RAIN, SUBT], [HF]), // Fig
  dfu(32, 2, ALL_YEAR, [DES, DES2], [HF, EL]), // Cactus
  herb(653, 2, ALL_YEAR, [RAIN], [VW, CY]), // Resin
  herb(735, 1, ALL_YEAR, [WOOD, MTN, MTWD], [MO, SK]), // Ash Yam
  herb(736, 1, ALL_YEAR, [SWAMP], [MO, BM]), // Ampoule Pod
  herb(737, 2, BLOOM, [WOOD, SWAMP, MTWD], [MO]), // Bittergreen Petals
  herb(738, 1, BLOOM, [WOOD], [MO]), // Black Anther
  herb(739, 2, ALL_YEAR, [MTN], [MO, SK]), // Black Lichen
  herb(740, 2, ALL_YEAR, [SWAMP], [MO, BM, VW]), // Bloat
  herb(741, 1, ALL_YEAR, [SWAMP], [MO, BM]), // Bungler's Bane
  herb(742, 1, ALL_YEAR, [WOOD, SWAMP], [MO]), // Chokeweed
  herb(743, 3, BLOOM, [MTN, SWAMP], [MO, BM]), // Coda Flower
  herb(744, 1, FRUIT, [WOOD, MTWD], [MO]), // Comberry
  herb(745, 1, ALL_YEAR, [WOOD, SWAMP], [MO]), // Corkbulb Root
  herb(746, 2, BLOOM, [MTN], [MO]), // Fire Petal
  herb(747, 1, BLOOM, [WOOD, MTN], [MO]), // Gold Kanet
  herb(748, 1, ALL_YEAR, [SWAMP, MTWD], [MO]), // Green Lichen
  herb(749, 3, ALL_YEAR, [WOOD], [MO]), // Hackle-Lo Leaf
  herb(750, 1, BLOOM, [WOOD], [MO]), // Heather
  herb(751, 1, ALL_YEAR, [SWAMP], [MO, BM]), // Hypha Facia
  herb(752, 1, ALL_YEAR, [MTN, WOOD, DES, DES2], [EVERYWHERE]), // Kresh Fiber
  herb(753, 1, ALL_YEAR, [SWAMP, RAIN, HAUNT], [EVERYWHERE]), // Luminous Russula
  herb(754, 1, ALL_YEAR, [SWAMP], [MO]), // Marshmerrow
  herb(755, 4, ALL_YEAR, [SUBT, RAIN], [EL, VW]), // Moon Sugar
  herb(756, 1, ALL_YEAR, [SWAMP], [MO, BM]), // Muck
  herb(757, 3, ALL_YEAR, [MTWD, MTN], [MO]), // Red Lichen
  herb(759, 1, ALL_YEAR, [MTN], [MO]), // Roobrush
  herb(760, 1, BLOOM, [WOOD, SUBT], [MO, EL]), // Saltrice
  herb(761, 1, ALL_YEAR, [MTN], [MO, SK]), // Scathecraw
  herb(762, 1, ALL_YEAR, [SWAMP], [MO, BM]), // Spore Pod
  herb(763, 1, BLOOM, [WOOD, MTWD], [MO]), // Stoneflower Petals
  herb(764, 2, ALL_YEAR, [MTN], [MO, SK]), // Trama Root
  herb(765, 1, ALL_YEAR, [SWAMP, WOOD, HAUNT], [EVERYWHERE]), // Violet Coprinus
  herb(766, 1, BLOOM, [WOOD], [MO]), // Wickwheat
  herb(767, 2, BLOOM, [WOOD, SWAMP], [MO]), // Willow Anther
  herb(768, 3, BLOOM, [MTWD], [MO]), // Golden Sedge Flowers
  herb(769, 2, ALL_YEAR, [MTWD], [MO]), // Horn Lily Bulb
  herb(770, 3, ALL_YEAR, [MTWD], [MO]), // Lloramor Spines
  herb(771, 1, BLOOM, [MTWD, WOOD], [MO]), // Meadow Rye
  herb(772, 2, ALL_YEAR, [MTWD], [MO]), // Nirthfly Stalks
  herb(773, 2, BLOOM, [MTWD], [MO]), // Noble Sedge Flowers
  herb(774, 1, ALL_YEAR, [MTWD, WOOD], [MO]), // Scrib Cabbage
  herb(775, 2, BLOOM, [MTWD], [MO]), // Sweetpulp
  herb(776, 2, BLOOM, [MTWD], [MO]), // Timsa-Come-By Flowers
  herb(777, 2, FRUIT, [MTWD], [SK]), // Belladonna Berries
  herb(778, 1, FRUIT, [MTN], [SK]), // Holly Berries
  herb(779, 4, BLOOM, [MTWD], [CY, SK]), // Wolfsbane Petals
  herb(780, 4, ALL_YEAR, [SUBT, WOOD], [SU]), // Powdered Mother of Pearl
  herb(781, 3, ALL_YEAR, [SUBT, WOOD], [SU]), // Salloweed
  herb(782, 3, ALL_YEAR, [RAIN, SUBT], [VW, CY]), // Arrowroot
  herb(783, 3, ALL_YEAR, [WOOD, HAUNT, SWAMP, MTWD], [EVERYWHERE]), // Nightshade
  herb(784, 4, ALL_YEAR, [WOOD, MTWD, SWAMP], [CY, SK, HR]), // Nirnroot
  herb(785, 2, BLOOM, [WOOD], [CY]), // Bergamot
  herb(786, 5, ALL_YEAR, [SWAMP], [BM]), // Hist Sap
  herb(787, 2, ALL_YEAR, [SWAMP], [BM, CY]), // Somnalius Frond
  herb(788, 2, ALL_YEAR, [SWAMP, RAIN], [BM]), // Dragonthorn
  herb(789, 4, ALL_YEAR, [SWAMP], [BM]), // Seriweed
  herb(790, 3, ALL_YEAR, [SWAMP, RAIN], [BM]), // Xthari
  herb(791, 2, ALL_YEAR, [SWAMP], [BM]), // Hist Bulb
  herb(792, 4, ALL_YEAR, [SUBT, RAIN], [EL]), // Springmint
  herb(793, 2, BLOOM, [SUBT, DES2], [EL]), // Blue Poppy
  herb(794, 3, BLOOM, [DES2, SUBT], [EL]), // Arkay's Lash
  herb(795, 2, BLOOM, [SUBT, RAIN], [EL]), // Sugar Daisy
  herb(796, 1, ALL_YEAR, [SUBT, RAIN], [EL, BAY_LAND]), // Turmeric
  herb(797, 4, ALL_YEAR, [RAIN, MTN], [VW, SK]), // Gleamblossom
  herb(798, 3, ALL_YEAR, [RAIN, SWAMP], [VW]), // Fluster Fume
  herb(799, 4, ALL_YEAR, [SWAMP, RAIN], [VW]), // Flytrap
  herb(800, 2, BLOOM, [SWAMP, SUBT], [VW]), // Nereid's Smile
  herb(801, 3, ALL_YEAR, [SUBT, WOOD], [SU]), // Clam Gall
  herb(802, 5, BLOOM, [WOOD], [SU]), // Rose-of-Archon
  herb(803, 2, BLOOM, [SUBT, WOOD, MTN], [SU]), // Sunbird Shrub
  herb(804, 5, ALL_YEAR, [DES, MTN], [HF]), // Jarrin Root
  herb(805, 4, BLOOM, [DES, DES2], [HF]), // Satakal's Blossom
  herb(806, 1, ALL_YEAR, [SUBT, DES], [HF]), // Arabesque Nut
  herb(807, 1, ALL_YEAR, [SUBT, MTN], [HF]), // Angelica
  herb(808, 2, ALL_YEAR, [WOOD, MTWD, HAUNT], [HR]), // Shamrock
  herb(810, 2, ALL_YEAR, [MTN], [HR]), // Echatere Moss
  herb(811, 2, ALL_YEAR, [MTWD], [CY, SK]), // Dragon's Tongue
  herb(812, 2, BLOOM, [WOOD], [CY]), // Foxglove Nectar
  herb(813, 1, BLOOM, [WOOD, MTWD], [CY, SK]), // Lavender
  herb(1608, 1, ALL_YEAR, [WOOD, MTWD], [EVERYWHERE]), // Apple
  herb(1609, 1, ALL_YEAR, [SUBT, RAIN, WOOD], [CY]), // Orange
  herb(1610, 1, ALL_YEAR, [WOOD, MTWD, SWAMP, HAUNT, RAIN], [EVERYWHERE]), // Mushroom
  herb(1611, 1, ALL_YEAR, [MTN, MTWD, WOOD], [EVERYWHERE]), // Egg
]);
/** The plants that grow on trees, by UESP's lore: Daggerfall's twigs, leaves, pine, ginkgo, palm and fig, Forestry's
 *  Resin, the shelf fungi Bungler's Bane and Hypha Facia, Hist Sap, the Arabesque Nut, and the Apple and Orange. A
 *  patch of one stands at one of the forest's trees. */
export const TREE_HERBS = Object.freeze(new Set([8, 9, 14, 27, 29, 31, 653, 741, 751, 786, 806, 1608, 1609]));
const BY_HERB = new Map(HERB_LANDS.map((land) => [land.herb, land]));
/** A herb's land, or null for a template no patch grows. @param {unknown} template @returns {HerbLand | null} */
export const herbLandOf = (template) => BY_HERB.get(/** @type {number} */ (template)) ?? null;
/** Whether a herb grows everywhere on its climates. @param {HerbLand} land */
export const growsEverywhere = (land) => land.homes.includes(EVERYWHERE);
