// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE STORES PAGE of the character sheet's Holdings rail, and the pages of the crafts' STATIONS. A craft's window
// (ui/professions/craftWindow.js) draws a station's page, and the Professions page (ui/professions/professionsPage.js)
// reads this module's words. Online only, and only while the professions are this account's: the host registers its book
// here (`setProfessionsPages`), and a page with nothing behind it is never drawn.
//
// THE STORES PAGE: the materials with their counts, the families to filter by, a search and the sort, and what to do
// with the one picked. THE STATIONS (`STATIONS`, below): each works while the player stands at one, a shop's for its fee
// or a home's for none, and is drawn with the kit it is handed (an element, a divider, a meter).
// ═══════════════════════════════════════════════════════════════════
import { clampCarried, carriedTotal, DEPOSIT_MAX, BAG_WORDS } from '../../net/bagLaw.js';   // BAG1: what a character carries
import { sellableUnits } from '../storesWalled.js';
import { updateRows } from '../keptRows.js';
import {
  trackXpForRank, rankName, PROF_RANK_MAX,
  MATERIAL_FAMILIES, WITHDRAW_MAX, professionName, SMELT_RECIPES, SMELT_MAX, FORGE_FEE,
  withdrawable, stockOf, STOCK_MAX, BURN_RECIPES, SAW_RECIPES, WORKBENCH_FEE, WOODS, CURE_RECIPES, LEATHER_RECIPES,
  WEAVE_RECIPES, SPIN_RECIPES, LINEN, LOOM_FEE, WEAVERS_STOCK, STANDARD_SILK,   // CLOTH-GEMS: the loom's Linen and Wool
  MASON_RECIPES, MASON_FEE, workOpen,   // PROF11: the mason's bench
  JEWEL_FEE,   // PROF10: the jeweller's bench
  ALCHEMY_FEE, ENCHANT_FEE, TRANSMUTE_RECIPES, TRANSMUTER, APOTHECARY_STOCK,   // PROF12: the alchemy and enchanting stations
  STORES_MAX, ARCANE_ESSENCE,   // AUDIT PROF-541 B8: a disenchant's room in the Stores
  smeltRecipe,   // CRAFT1: a chain's works said
  trackOf, disciplinesOf, disciplineName,
  specOf,
  craftLimitOf,   // CRAFT-LIMIT-SAID: the crafter's limit over a track, as the service's decisions bind it
  craftPlaceHoldersOf,
} from '../../net/professionLaw.js';
import { ORE_SURVEYOR } from '../../net/miningPerks.js';
import { xpPct } from '../../net/firmament/firmamentLaw.js';   // CRAFT-LIMIT-SAID: the Firmament's hand on a craft's XP, as the service applies it
import { firmamentStats } from '../../systems/firmamentLive.js';   // CRAFT-LIMIT-SAID: the stars in force
import {
  enchantDiscountPct, DISENCHANTER, disenchantXp, essenceOf,
  piecePoints, ESSENCE_POINTS,   // DISENCHANT-SAID: the station's list made here, and a piece under one Essence said
} from '../../net/alchemyLaw.js';   // PROF12: Enchanting's layer and Disenchanting
import { MIX_SHOWN_FROM, mixToolsOf } from '../../net/mixLaw.js';
import {
  RECIPES, recipeOpen, qualityOdds, qualityMargin, QUALITY_NAMES, HEAT_ACT, takesQuality, rollsQuality, recipeInputs, takesHeartwood, PLANE_ACT, STITCH_ACT,
  GARMENT_DYES, MASONRY_RECIPES, CHISEL_ACT, chiselStrikes, chiselMarkS, SCULPTOR,   // PROF11: the Sculptor's stone and the chisel
  COOKING_RECIPES, dishOf, dishEffectText, dishHand, craftCount, cookXp, panCount, panWindow, HAND_PROVISIONER,   // PROF9: the fire's dishes and the pan
  JEWELCRAFTING_RECIPES, jewelPointsPct, masterworkSpec, gemPlaces, qualitySteps,
  recipeById,   // AUDIT PROF12 E2: a disenchant's XP is its piece's recipe's tier
  counterMade,   // CLOTH-GEMS: the recipes AUDIT 32 S1 judges by their units
  patternsOf,   // CRAFT2: a station lists its patterns, the material chosen from what is held
  isChainArmour,
} from '../../net/recipeLaw.js';
import { SOCKET_KITS_A_PRESS } from '../../net/socketLaw.js';
import { combineXpLine, craftXpLine, dishFirstLine, capLine, paidXp, refineXpLine, refiningXpLine, socketKitXpLine, socketXpLine } from '../craftXpWords.js';   // CRAFT-FIRST-SHOWN: what a craft pays, and its first, said in its box; CRAFT-LIMIT-SAID: as the service credits it
import {
  STATION_TRACKS, CRAFT_TRACKS, stationsOf, trackBar, toNextWords, firstBadge, recipeFirstOwed, workFirstOwed, madeShown,
} from './craftHall.js';   // CRAFT-HALL
import { temperableRecipe, temperCost, temperXp, REFORGE_RANK, REFORGE_ESSENCE, reforgeEssence } from '../../net/temperLaw.js';   // CRAFT4: the temper and the Reforge with Essence
import { affixLine, reforgeCount } from '../../systems/loot/lootRarity.js';   // REFORGE-REPLACE: the reforges a piece has taken - its next price
import { lostGemLines } from '../../systems/specialGems/specialGemWords.js';
import { rerollOdds, spentAffixes } from './gemCraft/rerollOdds.js';
import { drawMasterBox, resetMasterBoxes } from './masterBox.js';
import { dropPresses, keepPress, pressAgain } from './stationPresses.js';
import { actButton, actKey, startActLoop, wantsCalm } from './stationActs.js';
import { drawRefineBox, refineEntry, refiningWord } from './refineBox.js';
import { keepShown, linkGood, makersOf } from './goodsMade.js';
import { numberBox } from '../numberBox.js';
import { dyeSwatch } from './dyeSwatch.js';
import { drawQualityBoxes, oddsAfterSteps } from './qualityBoxes.js';
import { drawGemSockets } from './gemCraft/gemSockets.js';
import { drawGemCards, gemFacts } from './gemCraft/gemCards.js';
import { gemsSet, hasCraftAffixes, kindOfKey, resetGemPicks } from './gemCraft/gemPicks.js';
import { piecePictureNode } from './gemCraft/shownPiece.js';
import { createGrinding } from './gemCraft/grindPanel.js';
import { drawCombineTab } from './gemCraft/combineTab.js';
import { drawKitTab } from './gemCraft/kitTab.js';
import { drawSocketTab } from './gemCraft/socketTab.js';
import { resetSocketPicks, socketPicksOf } from './gemCraft/socketPicks.js';
import { createChipping } from './gemCraft/chipPanel.js';
import { drawUnknownTab, refinePicksOf, resetRefinePicks } from './gemCraft/unknownTab.js';
import { chooseWild } from './gemCraft/wildWindow.js';
import { createStitchAct } from '../../systems/stitchAct.js';
import { createChiselAct } from '../../systems/chiselAct.js';   // PROF11
import { createPanAct } from '../../systems/panAct.js';   // PROF9
import { RRI_CLASSES, customItemClass } from '../../systems/roleplayRealismItems/rriItems.js';   // SMITH-RRI: a mod's weapon, made while its class stands
import { itemLongName } from '../../systems/item/itemInfo.js';   // DISENCHANT-SAID: a piece the station lists, named as the pack names it
import { tradeRefusal } from '../../systems/tradePack.js';   // DISENCHANT-SAID: a piece that may not leave the pack is not the station's (PROF12)
import { isLocked } from '../../systems/item/itemLock.js';   // DISENCHANT-SAID: nor a locked one (PROF5)
import { DYE_NAMES } from '../../characters/dyes.js';
import { isTextEntryTarget } from '../input.js';
import { createHeatAct } from '../../systems/heatAct.js';
import { createPlaneAct } from '../../systems/planeAct.js';
import { material } from '../../net/nodeLaw.js';
import { marksText } from '../../net/marksLaw.js';   // AUDIT 32 R13: "1 Drake", as the Market tab says it
import { chainPlan, chainNeeded, chainYield, storesRoom } from '../../net/chainLaw.js';   // CRAFT1: the works a craft's inputs want first
import { STATION_FEES, workStation } from '../../net/stationLaw.js';
import { accountRefusalText } from '../../net/accountClient.js';
import { getPref } from '../../systems/uiPrefs.js';
import { frameWake, pictureNode } from '../menu/menuGlyphs.js';   // MENU-ORDER: a material's picture, the host's
import { t, localizedText, formatMessage, formatNumber } from '../../systems/textManager.js';   // L10N4: the pages' words in the player's language; the smith's lone metals, Leather, Arrows and All are DFU's own
import { noteFirstUse } from '../../systems/tutorials.js';
import { capturePointer } from '../pointerCapture.js';   // RPT1026-CLIENT: a pad's synthetic pointer is refused a capture, never thrown

/**
 * @typedef {object} ProfPagesBase
 * @property {any} book                                   net/profBook.js - the character's professions
 * @property {(key: string) => string} name               a material's name (systems/professions/profItems.js materialLabel)
 * @property {(key: string, wake: () => void, box?: number) => ({ src: string, w: number, h: number }|null)} [picture]   a material's picture (ui/menu/menuPicture.js), null while made
 * @property {(item: any, wake: () => void, box: number) => ({ src: string, w: number, h: number }|null)} [itemPicture] an item's picture, in the square it is fitted to
 * @property {(key: string, qty: number) => Promise<{ ok: boolean, text: string }>} withdraw   out of the Stores, into the pack
 * @property {() => ({ kind: 'shop'|'home', fee: number }|null)} [forge]   PROF2: the forge the player stands at, or null
 * @property {(recipe: string, count: number, opts?: { clean?: boolean, told?: (text: string) => void }) => Promise<{ ok: boolean, text: string }>} [smelt]   a smelt, its fee paid, or a mason's work, `clean` the chisel's report, `told` what it waits for @property {() => boolean} [refiningTakesFees] whether each work of a craft's refining asks its station's fee too
 * @property {() => Promise<any>} [settle]   the kept withdrawals asked again (the Stores page opened)
 * @property {(recipe: string, opts: { clean: boolean, heartwood?: boolean, dye?: number|null, gems?: readonly string[], chooseWild?: (data: any) => Promise<number[]|null>, master?: readonly string[], run?: number, told?: (text: string) => void }) => Promise<{ ok: boolean, text: string }>} [craft]
 *   a craft at its recipe's station, `gems` the gems set in it, and `chooseWild` asks for the affixes of those that roll Wild; `run` is how many crafts it begins, and `told` hears what it waits for
 * @property {ReturnType<typeof import('../../scenes/socketBenchHost.js').createSocketBench>} [sockets] the pack's pieces that take sockets, its Socket Kits, and a try with either @property {ReturnType<typeof import('../../scenes/refineBenchHost.js').createRefineBench>} [refining] the pack's Unknown Gems and special gems, an opening, and a trade of three for one @property {ReturnType<typeof import('../../systems/gemBenchSounds.js').createGemBenchEar>} [benchEar] what the bench sounds with beside the wheel
 * @property {(wake?: () => void) => boolean} [gemsOpen] whether gems can be set in a craft, and combined; `wake` told once if the answer is still to come
 * @property {(wake?: () => void) => boolean} [chainArmourOpen] whether the stations make mail, Brigandine and their leathers; `wake` as gemsOpen's
 * @property {(material: string, qty: number, counter?: string) => Promise<{ ok: boolean, text: string }>} [stock] buys a counter's stock: the smith's, the furnisher's or, at the tailor's loom, the Weavers' (`counter`)
 * @property {() => number} [heatBand]   PROF3: the heat's attribute band (recipeLaw heatBand)
 * @property {() => ({ kind: 'shop'|'home', fee: number, who?: string, yard?: boolean }|null)} [workbench]   PROF4: the workbench the player stands at; CARP-YARD: a joinery's names its carpenter (`who`) and is a yard's (`yard`)
 * @property {() => number} [planeBand]   PROF4: the plane's attribute band (recipeLaw planeBand)
 * @property {() => number} [purse]   AUDIT 30 U13: the gold the player carries - a station's fee the purse cannot meet is
 *   not offered (the heat was struck, and then the smith refused)
 * @property {() => ({ kind: 'shop'|'home', fee: number }|null)} [loom]   PROF7: the loom the player stands at
 * @property {() => number} [stitchBand]   PROF7: the stitch's attribute band (recipeLaw stitchBand)
 * @property {() => 'MensClothing'|'WomensClothing'} [clothing]   PROF7: the clothing the loom shows first - the player's own,
 *   as DFU's Clothing Store shelves it
 * @property {() => (number|null)} [marks]   AUDIT 32 P6: the Marks held (the Bank's book), or null unknown - a counter's
 *   purchase the balance cannot meet is held and said
 * @property {() => boolean} [marksOpen]   AUDIT 32 P6: whether Marks are struck at all - a counter is offered only then
 * @property {() => ({ kind: 'shop'|'home', fee: number }|null)} [mason]   PROF11: the mason's bench the player stands at
 * @property {() => number} [chiselBand]   PROF11: the chisel's attribute band (recipeLaw chiselBand)
 * @property {() => ({ kind: 'fire', fee: number }|null)} [fire]   PROF9: the fire the player stands at (a campfire, a hearth, a
 *   brazier - within C&C's reach of its flame), or null
 * @property {() => number} [panBand]   PROF9: the pan's attribute band (recipeLaw panBand)
 * @property {() => boolean} [skillet]   PROF9: whether the pack holds C&C's Skillet (the pan's window half again)
 * @property {() => number} [cookSteps]   AUDIT PROF-541 K7: the town Apothecary's steps a dish's XP takes here (0 where my guild holds no hall)
 * @property {() => ({ kind: 'shop'|'home', fee: number }|null)} [jeweller]   PROF10: the jeweller's bench the player stands at
 * @property {() => number} [grindBand]   the grinding's attribute band (recipeLaw grindBand)
 * @property {ReturnType<typeof import('../../systems/grindSounds.js').createGrindEar>} [grindEar] what the grinding sounds with
 * @property {(profession: string) => number} [hallSteps]   the quality steps the guild's town halls give a craft here
 * @property {() => ({ kind: 'shop'|'home', fee: number }|null)} [alchemy]   PROF12: the alchemy station the player stands at
 * @property {(keys: string[], tries: number, name: string|null, use?: number[]|null) => Promise<{ ok: boolean, text: string }>} [mix]   a mix, its potions into the pack, `use` the apparatus chosen
 * @property {() => any} [openMixer]   opens the Potion Maker where the world stands (null: it did not open) @property {(press: import('./madeShow.js').MadePress) => void} [showMade] shows what a press made, over the page
 * @property {() => number[]} [apparatus]   the templates of the apparatus the pack holds
 * @property {() => ({ intelligence: number, luck: number })} [mixer]   the mixer's Intelligence and Luck, the mix's preview
 * @property {() => ({ kind: 'shop'|'home', fee: number }|null)} [enchanter]   PROF12: the enchanting station the player stands at
 * @property {() => Array<{ provenance: string, name: string, points: number, essence: number, recipe?: string, loses?: string }>} [disenchantable]   PROF12: the
 *   pack's crafted pieces the enchanting station lists (disenchantableOf), each its points and its Essence (AUDIT PROF12 E2:
 *   and its recipe, the XP's tier) - the pieces it may take apart, and (DISENCHANT-SAID) those whose points make no
 *   Essence, `essence` 0, which the page greys with the reason and the station never takes apart
 * @property {(provenance: string) => Promise<{ ok: boolean, text: string }>} [disenchant]   PROF12: a piece taken apart
 * @property {(where: 'anvil'|'loom') => Array<{ item: any, name: string, recipe: string, quality: number, provenance: string|null }>} [temperable]
 *   CRAFT4: the pack's pieces the station's craft tempers (the smith's at the anvil, the tailor's at the loom), each its
 *   recipe and its quality
 * @property {(offer: { item: any, name: string, recipe: string, quality: number, provenance: string|null }) => Promise<{ ok: boolean, text: string }>} [temper]
 *   CRAFT4: a temper, the step laid on the piece and the station's fee paid
 * @property {() => Array<{ item: any, name: string, tier: string, lines: Array<{ index: number, text: string }> }>} [reforgeable]
 *   CRAFT4: the pack's known Magic and Rare pieces an Enchanter reforges with Essence, each line it may roll
 * @property {(offer: { item: any, name: string, tier: string }, index: number) => Promise<{ ok: boolean, text: string }>} [essenceReforge]
 *   CRAFT4: a line replaced for Arcane Essence (REFORGE-REPLACE: by another kind)
 * @property {(plan: { material: string, qty: number, order: string }[]) => Promise<{ ok: boolean, text: string, kept?: boolean }[]>} [deposit]   BAG1:
 *   a material's carried units into the Stores; FB1020c ONE-SAVE: a plan of put-ins in one save, one answer each, in order
 * @property {() => string | null} [race]   the crafter's race (races.js key): an Orc's anvil rolls on a wider margin
 * @property {() => boolean} [inTown]   BAG1: whether the Stores are reached here - in a town, indoors or out
 * @property {(key: string) => number} [room]   BAG1: how many more units of a material the bag and the pack can take
 * @property {(key: string) => number} [carriedHeld]   BAG1: how many units of a material the bag and the pack hold
 * @property {() => string[]} [heldKeys]   UNCOUNTED: every material the bag, the pack and the wagon hold an item of
 * @property {() => ({ has: boolean, kg: number, max: number, count?: number })} [bag]   BAG1: the Materials Bag - held, its load and
 *   its limit (AUDIT2: and how many pieces its list holds)
 * @property {() => ({ moved: number, left: number })} [emptyBag]   every piece in the bag into the pack, as much as it carries
 */
let _provider = /** @type {ProfPagesProvider|null} */ (null);
/** @typedef {ProfPagesBase & import('./profScrollPress.js').ScrollPresses} ProfPagesProvider */
/** BAG-CRAFT (FIELD BUGS 2026-10-09d, Mac: "I just want players to also be able to craft from their inventory, not just
 *  the store"): WHAT A STATION MAY WORK OF A MATERIAL - every station's read, one home: the book's `workable` (the Stores,
 *  and the bag, the pack and the wagon counted or not - net/profBook.js); a book that has none answers its `held`. */
const workOf = (/** @type {any} */ book, /** @type {string} */ k) => (typeof book?.workable === 'function' ? book.workable(k) : book.held(k));
/** The host's book, or null to take the pages down (offline, a closed switch, the host gone). */
export function setProfessionsPages(p) { _provider = p ?? null; }
/** The host's book, for the Potion Maker (ui/professions/potionMixer.js): null while the pages are down. */
export const professionsProvider = () => _provider;
/** Whether the pages stand: a book, and the professions this account's. */
export const profPagesShown = () => !!_provider && _provider.book?.state?.open === true;
/** AUDIT 29 B2: whether a Forge works here - the professions the account's (the pages shown). A home's Forge station is
 *  offered, and sold, only while it does: its 50,000 gold bought a piece that did nothing offline, or for an account the
 *  switch had not opened to. CLASSIC-PAGES: on either skin - the Stores page opens on the classic skin too
 *  (ui/pauseDoor.js openPauseFlow), where AUDIT 29 B2 held the classic skin out because its pause had no pages. */
export const forgeOffered = () => profPagesShown();
/** What a Forge station says when it cannot be worked here. */
export const FORGE_COLD_LINE = 'The forge is cold. Smelting is done online.';
/** L10N4: the cold lines in the player's language - the constants stay the English the tests compare against. */
export const forgeColdLine = () => t('prof.page.cold.forge', FORGE_COLD_LINE);
/** PROF4 (bible/06-Systems/Professions-Arc.md 25): the home stations the Stores page works - the forge and the workbench -
 *  offered, sold and worked only where it is (forgeOffered's gate, AUDIT 29 B2). */
export const PROF_STATIONS = Object.freeze(['forge', 'workbench', 'loom', 'mason', 'jeweller']);   // PROF7: the loom; PROF11: the mason's bench; PROF10: the jeweller's
export const WORKBENCH_COLD_LINE = 'The workbench is bare. Carpentry is done online.';
export const LOOM_COLD_LINE = 'The loom is still. Outfitting is done online.';
export const MASON_COLD_LINE = 'The mason\'s bench is idle. Masonry is done online.';   // PROF11
export const JEWEL_COLD_LINE = 'The jeweler\'s bench is bare. Jewelcrafting is done online.';   // PROF10
export const stationColdLine = (station) => (station === 'workbench' ? t('prof.page.cold.workbench', WORKBENCH_COLD_LINE) : station === 'loom' ? t('prof.page.cold.loom', LOOM_COLD_LINE)
  : station === 'mason' ? t('prof.page.cold.mason', MASON_COLD_LINE) : station === 'jeweller' ? t('prof.page.cold.jeweller', JEWEL_COLD_LINE) : forgeColdLine());
/** L10N4: a frozen row `[id, label]` whose label is read when it is read (in the player's language) - the shape the
 *  rails and the pins destructure. */
const wordRow = (id, label) => {
  const row = [id];
  Object.defineProperty(row, 1, { enumerable: true, get: label });
  return Object.freeze(row);
};
/** STATION-DOOR (bible/01-Overview/bugs/Field-Bugs-2026-10-11f.md): the home stations whose press opens Daggerfall's maker AND
 *  whose profession's act is this page's - each the act's word, as the press's chooser offers it beside the maker. An
 *  alchemy station's maker is its act: online the Potion Maker mixes (ui/professions/potionMixer.js). */
export const STORES_ACT_STATIONS = Object.freeze({ enchant: 'Disenchant' });
/** AUDIT HORIZONTAL A7: the press's chooser's option for that act, in the player's language ('' for any other station). */
export const stationActLabel = (/** @type {string} */ kind) => (kind === 'enchant' ? t('prof.page.stationAct.disenchant', '2 - Disenchant') : '');
/** The rail's rows the pages add: the Professions page, and the Stores. The crafts have windows of their own. */
export const PROF_PAGE_SECTIONS = Object.freeze([
  wordRow('professions', () => t('prof.page.rail.professions', 'Professions')),
  wordRow('stores', () => t('prof.page.rail.stores', 'Stores')),
]);
/** The pages on the Stats rail. The rest (the Stores) are on the Holdings rail. */
export const PROF_STATS_PAGES = Object.freeze(['professions']);

/** What a door to a craft's window starts with; the station follows, a key of STATIONS. */
const CRAFT_DOOR = 'craft:';
/** The door to the window of the craft worked at a station. A forge's opens on its anvil. @param {string} kind the station */
export const stationDoorAt = (kind) => `${CRAFT_DOOR}${kind === 'forge' ? 'anvil' : kind}`;
/** The station a door names, or null for any other door. @param {unknown} at */
export function stationOfDoor(at) {
  const station = typeof at === 'string' && at.startsWith(CRAFT_DOOR) ? at.slice(CRAFT_DOOR.length) : '';
  return Object.hasOwn(STATIONS, station) ? station : null;
}
/** The stations the player stands at, each by the one its craft's window opens on. */
export const stationsHere = () => LANDINGS.filter((station) => placeOf(station));
/** Where the Professions key leads: to a craft's window where only that craft is worked here, else to the Professions
 *  page, which opens any of them. */
export function professionsKeyAt() {
  const here = stationsHere();
  return new Set(here.map((station) => STATION_TRACKS[station])).size === 1 ? stationDoorAt(here[0]) : 'professions';
}

/** The Stores page's filter, search, sort, the material chosen and the quantity to withdraw. */
const _stores = { family: null, query: '', sort: 'tier', picked: null, qty: 1, word: null, benchWord: null, busy: false, settledAt: -Infinity };
/** BAG1: the Stores page's own words for a carrying book. */
export const BAG_PAGE_WORDS = Object.freeze({
  noBag: 'You have no Materials Bag: what you gather goes into your pack. Every General Store sells one.',
  // AUDIT2 BAG1 U11: the pack takes what the bag has no room for too, and a deposit takes from the wagon last
  takenNote: 'A material you take out goes into your Materials Bag, then your pack. Put it back from your bag, pack or wagon in any town.',
  /** AUDIT FB1031 III I2: the bench bar draws it too (STORES-AT-BENCH), so it is the catalog's */
  get allIn() { return t('prof.page.stores.allIn', 'Put everything in'); },
  /** AUDIT2 BAG1 H1/U2: the bag emptied into the pack - the classic inventory draws no bag, and a food rotted in it held it */
  emptyBag: 'Empty your bag into your pack',
  emptied: (moved, left) => `${moved.toLocaleString('en-US')} moved into your pack.${left > 0 ? ` ${left.toLocaleString('en-US')} stay in your bag: your pack can carry no more.` : ''}`,
  /** AUDIT2 BAG1 U1: a material whose Stores are full, passed over by Put everything in without asking */
  storesFull: 'Your Stores can\'t hold any more of it.',
  /** FB1020c ONE-SAVE: a put-in the counting-house has not answered yet - its goods out of the bag, asked again later (the
   *  world host's BAG_DEPOSIT_KEPT_TEXT, this its one home) */
  kept: 'The counting-house is slow to answer. Your goods are on their way to the Stores.',
  /** AUDIT BAG1: what went in, and each material that would not with its reason - a refusal partway said only itself, and
   *  the units that had gone in were never said; `stop` the counting-house's silence, which ends the run */
  allInDone: (n, refused = [], stop = null) => [
    t('prof.page.stores.allInDone', '{n, number} put in the Stores.', { n }),
    ...refused.map((r) => `${r.name}: ${r.text ?? t('prof.page.stores.notPutIn', 'not put in.')}`),
    ...(stop ? [stop] : []),
  ].join(' '),
  /** UNCOUNTED (FIELD BUGS 2026-10-09c, "Some ingredients won't let you store them": Troll's Blood and Orc's Blood from a
   *  dungeon, and what a friend was traded): units held that the service never handed out (law 3) - a card's split, and
   *  the picked bar's why. The page listed none of them and said nothing. */
  uncountedSplit: (n) => `${n.toLocaleString('en-US')} loose`,
  /** LOOT-LOOSE (FIELD BUGS 2026-10-15c, "a lot of alchemy and some other ingredients when looted from a dungeon are
   *  unstorable"; Mac: "Store as loose"): Put in takes them now - as loose, a station's alone (BAG-CRAFT's origin). */
  uncounted: 'Materials you loot, buy at a shop or get from another player go into your Stores as loose goods. Crafting stations can use them, but writs, guild Stores and the market only take what you gathered.',   // BAG-CRAFT: a station's put-in takes it, loose
});
/** AUDIT2 BAG1 U1: how many more units of a row's material the Stores take - their bound less what they hold, every
 *  origin (the deposit's own decision, server-account/src/professions.js depositStores). */
export const storesRoomOf = (book, row) => Math.max(0, (book?.state?.caps?.stores ?? STORES_MAX) - ((row?.own | 0) + (row?.bought | 0) + (row?.gold | 0) + (row?.loose | 0)));   // AUDIT BAG-CRAFT A1: every origin fills it
/** BAG1: the page's rows for a carrying book - every material the Stores hold or the character carries, each with its
 *  Stores split (`own`, `bought`, `gold`) and `carried`: what the bag and the pack hold of it that the service counts.
 *  UNCOUNTED: and, with `heldKeys` (every material held), `uncounted` - what is held past the count, which no Put in takes. */
export function carryRows(book, carriedHeld, heldKeys = null) {
  const out = new Map();
  for (const [k, s] of book.state.stores) out.set(k, { ...s, carried: 0 });
  for (const k of new Set([...(book.state.carried?.keys?.() ?? []), ...(heldKeys?.() ?? [])])) {
    const held = carriedHeld?.(k) ?? 0;
    const n = carriedTotal(clampCarried(book.carried(k), held));   // every origin, as far as the pack still holds it
    const uncounted = heldKeys ? Math.max(0, held - Math.max(0, n)) : 0;
    if (n <= 0 && uncounted <= 0) continue;
    const row = out.get(k) ?? { material: k, own: 0, bought: 0, carried: 0 };
    row.carried = Math.max(0, n);
    if (uncounted > 0) row.uncounted = uncounted;
    out.set(k, row);
  }
  return out;
}
/** What every craft station's page keeps: the family shown, the pattern picked and what the last was made of (the next
 *  pattern's first choice), the recipe picked, a craft in flight, a counter's purchase or a work in flight, the station's
 *  last word, and its small game. The gems chosen stand in `gems` (gemCraft/gemPicks.js). */
const craftPage = () => ({
  family: '', pattern: /** @type {string|null} */ (null), madeOf: /** @type {string|null} */ (null), picked: /** @type {string|null} */ (null),
  busy: false, crafting: false, word: /** @type {string|null} */ (null), counts: /** @type {Record<string, number>} */ ({}), heartwood: false, ...noGame(),
});
/** What a station that crafts too keeps of its refining: the good picked, its source, and how many of each. */
const refinePicks = () => ({ pattern: /** @type {string|null} */ (null), picked: /** @type {string|null} */ (null), madeOf: /** @type {string|null} */ (null), counts: /** @type {Record<string, number>} */ ({}) });
/** The forge only refines. @type {any} */
const _forge = craftPage();
/** @type {any} */
const _anvil = { ...craftPage(), family: 'weapons' };
/** @type {any} */
const _bench = { ...craftPage(), family: 'staves', refining: refinePicks() };
/** The loom keeps the clothing shown and the dye chosen too. @type {any} */
const _loom = { ...craftPage(), family: 'leather', clothing: null, dye: null, refining: refinePicks() };
/** The jeweler's bench keeps the tab shown, and the gem picked to combine. @type {any} */
const _jewel = { ...craftPage(), tab: 'make', combine: null };
/** The mason's bench: its small game makes a work and its count, or a carving. @type {any} */
const _mason = craftPage();
/** The fire: its small game cooks a dish, by its recipe. @type {any} */
const _cook = craftPage();
/** The alchemy station keeps its transmutations. @type {any} */
const _alchemy = craftPage();
/** PROF12: the enchanting station - the piece pressed once (a disenchant is pressed twice), one in flight and its word. */
const _enchant = { armed: /** @type {string|null} */ (null), busy: false, word: /** @type {string|null} */ (null) };
/** CRAFT4: the temper - the piece in flight, the station its word is (the anvil's or the loom's) and the word; the
 *  Reforge with Essence's piece in flight and its word. */
const _temper = { busy: /** @type {any} */ (null), where: /** @type {string|null} */ (null), word: /** @type {string|null} */ (null) };
const _essReforge = { busy: /** @type {any} */ (null), word: /** @type {string|null} */ (null) };
/** AUDIT 30 U20: the one row a smelt, burn or saw is under way on - its button alone says so. */
let _workingOn = /** @type {string|null} */ (null);
/**
 * AUDIT 32 P2: ONE ACT A PAGE - the station whose act is under way, other than `me`'s, or null. A home with a forge and a
 * loom showed both, and one Space struck the heat AND stitched (two capture listeners on the one document): a craft the
 * player never finished spent its ingot. Every station's Craft waits on the others'.
 * @param {object} me
 */
const handsAt = (me) => (me !== _anvil && (_anvil.act || _anvil.crafting) ? 'anvil' : me !== _bench && (_bench.act || _bench.crafting) ? 'workbench'
  : me !== _loom && (_loom.act || _loom.crafting) ? 'loom' : me !== _mason && (_mason.act || _mason.crafting) ? 'mason'
    : me !== _cook && (_cook.act || _cook.crafting) ? 'fire' : me !== _jewel && (_jewel.act || _jewel.crafting) ? 'jeweller' : null);   // PROF11; PROF9: the fire; PROF10: the jeweller's bench; AUDIT CRAFT1 N1: a craft in flight (its chain's works) holds the hands as its act does
/** What a station says while the hands are at another (`at`, handsAt's). */
const handsLine = (at) => t('prof.page.hands', 'Your hands are at {at, select, anvil {the anvil} workbench {the workbench} loom {the loom} mason {the mason\'s bench} fire {the fire} other {the jeweler\'s bench}}. Finish there first.', { at });
/** AUDIT CRAFT1 F1: whether a craft RUNNING ITS CHAIN is in flight at any bench - the chain may run any station's works,
 *  so no work row is pressed under it (a press would spend what the chain planned on). A craft of what is held keeps
 *  AUDIT 32 P5's word: a station's works stay live under it. */
const chaining = () => [_anvil, _bench, _loom, _mason, _jewel].some((s) => s.crafting && s.chained === true);
/** AUDIT 30 U13: a station's fee the purse cannot meet - its words, or null. `which` the station (L10N4: each its own
 *  sentence: 'forge', 'anvil', 'workbench', 'loom', 'mason', 'jeweller', 'alchemy', 'enchanter'; CRAFT4's 'temperAnvil' and
 *  'temperLoom'). */
function purseShort(station, which) {
  const p = _provider;
  if (!station || station.kind !== 'shop' || !(station.fee > 0) || typeof p?.purse !== 'function') return null;
  const have = p.purse();
  if (have >= station.fee) return null;
  const a = { fee: station.fee, have };
  switch (which) {
    case 'forge': return t('prof.page.purse.forge', 'The smith asks {fee} gold a smelt; you carry {have}.', a);
    case 'anvil': return t('prof.page.purse.anvil', 'The smith asks {fee} gold a craft; you carry {have}.', a);
    case 'workbench': return t('prof.page.purse.workbench', 'The {who, select, carpenter {carpenter} other {furnisher}} asks {fee} gold a craft or a saw; you carry {have}.', { ...a, who: station.who ?? 'furnisher' });   // CARP-YARD: a joinery's carpenter
    case 'loom': return t('prof.page.purse.loom', 'The tailor asks {fee} gold a craft, a cure or a weave; you carry {have}.', a);
    case 'mason': return t('prof.page.purse.mason', 'The mason asks {fee} gold a cut, a mix or a carving; you carry {have}.', a);
    case 'jeweller': return t('prof.page.purse.jeweller', 'The jeweler asks {fee} gold a piece; you carry {have}.', a);
    case 'alchemy': return t('prof.page.purse.alchemyMix', 'The alchemist asks {fee} gold a mix; you carry {have}.', a);
    case 'temperAnvil': return t('prof.page.purse.temperAnvil', 'The smith asks {fee} gold a temper; you carry {have}.', a);   // CRAFT4
    case 'temperLoom': return t('prof.page.purse.temperLoom', 'The tailor asks {fee} gold a temper; you carry {have}.', a);
    default: return t('prof.page.purse.enchanter', 'The enchanter asks {fee} gold a piece; you carry {have}.', a);
  }
}
/** What a Stores material of the smith's stock says in place of a withdrawal. */
export const STOCK_STAYS_LINE = 'It stays at the bench for the anvil and the workbench to use.';   // PROF4: a counter's good with no pack form - none since PROF7 registered them all (NO_PACK_FORM empty), kept for a material to come
const stockStaysLine = () => t('prof.page.stores.stockStays', STOCK_STAYS_LINE);
/** SEAT2b part two: what a siege work (the Ram Kit) says in place of a withdrawal - its road is a Siege Camp's writ. */
export const SIEGE_STAYS_LINE = 'Siege works stay in your Stores. Deliver them to your guild\'s Siege Camp with a writ on a Notice Board\'s Work tab.';
const siegeStaysLine = () => t('prof.page.stores.siegeStays', SIEGE_STAYS_LINE);
/** AUDIT PROF12 E1: what Arcane Essence says in place of a withdrawal - it never goes to the pack (NO_PACK_FORM). */
export const ESSENCE_STAYS_LINE = 'Arcane Essence stays in your Stores and can\'t go to your pack.';
/** How much of the Essence a market listing takes. Loose Essence is left out: only stations take it, as its own line says.
 *  @param {number} units @returns {string} */
export const essenceSellsLine = (units) => t('prof.page.stores.essenceSells', 'You can sell {n, number} of it on the Market tab.', { n: units });
/** The Essence card's line: it stays, and how much of it may be sold, said only where some may.
 *  @param {any} pick the Stores row of the Essence */
const essenceStaysLine = (pick) => {
  const stays = t('prof.page.stores.essenceStays', ESSENCE_STAYS_LINE);
  const sellable = sellableUnits(pick);
  return sellable > 0 ? `${stays} ${essenceSellsLine(sellable)}` : stays;
};
/** What setting the heat, the plane and the needle down says. */
const heatDownLine = () => t('prof.page.anvil.down', 'You let the ingot cool; nothing is spent.');
const planeDownLine = () => t('prof.page.bench.down', 'You set the plane down; nothing is spent.');
const needleDownLine = () => t('prof.page.loom.down', 'You set the needle down; nothing is spent.');
/** BAG1: what a material with no pack form says where Withdraw would stand - an essence's, a siege work's, the stock's -
 *  one law for the Stores page and the bag's page beside it (L10N4: in the player's language). */
const staysLine = (pick) => (pick.family === 'essences' ? essenceStaysLine(pick) : pick.family === 'siege' ? siegeStaysLine() : stockStaysLine());
/**
 * AUDIT 32 P12: ESCAPE SETS AN ACT DOWN before it closes the window (AUDIT 31's law: Escape closes a form before the
 * window) - the heat, the plane or the stitch under way let go, nothing spent, and said. It closed the pause window, and
 * the act was dropped silently with the page. True when there was one.
 */
export function setDownProfAct() {
  const games = [[_anvil, heatDownLine], [_bench, planeDownLine], [_loom, needleDownLine], [_mason, chiselDownLine], [_cook, panDownLine], [_jewel, jewelDownLine]];
  for (const [state, said] of games) {
    if (!state.act) continue;
    setGameDown(state, said());
    return true;
  }
  return false;
}
/** Whether an act is under way on the Stores page (the back stack's question). */
export const profActUnderWay = () => !!(_anvil.act || _bench.act || _loom.act || _mason.act || _cook.act || _jewel.act);   // PROF11: the chisel; PROF9: the pan; PROF10: the facet
/** A fresh visit starts plain (the menu calls it with its own reset). */
export function resetProfPages() {
  _stores.word = null; _stores.benchWord = null; _stores.picked = null;
  _stores.qty = 1;
  for (const station of [_forge, _anvil, _bench, _loom, _jewel, _mason, _cook, _alchemy]) {
    endGame(station);
    Object.assign(station, { word: null, picked: null, pattern: null, madeOf: null, counts: {}, heartwood: false, chained: false });
    resetGemPicks(station);
    if (station.refining) station.refining = refinePicks();
  }
  _loom.dye = null; _cook.crafting = false; _jewel.crafting = false; _jewel.tab = 'make'; _jewel.combine = null; resetSocketPicks(_jewel); resetRefinePicks(_jewel);
  _enchant.word = null; _enchant.armed = null;   // PROF12
  resetMasterBoxes();   // MASTER-ART
  for (const station of [_forge, _anvil, _bench, _loom, _mason, _cook, _jewel, _alchemy]) dropPresses(station);
  _stationsPage = null;
}

/** What the Professions page says a harvest earns for each profession PROF1 gathers, by tier - and a craft's
 *  discipline makes (CRAFT3: a merged craft's are its two disciplines', unlocksOf). L10N4: each a function, its words
 *  read when the page is drawn (in the player's language); the smith's lone metals are DFU's own words. */
const UNLOCKS = Object.freeze({
  // a row for each rarity a herb has (net/commonDraws.js HERB_RARITY_WEIGHTS), Common to Fabled
  herbalism: () => [[t('prof.page.unlocks.herbalism1', 'Common herbs and foods'), 1], [t('prof.page.unlocks.herbalism2', 'Uncommon herbs'), 2], [t('prof.page.unlocks.herbalism3', 'Rare herbs'), 3],
    [t('prof.page.unlocks.herbalism4', 'Very rare herbs'), 4], [t('prof.page.unlocks.herbalism5', 'Fabled herbs'), 5]],
  // PROF2: the metals by their tiers (PROF0 4.1), the stone and the dungeons' deep veins
  mining: () => [[t('prof.page.unlocks.mining1', 'Iron, Tin, Zinc, Copper, Lead, Sulphur; quarrying'), 1], [t('prof.page.unlocks.mining2', 'Lodestone, Mercury'), 2], [t('prof.page.unlocks.mining3', 'Silver; the dungeons\' deep veins'), 3],
    [t('prof.page.unlocks.mining4', 'Gold, Moonstone, Dwarven Ore'), 4], [t('prof.page.unlocks.mining5', 'Platinum, Mithril'), 5], [t('prof.page.unlocks.mining6', 'Adamantium, Ebony, Orichalcum'), 6]],
  // PROF4: the woods by their tiers (PROF0 4.2); Smithing's metals and Carpentry's woods by theirs
  logging: () => [[t('prof.page.unlocks.logging1', 'Pine'), 1], [t('prof.page.unlocks.logging2', 'Oak'), 2], [t('prof.page.unlocks.logging3', 'Cherry'), 3], [t('prof.page.unlocks.logging4', 'Teak'), 4],
    [t('prof.page.unlocks.logging5', 'Mahogany'), 5], [t('prof.page.unlocks.logging6', 'Ironwood, Ghostwood'), 6]],
  // AUDIT 30 U19: the Spade is rank 10's. PROF7 (FOUND): that note once swallowed Silver, Elven and Dwarven, and Mithril
  smithing: () => [[t('prof.page.unlocks.smithing1', 'Iron weapons, plate and mail; the Wood-Axe, Pick-Axe, Sickle and Skinning Knife'), 1], [t('prof.page.unlocks.smithing2', 'Steel; the Spade'), 2],
    [localizedText('silver', 'Silver'), 3], [t('prof.page.unlocks.smithing4', 'Elven, Dwarven'), 4], [localizedText('mithril', 'Mithril'), 5], [t('prof.page.unlocks.smithing6', 'Adamantium, Ebony, Orcish; Warforged'), 6],
    [localizedText('daedric', 'Daedric'), 7]],
  carpentry: () => [[t('prof.page.unlocks.carpentry1', 'Pine: staves, bows, arrows, the Basket, a plain single bed'), 1], [t('prof.page.unlocks.carpentry2', 'Oak: tables, chairs, a plain double bed'), 2],
    [t('prof.page.unlocks.carpentry3', 'Cherry: a fancy single bed'), 3], [t('prof.page.unlocks.carpentry4', 'Teak: a fancy double bed'), 4], [t('prof.page.unlocks.logging5', 'Mahogany'), 5],
    [t('prof.page.unlocks.carpentry6', 'Ironwood, Ghostwood: staves and bows'), 6]],
  // PROF7: the hides by their tiers (PROF0 4.4) - DEX-HIDES (FIELD BUGS 2026-10-20h): Daggerfall Enemy Expansion's three
  // with them; Outfitting's leathers, cloths and Brigandine by theirs
  hunting: () => [[t('prof.page.unlocks.hunting1', 'Rat Pelt, Mudcrab Chitin'), 1], [t('prof.page.unlocks.hunting2', 'Bat Leather, Bear Hide, Wolf Pelt, Boar Hide'), 2], [t('prof.page.unlocks.hunting3', 'Tiger Pelt, Spider Silk'), 3],
    [t('prof.page.unlocks.hunting4', 'Scorpion Chitin, Slaughterfish Scales'), 4], [t('prof.page.unlocks.hunting5', 'Harpy Feathers, Dreugh Shell'), 5], [t('prof.page.unlocks.hunting6', 'Dragonling Scale'), 6]],
  // AUDIT 32 R4: the skins by their pelt's tier (the Rat's open at 0, the Bat's, the Bear's, the Wolf's and the Boar's at
  // 10 - DEX-HIDES - the Tiger's at 25),
  // and Standard-bearer's Silk said for what it waits on
  outfitting: () => [[t('prof.page.unlocks.outfitting1', 'Linen clothing; Iron Brigandine; the Rat\'s skins; the Fishing-Net'), 1],
    [t('prof.page.unlocks.outfitting2', 'Cured Leather armor; Steel Brigandine; Wool clothing, rugs and tapestries; the Bat\'s, the Bear\'s, the Wolf\'s and the Boar\'s skins'), 2],
    [t('prof.page.unlocks.outfitting3', 'Silver Brigandine; the Tiger\'s skins'), 3], [t('prof.page.unlocks.outfitting4', 'Elven and Dwarven Brigandine; Silk clothing'), 4],
    [t('prof.page.unlocks.outfitting5', 'Hardened Leather armor; Mithril Brigandine; Standard-bearer\'s Silk clothing (its silk comes with the sieges)'), 5],
    [t('prof.page.unlocks.outfitting6', 'Adamantium, Ebony and Orcish Brigandine'), 6], [t('prof.page.unlocks.outfitting7', 'Daedric Brigandine'), 7]],
  // every haul is Raw Fish - the rank sets its XP (a haul is worked at the rank's own tier); the sea's finds need no rank
  fishing: () => [[t('prof.page.unlocks.fishing1', 'Raw Fish in any water; extra fish from a school; a Black Pearl or a Slaughterfish at sea; a trophy'), 1]],
  // PROF11: the bench's two works by their ranks - the cut Rough Stone's (tier 1), the mix Mortar's (tier 2); the
  // Sculptor's stone decor comes with its card at 100
  masonry: () => [[t('prof.page.unlocks.masonry1', 'Cut Stone, from Rough Stone'), 1], [t('prof.page.unlocks.masonry2', 'Mortar, from Sulphur, Lead and Rough Stone'), 2]],
  // PROF9: the four dishes by their ranks (9.3; recipeLaw DISHES) - a dish's XP follows the rank, not the dish
  cooking: () => [[t('prof.page.unlocks.cooking1', 'Hunter\'s Stew, Fisherman\'s Supper'), 1], [t('prof.page.unlocks.cooking2', 'Orchard Tart'), 2], [t('prof.page.unlocks.cooking6', 'Feast of the Hearth'), 6]],
  // the metals by their ranks (recipeLaw JEWEL_METALS), and the sockets by theirs (socketLaw SOCKET_TRIES)
  jewelcrafting: () => [[t('prof.page.unlocks.jewelcrafting1', 'Silver jewelry'), 1], [t('prof.page.unlocks.jewelcrafting2', 'The first socket of a weapon or armor'), 2],
    [t('prof.page.unlocks.jewelcrafting3', 'Gold jewelry; the socket of an accessory'), 3], [t('prof.page.unlocks.jewelcrafting4', 'The second socket of a weapon or armor'), 4],
    [t('prof.page.unlocks.jewelcrafting5', 'Platinum jewelry'), 5], [t('prof.page.unlocks.jewelcrafting6', 'The third socket of a weapon'), 6]],
  // Alchemy's ladder: mixing from rank 0, and the rank each of an ingredient's effects shows from (mixLaw MIX_SHOWN_FROM),
  // each row its own rank, third
  alchemy: () => [[t('prof.page.unlocks.alchemy1', 'Mixing potions; the first effect of each ingredient'), 1, MIX_SHOWN_FROM[0]],
    [t('prof.page.unlocks.alchemy2', 'The second effect of each ingredient'), 4, MIX_SHOWN_FROM[1]],
    [t('prof.page.unlocks.alchemy3', 'The third effect of each ingredient'), 6, MIX_SHOWN_FROM[2]],
    [t('prof.page.unlocks.alchemy4', 'The fourth effect of each ingredient'), 7, MIX_SHOWN_FROM[3]]],
});
/**
 * CRAFT3: WHAT A TRACK UNLOCKS, by tier - a craft of two disciplines their two lists in one, each line its discipline's
 * name ("Jewelcrafting: Gold pieces"), by the rank it opens at (a discipline's first where two share one).
 * @returns {ReadonlyArray<readonly [string, number]>|null}
 */
export function unlocksOf(track) {
  const of = disciplinesOf(track);
  if (of.length < 2) return UNLOCKS[of[0] ?? track]?.() ?? null;   // L10N4: UNLOCKS' rows are read when asked; a lone discipline's are its own
  return of.flatMap((d, i) => (UNLOCKS[d]?.() ?? []).map(([what, tier]) => ({ what: `${disciplineName(d)}: ${what}`, tier, i })))
    .sort((a, b) => a.tier - b.tier || a.i - b.i).map((u) => Object.freeze([u.what, u.tier]));
}
/** PROF8: how a haul is made, as the page says it. */
export const FISHING_HOW = 'With a Fishing-Net in your pack, fish while standing or swimming in water, or aboard a ship, at any hour. Hold the use key to draw back and release to cast. When the floats dip, press it again. Then hold to raise the band and release to lower it, keeping the net\'s weight inside the band to fill the net. Cast at a rising school for an extra fish.';
/** FIELD BUGS 2026-09-30b (TOOL-SAID): how the other three gathering professions gather, as the page says it - the page
 *  said it for Hunting and Fishing alone, and players used the tools from the pack. TOOL-USE: a tool's Use at the node
 *  (the hotbar's, a quick slot's) is the key's; from the pack it only points the way. */
const GATHER_HOW_HERBALISM = 'Press the use key at a patch of herbs in the wilderness, with a Basket in your pack. Uncommon and rarer herbs also need a Sickle. Some herbs grow on trees. The Sickle and the Basket can be used from your hotbar or quick slots as well. Used from your pack, a tool only tells you where it can be used.';
const GATHER_HOW_MINING = 'Press the use key at a vein of ore or a boulder in the wilderness, or at a vein in a dungeon. You need a Pick-Axe in your pack. The pick can also be used from your hotbar or quick slots. Used from your pack, a tool only tells you where it can be used.';
const GATHER_HOW_LOGGING = 'Press the use key at a tree in the wilderness. You need a Wood-Axe in your pack. Only some trees in each place can be felled each day. The axe can also be used from your hotbar or quick slots. Used from your pack, a tool only tells you where it can be used.';
export const GATHER_HOW = Object.freeze({ herbalism: GATHER_HOW_HERBALISM, mining: GATHER_HOW_MINING, logging: GATHER_HOW_LOGGING });
/** L10N4: how a gathering profession gathers, in the player's language (GATHER_HOW the English). */
export const gatherHow = (id) => (id === 'herbalism' ? t('prof.page.how.herbalism', GATHER_HOW_HERBALISM) : id === 'mining' ? t('prof.page.how.mining', GATHER_HOW_MINING)
  : id === 'logging' ? t('prof.page.how.logging', GATHER_HOW_LOGGING) : '');
/** The ground's law, said on the Mining page: a climate's metals everywhere, the rare ores in their homes
 *  (net/regionalNodes.js), a dungeon's whole table - and where to read it for a place, the world map's ore card. */
export const MINING_GROUND_LINE = 'Veins hold their climate\'s metals everywhere. Rare ores appear only in the lands known for them. Deep veins in dungeons hold any of their ores. Point at ground on the world map to see its ores.';
/** L10N4: MINING_GROUND_LINE in the player's language. */
export const miningGroundLine = () => t('prof.page.how.miningGround', MINING_GROUND_LINE);
/** What the line above means for an Ore Surveyor (net/nodeLaw.js vein `surveyed`): said under it, theirs alone. */
export const MINING_SURVEYOR_LINE = 'As a {name}, you find rare ores twice as often in your veins.';
export const miningSurveyorLine = () => t('prof.page.how.miningSurveyor', MINING_SURVEYOR_LINE, { name: specOf('mining', 100, ORE_SURVEYOR)?.name ?? '' });
/** How Hunting is practised, as the page says it. */
export const huntingHow = () => t('prof.page.how.hunting', 'With a Skinning Knife in your pack, you can skin a creature you killed. Hold the use key at the start of the line and drag the knife along it. Used from your hotbar or a quick slot, the knife is held for you: follow the line with your eyes. The carcass\'s list also lets you search it.');
/** TOOL-SAID: the empty Stores say where their goods come from - a node's act (TOOL-USE: the key's, or the tool's Use
 *  there), never a tool used from the pack. */
/** AUDIT (2026-10-04): the empty Stores on BAG1's page - a carrying book's harvest goes into the bag or the pack, never
 *  straight into the Stores, so STORES_EMPTY_LINE (an older book's, below) said where its goods go wrongly there. */
export const STORES_EMPTY_CARRY_LINE = 'Your Stores are empty. What you gather goes into your Materials Bag or pack. Put it in here in any town.';
export const STORES_EMPTY_LINE = 'Your Stores are empty. What you gather online goes here. Press the use key at an herb patch, a tree, an ore vein, a boulder or a creature you killed, or in water with a net. You can also use the matching tool from your hotbar or a quick slot. Tools used from your pack gather nothing.';   // TOUCH-HOLD: the knife's Use
const storesEmptyLine = () => t('prof.page.stores.empty', STORES_EMPTY_LINE);
const storesEmptyCarryLine = () => t('prof.page.stores.emptyCarry', STORES_EMPTY_CARRY_LINE);
/** How Alchemy is practised, as the Professions page says it: the Potion Maker at an alchemy station, or the pack's own
 *  Mortar and Pestle, from what the Stores, the bag and the pack hold (workOf). */
export const ALCHEMY_HOW = 'Mix potions in the Potion Maker at an alchemy station: Alchemists, Mages Guild halls and your home have one. With a Mortar and Pestle in your pack, you can open it anywhere. Shared effects go into the potion.';
export const fishingHow = () => t('prof.page.how.fishing', FISHING_HOW);
export const alchemyHow = () => t('prof.page.how.alchemy', ALCHEMY_HOW);
/**
 * FB1018D CRAFT-HOWTO (FIELD BUGS 2026-10-18d, the Discord's #bug-reports, MoonGeneral: "for the crafting side of this
 * mechanic i have no clue on how to start it ... when it comes to the crafting skills you no explanation there"): HOW A
 * CRAFT IS PRACTISED, as the page says it - each crafting profession's paragraph where a gathering one's stands
 * (GATHER_HOW, TOOL-SAID), each a function read when the page is drawn (L10N4, UNLOCKS' shape). Alchemy's word is
 * ALCHEMY_HOW's and Enchanting's whole word ENCHANTING_HOW's; this says the rest. The port's own: DFU has no crafting
 * profession (Ledger A, the professions' row). Every claim is the code's:
 * - WHERE: a station is worked in its craft's window (ui/professions/craftWindow.js) while the player stands at it (the
 *   provider's station question): a Weaponsmith's or an Armorer's forge and anvil, a Pawn Shop's or a Gem Store's
 *   jeweller's bench, a Furniture Store's workbench, a General Store's mason's bench, a Clothing Store's loom - or the
 *   home's own (scenes/worldModes.js forgeHere, jewellerHere, workbenchHere, masonHere, loomHere); a joinery's bench
 *   (scenes/world.js workbenchHere, CARP-YARD); any lit fire (professionLaw COOK_FIRE; worldModes cookFireHere).
 * - WHAT: the forge's smelts (professionLaw SMELT_RECIPES - two ore an ingot), the anvil's weapons, armour and tools
 *   (recipeLaw SMITH_RECIPES) and from raw ore its chain's smelts (net/chainLaw.js chainPlan, CRAFT1); the workbench's
 *   saws (SAW_RECIPES) and its staves, bows, arrows and furniture (CARPENTRY_RECIPES); the mason's cut and mix
 *   (MASON_RECIPES - Rough Stone, quarried); the loom's cures (CURE_RECIPES - hides, skinned) and its pieces
 *   (OUTFITTING_RECIPES), its Linen woven from Root Tendrils and its Wool spun from furs (CLOTH-GEMS: WEAVE_RECIPES,
 *   SPIN_RECIPES) or bought (COUNTER_ONLY; WEAVERS_STOCK, at a Clothing Store's loom and the Market tab - and Linen at a
 *   furnisher's counter too, FURNISHER_STOCK: AUDIT FB1018D L1-9), the first-time bonus only the made cloth's (AUDIT 32
 *   S1, judged by the units); a dish's meat, fish, herbs and Basket's food (recipeLaw DISHES), into the pack.
 * - XP: a smelt's (smeltXp) and a piece's (craftXp), a mason's work's (masonXp), a dish's (cookXp) and a brew's, each on
 *   its craft's track (trackOf); a saw and a cure none (`xp: null`).
 */
export const CRAFT_HOW = Object.freeze({
  smithing: () => t('prof.page.how.smith', 'Smith at a forge: Weaponsmiths, Armorers and your home have one. It smelts ore into ingots. Its anvil makes weapons, armor and tools, even from raw ore.'),
  jewelcrafting: () => t('prof.page.how.jewelcrafting', 'Jewelcrafting needs a jeweler\'s bench: Pawn Shops, Gem Stores and your home have one. It makes rings, amulets and other jewelry of Silver, Gold and Platinum, which hold up to three gems.'),
  building: () => t('prof.page.how.building', 'Carpentry needs a workbench: Furniture Stores, joineries and your home have one. It saws logs into planks and makes staves, bows, arrows and furniture. A mason\'s bench, in General Stores and your home, cuts stone and mixes Mortar.'),
  outfitting: () => t('prof.page.how.outfitting', 'Outfitting needs a loom: Clothing Stores and your home have one. It cures hides into leather, weaves Root Tendrils into Linen and spins furs into Wool. It makes leather armor, Brigandine, clothing and furnishings. Weavers sell Linen and Wool too.'),
  provisioning: () => t('prof.page.how.cooking', 'Cook at any lit fire: a campfire, a hearth or a brazier. Stand close to the flame. Dishes use the meat you skin, the fish you net, herbs and Basket finds, and go to your pack.'),
});
/** The potion maker's door (scenes/potionMakerHost.js): whether the professions are this account's, so a classic mix
 *  says it earns no Alchemy experience. False offline or with the pages shut: Daggerfall's maker as it is. */
export const potionMakerDoor = () => profPagesShown();
/** PROF12: how Enchanting is practised, and what its rank takes off the item maker's gold. */
export const ENCHANTING_HOW = (pct) => t('prof.page.how.enchanting', 'Enchanting rises as you break crafted pieces into Arcane Essence at an enchanting station. Mages Guild halls and your home have one. {off, select, yes {The item maker costs you {pct}% less.} other {From Journeyman on, the item maker costs you less.}}',
  { off: pct > 0 ? 'yes' : 'no', pct });   // L10N4: one sentence, its rank's share a select
/** PROF12: ENCHANTING'S LAYER OVER DFU'S ITEM MAKER (9.3) - the share off its gold, percent: online, the professions this
 *  account's, by the Enchanting track's rank (and an Efficient's at 50); none else. The item maker reads it (worldModes). */
export function enchantGoldPct() {
  if (!profPagesShown()) return 0;
  const t = _provider?.book?.track?.('enchanting');
  return enchantDiscountPct(t?.rank ?? 0, t?.specs?.[50] ?? null);
}
/** The line a track's XP makes: "11,900 / 12,250 XP" to the next rank, or the Master's total. CRAFT-LIMIT-SAID (FIELD
 *  BUGS 2026-10-18f): a craft the crafter's limit holds (`limit`, professionLaw craftLimitOf) its ceiling - "26,009 /
 *  26,009 XP - the crafter's limit holds it at rank 50" - where "26,009 / 26,010 XP" read as one XP from rank 51. AUDIT
 *  FB1018f L5-3: only at the rank it is held at (the limit's `rank`) - a third craft at 10 keeps its next rank's figure,
 *  "1,005 / 1,210 XP", where it read "1,005 / 26,009 XP - the crafter's limit holds it at rank 50"; L5-2: and one past its
 *  cap its own XP and rank, "36,000 / 36,000 XP - ... at rank 60", never "36,000 / 26,009 XP - ... at rank 50". */
export function xpLine(track, limit = null) {
  if (track.rank >= PROF_RANK_MAX) return t('prof.page.xpMaster', '{xp, number} XP - Master', { xp: track.xp });
  if (limit?.choose && track.rank >= limit.rank)
    return t('prof.page.xpChoose', '{xp, number} / {cap, number} XP - specialize in it to pass rank {rank}', { xp: track.xp, cap: Math.max(limit.cap, track.xp), rank: limit.rank });
  if (limit?.held && track.rank >= limit.rank) return t('prof.page.xpHeld', '{xp, number} / {cap, number} XP - the crafter\'s limit holds it at rank {rank}', { xp: track.xp, cap: Math.max(limit.cap, track.xp), rank: limit.rank });
  return t('prof.page.xp', '{xp, number} / {next, number} XP', { xp: track.xp, next: trackXpForRank(track.profession, track.rank + 1) });
}
/**
 * A profession's header: its picture and name, its rank, its bar, and its experience.
 * @param {{ el: Function, meter?: (now: number, max: number, tone: string) => HTMLElement }} kit @param {any} book
 * @param {string} profession
 */
export function trackHeader({ el, meter }, book, profession) {
  const track = book.track(profession);
  const limit = craftLimitOf(book.state?.tracks?.values?.() ?? [], profession);
  const head = el('div', 'prof-track');
  const top = el('div', 'prof-track-top');
  const name = el('b', null, professionName(profession));
  name.setAttribute('data-dficon', professionIcon(profession));
  top.append(name, el('span', 'prof-rank', track.rank >= PROF_RANK_MAX ? t('prof.page.master', 'Master 100') : t('prof.page.rankOf', '{rankName} {rank}', { rankName: rankName(track.rank), rank: track.rank })));
  head.append(top);
  const bar = trackBar(track, limit);
  if (meter) head.append(meter(bar.now, bar.max, ''));
  const next = toNextWords(track, limit);
  head.append(el('span', 'prof-track-xp', next ? `${xpLine(track, limit)} · ${next}` : xpLine(track, limit)));
  return head;
}
/** AUDIT HORIZONTAL A2: what the character has made as every page reads it - a craft that takes no more XP named
 *  closed (craftHall.js madeShown), so none of its first-time bonuses is offered. */
export const madeOf = (/** @type {any} */ book) => madeShown(book?.state?.made ?? null, book?.state?.tracks?.values?.() ?? []);
/** CRAFT-HALL: Craft x N's ceiling (section 8's "quick, up to 10"). */
export const CRAFT_TIMES_MAX = 10;
/** CRAFT-HALL: how many crafts of `inputs` the held goods cover, raw goods the chain can refine included, up to `max`.
 *  `isPaid` answers whether the purse pays that many, with the refining they run first (null for none).
 *  @param {readonly { key: string, n: number }[]} inputs @param {any} book @param {number} [max]
 *  @param {(count: number, plan: import('../../net/chainLaw.js').ChainPlan | null) => boolean} [isPaid] */
export function craftsHeld(inputs, book, max = CRAFT_TIMES_MAX, isPaid = () => true) {
  let most = 0;
  for (let count = 1; count <= max; count++) {
    const want = inputs.map(({ key, n }) => ({ key, n: n * count }));
    const plan = craftable(null, (key) => workOf(book, key), want) ? null : chainOf(want, book);
    if ((plan && !plan.ok) || !isPaid(count, plan)) break;
    most = count;
  }
  return most;
}
/** What the works of a craft's refining cost at `place`: a fee each at a shop, where the realm's home takes them.
 *  @param {any} place @param {import('../../net/chainLaw.js').ChainPlan | null} plan */
function refiningFee(place, plan) {
  if (place?.kind !== 'shop' || !plan?.ok || _provider?.refiningTakesFees?.() !== true) return 0;
  return plan.works.reduce((gold, { id }) => gold + (STATION_FEES[/** @type {keyof typeof STATION_FEES} */ (workStation('smelt', { recipe: id }))] ?? 0), 0);
}
/** Whether the purse pays a number of crafts, each its `fee`, and the refining they run first: craftsHeld's question.
 *  @param {any} place @param {number} fee */
const purseHolds = (place, fee) => (/** @type {number} */ count, /** @type {import('../../net/chainLaw.js').ChainPlan | null} */ plan) => {
  const purse = _provider?.purse?.();
  return place?.kind !== 'shop' || typeof purse !== 'number' || purse >= fee * count + refiningFee(place, plan);
};
/** What one craft costs with the refining it runs first, where the refining costs anything; and whether the purse pays it.
 *  @param {HTMLElement} box @param {Function} el @param {any} place @param {number} fee @param {import('../../net/chainLaw.js').ChainPlan | null} plan */
function refiningFeeNote(box, el, place, fee, plan) {
  const isPaid = purseHolds(place, fee)(1, plan);
  const refining = refiningFee(place, plan);
  if (refining > 0) box.append(el('p', `px-note${isPaid ? '' : ' prof-short'}`, t('prof.page.purse.refining', 'With its refining, this costs {fee, number} gold here. You carry {have, number}.', { fee: fee + refining, have: _provider?.purse?.() ?? 0 })));
  return isPaid;
}
/** Asks the host for a press, and hands `done` its answer, or a refusal where the press threw: a station is never left at
 *  work on what has ended. @param {() => any} ask @param {(answer: any) => void} done */
async function pressHost(ask, done) {
  let answer;
  try {
    answer = await ask();
  } catch (error) {
    console.warn('[professions] a station\'s press threw', error);
    answer = { ok: false, text: accountRefusalText('server') };
  }
  done(answer);
}
/** Puts what a work waits for on its station's page. @param {any} state @param {() => void} rerender */
const toldOn = (state, rerender) => (/** @type {string} */ text) => { state.word = text; rerender(); };
/**
 * CRAFT-HALL: Craft x N - repeats Quick craft up to N times and stops at the first refusal. Shown when two or more can
 * be made. Each craft is its own request, so pieces, fees and experience land as for a single craft; the first refines for
 * them all. `once(run)` asks for one craft, the first of `run`.
 * @param {HTMLElement} box @param {Function} el @param {any} state the station's page state @param {() => void} rerender
 * @param {{ ready: boolean, most: number, once: (run: number) => Promise<import('./madeItems.js').MadeAnswer> | undefined }} how
 */
function craftTimes(box, el, state, rerender, { ready, most, once }) {
  if (most < 2 && !state.repeat) return;
  const row = el('div', 'prof-times');
  const n = Math.max(2, Math.min(state.times ?? 2, Math.max(2, most)));
  const go = el('button', 'act', state.repeat ? t('prof.page.times.going', 'Crafting {done} of {of}...', state.repeat) : t('prof.page.times.go', 'Craft x{n}', { n }));
  const qty = numberBox({
    value: n, least: 2, most: Math.max(2, most), isShut: !ready,
    change: (count) => { state.times = count; go.textContent = t('prof.page.times.go', 'Craft x{n}', { n: count }); },   // the button says the count typed
  });
  go.type = 'button';
  go.disabled = !ready || most < 2;
  go.onclick = async () => {
    if (go.disabled || state.repeat) return;
    const want = Math.max(2, Math.min(state.times ?? 2, most));
    state.repeat = { done: 0, of: want };
    state.crafting = true; rerender();
    const answers = [];
    for (let i = 0; i < want; i++) {
      await pressHost(() => once(i === 0 ? want : 1), (answer) => answers.push(answer));
      if (!answers[i]?.ok) break;
      state.repeat = { done: i + 1, of: want }; rerender();
    }
    const done = state.repeat.done;
    state.repeat = null; state.crafting = false;
    state.word = [t('prof.page.times.made', 'Made {done} of {of}.', { done, of: want }), answers.at(-1)?.text ?? ''].filter(Boolean).join(' ');
    rerender();
    showMade(state, answers, want);
  };
  keepPress(state, 'times', go);
  row.append(qty, go);
  box.append(row);
}

/** The crafts its player specializes in, which hold the places past Journeyman, in the tab's order. @param {Map<string, any>} tracks */
export const craftsSpecializedIn = (tracks) => craftPlaceHoldersOf(tracks?.values?.() ?? []);
/** CRAFT-LIMIT-SAID (FIELD BUGS 2026-10-18f): WHAT A STATION'S ACTS ARE PAID UNDER, read as the service pays them - the
 *  crafter's limit over the craft's track, off the book's tracks (professionLaw craftLimitOf; the service's decisions bind
 *  craftXpCap of the same ranks), and the Firmament's percent on its XP (FIRM1: the stars in force; the service scales by
 *  its own firmStatsOf). ui/craftXpWords.js says them. @param {any} book @param {string} id a craft or a discipline */
export const craftPayOf = (book, id) => ({ limit: craftLimitOf(book?.state?.tracks?.values?.() ?? [], id), pct: xpPct(firmamentStats(), trackOf(id)) });
/** CLOTH-GEMS (AUDIT 32 S1 - bible/06-Systems/Professions-Arc.md 50): WHAT KEEPS A CRAFT OF `r` FROM ITS FIRST, as the book
 *  reads it - WOVEN-PAYS (AUDIT WOVEN-PAYS): the silver count of its cloth (net/profBook.js silver - the bolts bought with
 *  silver its stations have not used since; the most of its inputs'), 0 where none stands, whatever the units' origins.
 *  The service's decision reads the same count, and its answer says what it did (`firstPaid`). A book without the count
 *  (an older book) reads none. */
export const silverOf = (book, r) => (!r ? 0 : Math.max(0, ...r.inputs.map((/** @type {{ key: string }} */ i) => (typeof book?.silver === 'function' ? book.silver(i.key) | 0 : 0))));

/** AUDIT 29 C1: a stale state read again - the page drawn again only once a NEW read has answered. The book hands a
 *  read inside its backoff the last answer at once, and redrawing on that drew, found it stale and asked again: a
 *  loop of draws that starved the tab. */
export function readStale(book, rerender) {
  if (!book.stale?.()) return;
  const before = book.state.readAt;
  book.refresh().then(() => { if (book.state.readAt !== before) rerender(); }, () => {});
}
/** The Stores' materials as the page lists them: filtered by family and search, sorted by tier, name or count. */
export function storesRows(stores, { family = null, query = '', sort = 'tier' } = {}, nameOf = (k) => k) {
  const q = String(query ?? '').trim().toLowerCase();
  const rows = [...stores.values()].map((s) => {
    const m = material(s.material);
    return { ...s, name: nameOf(s.material), family: m?.family ?? null, tier: m?.tier ?? 0, value: m?.value ?? 0, total: s.own + s.bought + (s.gold | 0) + (s.loose | 0), carried: s.carried | 0, uncounted: s.uncounted | 0 };   // AUDIT BAG-CRAFT A1: and what a station's put-in brought loose; GOLD-MARKET: what gold bought is held too; BAG1: what is carried beside it; UNCOUNTED: and held past the count
  }).filter((r) => r.total + r.carried + r.uncounted > 0 && (!family || r.family === family) && (!q || r.name.toLowerCase().includes(q)));
  const byName = (a, b) => a.name.localeCompare(b.name);
  rows.sort(sort === 'name' ? byName : sort === 'count' ? (a, b) => (b.total - a.total) || byName(a, b) : (a, b) => (a.tier - b.tier) || byName(a, b));
  return rows;
}

/** A Stores card's split: own, bought and (GOLD-MARKET) bought with gold - "own" alone where nothing was bought. AUDIT
 *  BAG-CRAFT A1: and what a station's put-in brought from the pack, loose. FB1020h ESSENCE-LOOSE: a material with no pack
 *  form (Arcane Essence, a Ram Kit) never came from the pack itself - its loose units were MADE of goods that did (a piece
 *  of them disenchanted, a kit of them built), and say so. */
export function storesSplit(r) {
  const gold = r.gold | 0, loose = r.loose | 0;
  const own = () => t('prof.page.stores.own', '{n} own', { n: r.own }), bought = () => t('prof.page.stores.bought', '{n} bought', { n: r.bought });
  if (!gold && !loose) return r.bought ? `${own()} · ${bought()}` : t('prof.page.stores.ownOnly', 'own');
  const fromPack = () => (withdrawable(r.material) ? t('prof.page.stores.fromPack', '{n} from your pack', { n: loose }) : t('prof.page.stores.fromPackGoods', '{n} made from pack goods', { n: loose }));
  return [r.own ? own() : null, r.bought ? bought() : null, gold ? t('prof.page.stores.boughtGold', '{n} bought with gold', { n: gold }) : null,
    loose ? fromPack() : null].filter(Boolean).join(' · ');
}
/** GOLD-MARKET: what the page says of a material gold bought (Professions-Arc 10.8's wall). */
export const GOLD_GOODS_LINE = 'Bought with gold. It can go to your pack or be sold on the market for gold, but no station, craft, writ or silver sale takes it.';
/** FB1020h ESSENCE-LOOSE: and of one with no pack form (Arcane Essence of a piece bought with gold) - it never goes to the
 *  pack (AUDIT PROF12 E1), so the line no longer says it can. */
export const GOLD_STAYS_LINE = 'Bought with gold, or made from a piece bought with gold. It can be sold on the market for gold, but no station, craft, writ or silver sale takes it.';
const goldGoodsLine = (/** @type {string} */ m) => (withdrawable(m) ? t('prof.page.stores.goldGoods', GOLD_GOODS_LINE) : t('prof.page.stores.goldStays', GOLD_STAYS_LINE));
/** AUDIT BAG-CRAFT A1: what the page says of a material a station's put-in brought from the pack - the stations' wall. */
export const LOOSE_GOODS_LINE = 'From your pack. Stations can use it, or it can go back to your pack. Writs, guilds and sales only take what you gathered or took from your Stores.';
/** FB1020h ESSENCE-LOOSE: and of one with no pack form, made of such goods (Arcane Essence of a piece made from them) -
 *  the stations' wall, its pack never offered. */
export const LOOSE_MADE_LINE = 'Made from goods from your pack. Stations can use it, but writs, guilds and sales only take what you gathered or took from your Stores.';
const looseGoodsLine = (/** @type {string} */ m) => (withdrawable(m) ? t('prof.page.stores.looseGoods', LOOSE_GOODS_LINE) : t('prof.page.stores.looseMade', LOOSE_MADE_LINE));

/**
 * THE STORES PAGE.
 * @param {HTMLElement} detail @param {() => void} rerender
 * @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
export function drawStoresPage(detail, rerender, kit) {
  const p = _provider;
  if (!p) return;
  const { el, divider } = kit;
  const book = p.book;
  readStale(book, rerender);
  // AUDIT 29 C4: a withdrawal kept (its answer lost) is asked again when the Stores are opened - not only at the next read
  // PROF5 (FOUND): a kept craft settles too - `pendingCrafts` had no reader, so a craft whose answer was lost waited for an
  // unrelated withdrawal
  // BAG1: and a deposit whose answer was lost
  if ((book.pendingWithdrawals || book.pendingCrafts || book.pendingDeposits) && p.settle && Date.now() - _stores.settledAt > 30_000) { _stores.settledAt = Date.now(); p.settle().then(rerender, () => {}); }
  const head = el('div', 'prof-storehead');
  const search = el('input', 'prof-search');
  search.type = 'search'; search.placeholder = t('prof.page.stores.search', 'Search'); search.value = _stores.query;
  search.setAttribute?.('data-focus', 'stores-search');
  search.oninput = () => {
    _stores.query = search.value;
    rerender();   // AUDIT 32 P13: the window keeps the caret where the typing left it (P3) - this put it at the end every key
  };
  const sort = el('select', 'prof-sort');
  for (const [v, w] of [['tier', t('prof.page.stores.sortTier', 'Sort by grade')], ['name', t('prof.page.stores.sortName', 'Sort by name')], ['count', t('prof.page.stores.sortCount', 'Sort by count')]]) { const o = el('option', null, w); o.value = v; if (v === _stores.sort) o.selected = true; sort.append(o); }
  sort.onchange = () => { _stores.sort = sort.value; rerender(); };
  head.append(search, sort);
  const fams = el('div', 'prof-families');
  for (const [id, word] of [[null, localizedText('all', 'All')], ...MATERIAL_FAMILIES]) {
    const b = el('button', `prof-family${_stores.family === id ? ' on' : ''}`, word);
    b.type = 'button';
    b.onclick = () => { _stores.family = id; rerender(); };
    fams.append(b);
  }
  detail.append(divider(t('prof.page.stores.title', 'The Stores')), head, fams);
  // BAG1: A CARRYING BOOK's page - what is stored and what is carried, side by side; Take out and Put in, in a town
  if (book.carrying?.() === true) { drawCarryStores(detail, rerender, kit); return; }
  const rows = storesRows(book.state.stores, _stores, p.name);
  const grid = el('div', 'prof-grid');
  if (!rows.length) grid.append(el('p', 'px-note', book.state.stores.size ? t('prof.page.stores.noMatch', 'Nothing in the Stores matches.') : storesEmptyLine()));
  for (const r of rows) {
    const card = el('button', `prof-mat${_stores.picked === r.material ? ' on' : ''}`);
    card.type = 'button';
    card.append(matName(el, r, rerender), el('span', 'prof-count', formatNumber(r.total)), el('span', 'prof-split', storesSplit(r)));
    card.onclick = () => { _stores.picked = r.material; _stores.qty = Math.min(_stores.qty, r.total) || 1; _stores.word = null; rerender(); };
    grid.append(card);
  }
  detail.append(grid);
  const pick = rows.find((r) => r.material === _stores.picked);
  if (pick) {
    const bar = el('div', 'prof-matbar');
    bar.append(el('span', 'prof-matline', t('prof.page.stores.matLine', '{name} x{n}, grade {tier}, {value} silver each', { name: pick.name, n: pick.total, tier: pick.tier, value: pick.value })));
    const qty = numberBox({ value: _stores.qty, most: Math.min(WITHDRAW_MAX, pick.total), change: (count) => { _stores.qty = count; } });
    const go = el('button', 'act primary', _stores.busy ? t('prof.page.stores.sending', 'Sending...') : t('prof.page.stores.withdraw', 'Withdraw to pack'));
    go.type = 'button';
    go.disabled = _stores.busy || !withdrawable(pick.material);   // PROF3: the smith's stock stays at the bench
    go.onclick = async () => {
      if (_stores.busy) return;
      _stores.busy = true; rerender();
      const res = await p.withdraw(pick.material, Math.max(1, Math.min(_stores.qty, pick.total, WITHDRAW_MAX)));
      _stores.busy = false;
      _stores.word = res?.text ?? null;
      rerender();
    };
    if (withdrawable(pick.material)) bar.append(qty, go);   // AUDIT PROF12 E1: no Withdraw offered for a material with no pack form
    detail.append(bar);
    detail.append(el('p', 'px-note', withdrawable(pick.material)
      ? t('prof.page.stores.withdrawNote', 'A withdrawn material becomes an item in your pack and can\'t go back into the Stores. Writs are delivered on a Notice Board\'s Work tab.')
      : staysLine(pick)));   // SEAT2b part two: a siege work's road
    if ((pick.gold | 0) > 0) detail.append(el('p', 'px-note', goldGoodsLine(pick.material)));
    if ((pick.loose | 0) > 0) detail.append(el('p', 'px-note', looseGoodsLine(pick.material)));   // AUDIT BAG-CRAFT A1: an older book's page (another device's put-in)
  }
  if (_stores.word) detail.append(el('p', 'prof-word', _stores.word));
  craftDoors(detail, kit);
}
/** MENU-ORDER (2026-10-12): a material card's name with its picture before it - the item the Stores withdraw it as, the
 *  host's to make (`picture`); none (no data, or not made yet) is the name alone. */
function matName(el, r, rerender) {
  const n = el('b', null, r.name);
  const pic = pictureNode(_provider?.picture?.(r.material, rerender) ?? null, el, 'prof-matpic');
  if (pic) { if (n.prepend) n.prepend(pic); else n.append(pic); }
  return n;
}
/** A station: its name and its picture (ui/menu/menuGlyphs.js), what it asks of the host - first where it is worked, then
 *  what works it - and its page.
 * @typedef {{ name: () => string, icon: string, asks: readonly string[],
 *   draw: (detail: HTMLElement, rerender: () => void, kit: any) => void }} Station */
/** @type {Readonly<Record<string, Station>>} */
const STATIONS = Object.freeze({
  forge: { name: () => t('prof.station.forge', 'Forge'), icon: 'forge', asks: ['forge', 'smelt'], draw: drawForge },
  anvil: { name: () => t('prof.station.anvil', 'Anvil'), icon: 'anvil', asks: ['forge', 'craft'], draw: drawAnvil },
  'temper-anvil': {
    name: () => t('prof.station.temper', 'Temper'), icon: 'temper', asks: ['forge', 'temperable', 'temper'],
    draw: (detail, rerender, kit) => drawTemper(detail, rerender, kit, 'anvil'),
  },
  workbench: { name: () => t('prof.station.workbench', 'Workbench'), icon: 'saw', asks: ['workbench', 'craft', 'smelt'], draw: drawWorkbench },
  mason: { name: () => t('prof.station.mason', 'Mason\'s bench'), icon: 'chisel', asks: ['mason', 'smelt'], draw: drawMasonBench },
  loom: { name: () => t('prof.station.loom', 'Loom'), icon: 'spool', asks: ['loom', 'craft', 'smelt'], draw: drawLoom },
  'temper-loom': {
    name: () => t('prof.station.temper', 'Temper'), icon: 'temper', asks: ['loom', 'temperable', 'temper'],
    draw: (detail, rerender, kit) => drawTemper(detail, rerender, kit, 'loom'),
  },
  jeweller: { name: () => t('prof.page.jewel', 'The Jeweler\'s Bench'), icon: 'ring', asks: ['jeweller', 'craft'], draw: drawJewellerBench },
  fire: { name: () => t('prof.page.fire', 'The Fire'), icon: 'fire', asks: ['fire', 'craft'], draw: drawCookFire },
  alchemy: { name: () => t('prof.page.alchemy', 'The Alchemy Station'), icon: 'flask', asks: ['alchemy', 'mix'], draw: drawAlchemyStation },
  enchant: { name: () => t('prof.page.enchant', 'The Enchanting Station'), icon: 'rune', asks: ['enchanter', 'disenchant', 'disenchantable'], draw: drawEnchantingStation },
});
/** The stations a craft's window can open on from the world, each where its craft's work is made. */
const LANDINGS = Object.freeze(['anvil', 'workbench', 'loom', 'mason', 'jeweller', 'alchemy', 'enchant', 'fire']);
/** The station of this kind that the player stands at, or null. @param {string} station a key of STATIONS */
const placeOf = (station) => /** @type {any} */ (_provider)?.[STATIONS[station].asks[0]]?.() ?? null;
/** Each profession's picture (ui/menu/menuGlyphs.js): a craft's is its station's. */
const PROFESSION_ICONS = Object.freeze({
  mining: 'pickaxe', logging: 'axe', herbalism: 'leaf', hunting: 'bow', fishing: 'fish',
  smithing: 'anvil', jewelcrafting: 'ring', building: 'saw', outfitting: 'spool', provisioning: 'fire', alchemy: 'flask', enchanting: 'rune',
});
/** A profession's picture, by it or by a discipline of it, or null. @param {string} profession @returns {string|null} */
export const professionIcon = (profession) => PROFESSION_ICONS[trackOf(profession)] ?? null;
/** Whether a station is worked from here: the player stands at it, or carries what does its work.
 *  @param {string} station a key of STATIONS */
const isWorkedHere = (station) => !!placeOf(station) || worksWithOwnKit(station);
/** Whether the host answers all that a station asks. @param {string} station a key of STATIONS */
const isHosted = (station) => STATIONS[station].asks.every((ask) => typeof (/** @type {any} */ (_provider)?.[ask]) === 'function');
/**
 * The stations of a craft that the host works, in its window's order. A temper is offered only at its station: it lists
 * the pieces in the pack, and has no word for a player who is away.
 * @param {string} craft @returns {{ id: string, name: string, icon: string, isHere: boolean }[]}
 */
export const craftStations = (craft) =>
  stationsOf(craft)
    .filter(isHosted)
    .map((id) => ({ id, name: STATIONS[id].name(), icon: STATIONS[id].icon, isHere: isWorkedHere(id) }))
    .filter(({ id, isHere }) => isHere || !STATIONS[id].asks.includes('temper'));
/** The crafts worked from here, in the Professions page's order. */
export const craftsHere = () => CRAFT_TRACKS.filter((craft) => craftStations(craft).some((station) => station.isHere));
/** The page the last station was drawn on. */
let _stationsPage = /** @type {HTMLElement|null} */ (null);
/** Turns that page to the one where a good is made, or null where its window turns to none. */
let _openGood = /** @type {((good: import('./goodsMade.js').GoodWanted) => void) | null} */ (null);
/**
 * Shows what a station's press made, over its page, once the page is drawn again after it. Nothing shows where the
 * player left the page while the craft was on its way: the pieces are in the pack, and the station's word says them.
 * @param {any} state the station's page state @param {import('./madeItems.js').MadeAnswer[]} answers one a craft
 * @param {number} [asked] how many crafts the press asked for
 */
function showMade(state, answers, asked = 1) {
  if (!_stationsPage || _stationsPage.isConnected === false) return;
  _provider?.showMade?.({ answers, asked, word: state.word, again: pressAgain(state), page: _stationsPage });
}
/** The station a craft's window opens on: where its work is made, one the player stands at first. @param {string} craft */
export function openingStationOf(craft) {
  const landings = craftStations(craft).filter(({ id }) => LANDINGS.includes(id));
  return (landings.find(({ isHere }) => isHere) ?? landings[0])?.id ?? null;
}
/** The page of one station, in its craft's window (ui/professions/craftWindow.js).
 *  @param {string} station a key of STATIONS @param {HTMLElement} detail @param {() => void} rerender @param {any} kit */
export function drawStation(station, detail, rerender, kit) {
  _stationsPage = detail;
  _openGood = kit.openGood ?? null;
  STATIONS[station].draw(detail, rerender, kit);
}
/**
 * Whether the player's own kit works a station away from one: the pack's Mortar and Pestle opens the Potion Maker
 * anywhere.
 * @param {string} station a key of STATIONS
 */
export function worksWithOwnKit(station) {
  return station === 'alchemy' && mixToolsOf(_provider?.apparatus?.() ?? []).mortar > 0;
}
/** What stands over a station's page: Put everything in, with its answer under it, and the doors to the Stores and to the
 *  Professions page.
 *  @param {HTMLElement} detail @param {() => void} rerender @param {any} kit */
export function drawStoresBar(detail, rerender, kit) {
  const { el } = kit;
  const bar = el('div', 'prof-doors');
  const allIn = putAllButton(kit, rerender, 'benchWord');
  if (allIn) bar.append(allIn);
  const pages = kit.go
    ? [['stores', t('prof.page.crafting.stores', 'Your Stores')], ['professions', t('prof.page.rail.professions', 'Professions')]]
    : [];
  for (const [page, words] of pages) {
    const door = el('button', 'act', words);
    door.type = 'button';
    door.onclick = () => kit.go(page);
    bar.append(door);
  }
  if (bar.children?.length) detail.append(bar);
  if (_stores.benchWord) detail.append(el('p', 'prof-word', _stores.benchWord));
}
/** Forgets what the stations last said, for a craft's window opened again: what was picked is kept. */
export function forgetStationWords() {
  _stores.benchWord = null;
  for (const station of [_forge, _anvil, _bench, _loom, _mason, _cook, _jewel, _alchemy, _enchant, _temper, _essReforge]) station.word = null;
  _enchant.armed = null;
}
/** The doors under the Stores to the crafts worked from here, a button each. @param {HTMLElement} detail @param {any} kit */
function craftDoors(detail, kit) {
  const crafts = kit.openCraft ? craftsHere() : [];
  if (!crafts.length) return;
  const row = kit.el('div', 'prof-doors');
  for (const craft of crafts) row.append(craftDoor(kit, craft));
  detail.append(row);
}
/** The button that opens a craft's window. @param {any} kit @param {string} craft @param {string} [className] */
export function craftDoor(kit, craft, className = 'act') {
  const door = kit.el('button', className, t('prof.page.openCraft', 'Open {profession}', { profession: professionName(craft) }));
  door.type = 'button';
  door.setAttribute('data-dficon', professionIcon(craft));
  door.setAttribute('data-focus', `craft-door-${craft}`);
  door.onclick = () => kit.openCraft(craft);
  return door;
}

/** BAG1: Put everything in - what is carried into the Stores at once, or null when nothing is carried (a book that does
 *  not carry has no put-in). AUDIT BAG1: whatever the filter shows, so a search never hides it. STORES-AT-BENCH: the
 *  Stores page and a craft's window both draw it, each with its own line for the answer (`wordKey`). */
function putAllButton(kit, rerender, wordKey = 'word') {
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const { el } = kit;
  const book = p?.book;
  if (book?.carrying?.() !== true) return null;
  const town = p.inTown?.() === true;
  const all = carryRows(book, p.carriedHeld, p.heldKeys);
  const carriedAny = [...all.values()].some((r) => r.carried + (r.uncounted | 0) > 0);   // LOOT-LOOSE: and the loose
  if (!carriedAny) return null;
  const allIn = el('button', 'act', _stores.busy ? t('prof.page.stores.sending', 'Sending...') : BAG_PAGE_WORDS.allIn);
  allIn.type = 'button';
  allIn.disabled = _stores.busy || !town || !p.deposit;
  if (!town) allIn.title = BAG_WORDS.town;
  allIn.onclick = async () => {
    if (_stores.busy || !p.deposit) return;
    _stores.busy = true; rerender();
    // AUDIT BAG1: a material refused (its Stores full) is said and passed over - the rest still go in; the counting-house
    // silent (a deposit kept) ends the run, its goods on their way
    // FB1020c ONE-SAVE: every put-in planned first, then ONE batch (the provider's deposit - profBook.js depositMany): one
    // save for them all, where a put-in a material each waited on a save of the whole game, in series, every button held
    const refused = [], plan = [];
    for (const r of storesRows(carryRows(book, p.carriedHeld, p.heldKeys), {}, p.name)) {
      // AUDIT2 BAG1 U1: as many as the Stores have room for - a material whose Stores are full is said, never asked
      let room = storesRoomOf(book, r);
      const held = r.carried + (r.uncounted | 0);
      if (held > 0 && room < 1) { refused.push({ name: r.name, text: BAG_PAGE_WORDS.storesFull }); continue; }
      // LOOT-LOOSE: what the service counts by `all` (every origin as it was), then the rest held as loose (`work`)
      for (const [n, order] of /** @type {[number, string][]} */ ([[r.carried, 'all'], [r.uncounted | 0, 'work']])) {
        for (let left = Math.min(n, room); left > 0; left -= DEPOSIT_MAX) {
          const qty = Math.min(left, DEPOSIT_MAX);
          plan.push({ material: r.material, qty, order, name: r.name });
          room -= qty;
        }
      }
    }
    const answers = plan.length ? await p.deposit(plan) : [];
    let moved = 0, stop = null;
    const said = new Set();
    for (const [i, res] of answers.entries()) {
      if (res?.ok) moved += plan[i].qty;
      else if (res?.kept) stop ??= res.text ?? null;
      else if (!said.has(plan[i].material)) { said.add(plan[i].material); refused.push({ name: plan[i].name, text: res?.text ?? null }); }
    }
    _stores.busy = false;
    // AUDIT FB1031 P2: the bench's answer is the Stores page's too, so one followed there mid-flight still reads it
    _stores[wordKey] = _stores.word = BAG_PAGE_WORDS.allInDone(moved, refused, stop);
    rerender();
  };
  return allIn;
}

/**
 * BAG1: THE STORES PAGE FOR A CARRYING BOOK (bible/06-Systems/Materials-Bag.md): the bag's load first (or that there is
 * none, and where one is sold), then every material stored or carried - each card its Stores count and split and what
 * the bag and the pack hold of it - and, for the one picked, TAKE OUT (the Stores into the bag, then the pack, as many as
 * fit) and PUT IN (the bag and the pack into the Stores); both only in a town (`inTown`), where the Stores are kept. Put
 * everything in empties what is carried into the Stores at once. The stations below read both.
 */
function drawCarryStores(detail, rerender, kit) {
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const { el } = kit;
  const book = p.book;
  const town = p.inTown?.() === true;
  const bag = p.bag?.() ?? { has: false, kg: 0, max: 0 };
  detail.append(el('p', 'px-note prof-bagline', bag.has ? `Materials Bag: ${bag.kg.toFixed(1)} / ${bag.max} kg` : BAG_PAGE_WORDS.noBag));
  if (!town) detail.append(el('p', 'px-note', BAG_WORDS.town));
  // AUDIT2 BAG1 H1/U2: THE BAG EMPTIED INTO THE PACK - anywhere, on either skin: the classic inventory draws no bag, and a
  // piece no Put in takes (a food that rotted in it) held the bag loaded for good, never to be sold
  if ((bag.count ?? 0) > 0 && p.emptyBag) {
    const empty = el('button', 'act', BAG_PAGE_WORDS.emptyBag);
    empty.type = 'button';
    empty.disabled = _stores.busy;
    empty.onclick = () => {
      if (_stores.busy) return;
      const r = p.emptyBag?.() ?? { moved: 0, left: 0 };
      _stores.word = BAG_PAGE_WORDS.emptied(r.moved | 0, r.left | 0);
      rerender();
    };
    detail.append(empty);
  }
  const all = carryRows(book, p.carriedHeld, p.heldKeys);
  const rows = storesRows(all, _stores, p.name);
  const allIn = putAllButton(kit, rerender);
  if (allIn) detail.append(allIn);
  const grid = el('div', 'prof-grid');
  if (!rows.length) grid.append(el('p', 'px-note', all.size ? t('prof.page.stores.noMatch', 'Nothing in the Stores matches.') : storesEmptyCarryLine()));
  for (const r of rows) {
    const card = el('button', `prof-mat${_stores.picked === r.material ? ' on' : ''}`);
    card.type = 'button';
    card.append(matName(el, r, rerender), el('span', 'prof-count', r.total.toLocaleString('en-US')),
      el('span', 'prof-split', [r.total ? storesSplit(r) : null, r.carried ? `${r.carried.toLocaleString('en-US')} carried` : null, r.uncounted ? BAG_PAGE_WORDS.uncountedSplit(r.uncounted) : null].filter(Boolean).join(' · ')));
    card.onclick = () => { _stores.picked = r.material; _stores.qty = Math.max(1, Math.min(_stores.qty, Math.max(r.total, r.carried))); _stores.word = null; rerender(); };
    grid.append(card);
  }
  detail.append(grid);
  const pick = rows.find((r) => r.material === _stores.picked);
  if (pick) {
    const bar = el('div', 'prof-matbar');
    bar.append(el('span', 'prof-matline', `${pick.name} - ${pick.total} stored, ${pick.carried} carried - tier ${pick.tier} - ${pick.value} silver each`));
    const room = Math.max(0, p.room?.(pick.material) ?? 0);
    const outMost = Math.min(WITHDRAW_MAX, pick.total, room);
    const inMost = Math.min(DEPOSIT_MAX, pick.carried + (pick.uncounted | 0), storesRoomOf(book, pick));   // AUDIT2 BAG1 U1: and the Stores' room; LOOT-LOOSE: and the loose
    const most = Math.max(1, outMost, inMost);
    const qty = numberBox({ value: _stores.qty, most, change: (count) => { _stores.qty = count; } });
    const run = (fn) => async () => {
      if (_stores.busy) return;
      _stores.busy = true; rerender();
      const res = await fn();
      _stores.busy = false;
      _stores.word = res?.text ?? null;
      rerender();
    };
    const take = el('button', 'act primary', _stores.busy ? 'Sending...' : 'Take out');
    take.type = 'button';
    take.disabled = _stores.busy || !town || outMost < 1 || !withdrawable(pick.material);
    take.title = !town ? BAG_WORDS.town : room < 1 ? BAG_WORDS.noRoom : '';
    take.onclick = run(() => p.withdraw(pick.material, Math.max(1, Math.min(_stores.qty, outMost))));
    const put = el('button', 'act', _stores.busy ? 'Sending...' : 'Put in');
    put.type = 'button';
    put.disabled = _stores.busy || !town || inMost < 1 || !p.deposit;
    put.title = !town ? BAG_WORDS.town : pick.carried + (pick.uncounted | 0) > 0 && inMost < 1 ? BAG_PAGE_WORDS.storesFull : '';
    // LOOT-LOOSE: the counted units first, by `all` (a `work` order moves no gold's), then the loose by `work`
    // FB1020c ONE-SAVE: the two as one batch - one save
    put.onclick = run(async () => {
      const q = Math.max(1, Math.min(_stores.qty, inMost)), counted = Math.min(q, pick.carried);
      const plan = [...(counted > 0 ? [{ material: pick.material, qty: counted, order: 'all' }] : []), ...(q > counted ? [{ material: pick.material, qty: q - counted, order: 'work' }] : [])];
      const answers = (await p.deposit?.(plan)) ?? [];
      const failed = answers.find((res) => !res?.ok);
      const went = answers.reduce((n, res, i) => n + (res?.ok ? plan[i].qty : 0), 0);
      if (failed) return went > 0 ? { ...failed, text: BAG_PAGE_WORDS.allInDone(went, [], failed.text ?? null) } : failed;
      return answers.length > 1 ? { ...answers[1], text: BAG_PAGE_WORDS.allInDone(q) } : answers[0];
    });
    if (withdrawable(pick.material)) bar.append(qty, take, put);
    detail.append(bar);
    // AUDIT2 BAG1 U14: why Take out or Put in is shut, drawn - a title is no word on a touch screen
    if (town && withdrawable(pick.material)) {
      const why = [pick.total > 0 && room < 1 ? BAG_WORDS.noRoom : null, pick.carried + (pick.uncounted | 0) > 0 && inMost < 1 ? BAG_PAGE_WORDS.storesFull : null].filter(Boolean);
      if (why.length) detail.append(el('p', 'px-note prof-why', why.join(' ')));
    }
    if (pick.uncounted > 0) detail.append(el('p', 'px-note prof-why', BAG_PAGE_WORDS.uncounted));   // UNCOUNTED: what Put in makes of them (LOOT-LOOSE)
    detail.append(el('p', 'px-note', withdrawable(pick.material) ? BAG_PAGE_WORDS.takenNote
      : staysLine(pick)));
    if ((pick.gold | 0) > 0) detail.append(el('p', 'px-note', goldGoodsLine(pick.material)));
    if ((pick.loose | 0) > 0) detail.append(el('p', 'px-note', looseGoodsLine(pick.material)));   // AUDIT BAG-CRAFT A1: a carrying book's page
  }
  if (_stores.word) detail.append(el('p', 'prof-word', _stores.word));
  craftDoors(detail, kit);
}

/** What the Stores make of a recipe now: the most it can smelt (every input's units over its need), to SMELT_MAX.
 *  DAEDRIC-SMELT (bible/06-Systems/Professions-Arc.md section 53): and over the Deadlands Embers it spends a unit
 *  (professionLaw workEmbers) where `embers` - the pack's, the book's `embers()` - is known. */
export function smeltable(r, held, embers = null) {
  let n = SMELT_MAX;
  for (const inp of r.inputs) n = Math.min(n, Math.floor(held(inp.key) / inp.n));
  if (r.embers > 0 && Number.isSafeInteger(embers)) n = Math.min(n, Math.floor(embers / r.embers));
  return Math.max(0, n);
}

/** The Deadlands Embers `n` of a work spend, and the pack's where the book holds one: the service's purse is the bound. */
const embersWord = (n, held) => (Number.isSafeInteger(held)
  ? t('prof.page.work.emberHeld', '{n, plural, one {# Deadlands Ember} other {# Deadlands Embers}} ({held})', { n, held })
  : t('prof.page.work.ember', '{n, plural, one {# Deadlands Ember} other {# Deadlands Embers}}', { n }));
/** What a work makes: "Charcoal x2", or the name alone for one. */
const workOut = (name, n) => (n > 1 ? t('prof.page.work.out', '{name} x{n}', { name, n }) : name);
/** "rank 25" - what a recipe or an unlock asks. */
export const rankWord = (rank) => t('prof.page.rankN', 'rank {rank}', { rank });
/** A craft's head: "Iron Longsword - rank 0". */
const craftHead = (name, rank) => t('prof.page.craft.head', '{name} - rank {rank}', { name, rank });
/** A craft's input as the Stores hold it: "Iron Ingot 2 / 3 (2 stored)". */
const inputLine = (name, have, need) => t('prof.page.craft.input', '{name} {have} / {need} ({held} stored)', { name, have: Math.min(have, need), need, held: have });
/** A station's rank: "Smithing 12 (Apprentice)." */
/** The odds a margin rolls on: "Standard 60% | Fine 40%". */
const oddsText = (odds) => odds.map((o, q) => (o ? `${QUALITY_NAMES[q]} ${o}%` : null)).filter(Boolean).join(' | ');
const craftWord = () => t('prof.page.craft.go', 'Craft');
const strikeWord = () => t('prof.page.act.strike', 'Strike');
/** A bench's button while its work is in flight (the mason's, the jeweller's). */
const benchBusyWord = () => t('prof.page.craft.atBench', 'At the bench...');
const quickWord = () => t('prof.page.craft.quick', 'Quick craft');

/**
 * What a station refines. `state` is its page state and `picks` the good chosen (the same, where it only refines), `rank` its
 * profession's for a work that asks one, `notesOf` what to know of a work, `waits` where its goods are short.
 * @typedef {{ state: any, picks: any, place: any, short: string | null, rank?: number, saleOf?: CraftStation['saleOf'],
 *   notesOf?: (work: any, waits: boolean) => string[], isHeld?: boolean, game?: HTMLElement | null,
 *   refine?: (work: any, count: number) => void, quick?: (work: any, count: number) => void }} RefineStation */
/** A good's picture on a card or a tile, the size of a piece's, or null while it is made. @param {string} key @param {Function} el @param {() => void} wake */
const goodPicture = (key, el, wake) => pictureNode(_provider?.picture?.(key, wake, CARD_PICTURE) ?? null, el, 'gem-piece-picture');
/** How a refining work stands: open at the rank, and held for one. @param {any} entry @param {number} rank @param {any} book */
function workStanding({ work, inputs }, rank, book) {
  const held = (/** @type {string} */ key) => workOf(book, key);
  const open = workOpen(work, rank);
  return { open, can: open && smeltable(work, held, book.embers?.() ?? null) > 0, raw: false, share: heldShare(inputs, held) };
}
/**
 * The goods a station refines, as its crafts stand: a card a good, and under them the box of the one picked.
 * @param {HTMLElement} detail @param {any} kit @param {() => void} rerender @param {readonly any[]} works @param {RefineStation} station
 */
function drawRefinery(detail, kit, rerender, works, station) {
  const { el } = kit;
  const { picks, rank = 0 } = station;
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const wake = frameWake(rerender);
  const list = works.map((work) => refineEntry(work, p.name));
  const stand = standings((entry) => workStanding(entry, rank, p.book));
  patternRows(detail, el, list, picks, rerender, { stand, word: (entry, s) => (s.open ? makeWord(s.can, false) : rankWord(entry.rank)), picture: (entry) => goodPicture(entry.work.out, el, wake) });
  const entry = pickedIn(list, picks);
  if (entry) drawGoodBox(detail, kit, rerender, { entry, list, stand }, station);
}
/**
 * The box of the good picked: what it can be made from, what it takes and gives, how many, and Refine.
 * @param {HTMLElement} detail @param {any} kit @param {() => void} rerender
 * @param {{ entry: any, list: readonly any[], stand: (entry: any) => Standing }} chosen @param {RefineStation} station
 */
function drawGoodBox(detail, kit, rerender, { entry, list, stand }, station) {
  const { el } = kit;
  const { state, picks, place, short, rank = 0, saleOf, notesOf, isHeld = false, game = null } = station;
  const { work } = entry;
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const book = p.book;
  const wake = frameWake(rerender);
  const held = (/** @type {string} */ key) => workOf(book, key);
  const embers = () => book.embers?.() ?? null;
  const box = el('div', 'prof-craft');
  detail.append(box);
  box.append(el('b', null, entry.rank ? craftHead(entry.name, entry.rank) : entry.name));
  if (list.some((other) => other !== entry && other.product === entry.product)) box.append(el('b', 'gem-head', t('prof.works.from', 'Made from')));
  materialRow(box, el, list, entry, picks, rerender, stand, !!game, null, {
    picture: ({ inputs }) => goodPicture(inputs[0].key, el, wake),
    note: ({ inputs }) => t('prof.refine.held', '{n} held', { n: held(inputs[0].key) }),
  });
  const each = chainYield(work, (profession) => book.track(profession));
  const drawSums = (/** @type {HTMLElement} */ sums, /** @type {number} */ count) => {
    const takes = el('div', 'prof-refine-part'), gives = el('div', 'prof-refine-part');
    const wanted = Math.max(count, picks.counts[work.id] ?? 1);   // the count asked for, which the goods held may not reach yet
    const goodsTaken = goodsRow(takes, el, work.inputs.map((/** @type {{ key: string, n: number }} */ { key, n }) => ({ key, n: n * count, want: n * wanted })), { state, place, saleOf, making: entry.name }, rerender, wake);
    if (work.embers) {
      const need = work.embers * count, have = embers();
      const line = el('div', `prof-input${have !== null && have < need ? ' prof-short' : ''}`);
      line.append(el('span', null, embersWord(need, have)));
      goodsTaken.append(line);
    }
    const goods = el('div', 'prof-goods'), good = el('div', 'prof-input');
    const picture = pictureNode(p.picture?.(work.out, wake) ?? null, el, 'prof-matpic');
    good.append(...(picture ? [picture] : []), el('span', null, workOut(entry.name, each * count)));
    goods.append(good);
    gives.append(el('b', 'gem-head', t('prof.works.gets', 'You get')), goods);
    sums.append(takes, gives);
    const owed = stand(entry).open ? workFirstOwed(madeOf(book), work) : null;
    const pays = refiningXpLine(work, count, book.track(work.xp)?.rank ?? 0, professionName(work.xp), craftPayOf(book, work.xp), owed);
    if (pays) sums.append(el('p', 'px-note', pays));
  };
  const most = () => (workOpen(work, rank) ? smeltable(work, held, embers()) : 0);
  const smelt = async (/** @type {number} */ count) => {
    if (state.busy || chaining()) return;
    state.busy = true; _workingOn = work.id; rerender();
    await pressHost(() => p.smelt?.(work.id, count, { told: toldOn(state, rerender) }), (res) => {
      state.busy = false; _workingOn = null; state.word = res?.text ?? null;
      rerender();
      showMade(state, [res]);
    });
  };
  const { refine, quick } = station;
  drawRefineBox(box, {
    el, state, counts: picks.counts, work, most, drawSums, game,
    isShut: state.busy || !!state.act || !!short || isHeld || chaining(),   // a craft running its chain may spend what this would
    isBusy: state.busy && _workingOn === work.id,
    notes: notesOf?.(work, most() < 1) ?? [],
    refine: refine ? (count) => refine(work, count) : (count) => void smelt(count),
    quick: quick ? (count) => quick(work, count) : null,
  });
}

/**
 * COUNTER-GATES (AUDIT 2026-10-01 part four): A COUNTER'S BUY, ONE HOME - the loom's AUDIT 32 P6 law for every counter:
 * offered only while Marks are struck, the price held or said before the press (the anvil's and the workbench's offered
 * it whatever the balance, and with Marks shut, and refused it after). `state` the station's page state (its `busy`, its
 * `word`); `who` the counter the button names ('smith', 'furnisher', 'weavers', 'apothecaries' - L10N4: its words the
 * pattern's); `counter` the Weavers' own door, where the stock is theirs.
 * @param {HTMLElement} line
 */
function counterBuy(line, { el, p, state, rerender, key, need, sale, who, counter = null }) {
  if (!p.stock || p.marksOpen?.() === false) return;
  const balance = p.marks?.() ?? null;
  const shortOf = Number.isSafeInteger(balance) && balance < sale.marks * need;
  const buy = el('button', 'act', t('prof.page.buy', 'Buy {n} from {who, select, smith {the smith} furnisher {the furnisher} weavers {the Weavers} other {the Apothecaries}} - {cost} silver', { n: need, who, cost: sale.marks * need }));
  buy.type = 'button';
  buy.disabled = state.busy || shortOf;
  if (shortOf) line.append(el('span', 'prof-split', t('prof.page.buy.hold', 'you hold {balance}', { balance: marksText(balance) })));   // AUDIT 32 R13: "1 Drake"
  buy.onclick = async () => {
    if (state.busy) return;
    state.busy = true; rerender();
    const res = await (counter ? p.stock(key, Math.min(STOCK_MAX, need), counter) : p.stock(key, Math.min(STOCK_MAX, need)));
    state.busy = false; state.word = res?.text ?? null; rerender();
  };
  line.append(buy);
}

/** The Charcoal a smith sells, and the works of a forge: the ingots and the brass, then the logs burnt to Charcoal. */
const CHARCOAL = 'wood:charcoal';
const FORGE_WORKS = Object.freeze([...SMELT_RECIPES, ...BURN_RECIPES]);
/** What the smelter should know of a forge's work: where Charcoal comes from while none is held, and a Daedric Ingot's heart
 *  and ember while they are short. @param {any} work @param {boolean} waits */
const forgeNotes = (work, waits) => [
  ...([work.out, ...work.inputs.map((/** @type {{ key: string }} */ input) => input.key)].includes(CHARCOAL) && workOf(_provider?.book, CHARCOAL) < 1
    ? [t('prof.page.forge.charcoal', 'Steel needs Charcoal. Burn a log here to make it, or buy it from the smith.')] : []),
  ...(work.embers && waits ? [daedricWord()] : []),
];
/**
 * The forge, where ore becomes ingots and logs become Charcoal: a Weaponsmith's or an Armorer's, whose fee is paid a smelt,
 * or the player's own. A smith's also sells the Charcoal that Steel takes.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawForge(detail, rerender, kit) {
  const { el } = kit;
  const p = _provider;
  if (!p?.forge || !p.smelt) return;
  const forge = p.forge();
  const top = stationTop(detail, kit, {
    id: 'forge', state: _forge, place: forge, head: t('prof.page.forge', 'The Forge'), down: '',
    away: t('prof.page.forge.away', 'Smelting is done at a forge: a Weaponsmith\'s or an Armorer\'s ({fee} gold a smelt), or your own home\'s forge.', { fee: FORGE_FEE }),
    here: () => (forge?.kind === 'shop' ? t('prof.page.forge.shop', 'The smith\'s forge - {fee} gold a smelt.', { fee: forge.fee }) : t('prof.page.forge.home', 'Your forge.')),
  });
  if (!top) return;
  drawRefinery(detail, kit, rerender, FORGE_WORKS, {
    state: _forge, picks: _forge, place: forge, short: top.short, notesOf: forgeNotes,
    saleOf: (key) => (key === CHARCOAL ? { sale: stockOf(CHARCOAL), who: 'smith' } : null),
  });
  if (_forge.word) detail.append(el('p', 'prof-word', _forge.word));
}
/** DAEDRIC-SMELT: the Daedric line - what its smelt takes, and where a heart and an ember are won (systems/loot/lootThemes.js
 *  CREATURE_INGREDIENT_THEME, the daedra's hearts; systems/riteChest.js RITE_HEART, the Breach's faithful's chest;
 *  accounts.js EMBERS_EARNED_SQL, the embers the account earned). */
export const DAEDRIC_LINE = 'A Daedric Ingot takes an Ebony Ingot, a Daedra\'s Heart and a Deadlands Ember. Hearts are carried by the daedra you slay and won at Dagon\'s Breaches; embers are won closing the Breaches, slaying Sea Serpents and taking Elite Breach Redoubts, and each one is spent from what your account has won.';
const daedricWord = () => t('prof.page.forge.daedric', DAEDRIC_LINE);

// ─── WHAT THE STATIONS MAKE ─────

/** The first of a workbench's and a loom's lists: what the station refines, by the kinds of gear it makes. */
const REFINING = 'refining';
/** The anvil's families, in its row's order, and the metals a family is made in. */
const toolsWord = () => t('prof.page.family.tools', 'Tools');
export const ANVIL_FAMILIES = Object.freeze([wordRow('weapons', () => t('prof.page.family.weapons', 'Weapons')), wordRow('armour', () => t('prof.page.family.armour', 'Armour')),
  wordRow('tools', toolsWord), wordRow('kits', () => t('prof.page.family.kits', 'Repair Kits'))]);
/** A mod's piece (Roleplay & Realism: Items' two weapons, its mail and its Brigandine) is made only while its class
 *  stands: unregistered, a weapon swings as nothing (fpsWeapon.js weaponTypeForItem). Online it always stands
 *  (onlineLane.js newWeapons). */
const classStands = (r) => !RRI_CLASSES[r.templateIndex] || !!customItemClass(r.templateIndex);
/** The recipes the anvil makes for a family - at a metal where one is named (the tools are Iron's alone). CRAFT2: the anvil lists them as patterns (patternsOf), every metal under its piece. */
export const anvilRecipes = (family, metal = null) => RECIPES.filter((r) => r.profession === 'smithing' && r.family === family && (metal == null || family === 'tools' || r.metal === metal) && classStands(r));
/** A station's list as this player may make it: without the mail and the Brigandine while they are shut, as they are until
 *  the service has answered. @param {readonly any[]} recipes @param {() => void} rerender */
const openList = (recipes, rerender) => (!recipes.some(isChainArmour) || _provider?.chainArmourOpen?.(frameWake(rerender)) === true ? recipes : recipes.filter((r) => !isChainArmour(r)));
/** What a craft spends as this crafter would spend it: a Joiner's half the planks, a Heartwood for one, and its gems.
 *  @param {any} r @param {any} book @param {boolean} heartwood @param {readonly string[]} [gems] their keys in the Stores */
const spendsOf = (r, book, heartwood, gems = []) => recipeInputs(r, { heartwood: heartwood && takesHeartwood(r), joiner: book.track(r.profession)?.specs?.[50] === 'joiner', gems });
/** Whether the Stores make a recipe now - its inputs, or (PROF4) what it would spend (`inputs`). */
export const craftable = (r, held, inputs = r.inputs) => inputs.every((inp) => held(inp.key) >= inp.n);

// ─── CRAFT1: THE CHAIN (bible/06-Systems/Professions-Arc.md 41) ─────

/** CRAFT1: the chain a recipe's inputs want from what is held (net/chainLaw.js) - null where they are held as they stand. */
export function chainOf(inputs, book) {
  // AUDIT CRAFT1 F6: a carrying book's `held` reads the pack, the bag and the wagon each call - once a key a plan
  const seen = new Map();
  const held = (k) => { if (!seen.has(k)) seen.set(k, workOf(book, k)); return seen.get(k); };
  return chainNeeded(inputs, held) ? chainPlan(inputs, held, { track: (prof) => book.track(prof), room: (k) => storesRoom(book.store(k)) }) : null;
}
/** CRAFT1: whether inputs not held as they stand are made from what is (the craft runs the chain first, profBook craft). */
export const fromRaw = (inputs, book) => chainOf(inputs, book)?.ok === true;
/** A recipe row's word: held now, made from raw, or wanting its inputs. */
export const makeWord = (can, raw) => (can ? t('prof.page.craft.canMake', 'can make now') : raw ? t('prof.page.craft.fromRaw', 'can make from raw') : t('prof.page.craft.wants', 'needs materials'));   // L10N4: in the player's language (the recipe rows' words, where CRAFT1 moved them)
/** A work's verb in the chain's words: "smelt Iron Ingot x3". @param {string} id */
const workVerb = (id) => { const v = String(id).split(':')[0]; return ['burn', 'saw', 'cure', 'sew', 'weave', 'spin', 'cut', 'mix'].includes(v) ? v : 'smelt'; };
/**
 * CRAFT1: THE CHAIN SAID under a recipe whose inputs are not held as they stand - the works the craft runs first and the
 * goods they take ("Refined first: smelt Iron Ingot x3, ... - from Iron x6, ..."), or what the bottom of the chain is
 * short of. Answers the plan (null where none is wanted).
 */
export function chainNote(box, el, p, book, inputs) {
  const plan = chainOf(inputs, book);
  if (!plan) return null;
  if (!plan.ok) {
    if (plan.short.length) box.append(el('p', 'px-note prof-short', `Not enough raw materials: short of ${plan.short.map((s) => `${p.name(s.key)} x${s.n}`).join(', ')}.`));
    // AUDIT CRAFT1 F1: the Stores' room - every origin counts against it, the gold-bought units too
    if (plan.full.length) box.append(el('p', 'px-note prof-short', `Your Stores have no room for the ${plan.full.map((s) => p.name(s.key)).join(', ')} it would refine.`));
    return plan;
  }
  const made = new Map();
  for (const w of plan.works) {
    const r = smeltRecipe(w.id);
    if (!r) continue;
    const k = `${workVerb(w.id)} ${p.name(r.out)}`;
    made.set(k, (made.get(k) ?? 0) + w.count * chainYield(r, (prof) => book.track(prof)));
  }
  const raw = plan.spent.filter((s) => !inputs.some((i) => i.key === s.key));
  box.append(el('p', 'px-note prof-chain', `Refined first: ${[...made].map(([k, n]) => `${k} x${n}`).join(', ')}${raw.length ? ` - from ${raw.map((s) => `${p.name(s.key)} x${s.n}`).join(', ')}` : ''}. The refining earns its own experience, and anything left over stays in your Stores.`));
  return plan;
}

// ─── CRAFT2: PATTERNS, NOT A MATRIX (bible/06-Systems/Professions-Arc.md 41) ─────

/**
 * @typedef {{ open: boolean, can: boolean, raw: boolean, share: number }} Standing
 * CRAFT2: a recipe as a station stands it - `open` at the rank, `can` its inputs held as they stand, `raw` made from raw
 * goods (CRAFT1's chain), and `share` the part of its inputs' units held (0 to 1).
 */
/** CRAFT2: a station's standing read once a recipe a draw - `of` the station's own (its spends, its rank, its chain). */
export function standings(/** @type {(r: any) => Standing} */ of) {
  const seen = new Map();
  return (/** @type {any} */ r) => { if (!seen.has(r.id)) seen.set(r.id, of(r)); return /** @type {Standing} */ (seen.get(r.id)); };
}
/** CRAFT2: the part of `inputs`' units `held` holds, 0 to 1. */
export const heldShare = (/** @type {readonly { key: string, n: number }[]} */ inputs, /** @type {(k: string) => number} */ held) => {
  const all = inputs.reduce((n, i) => n + i.n, 0);
  return all > 0 ? inputs.reduce((n, i) => n + Math.min(i.n, Math.max(0, held(i.key))), 0) / all : 0;
};
/** CRAFT2: how far a standing goes - made now 3, from raw 2, open 1, shut 0. */
const reach = (/** @type {Standing} */ s) => (!s.open ? 0 : s.can ? 3 : s.raw ? 2 : 1);
/** The highest-tier first - the table's order among a tier (a pattern stands its materials low first, the Warforged after
 *  the Daedric). */
const byTier = (/** @type {readonly any[]} */ rs) => [...rs].sort((a, b) => b.tier - a.tier);
/**
 * CRAFT2: WHAT A PICKED PATTERN IS MADE OF, chosen from what is held: what the last craft here was made of (`madeOf`)
 * where this pattern is made of it and it can be made, now or from raw; else the highest tier made now, then the highest
 * made from raw; else the open one holding the most of its inputs (the Mithril Longsword for three Mithril Ingots, its
 * leather still to buy); else the last craft's material, else the pattern's first.
 * @param {{ recipes: readonly any[] }} pattern @param {(r: any) => Standing} stand @param {string|null} [madeOf]
 */
export function pickedOf(pattern, stand, madeOf = null) {
  const same = pattern.recipes.find((r) => r.madeOf === madeOf) ?? null;
  if (same && reach(stand(same)) >= 2) return same;
  const top = byTier(pattern.recipes);
  const best = top.find((r) => reach(stand(r)) === 3) ?? top.find((r) => reach(stand(r)) === 2);
  if (best) return best;
  let most = null;
  for (const r of top) if (stand(r).open && stand(r).share > 0 && (!most || stand(r).share > stand(most).share)) most = r;
  return most ?? same ?? pattern.recipes[0];
}
/** CRAFT2: the recipe a pattern's row speaks for - the one that goes furthest (the first of the table's among equals),
 *  or where none is open the lowest rank it asks. */
export function patternLead(/** @type {{ recipes: readonly any[] }} */ pattern, /** @type {(r: any) => Standing} */ stand) {
  let lead = pattern.recipes[0];
  for (const r of pattern.recipes) {
    const a = reach(stand(r)), b = reach(stand(lead));
    if (a > b || (a === 0 && b === 0 && r.rank < lead.rank)) lead = r;
  }
  return lead;
}
/** CRAFT-HALL: the pattern filters from section 8's design. Its "by tier" filter is the material row since CRAFT2 put
 *  every grade of a piece under one pattern. */
export const PATTERN_SHOWS = Object.freeze([wordRow('all', () => localizedText('all', 'All')), wordRow('can', () => t('prof.page.show.can', 'Can make now')),
  wordRow('first', () => t('prof.page.show.first', 'First-time bonus'))]);
/** CRAFT-HALL: 'owed' if any open grade of the pattern still has its first-time bonus, 'made' if none does, null when no
 *  grade is open or nothing is known. */
export function patternFirst(/** @type {{ recipes: readonly any[] }} */ pt, /** @type {(r: any) => Standing} */ stand, /** @type {((r: any) => boolean|null)|null} */ first) {
  if (!first) return null;
  const open = pt.recipes.filter((r) => stand(r).open).map((r) => first(r)).filter((x) => x !== null);
  return !open.length ? null : open.includes(true) ? 'owed' : 'made';
}
/**
 * CRAFT2: THE PATTERNS A STATION LISTS - each piece once whatever it is made of (recipeLaw patternsOf), its word the
 * furthest its materials go (`word` the station's own, of the recipe that goes furthest); picking one chooses what it is
 * made of from what is held (pickedOf). CRAFT-HALL adds the filters and each card's first-time mark.
 * @param {HTMLElement} detail @param {Function} el @param {readonly any[]} list @param {any} state @param {() => void} rerender
 * @param {{ stand: (r: any) => Standing, word: (r: any, s: Standing) => string, locked?: boolean, first?: ((r: any) => boolean|null)|null,
 *   picture?: (r: any) => HTMLElement | null }} how `picture` a card's, in the material last chosen where it is made of it
 */
export function patternRows(detail, el, list, state, rerender, { stand, word, locked = false, first = null, picture }) {
  const patterns = patternsOf(list);
  const known = !!first && list.some((r) => first(r) !== null);
  const show = state.show === 'first' && !known ? 'all' : state.show ?? 'all';
  const shows = el('div', 'prof-shows');
  for (const [id, w] of PATTERN_SHOWS) {
    if (id === 'first' && !known) continue;
    const b = el('button', `prof-show${show === id ? ' on' : ''}`, w);
    b.type = 'button';
    b.disabled = locked;
    b.onclick = () => { state.show = id; rerender(); };
    shows.append(b);
  }
  detail.append(shows);
  const grid = el('div', 'prof-recipes');   // MENU-ORDER: the patterns a grid of cards, not a column of lines
  detail.append(grid);
  const shown = patterns.filter((pt) => {
    if (show === 'can') { const s = stand(patternLead(pt, stand)); return s.can || s.raw; }
    return show !== 'first' || patternFirst(pt, stand, first) === 'owed';
  });
  if (!shown.length) grid.append(el('p', 'px-note', show === 'can' ? t('prof.page.show.noneCan', 'Nothing here can be made from what you hold.') : t('prof.page.show.noneFirst', 'No first-time bonus is left here at your rank.')));
  for (const pt of shown) {
    const lead = patternLead(pt, stand);
    const s = stand(lead);
    const row = el('button', `prof-recipe${state.pattern === pt.id ? ' on' : ''}${s.can || s.raw ? '' : ' prof-locked'}`);
    row.type = 'button';
    row.disabled = locked;
    const shownPicture = picture?.(pt.recipes.find((r) => r.madeOf === state.madeOf) ?? lead);
    row.append(...(shownPicture ? [shownPicture] : []), el('b', null, pt.name), el('span', 'prof-split', word(lead, s)));
    const f = patternFirst(pt, stand, first);
    if (f) row.append(el('span', `prof-first${f === 'made' ? ' made' : ''}`, firstBadge(f === 'owed')));
    row.onclick = () => { const r = pickedOf(pt, stand, state.madeOf); state.pattern = pt.id; state.picked = r.id; state.madeOf = r.madeOf; rerender(); };
    grid.append(row);
  }
}
/** CRAFT-HALL: the owed first-time bonus mark. */
export const FIRST_STAR = '\u2605';
/** CRAFT2: the recipe a station's box is for - the picked one, where it is still of the pattern shown in `list`. */
export const pickedIn = (/** @type {readonly any[]} */ list, /** @type {any} */ state) => list.find((x) => x.id === state.picked && x.product === state.pattern) ?? null;
/**
 * CRAFT2: WHAT THE PICKED PATTERN IS MADE OF, a button each of its materials (none where it is made one way) - the one
 * chosen marked, one that cannot be made now or from raw dimmed, one past the rank naming the rank it asks. CRAFT-HALL:
 * a star where that grade's first-time bonus is owed.
 * @param {HTMLElement} box @param {Function} el @param {readonly any[]} list @param {any} r @param {any} state
 * @param {() => void} rerender @param {(r: any) => Standing} stand @param {boolean} [locked] @param {((r: any) => boolean|null)|null} [first]
 * @param {{ picture: (r: any) => HTMLElement | null, note: (r: any) => string } | null} [tile] a material's picture, and what it gives
 */
export function materialRow(box, el, list, r, state, rerender, stand, locked = false, first = null, tile = null) {
  const made = list.filter((x) => x.product === r.product);
  if (made.length < 2) return;
  const row = el('div', `prof-families prof-metals prof-made${tile ? ' prof-tiles' : ''}`);
  for (const x of made) {
    const s = stand(x);
    const star = s.open && first?.(x) === true ? ` ${FIRST_STAR}` : '';
    const b = el('button', `prof-family${x.id === r.id ? ' on' : ''}${s.can || s.raw ? '' : ' prof-locked'}`, tile ? '' : s.open ? `${x.madeOf}${star}` : `${x.madeOf} - rank ${x.rank}`);
    if (tile) {
      const picture = tile.picture(x);
      b.append(...(picture ? [picture] : []), el('b', null, `${x.madeOf}${star}`), el('span', null, s.open ? tile.note(x) : t('prof.page.material.opens', 'Opens at rank {rank}', { rank: x.rank })));
    }
    b.type = 'button';
    b.disabled = locked;
    b.onclick = () => { state.picked = x.id; state.madeOf = x.madeOf; rerender(); };
    row.append(b);
  }
  box.append(row);
}

// ─── THE SMALL GAMES ─────

/** What a station's page keeps of its small game: the act, the loop that runs it, the nodes it is drawn on, the press its
 *  button and its keys make, and what it makes, bound as it starts because the page may show another recipe by its end.
 *  @returns {{ act: any, loop: any, els: any, press: ((event?: any) => void) | null, making: any }} */
function noGame() {
  return { act: null, loop: null, els: null, press: null, making: null };
}
/** Lets a station's small game go, with its loop and its keys. @param {any} state the station's page state */
function endGame(state) {
  state.loop?.stop();
  Object.assign(state, noGame());
}
/** Sets a small game down: nothing is spent, and the page says so. @param {any} state @param {string} said */
function setGameDown(state, said) {
  state.act?.cancel?.();
  endGame(state);
  state.word = said;
}
/** Runs the small game a page has just drawn, until its last press. `state` keeps its `act`, and in `els` the `surface` it is
 *  drawn on, its `marks`, a pip a press, and `hit`, its button. `press` judges a press made `lead` seconds after the last
 *  frame, null for one that does not count; `presses` are those judged; `key` hears a key in place of the act's own.
 * @param {any} state
 * @param {{ press: (act: any, lead: number) => boolean | null, presses: (act: any) => readonly boolean[],
 *   paint: (act: any, els: any) => void, finish: (clean: boolean) => void,
 *   key?: (event: any, press: (event?: any) => void) => void }} game */
function runGame(state, { press, presses, paint, finish, key = (event, hit) => actKey(event, state.els?.hit, hit) }) {
  const end = () => {
    const clean = state.act.report().clean === true;
    endGame(state);
    finish(clean);
  };
  const draw = () => {
    const { act, els } = state;
    paint(act, els);
    presses(act).forEach((isHit, i) => els.marks?.[i]?.classList.add(isHit ? 'hit' : 'miss'));
  };
  const hit = (/** @type {any} */ event) => {
    if (!state.act || press(state.act, state.loop?.lead(event) ?? 0) === null) return;
    if (state.act.state.done) end();
    else draw();
  };
  state.press = hit;
  state.loop = startActLoop({
    act: () => state.act,
    surface: () => state.els?.surface,
    onGone: () => endGame(state),
    draw: () => {
      if (!state.act.state.done) return draw();
      end();
      return false;
    },
    keys: { keydown: (event) => key(event, hit) },
  });
}
/** A pip for each press of a small game, the ones made marked. @param {Function} el @param {readonly boolean[]} presses @param {number} of
 *  @returns {{ row: HTMLElement, marks: HTMLElement[] }} */
function pipRow(el, presses, of) {
  const row = el('div', 'prof-strikes');
  const marks = Array.from({ length: of }, (_, i) => el('span', `prof-strike${i < presses.length ? (presses[i] ? ' hit' : ' miss') : ''}`, 'o'));
  row.append(...marks);
  return { row, marks };
}
/** The button that sets a small game down. @param {Function} el @param {string} words @param {() => void} setDown */
function setDownButton(el, words, setDown) {
  const button = el('button', 'act', words);
  button.type = 'button';
  button.onclick = setDown;
  return button;
}
/**
 * A small game drawn as a bar: the bands a press lands on, the marker that runs along it, a pip a press, and its buttons.
 * @param {Function} el @param {any} state the station's page state, which keeps the nodes in `els`
 * @param {{ how: string, bands: readonly (readonly [number, number])[], presses: readonly boolean[], of: number, press: string,
 *   setDown: string, onSetDown: () => void, shape?: string }} game `bands` each its start and its width, of the bar's 1
 */
function barPanel(el, state, { how, bands, presses, of, press, setDown, onSetDown, shape = '' }) {
  const panel = el('div', `prof-heat${shape && ` ${shape}`}`);
  const bar = el('div', 'prof-heatbar');
  for (const [left, width] of bands) {
    const band = el('div', 'prof-heatband');
    band.style.left = `${(left * 100).toFixed(1)}%`;
    band.style.width = `${(width * 100).toFixed(1)}%`;
    bar.append(band);
  }
  const marker = el('div', 'prof-heatmark');
  bar.append(marker);
  const { row, marks } = pipRow(el, presses, of);
  const hit = actButton(el, press, (event) => state.press?.(event));
  panel.append(el('span', 'prof-heatword', how), bar, row, hit, setDownButton(el, setDown, onSetDown));
  state.els = { surface: bar, marker, marks, hit };
  return panel;
}
/** Draws a bar's marker at `at` of its length, lit while a press would land. @param {any} els @param {number} at @param {boolean} isIn */
function paintBar({ surface, marker }, at, isIn) {
  marker.style.left = `${(Math.min(1, at) * 100).toFixed(1)}%`;
  surface.classList.toggle('prof-inband', isIn);
}
/** A bar that also glows with its heat, unless the player asked for less motion. @param {boolean} isCalm
 *  @returns {(els: any, heat: number, isIn: boolean) => void} */
const paintHeatBar = (isCalm) => (els, heat, isIn) => {
  paintBar(els, heat, isIn);
  if (!isCalm) els.surface.style.setProperty?.('--heat', heat.toFixed(3));
};

// ─── THE CRAFT STATIONS: THE ANVIL, THE WORKBENCH, THE LOOM AND THE JEWELER'S BENCH ─────

/** What the crafter chose: `gems` by their keys in the Stores, in the order of their places, and the `ore` of a third Socket Kit. @typedef {{ id: string, heartwood: boolean, dye: number | null, gems: readonly string[], ore?: string | null }} CraftAsk */
/** What one station adds to the page that the four share. `place` is where the crafter stands and its fee, `short` why the
 *  purse cannot pay it; `clean` says what a clean act does, `busy`, `start` and `plain` are its button's words; `begin` makes
 *  the small game, `drawAct` draws it, and `isGemGame` marks one that a craft without a gem has not; `saleOf` is what the
 *  counter beside it sells, `notesOf` what to know of a recipe, `dyeOf` and `choices` a garment's dyes.
 * @typedef {{ id: 'anvil'|'workbench'|'loom'|'jeweller', state: any, place: any, profession: string, list: readonly any[], short: string | null, clean: (gems: readonly string[]) => string, busy: string, start: (gems: readonly string[]) => string, begin: (ask: CraftAsk) => void, drawAct: (box: HTMLElement, finish: (clean: boolean, said?: string) => void) => void, isGemGame?: boolean, plain?: string, saleOf?: (key: string) => { sale: any, who: string, counter?: string } | null, notesOf?: (r: any) => string[], dyeOf?: (r: any) => number | null, choices?: (box: HTMLElement, r: any) => void }} CraftStation */
/** The side of a piece's picture on its card and on a material's tile, in the page's pixels. */
const CARD_PICTURE = 40;

/**
 * The top of a station's page: its heading, its craft's track, where the crafter stands, and a fee the purse cannot pay.
 * Away from the station its small game ends and the page says where one is; and Gentle acts switched on under a small game
 * sets it down.
 * @param {HTMLElement} detail @param {any} kit
 * @param {{ id: string, state: any, place: any, head: string, away: string, here: () => string, down: string }} top
 * @returns {{ short: string | null } | null} null away from the station
 */
function stationTop(detail, kit, { id, state, place, head, away, here, down }) {
  const { el, divider } = kit;
  detail.append(divider(head));
  if (!place) {
    endGame(state);
    detail.append(el('p', 'px-note', away));
    return null;
  }
  detail.append(el('p', 'px-note', here()));
  const short = purseShort(place, id);
  if (short) detail.append(el('p', 'px-note prof-short', short));
  if (state.act && getPref('gentleActs') === true) setGameDown(state, down);
  return { short };
}
/** Brings the small game just started into view: it opens at the foot of the craft box, below the page's edge on most
 *  screens. @param {any} state its page state */
const showGame = (state) => globalThis.requestAnimationFrame?.(() => state.game?.scrollIntoView?.({ block: 'center' }));
/** A row of choices, a button each. @param {HTMLElement} box @param {Function} el @param {readonly (readonly any[])[]} choices each its id, its word and the colour that shows it
 *  @param {{ on: any, pick: (id: any) => void, isLocked: boolean, shape?: string }} how */
function choiceRow(box, el, choices, { on, pick, isLocked, shape = 'prof-families' }) {
  const row = el('div', shape);
  for (const [id, word, colour = null] of choices) {
    const button = el('button', `prof-family${on === id ? ' on' : ''}`, colour ? null : word);
    if (colour) {
      const swatch = el('i', 'prof-swatch');
      swatch.style.background = colour;
      button.append(swatch, el('span', null, word));
    }
    button.type = 'button';
    button.disabled = isLocked;
    button.onclick = () => pick(id);
    row.append(button);
  }
  box.append(row);
}
/** The kinds of gear a station makes, a button each. @param {HTMLElement} detail @param {Function} el @param {readonly any[]} families @param {any} state @param {() => void} rerender */
function familyRow(detail, el, families, state, rerender) {
  const pick = (/** @type {string} */ id) => { Object.assign(state, { family: id, picked: null, pattern: null }); rerender(); };
  choiceRow(detail, el, families, { on: state.family, pick, isLocked: !!state.act });
}

/** What the craft door is told of a craft. A gem can roll Wild, and the player then chooses before the piece is made.
 *  @param {CraftAsk} ask @param {boolean} clean @param {(text: string) => void} told hears what it waits for
 *  @param {number} [run] how many crafts it begins */
const craftOptions = ({ heartwood, dye, gems, ore = null }, clean, told, run = 1) => ({
  clean,
  heartwood,
  dye,
  told,
  ...(run > 1 ? { run } : {}),
  ...(ore ? { ore } : {}),
  ...(gems.length ? { gems, chooseWild: (/** @type {any} */ data) => chooseWild(data, _stationsPage) } : {}),
});
/** Asks for a craft, and shows what it made. @param {any} state @param {() => void} rerender @param {CraftAsk} ask @param {boolean} clean @param {string} [said] what its small game says */
async function askCraft(state, rerender, ask, clean, said = '') {
  state.crafting = true;
  rerender();
  await pressHost(() => _provider?.craft?.(ask.id, craftOptions(ask, clean && getPref('gentleActs') !== true, toldOn(state, rerender))), (res) => {
    state.crafting = false;
    state.word = [said, res?.text ?? ''].filter(Boolean).join(' ') || null;
    rerender();
    showMade(state, [res]);
  });
}

/** What a material gives, under its name: how many gems the piece holds, and an accessory's share of points. @param {any} r @param {number} rank the crafter's */
function materialNote(r, rank) {
  if (!hasCraftAffixes(r)) return '';
  const percent = jewelPointsPct(r);
  return percent
    ? t('prof.gem.material.points', '{n, plural, one {# gem} other {# gems}}, +{percent}% points', { n: gemPlaces(r, rank), percent })
    : t('prof.gem.material', '{n, plural, one {# gem} other {# gems}}', { n: gemPlaces(r, rank) });
}
/** The stations that refine goods, and the page state of each. */
const MAKERS = Object.freeze({ forge: _forge, workbench: _bench, loom: _loom, mason: _mason, jeweller: _jewel, alchemy: _alchemy });
/** Where a good is made on this host, and by which works, or null. A work the player cannot do now is none: a gem's while
 *  gems are shut, a mail's leather while mail is. @param {string} key @param {() => void} [wake] */
function goodMakers(key, wake) {
  const made = makersOf(key, (profession) => _provider?.book?.track(profession));
  if (!made || !isHosted(made.station)) return null;
  if (made.station === 'jeweller') return _provider?.gemsOpen?.(wake) === true ? made : null;
  const isMail = _provider?.chainArmourOpen?.(wake) === true;
  const works = made.works.filter((work) => isMail || !LEATHER_RECIPES.includes(work));
  return works.length ? { ...made, works } : null;
}
/**
 * Makes the page where a good is made show it: the good picked, its best source, and as many as the craft is short of.
 * @param {string} key the good's key in the Stores @param {number} need how many the craft takes
 * @returns {{ craft: string, station: string, putBack: () => void } | null} where, and what shows the page as it was;
 *   null for a good that is made nowhere here
 */
export function showGood(key, need) {
  const made = goodMakers(key);
  if (!made) return null;
  const { book, name } = /** @type {ProfPagesProvider} */ (_provider);
  const station = /** @type {keyof typeof MAKERS} */ (made.station);
  const state = MAKERS[station];
  const putBack = keepShown(state);
  state.word = null;
  const shown = { craft: STATION_TRACKS[station], station, putBack };
  if (station === 'jeweller') {
    Object.assign(state, { tab: 'combine', combine: made.works[0].inputs[0].key });
    return shown;
  }
  if (state.refining) state.family = REFINING;
  const picks = state.refining ?? state;
  const track = (/** @type {string} */ profession) => book.track(profession);
  const stand = standings((entry) => workStanding(entry, track(entry.work.xp)?.rank ?? 0, book));
  const { id, work, product, madeOf: source } = pickedOf({ recipes: made.works.map((each) => refineEntry(each, name)) }, stand, picks.madeOf);
  Object.assign(picks, { pattern: product, picked: id, madeOf: source });
  picks.counts[id] = Math.max(1, Math.ceil((need - workOf(book, key)) / chainYield(work, track)));
  return shown;
}
/** The goods a craft spends, each with its picture and how many are held, and a button to buy what is short. One that a
 *  station makes opens that station's page (goodsMade.js linkGood), but not while a small game runs.
 *  @param {HTMLElement} box @param {Function} el @param {readonly { key: string, n: number, want?: number }[]} spends
 *    `want` is how many that page is asked for, where it is more than the `n` shown
 *  @param {Pick<CraftStation, 'state' | 'place' | 'saleOf'> & { takes?: string, making?: string }} station `takes` heads
 *    the row, and `making` names what the goods are for
 *  @param {() => void} rerender @param {() => void} wake */
function goodsRow(box, el, spends, { state, place, saleOf, takes = t('prof.page.craft.takes', 'What it takes'), making = '' }, rerender, wake) {
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const row = el('div', 'prof-goods');
  for (const { key, n, want = n } of spends) {
    const have = workOf(p.book, key);
    const line = el('div', `prof-input${have >= n ? '' : ' prof-short'}`);
    const picture = pictureNode(p.picture?.(key, wake) ?? null, el, 'prof-matpic');
    line.append(...(picture ? [picture] : []), el('span', null, inputLine(p.name(key), have, n)));
    const offer = have < n && place.kind === 'shop' ? saleOf?.(key) : null;
    if (_openGood && !state.act && goodMakers(key, wake)) linkGood(line, el, { key, name: p.name(key), isShort: have < n, open: () => _openGood?.({ key, need: want, making }) });
    if (offer?.sale) counterBuy(line, { el, p, state, rerender, key, need: n - have, ...offer });
    row.append(line);
  }
  box.append(el('b', 'gem-head', takes), row);
  return row;
}
/** The quality a recipe comes out at, and what can still change it. @param {HTMLElement} box @param {Function} el @param {any} r @param {CraftStation} station
 *  @param {{ rank: number, specs: any, gemCraft: import('./gemCraft/gemSockets.js').GemCraft | null, gems: readonly string[] }} crafter */
function qualityPart(box, el, r, { state, clean }, { rank, specs, gemCraft, gems }) {
  const rolled = qualityOdds(qualityMargin(r, rank, _provider?.race?.()), { masterwright: masterworkSpec(specs[100], r) });
  const halls = Math.max(0, Math.trunc(Number(_provider?.hallSteps?.(r.profession)) || 0));
  const steps = qualitySteps(r, { spec50: specs[50], heartwood: state.heartwood }) + halls;
  const facts = [t('prof.quality.rank', 'Your rank is {rank}, and this piece asks for {need}. The further you are above it, the better the odds.', { rank, need: r.rank })];
  if (steps) facts.push(t('prof.quality.steps', 'The odds include {n, plural, one {# step} other {# steps}} up from your specialization, your materials or your guild\'s halls.', { n: steps }));
  if (getPref('gentleActs') !== true) facts.push(clean(gems));
  if (gemCraft) facts.push(...gemFacts(gemCraft));
  drawQualityBoxes(box, el, { odds: oddsAfterSteps(rolled, steps), facts });
}

/**
 * A craft station's page from its patterns down. The box of the pattern picked holds its materials, its gems and what they
 * can give, the quality it comes out at, the goods it takes, and the buttons that make it.
 * @param {HTMLElement} detail @param {any} kit @param {() => void} rerender @param {CraftStation} station
 */
function drawCraftStation(detail, kit, rerender, station) {
  const { el } = kit;
  const { id, state, place, profession, list, short } = station;
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const book = p.book;
  const { rank = 0, specs = {} } = book.track(profession) ?? {};
  const held = (/** @type {string} */ key) => workOf(book, key);
  const wake = frameWake(rerender);
  const isLocked = !!state.act;   // nothing else is picked while the small game runs: it makes the recipe it began on
  const stand = standings((x) => {
    const spends = spendsOf(x, book, false);
    const open = recipeOpen(x, rank), can = open && craftable(x, held, spends);
    return { open, can, raw: open && !can && fromRaw(spends, book), share: heldShare(spends, held) };
  });
  const made = madeOf(book), first = (/** @type {any} */ x) => recipeFirstOwed(made, x);
  const dyeOf = (/** @type {any} */ x) => station.dyeOf?.(x) ?? null;
  const pictureOf = (/** @type {any} */ x) => piecePictureNode(x, { el, provider: p, wake, box: CARD_PICTURE, dye: dyeOf(x) });
  patternRows(detail, el, list, state, rerender, { stand, word: (x, s) => (s.open ? makeWord(s.can, s.raw) : rankWord(x.rank)), locked: isLocked, first, picture: pictureOf });
  const r = pickedIn(list, state);
  if (!r) return;
  const box = el('div', 'prof-craft');
  detail.append(box);
  box.append(el('b', null, craftHead(r.name, r.rank)));
  const woodOf = (/** @type {any} */ x) => (x.wood ? pictureNode(p.picture?.(x.wood, wake) ?? null, el, 'prof-matpic') : null);   // a wood shows its planks, for the piece alone hardly shows it
  materialRow(box, el, list, r, state, rerender, stand, isLocked, first, { picture: (x) => woodOf(x) ?? pictureOf(x), note: (x) => materialNote(x, rank) });
  station.choices?.(box, r);
  const isOpen = hasCraftAffixes(r) && p.gemsOpen?.(wake) === true;
  const gems = gemsSet(state, r, isOpen, rank);
  const dye = dyeOf(r);
  const gemCraft = hasCraftAffixes(r) ? { el, recipe: r, list, state, rank, spec50: specs[50] ?? null, isOpen, isLocked, dye, provider: p, held, page: _stationsPage, rerender, wake } : null;
  if (gemCraft) {
    drawGemSockets(box, gemCraft);
    drawGemCards(box, gemCraft);
  }
  if (!canUseHeartwood(r, book)) state.heartwood = false;
  // whether pressing Craft starts a small game: Gentle acts have none, and neither has a gems' game without a gem
  const hasGame = getPref('gentleActs') !== true && (station.isGemGame !== true || gems.length > 0);
  if (rollsQuality(r) && recipeOpen(r, rank)) qualityPart(box, el, r, station, { rank, specs, gemCraft, gems });
  const spends = spendsOf(r, book, state.heartwood, gems);
  goodsRow(box, el, spends, { ...station, making: r.name }, rerender, wake);
  const chain = chainNote(box, el, p, book, spends);
  state.chained = chain?.ok === true;   // a craft pressed now runs its chain, so the work rows are held under it
  const isPaid = refiningFeeNote(box, el, place, place.fee, chain);
  for (const note of station.notesOf?.(r) ?? []) box.append(el('p', 'px-note', note));
  if (recipeOpen(r, rank)) box.append(el('p', 'px-note', craftXpLine(r, rank, professionName(profession), craftPayOf(book, profession), silverOf(book, r), first(r))));
  heartwoodToggle(box, el, r, book, state, rerender, isLocked);
  const ask = Object.freeze({ id: r.id, heartwood: state.heartwood && takesHeartwood(r), dye, gems });
  if (state.act) {
    const { making } = state;
    const above = box.lastElementChild;
    station.drawAct(box, (clean, said) => void askCraft(state, rerender, making, clean, said));
    state.game = above?.nextElementSibling ?? null;
    return;
  }
  const elsewhere = handsAt(state);
  if (elsewhere) box.append(el('p', 'px-note', handsLine(elsewhere)));
  // the station free, its goods aside: a Master's work spends goods of its own
  const free = recipeOpen(r, rank) && isPaid && !elsewhere && !short && !state.busy && !state.crafting;
  const ready = free && (craftable(r, held, spends) || chain?.ok === true);
  const acts = el('div', 'prof-acts');
  const press = (/** @type {string} */ name, /** @type {string} */ look, /** @type {string} */ words, /** @type {() => void} */ run) => {
    const button = el('button', look, words);
    button.type = 'button';
    button.disabled = !ready;
    button.onclick = () => { if (!button.disabled) run(); };
    keepPress(state, name, button);
    acts.append(button);
  };
  const plain = () => void askCraft(state, rerender, ask, false);
  const start = () => {
    state.making = ask;
    station.begin(ask);
    rerender();
    showGame(state);
  };
  press('craft', 'act primary', state.crafting ? station.busy : hasGame ? station.start(gems) : station.plain ?? craftWord(), hasGame ? start : plain);
  if (hasGame) press('quick', 'act', quickWord(), plain);
  craftTimes(acts, el, state, rerender, {
    ready, most: recipeOpen(r, rank) ? craftsHeld(spends, book, CRAFT_TIMES_MAX, purseHolds(place, place.fee)) : 0,
    once: (run) => p.craft?.(r.id, craftOptions(ask, false, toldOn(state, rerender), run)),
  });
  box.append(acts);
  drawMasterBox(box, kit, r, {
    station: id, book, state, gems, free, rerender, name: p.name,
    go: async (lines) => p.craft?.(r.id, { clean: false, dye, gems, master: lines }),
    show: (res) => showMade(state, [res]),
  });
}

// ─── PROF3: THE ANVIL (bible/06-Systems/Professions-Arc.md 9, 24) ─────

/**
 * The anvil, which stands wherever a forge does: the smith's weapons, armour, tools and Repair Kits, the smith's stock
 * where a fitting is short, and the heat.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawAnvil(detail, rerender, kit) {
  const { el } = kit;
  const p = _provider;
  if (!p?.forge || !p.craft) return;
  const forge = p.forge();
  const top = stationTop(detail, kit, {
    id: 'anvil', state: _anvil, place: forge, head: t('prof.page.anvil', 'The Anvil'), down: heatDownLine(),
    away: t('prof.page.anvil.away', 'Smithing is done at an anvil, beside a forge: a Weaponsmith\'s or an Armorer\'s ({fee} gold a craft), or your own home\'s forge.', { fee: FORGE_FEE }),
    here: () => (forge?.kind === 'shop' ? t('prof.page.anvil.shop', 'The smith\'s anvil - {fee} gold a craft.', { fee: forge.fee }) : t('prof.page.anvil.home', 'Your anvil.')),
  });
  if (!top) return;
  familyRow(detail, el, ANVIL_FAMILIES, _anvil, rerender);
  drawCraftStation(detail, kit, rerender, {
    id: 'anvil', state: _anvil, place: forge, profession: 'smithing', list: openList(anvilRecipes(_anvil.family), rerender), short: top.short,
    clean: () => t('prof.page.anvil.clean', 'Land all three strikes in the gold band to raise the quality one step.'),
    busy: t('prof.page.anvil.crafting', 'At the anvil...'),
    saleOf: (key) => ({ sale: stockOf(key), who: 'smith' }),
    notesOf: (r) => (r.kind === 'kit' ? [KIT_REACH_LINE] : []),
    start: () => t('prof.page.anvil.start', 'Heat the metal'),
    begin: () => { _anvil.act = createHeatAct({ band: p.heatBand?.() ?? 1 }); },
    drawAct: (box, finish) => {
      const { lo, hi, strikes } = _anvil.act.state;
      box.append(barPanel(el, _anvil, {
        how: t('prof.page.anvil.heat', 'The heat: strike while the glow is in the band (Space)'),
        bands: [[lo, hi - lo]], presses: strikes, of: HEAT_ACT.strikes, press: strikeWord(),
        setDown: t('prof.page.anvil.cool', 'Let it cool'), onSetDown: () => { setGameDown(_anvil, heatDownLine()); rerender(); },
      }));
      if (_anvil.loop) return;
      const paint = paintHeatBar(wantsCalm());
      runGame(_anvil, { finish, press: (act, lead) => act.strike(lead), presses: (act) => act.state.strikes, paint: (act, els) => paint(els, act.glow, act.inBand) });
    },
  });
  if (_anvil.word) detail.append(el('p', 'prof-word', _anvil.word));
}

// ─── PROF4: THE WORKBENCH (bible/06-Systems/Professions-Arc.md 4.2, 9.3, 9.4, 25) ─────

/** Whether a Heartwood can stand in for a recipe's plank now: the recipe asks one, and one is held. @param {any} r @param {any} book */
const canUseHeartwood = (r, book) => takesHeartwood(r) && workOf(book, 'wood:heartwood') > 0;
/** The choice of a Heartwood for one of a recipe's planks. */
function heartwoodToggle(box, el, r, book, state, rerender, locked = false) {
  if (!canUseHeartwood(r, book)) return;
  const choice = el('label', 'prof-gentle');
  const tick = el('input');
  tick.type = 'checkbox';
  tick.checked = state.heartwood === true;
  tick.disabled = locked;   // the small game under way keeps the wood it began with
  tick.onchange = () => { state.heartwood = !!tick.checked; rerender(); };
  choice.append(tick, globalThis.document.createTextNode(` ${t('prof.page.heartwood', 'Use a Heartwood for one plank ({n} stored). It raises the quality one step.', { n: workOf(book, 'wood:heartwood') })}`));
  box.append(choice);
}
/** The workbench's families, in its row's order: staves and bows by wood, the arrows, the furniture by wood, the Basket,
 *  the Ram Kit. */
export const BENCH_FAMILIES = Object.freeze([wordRow(REFINING, refiningWord), wordRow('staves', () => t('prof.page.family.staves', 'Staves')), wordRow('bows', () => t('prof.page.family.bows', 'Bows')),
  wordRow('arrows', () => localizedText('Arrows', 'Arrows')), wordRow('furniture', () => t('prof.page.family.furniture', 'Furniture')), wordRow('tools', toolsWord),
  wordRow('siege', () => t('prof.page.family.siege', 'Siege'))]);
/** The woods a family is shown by - every wood for the staves and bows, DFU's furniture's four and the beds' for the
 *  furniture; none for the rest. */
const WOODS_OF = Object.freeze({ staves: WOODS.map((w) => `plank:${w.id}`), bows: WOODS.map((w) => `plank:${w.id}`), furniture: ['plank:pine', 'plank:oak', 'plank:cherry', 'plank:mahogany', 'plank:teak'] });
/** The recipes the workbench makes for a family - at a wood where one is named. CRAFT2: listed as patterns, every wood
 *  under its piece. */
export const benchRecipes = (family, wood = null) => RECIPES.filter((r) => r.profession === 'carpentry' && r.family === family && (wood == null || !WOODS_OF[family] || r.wood === wood));
/** What the plane's board says of its act, for the page and the pins. */
export const planeWord = (rep) => (rep ? (rep.clean ? t('prof.page.plane.clean', 'A clean pass, true to the grain.') : rep.seconds < PLANE_ACT.minS ? t('prof.page.plane.quick', 'Too quick. Draw the plane slowly.')
  : rep.seconds > PLANE_ACT.maxS ? t('prof.page.plane.slow', 'Too slow. The stroke wandered.') : t('prof.page.plane.strayed', 'The plane strayed from the grain.')) : '');

/**
 * THE PLANE'S BOARD: the grain drawn across it, the player's stroke over it as they draw, the pointer's press, draw and
 * release fed to the act; the craft asked when the pass reaches the foot.
 */
function planeBoard(el, act, finish, rerender) {
  const NS = 'http://www.w3.org/2000/svg';
  const doc = globalThis.document;
  const board = el('div', 'prof-board');
  const svg = doc.createElementNS?.(NS, 'svg');
  const pts = [];
  const trail = svg ? doc.createElementNS(NS, 'polyline') : null;
  if (svg) {
    svg.setAttribute('viewBox', '0 0 100 40');
    svg.setAttribute('preserveAspectRatio', 'none');
    const grain = doc.createElementNS(NS, 'polyline');
    const g = [];
    for (let i = 0; i <= 40; i++) { const x = i / 40; g.push(`${(x * 100).toFixed(1)},${(20 - act.grain(x) * 20).toFixed(2)}`); }
    grain.setAttribute('points', g.join(' '));
    grain.setAttribute('class', 'prof-grain');
    trail.setAttribute('class', 'prof-trail');
    const head = doc.createElementNS(NS, 'rect');
    head.setAttribute('x', '0'); head.setAttribute('y', '0'); head.setAttribute('width', String(PLANE_ACT.headX * 100)); head.setAttribute('height', '40');
    head.setAttribute('class', 'prof-boardhead');
    svg.append(head, grain, trail);
    board.append(svg);
  }
  const at = (e) => {
    const r = board.getBoundingClientRect?.() ?? { left: 0, top: 0, width: 1, height: 1 };
    const x = Math.max(0, Math.min(1, (e.clientX - r.left) / (r.width || 1)));
    const y = -(((e.clientY - r.top) / (r.height || 1)) * 2 - 1);
    return [x, y];
  };
  const now = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000;
  const done = () => { const rep = act.report(); finish(rep?.clean === true, rep); };
  // AUDIT 30 A2: a board drawn anew lost whatever drag the old one had - no release ever reached it
  if (act.state.planing) act.release();
  board.onpointerdown = (e) => {
    const [x, y] = at(e);
    if (!act.press(x, y, now())) return;
    capturePointer(board, e.pointerId);
    pts.length = 0; pts.push(`${(x * 100).toFixed(1)},${(20 - y * 20).toFixed(2)}`);
    trail?.setAttribute('points', pts.join(' '));
  };
  board.onpointermove = (e) => {
    if (!act.state.planing) return;
    // AUDIT 30 A2: the plane moves while it is held - a pointer passing over with nothing pressed lets go of the pass
    if (!((e.buttons ?? 1) & 1)) { act.release(); rerender(); return; }
    if (board.isConnected === false) { act.cancel(); return; }
    const [x, y] = at(e);
    act.move(x, y, now());
    pts.push(`${(x * 100).toFixed(1)},${(20 - y * 20).toFixed(2)}`);
    trail?.setAttribute('points', pts.join(' '));
    if (act.state.done) done();
  };
  board.onpointerup = () => { if (act.state.planing) { act.release(); rerender(); } };
  board.onpointercancel = board.onpointerup;
  return board;
}

/** What the crafter should know of a workbench's recipe. @param {any} r @returns {string[]} */
function benchNotes(r) {
  if (r.kind === 'siege') return [t('prof.page.bench.ramKit', 'A Ram Kit goes to your Stores. Deliver it to your guild\'s Siege Camp with a seat writ. If the camp wins a Right of Siege, it goes to the battle against a Gatehouse.')];
  if (r.kind === 'arrows') return [t('prof.page.bench.arrows', 'Makes a quiver of 20 arrows. Arrows have no quality.')];
  if (r.family === 'furniture') return [t('prof.page.bench.furniture', 'Furniture goes to your things. Place it in a room of your own with Decorate.')];
  return [];
}
/**
 * The workbench: the saw, which makes a log into planks, then Carpentry's recipes and the plane. A Furniture Store's also
 * sells the Linen a bed wants, and a joinery's in the street is its carpenter's.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawWorkbench(detail, rerender, kit) {
  const { el } = kit;
  const p = _provider;
  if (!p?.workbench || !p.craft || !p.smelt) return;
  const book = p.book;
  const bench = p.workbench();
  const top = stationTop(detail, kit, {
    id: 'workbench', state: _bench, place: bench, head: t('prof.page.bench', 'The Workbench'), down: planeDownLine(),
    away: t('prof.page.bench.away', 'Carpentry is done at a workbench: a Furniture Store\'s or a joinery\'s ({fee} gold a craft or a saw), or your own home\'s.', { fee: WORKBENCH_FEE }),
    here: () => (bench?.kind === 'shop' ? t('prof.page.bench.shop', 'The {who, select, carpenter {carpenter} other {furnisher}}\'s workbench - {fee} gold a craft or a saw.', { who: bench.who ?? 'furnisher', fee: bench.fee }) : t('prof.page.bench.home', 'Your workbench.')),
  });
  if (!top) return;
  familyRow(detail, el, BENCH_FAMILIES, _bench, rerender);
  if (_bench.family === REFINING) {
    drawRefinery(detail, kit, rerender, SAW_RECIPES, {
      state: _bench, picks: _bench.refining, place: bench, short: top.short,
      notesOf: (work, waits) => (waits ? [t('prof.page.bench.noLogs', 'A log saws into two planks here. Logs come from Logging.')] : []),
    });
  } else drawCraftStation(detail, kit, rerender, {
    id: 'workbench', state: _bench, place: bench, profession: 'carpentry', list: benchRecipes(_bench.family), short: top.short,
    clean: () => t('prof.page.bench.clean', 'Draw the plane true to the grain to raise the quality one step.'),
    busy: t('prof.page.bench.crafting', 'At the workbench...'),
    saleOf: (key) => { const sale = stockOf(key); return sale?.counter === 'furnisher' && !bench?.yard ? { sale, who: 'furnisher' } : null; },
    notesOf: benchNotes,
    start: () => t('prof.page.bench.start', 'Plane the wood'),
    begin: () => { _bench.act = createPlaneAct({ rank: book.track('carpentry')?.rank ?? 0, band: p.planeBand?.() ?? 1 }); },
    drawAct: (box, finish) => {
      const panel = el('div', 'prof-plane');
      const board = planeBoard(el, _bench.act, (clean, rep) => { endGame(_bench); finish(clean, planeWord(rep)); }, rerender);
      const { slips } = _bench.act.state;   // read after the board, which lets go of a drag the last one lost
      panel.append(
        el('span', 'prof-heatword', t('prof.page.plane.how', 'The plane: press at the top of the board and draw along the grain to the bottom')),
        board,
        ...(slips ? [el('span', 'prof-split', t('prof.page.plane.slips', '{n, plural, one {let go # time - start again at the head} other {let go # times - start again at the head}}', { n: slips }))] : []),
        setDownButton(el, t('prof.page.plane.setDown', 'Set the plane down'), () => { setGameDown(_bench, planeDownLine()); rerender(); }),
      );
      box.append(panel);
    },
  });
  if (_bench.word) detail.append(el('p', 'prof-word', _bench.word));
}

// ─── PROF7: THE LOOM AND THE TANNING RACK (bible/06-Systems/Professions-Arc.md 4.4, 4.5, 9.3, 9.4, 29) ─────

/** The loom's families, in its row's order: the leather armour and the Brigandine, the clothing, the rugs, tapestries and skins, the
 *  Fishing-Net. */
export const LOOM_FAMILIES = Object.freeze([wordRow(REFINING, refiningWord), wordRow('leather', () => localizedText('leather', 'Leather')), wordRow('clothing', () => t('prof.page.family.clothing', 'Clothing')),
  wordRow('furnishings', () => t('prof.page.family.furnishings', 'Furnishings')), wordRow('tools', toolsWord)]);
/** DFU's two clothing groups, as the loom's row names them. */
const CLOTHING_ROW = Object.freeze([wordRow('MensClothing', () => t('prof.page.loom.mens', 'Men\'s')), wordRow('WomensClothing', () => t('prof.page.loom.womens', 'Women\'s'))]);
/** The recipes the loom makes for a family - a garment of the group shown, of the cloth where one is named. CRAFT2: listed
 *  as patterns, every cloth under its garment. */
export const loomRecipes = (family, cloth = null, clothing = 'MensClothing') => RECIPES.filter((r) => r.profession === 'outfitting' && r.family === family
  && (family !== 'clothing' || ((cloth == null || r.cloth === cloth) && r.group === clothing)) && classStands(r));
/** A dye's name as the loom says it ("Dark Brown"). */
export const dyeWord = (dye) => DYE_WORDS[DYE_NAMES[dye]]?.() ?? String(DYE_NAMES[dye] ?? dye).replace(/([a-z])([A-Z])/g, '$1 $2');
/** L10N4: DFU's ten clothing dyes as the loom says them, in the player's language. */
const DYE_WORDS = Object.freeze({
  Blue: () => t('prof.page.dye.blue', 'Blue'), Grey: () => t('prof.page.dye.grey', 'Grey'), Red: () => t('prof.page.dye.red', 'Red'),
  DarkBrown: () => t('prof.page.dye.darkBrown', 'Dark Brown'), Purple: () => t('prof.page.dye.purple', 'Purple'), LightBrown: () => t('prof.page.dye.lightBrown', 'Light Brown'),
  White: () => t('prof.page.dye.white', 'White'), Aquamarine: () => t('prof.page.dye.aquamarine', 'Aquamarine'), Yellow: () => t('prof.page.dye.yellow', 'Yellow'),
  Green: () => t('prof.page.dye.green', 'Green'),
});

/** Tests: the loom's state - its stitch ticked by hand, as a frame would. */
export const _loomForTests = () => _loom;
/** Whether a recipe's piece is sewn in a dye the crafter chooses: every garment's is. @param {any} r */
const takesDye = (r) => r.kind === 'garment' && r.dyes === true;
/** What the crafter should know of a loom's recipe. @param {any} r @param {(key: string) => string} name @returns {string[]} */
const loomNotes = (r, name) => [
  ...(r.cloth === STANDARD_SILK.key ? [t('prof.page.loom.silk', '{name} comes only from the sieges, as a Siege Honor\'s Spoils.', { name: name(r.cloth) })] : []),
  ...(r.family === 'furnishings' ? [t('prof.page.loom.furnishings', 'Furnishings go to your things. Place them in a room of your own with Decorate.')] : []),
];

/** Where the hides of a cure and the goods of a cloth come from, while they are short. @param {any} work @param {boolean} waits */
const loomWorkNotes = (work, waits) => (!waits ? [] : CURE_RECIPES.includes(work)
  ? [t('prof.page.loom.noHides', 'Two hides cure into one leather here (one hide for a Tanner). Hides come from skinning bodies you kill (Hunting).')]
  : work.out === LINEN.key || SPIN_RECIPES.includes(work)
    ? [t('prof.page.loom.noCloth', 'Two Root Tendrils weave into a Linen Bolt here, and two furs - a Rat, Wolf or Tiger Pelt, a Boar or Bear Hide - spin into a Wool Bolt. Root Tendrils grow in the mountain woods, the haunted woods and the swamps.')] : []);

/**
 * The loom: the tanning rack's cures, the better leathers, the weave and the spin, then Outfitting's recipes, a garment's dye and the stitch. A
 * Clothing Store's also sells the Weavers' Linen and Wool.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawLoom(detail, rerender, kit) {
  const { el } = kit;
  const p = _provider;
  if (!p?.loom || !p.craft || !p.smelt) return;
  const loom = p.loom();
  const top = stationTop(detail, kit, {
    id: 'loom', state: _loom, place: loom, head: t('prof.page.loom', 'The Loom'), down: needleDownLine(),
    away: t('prof.page.loom.away', 'Outfitting, and the tanning of hides, is done at a loom: a Clothing Store\'s ({fee} gold a craft, a cure or a weave), or your own home\'s.', { fee: LOOM_FEE }),
    here: () => (loom?.kind === 'shop' ? t('prof.page.loom.shop', 'The tailor\'s loom and tanning rack - {fee} gold a craft, a cure or a weave.', { fee: loom.fee }) : t('prof.page.loom.home', 'Your loom.')),
  });
  if (!top) return;
  const isLocked = !!_loom.act;
  familyRow(detail, el, LOOM_FAMILIES, _loom, rerender);
  if (_loom.family === REFINING) {
    const isMail = p.chainArmourOpen?.(frameWake(rerender)) === true;
    drawRefinery(detail, kit, rerender, [...CURE_RECIPES, ...(isMail ? LEATHER_RECIPES : []), ...WEAVE_RECIPES, ...SPIN_RECIPES], {
      state: _loom, picks: _loom.refining, place: loom, short: top.short, notesOf: loomWorkNotes,
    });
    if (_loom.word) detail.append(el('p', 'prof-word', _loom.word));
    return;
  }
  const clothing = _loom.clothing ?? p.clothing?.() ?? 'MensClothing';
  if (_loom.family === 'clothing') {
    const pick = (/** @type {string} */ id) => { Object.assign(_loom, { clothing: id, picked: null, pattern: null }); rerender(); };
    choiceRow(detail, el, CLOTHING_ROW, { on: clothing, pick, isLocked, shape: 'prof-families prof-metals' });
  }
  const dyes = [[null, t('prof.page.loom.undyed', 'Undyed')], ...GARMENT_DYES.map((dye) => [dye, dyeWord(dye), dyeSwatch(dye)])];
  drawCraftStation(detail, kit, rerender, {
    id: 'loom', state: _loom, place: loom, profession: 'outfitting', list: openList(loomRecipes(_loom.family, null, clothing), rerender), short: top.short,
    clean: () => t('prof.page.loom.clean', 'Sew all eight stitches on the beat to raise the quality one step.'),
    busy: t('prof.page.loom.crafting', 'At the loom...'),
    saleOf: (key) => ({ sale: WEAVERS_STOCK.find((x) => x.key === key), who: 'weavers', counter: 'weavers' }),
    notesOf: (r) => loomNotes(r, p.name),
    dyeOf: (r) => (takesDye(r) ? _loom.dye : null),
    choices: (box, r) => {
      if (takesDye(r)) choiceRow(box, el, dyes, { on: _loom.dye, pick: (dye) => { _loom.dye = dye; rerender(); }, isLocked, shape: 'prof-families prof-metals prof-dyes' });
    },
    start: () => t('prof.page.loom.start', 'Start sewing'),
    begin: () => { _loom.act = createStitchAct({ band: p.stitchBand?.() ?? 1 }); },
    drawAct: (box, finish) => {
      const { w, stitches } = _loom.act.state;
      box.append(barPanel(el, _loom, {
        how: t('prof.page.loom.how', 'The stitch: press on the beat, {n} in a row (Space)', { n: STITCH_ACT.stitches }),
        bands: [[0, w / 2], [1 - w / 2, w / 2]], presses: stitches, of: STITCH_ACT.stitches, press: t('prof.page.loom.stitch', 'Stitch'),
        setDown: t('prof.page.loom.setDown', 'Set the needle down'), onSetDown: () => { setGameDown(_loom, needleDownLine()); rerender(); },
      }));
      if (!_loom.loop) runGame(_loom, { finish, press: (act, lead) => act.stitch(lead), presses: (act) => act.state.stitches, paint: (act, els) => paintBar(els, act.beat, act.onBeat) });
    },
  });
  if (_loom.word) detail.append(el('p', 'prof-word', _loom.word));
}

// ─── PROF11: THE MASON'S BENCH (bible/06-Systems/Professions-Arc.md 4.5, 9.3, 9.4) ─────

/** What setting the chisel down says. */
export const CHISEL_DOWN_LINE = 'You set the chisel down; nothing is spent.';
const chiselDownLine = () => t('prof.page.mason.down', CHISEL_DOWN_LINE);
/** Tests: the bench's state - its chisel ticked by hand, as a frame would. */
export const _masonForTests = () => _mason;
/** The chisel's stone drawn from the act: the marked line lit, and the line the chisel is set on. @param {any} act @param {any} els */
function paintChisel(act, { surface, lines }) {
  lines.forEach((line, i) => { line.classList.toggle('marked', i === act.mark); line.classList.toggle('at', i === act.state.at); });
  surface.classList.toggle('prof-inband', act.onMark);
}
/**
 * THE CHISEL'S KEYS (AUDIT 32 P1/P2/P4's law, the act's own and no other's): the arrows move the chisel a line; a digit
 * (1 to CHISEL_ACT.lines) sets it on that line and strikes; Space and Enter strike where it is set (actKey). A field's
 * keys stay the field's; a held key's repeats strike nothing.
 */
function chiselKey(e, strike) {
  if (isTextEntryTarget(e.target)) return;
  const d = e.code === 'ArrowUp' || e.code === 'ArrowLeft' ? -1 : e.code === 'ArrowDown' || e.code === 'ArrowRight' ? 1 : 0;
  const digit = /^(?:Digit|Numpad)([1-9])$/.exec(e.code ?? '');
  const line = digit ? Number(digit[1]) - 1 : -1;
  if (!d && !(line >= 0 && line < CHISEL_ACT.lines)) { actKey(e, _mason.els?.hit, strike); return; }
  e.preventDefault?.(); e.stopImmediatePropagation?.(); e.stopPropagation?.();
  if (e.repeat) return;
  const { act, els } = _mason;
  if (d) { act?.move(d); if (act && els) paintChisel(act, els); return; }
  _mason.act?.aim(line);
  strike(e);
}
/**
 * The chisel under way: the stone's lines, the marked one lit, and the strikes so far. A line is struck as it is pressed;
 * the arrows and a digit set the chisel, and Space and Enter strike.
 * @param {Function} el @param {string} label what is cut, mixed or carved @param {(clean: boolean) => void} finish @param {() => void} rerender
 */
function chiselPanel(el, label, finish, rerender) {
  const { act } = _mason;
  const panel = el('div', 'prof-heat prof-chisel');
  panel.append(el('span', 'prof-heatword', t('prof.page.chisel.how', 'The chisel ({what}): strike the marked line {n, plural, one {once} other {# times}}. Press the line, or set the chisel with the arrows and strike with Space', { what: label, n: act.state.need })));
  const stone = el('div', 'prof-stone');
  const lines = Array.from({ length: CHISEL_ACT.lines }, (_, i) => {
    const line = el('button', `prof-chisel-line${i === act.mark ? ' marked' : ''}${i === act.state.at ? ' at' : ''}`, String(i + 1));
    line.type = 'button';
    line.setAttribute?.('aria-label', t('prof.page.chisel.line', 'Strike line {n}', { n: i + 1 }));
    // struck on the pointer's down, its own moment; a click nobody pointed at (a screen reader's) strikes once
    let isPointed = false;
    line.onpointerdown = (event) => { event?.preventDefault?.(); isPointed = true; _mason.act?.aim(i); _mason.press?.(event); };
    line.onclick = (event) => { if (isPointed) { isPointed = false; return; } _mason.act?.aim(i); _mason.press?.(event); };
    return line;
  });
  stone.append(...lines);
  const { row, marks } = pipRow(el, act.state.strikes, act.state.need);
  const hit = actButton(el, strikeWord(), (event) => _mason.press?.(event));
  panel.append(stone, row, hit, setDownButton(el, t('prof.page.chisel.setDown', 'Set the chisel down'), () => { setGameDown(_mason, chiselDownLine()); rerender(); }));
  _mason.els = { surface: stone, lines, marks, hit };
  if (!_mason.loop) runGame(_mason, { finish, press: (running, lead) => running.strike(lead), presses: (running) => running.state.strikes, paint: paintChisel, key: chiselKey });
  return panel;
}
/** What the mason should know of a work: what goes into it and what the chisel adds, or where the stone comes from. */
const masonNotes = () => [workOf(_provider?.book, 'stone:rough') > 0
  ? t('prof.page.mason.works', 'Two Rough Stone are cut into one Cut Stone (two for a Quarryman). Sulphur, Lead and five Rough Stone mix into ten Mortar. Hit the marked line with every strike for half again as much Building experience.')
  : t('prof.page.mason.noStone', 'Rough Stone is quarried from the boulders of the rock fields with a Pick-Axe (Mining).')];

/**
 * The mason's bench: Rough Stone cut, Mortar mixed, and the Sculptor's stone decor, a card each. What is picked is worked
 * with the chisel or quickly: a clean chisel lifts a carving's quality a step, and gives a work half again its experience.
 * A General Store's bench asks its fee a cut, a mix or a carving; the player's own asks none.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawMasonBench(detail, rerender, kit) {
  const { el } = kit;
  const p = _provider;
  if (!p?.mason || !p.smelt) return;
  const book = p.book;
  const bench = p.mason();
  const top = stationTop(detail, kit, {
    id: 'mason', state: _mason, place: bench, head: t('prof.page.mason', 'The Mason\'s Bench'), down: chiselDownLine(),
    away: t('prof.page.mason.away', 'Masonry is done at a mason\'s bench: a General Store\'s ({fee} gold a cut, a mix or a carving), or your own home\'s.', { fee: MASON_FEE }),
    here: () => (bench?.kind === 'shop' ? t('prof.page.mason.shop', 'The mason\'s bench - {fee} gold a cut, a mix or a carving.', { fee: bench.fee }) : t('prof.page.mason.home', 'Your mason\'s bench.')),
  });
  if (!top) return;
  const { short } = top;
  const { rank = 0, specs = {} } = book.track('masonry') ?? {};
  const wake = frameWake(rerender);
  const elsewhere = handsAt(_mason);
  const held = (/** @type {string} */ key) => workOf(book, key);
  // what the chisel's end asks for: what it began on, a work its count or a carving
  const finishFor = (/** @type {{ kind: 'work' | 'carve', id: string, count: number }} */ what) => async (/** @type {boolean} */ isClean) => {
    const clean = isClean === true && getPref('gentleActs') !== true;
    if (what.kind === 'work') {
      _mason.busy = true; _workingOn = what.id; rerender();
      await pressHost(() => p.smelt?.(what.id, what.count, { clean, told: toldOn(_mason, rerender) }), (res) => {
        _mason.busy = false; _workingOn = null; _mason.word = res?.text ?? null; rerender();
        showMade(_mason, [res]);
      });
      return;
    }
    _mason.crafting = true; rerender();
    await pressHost(() => p.craft?.(what.id, { clean, told: toldOn(_mason, rerender) }), (res) => {
      _mason.crafting = false; _mason.word = res?.text ?? null; rerender();
      showMade(_mason, [res]);
    });
  };
  const begin = (/** @type {{ kind: 'work' | 'carve', id: string, count: number }} */ what, /** @type {any} */ recipe) => {
    if (getPref('gentleActs') === true) { void finishFor(what)(false); return; }   // Gentle acts: a plain work, no chisel
    _mason.act = createChiselAct({ strikes: chiselStrikes(recipe), markS: chiselMarkS(rank, p.chiselBand?.() ?? 1) });
    _mason.making = what;
    rerender();
    showGame(_mason);
  };
  const works = MASON_RECIPES.map((work) => refineEntry(work, p.name));
  const list = [...works, ...MASONRY_RECIPES];
  const stand = standings((entry) => {
    if (entry.work) return workStanding(entry, rank, book);
    const open = recipeOpen(entry, rank, specs), can = open && craftable(entry, held);
    return { open, can, raw: open && !can && fromRaw(entry.inputs, book), share: heldShare(entry.inputs, held) };
  });
  const made = madeOf(book);
  const isLocked = !!_mason.act;
  patternRows(detail, el, list, _mason, rerender, {
    stand, locked: isLocked,
    word: (entry, s) => (s.open ? makeWord(s.can, s.raw) : entry.spec ? t('prof.page.mason.sculptors', 'a Sculptor\'s') : rankWord(entry.rank)),
    first: (entry) => (entry.work ? workFirstOwed(made, entry.work) : recipeFirstOwed(made, entry)),
    picture: (entry) => (entry.work ? goodPicture(entry.work.out, el, wake) : piecePictureNode(entry, { el, provider: p, wake, box: CARD_PICTURE })),
  });
  const picked = pickedIn(list, _mason);
  let game = null;
  if (_mason.act) {
    const what = _mason.making;
    const making = list.find((entry) => entry.id === what.id);
    const label = what.kind === 'work' ? t('prof.page.chisel.work', '{name}, {n, plural, one {# time} other {# times}}', { name: making?.name ?? '', n: what.count }) : (making?.name ?? '');
    game = chiselPanel(el, label, finishFor(what), rerender);
    _mason.game = game;
  }
  if (elsewhere && !game) detail.append(el('p', 'px-note', handsLine(elsewhere)));
  if (picked?.work) {
    drawGoodBox(detail, kit, rerender, { entry: picked, list, stand }, {
      state: _mason, picks: _mason, place: bench, short, rank, game, isHeld: _mason.crafting || !!elsewhere, notesOf: masonNotes,
      refine: (work, count) => begin({ kind: 'work', id: work.id, count }, work),
      quick: (work, count) => void finishFor({ kind: 'work', id: work.id, count })(false),
    });
  } else if (picked && p.craft) {
    const box = el('div', 'prof-craft');
    detail.append(box);
    box.append(el('b', null, t('prof.page.mason.carvingHead', '{name} - a Sculptor\'s', { name: picked.name })));
    goodsRow(box, el, picked.inputs, { state: _mason, place: bench, making: picked.name }, rerender, wake);
    const chain = chainNote(box, el, p, book, picked.inputs);
    _mason.chained = chain?.ok === true;   // a craft pressed now runs its chain, so the works are held under it
    const isPaid = refiningFeeNote(box, el, bench, bench.fee, chain);
    box.append(el('p', 'px-note', t('prof.page.mason.decorGoes', 'Stone decor goes to your things. Place it in a room of your own with Decorate.')));
    const { open } = stand(picked);
    if (open) {
      const odds = qualityOdds(rank - picked.rank, { masterwright: false });
      box.append(el('p', 'px-note', t('prof.page.mason.odds', 'Quality chances: {odds}. They get better the further your rank ({rank}) is above the recipe\'s ({need}). Hit the marked line with every strike to raise the result one quality.', { odds: oddsText(odds), rank, need: picked.rank })));
      box.append(el('p', 'px-note', craftXpLine(picked, rank, professionName('masonry'), craftPayOf(book, 'masonry'), 0, recipeFirstOwed(made, picked))));
    }
    if (game) box.append(game);
    else {
      const what = Object.freeze({ kind: /** @type {const} */ ('carve'), id: picked.id, count: 1 });
      const ready = open && isPaid && (craftable(picked, held) || chain?.ok === true) && !_mason.busy && !_mason.crafting && !elsewhere && !short;
      const acts = el('div', 'prof-acts');
      const press = (/** @type {string} */ name, /** @type {string} */ look, /** @type {string} */ words, /** @type {() => void} */ run) => {
        const button = el('button', look, words);
        button.type = 'button';
        button.disabled = !ready;
        button.onclick = () => { if (!button.disabled) run(); };
        keepPress(_mason, name, button);
        acts.append(button);
      };
      press('craft', 'act primary', _mason.crafting ? benchBusyWord() : craftWord(), () => begin(what, picked));
      press('quick', 'act', quickWord(), () => void finishFor(what)(false));
      craftTimes(acts, el, _mason, rerender, {
        ready, most: open ? craftsHeld(picked.inputs, book, CRAFT_TIMES_MAX, purseHolds(bench, bench.fee)) : 0,
        once: (run) => p.craft?.(picked.id, { clean: false, run, told: toldOn(_mason, rerender) }),
      });
      box.append(acts);
    }
  }
  if (specs[100] !== SCULPTOR) detail.append(el('p', 'px-note', t('prof.page.mason.decorSculptor', 'Stone decor, such as columns, benches, fonts and statue plinths, is carved by a Sculptor (a Masonry choice at 100).')));
  if (_mason.word) detail.append(el('p', 'prof-word', _mason.word));
}

// ─── PROF9: THE FIRE (bible/06-Systems/Professions-Arc.md 9.3, 9.4, 35) ─────

/** What setting the pan aside says. */
export const PAN_DOWN_LINE = 'You take the pan off the fire; nothing is spent.';
const panDownLine = () => t('prof.page.fire.down', PAN_DOWN_LINE);
/** Where Cooking is done, said away from a fire. */
export const FIRE_AWAY_LINE = 'Cook at a fire, such as a campfire, a hearth or a brazier. Stand close to its flame. Your dishes go to your pack.';
const fireAwayLine = () => t('prof.page.fire.away', FIRE_AWAY_LINE);
/** Tests: the fire's state - its pan ticked by hand, as a frame would. */
export const _cookForTests = () => _cook;
/**
 * PROF9: THE FIRE - Cooking's dishes (9.3), each its inputs as the Stores hold them, the rank it asks, its effect and its
 * servings (a Cook's two); Cook (the pan, 9.4) and Quick cook. THE PAN: the dish's pans in turn, each heating from raw
 * to burnt along a bar with its window on it - wider at a higher rank, with a better (INT + PER) / 2, and half again with
 * C&C's Skillet in the pack; Space, Enter or "Take it off" takes the pan off, every pan done a clean act (half again the
 * Cooking XP). At any lit fire - a campfire (anyone's), a hearth, a brazier - for no fee: a fire is nobody's. C&C's own
 * cooking (a Raw Fish over the flame) is the fire's own menu, the mod's, untouched (scenes/camps.js openCook).
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawCookFire(detail, rerender, kit) {
  const { el, divider } = kit;
  const p = _provider;
  if (!p?.fire || !p.craft) return;
  const book = p.book;
  const fire = p.fire();
  detail.append(divider(t('prof.page.fire', 'The Fire')));
  if (!fire) {
    endGame(_cook);
    detail.append(el('p', 'px-note', fireAwayLine()));
    return;
  }
  const track = book.track('cooking');
  const rank = track?.rank ?? 0;
  const specs = track?.specs ?? {};
  const skillet = p.skillet?.() === true;
  detail.append(el('p', 'px-note', `${t('prof.page.fire.here', 'A fire to cook at.')} ${skillet ? t('prof.page.fire.skillet', 'Your Skillet widens the pan\'s window.') : t('prof.page.fire.noSkillet', 'A Skillet in your pack would widen the pan\'s window.')}`));
  // AUDIT 30 A2's law: Gentle acts switched on under the pan takes it off - nothing spent, the dish a plain one
  if (_cook.act && getPref('gentleActs') === true) setGameDown(_cook, panDownLine());
  const gentle = getPref('gentleActs') === true;
  const elsewhere = handsAt(_cook);   // AUDIT 32 P2: one act a page
  const held = (k) => workOf(book, k);
  // WHAT THE PAN'S END ASKS (AUDIT 30 A3's law: the dish it began on)
  const finishFor = (id) => async (clean) => {
    _cook.crafting = true; rerender();
    await pressHost(() => p.craft(id, { clean: clean === true && getPref('gentleActs') !== true }), (res) => {
      _cook.crafting = false; _cook.word = res?.text ?? null; rerender();
      showMade(_cook, [res]);
    });
  };
  if (_cook.act) {
    const { lo, hi, takes, need } = _cook.act.state;
    detail.append(barPanel(el, _cook, {
      how: t('prof.page.fire.how', 'The pan ({dish}): take each pan off when it is done, inside the window (Space). {n, plural, one {# pan} other {# pans}}', { dish: dishOf(_cook.making)?.name ?? '', n: _cook.act.state.need }),
      bands: [[lo, hi - lo]], presses: takes, of: need, press: t('prof.page.fire.take', 'Take it off'), shape: 'prof-pan',
      setDown: t('prof.page.fire.setAside', 'Set the pan aside'), onSetDown: () => { setGameDown(_cook, panDownLine()); rerender(); },
    }));
    if (!_cook.loop) {
      const paint = paintHeatBar(wantsCalm());
      runGame(_cook, { finish: finishFor(_cook.making), press: (act, lead) => act.take(lead), presses: (act) => act.state.takes, paint: (act, els) => paint(els, act.state.heat, act.inWindow) });
    }
  }
  // THE DISHES (9.3), in the fire's order - CRAFT2: each dish once, the herb's way chosen from what is held
  const stand = standings((x) => {
    const open = recipeOpen(x, rank, specs), can = open && craftable(x, held);   // the rank the dish asks, and its inputs held
    return { open, can, raw: false, share: heldShare(x.inputs, held) };
  });
  const made = madeOf(book), first = (/** @type {any} */ x) => recipeFirstOwed(made, x);   // CRAFT-HALL
  patternRows(detail, el, COOKING_RECIPES, _cook, rerender, { stand, word: (x, s) => (s.open ? (s.can ? t('prof.page.fire.canCook', 'can cook now') : t('prof.page.craft.wants', 'needs materials')) : rankWord(x.rank)), locked: !!_cook.act, first });
  const r = pickedIn(COOKING_RECIPES, _cook);
  if (r) {
    const box = el('div', 'prof-craft');
    box.append(el('b', null, craftHead(r.name, r.rank)));
    materialRow(box, el, COOKING_RECIPES, r, _cook, rerender, stand, !!_cook.act, first);   // CRAFT2: the herb's two ways
    for (const inp of r.inputs) {
      const have = held(inp.key);
      const line = el('div', `prof-input${have >= inp.n ? '' : ' prof-short'}`);
      line.append(el('span', null, inputLine(p.name(inp.key), have, inp.n)));
      box.append(line);
    }
    const hand = dishHand(r, specs[100]);
    const serves = craftCount(r, specs[100], specs[50]);
    const steps = Math.max(0, Math.trunc(Number(p.cookSteps?.()) || 0));   // AUDIT PROF-541 K7: the town Apothecary's steps where my guild holds it
    const effect = dishEffectText(dishOf(r.id), hand);
    box.append(el('p', 'px-note', hand === HAND_PROVISIONER ? t('prof.page.fire.effectKept', '{effect}. Yours never spoil.', { effect }) : t('prof.page.fire.effect', '{effect}.', { effect })));
    // CRAFT-LIMIT-SAID: the pans' XP as the service scales it (the Firmament's percent), and none said where the track can take none
    const pay = craftPayOf(book, 'cooking'), clean = paidXp(cookXp(rank, { clean: true, steps }), { pct: pay.pct });
    box.append(el('p', 'px-note', `${serves > 1 ? t('prof.page.fire.servesTwo', 'Two servings (a Cook\'s), into your pack.') : t('prof.page.fire.servesOne', 'One serving, into your pack.')} ${pay.limit.room === 0 ? t('prof.page.fire.pansOnly', '{pans, plural, one {# pan} other {# pans}}.', { pans: panCount(r) }) : t('prof.page.fire.pans',
      '{pans, plural, one {# pan} other {# pans}}. Take every pan off in time for {steps, plural, =0 {half as much again as its {xp} {profession} experience} one {{clean} {profession} experience instead of {xp}, with the town Apothecary\'s step in both} other {{clean} {profession} experience instead of {xp}, with the town Apothecary\'s # steps in both}}.',
      { pans: panCount(r), steps, xp: paidXp(steps > 0 ? cookXp(rank, { steps }) : cookXp(rank), { pct: pay.pct }), clean, profession: professionName('cooking') })}`));   // AUDIT PROF-541 K7: the XP the service pays (cookXp's steps); CRAFT3: the craft's own name
    const firstWord = dishFirstLine(r, professionName('cooking'), pay, clean, first(r));   // CRAFT-FIRST-SHOWN: the dish's first, laid on beside the pans' XP; CRAFT-LIMIT-SAID: or the limit's line; CRAFT-HALL: owed or made
    if (firstWord) box.append(el('p', 'px-note', firstWord));
    const ready = recipeOpen(r, rank, specs) && craftable(r, held) && !_cook.crafting && !_cook.act && !elsewhere;
    const go = el('button', 'act primary', _cook.crafting ? t('prof.page.fire.cooking', 'At the fire...') : t('prof.page.fire.cook', 'Cook'));
    go.type = 'button';
    go.disabled = !ready;
    go.onclick = () => {
      if (go.disabled) return;
      if (gentle) { void finishFor(r.id)(false); return; }   // Gentle acts: a plain dish, no pan
      _cook.act = createPanAct({ pans: panCount(r), done: panWindow(rank, p.panBand?.() ?? 1, skillet) });
      _cook.making = r.id;
      rerender();
    };
    const quick = el('button', 'act', t('prof.page.fire.quick', 'Quick cook'));
    quick.type = 'button';
    quick.disabled = !ready;
    quick.onclick = () => { if (!quick.disabled) void finishFor(r.id)(false); };
    keepPress(_cook, 'craft', go);
    keepPress(_cook, 'quick', quick);
    box.append(go, quick);
    craftTimes(box, el, _cook, rerender, { ready, most: recipeOpen(r, rank, specs) ? craftsHeld(r.inputs, book) : 0, once: () => p.craft(r.id, { clean: false }) });   // CRAFT-HALL: Cook x N, a fire's no fee
    detail.append(box);
  }
  detail.append(el('p', 'px-note', t('prof.page.fire.sources', 'Raw Meat comes from skinning, Raw Fish from the net, the Mushroom, the Egg, the Apple and the Orange from the Basket, and herbs from their patches. All go into your Materials Bag, then your pack. A Raw Fish from your pack or bag cooked over the flame is a plain meal and gives no Cooking experience.')));   // FB1020c BAG-COOK: the bag first since BAG1, and the fire's Cook food reads it
  if (elsewhere && !_cook.act) detail.append(el('p', 'px-note', handsLine(elsewhere)));
  if (_cook.word) detail.append(el('p', 'prof-word', _cook.word));
}

// ─── PROF10: THE JEWELLER'S BENCH (bible/06-Systems/Professions-Arc.md 9.3, 9.4, 36) ─────

/** What setting the stones down says. */
const stonesDownLine = () => t('prof.grind.down', 'You set the stones down. Nothing is spent.');
/** What leaving an Unknown Gem's stone says: the gem was the player's before the first blow. */
const stoneLeftLine = () => t('prof.refine.down', 'You leave the stone, and it splits by itself. The gem is in your pack.');
/** What setting the bench's small game down says. */
const jewelDownLine = () => (_jewel.tab === 'refine' ? stoneLeftLine() : stonesDownLine());
/** Tests: the bench's state - its grinding ticked by hand, as a frame would. */
export const _jewelForTests = () => _jewel;
/** The bench's tabs. */
const JEWEL_TABS = Object.freeze([
  wordRow('make', () => t('prof.page.jewel.tab.make', 'Make jewelry')),
  wordRow('sockets', () => t('prof.page.jewel.tab.sockets', 'Sockets')),
  wordRow('kits', () => t('prof.page.jewel.tab.kits', 'Socket Kits')),
  wordRow('refine', () => t('prof.page.jewel.tab.refine', 'Unknown Gems')),
  wordRow('combine', () => t('prof.page.jewel.tab.combine', 'Combine gems')),
]);
/** The tabs for the pack's pieces, their kits and the Unknown Gems, which take no fee. */
const FREE_TABS = Object.freeze(['sockets', 'kits', 'refine']);
/** The host's part each tab needs: a page without it has no such tab. @type {Readonly<Record<string, 'sockets' | 'refining'>>} */
const TAB_HOSTS = Object.freeze({ sockets: 'sockets', kits: 'sockets', refine: 'refining' });

/** The jeweler's crafts: the six pieces in three metals, and the grinding of their gems. @param {HTMLElement} detail @param {any} kit @param {() => void} rerender @param {any} bench @param {string | null} short */
function drawJewelry(detail, kit, rerender, bench, short) {
  const { el } = kit;
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const wake = frameWake(rerender);
  const groundGem = (/** @type {string} */ key) => ({
    kind: kindOfKey(key),
    name: p.name(key),
    picture: () => pictureNode(p.picture?.(key, wake) ?? null, el, 'gem-tile-picture'),
  });
  drawCraftStation(detail, kit, rerender, {
    id: 'jeweller', state: _jewel, place: bench, profession: 'jewelcrafting', list: JEWELCRAFTING_RECIPES, short, isGemGame: true,
    clean: (gems) => (gems.length ? t('prof.page.jewel.clean', 'Grind every facet clean to raise the quality one step.') : t('prof.page.jewel.noGems', 'With no gem to grind, the piece keeps the quality it rolls.')),
    busy: benchBusyWord(),
    plain: t('prof.page.jewel.make', 'Make the piece'),
    start: (gems) => t('prof.page.jewel.start', '{n, plural, one {Grind the gem} other {Grind the # gems}}', { n: gems.length }),
    begin: (ask) => {
      _jewel.loop = createGrinding({
        gems: ask.gems.map(groundGem),
        rank: p.book.track('jewelcrafting')?.rank ?? 0,
        band: p.grindBand?.() ?? 1,
        ear: p.grindEar ?? null,
        onEnd: (clean) => { endGame(_jewel); void askCraft(_jewel, rerender, ask, clean); },
        onGone: () => endGame(_jewel),
      });
      _jewel.act = _jewel.loop.act;
    },
    drawAct: (box) => box.append(_jewel.loop.draw(el), setDownButton(el, t('prof.grind.setDown', 'Set the stones down'), () => { setGameDown(_jewel, stonesDownLine()); rerender(); })),
  });
  detail.append(el('p', 'px-note', t('prof.page.jewel.sources', 'Silver, Gold and Platinum come from metal veins, and gems from gem veins (Mining). Amber comes from Amber Trees (Logging). Your piece goes to your pack.')));
}
/** The gems combined, three into one. @param {HTMLElement} detail @param {any} kit @param {() => void} rerender @param {string | null} short */
function drawCombining(detail, { el }, rerender, short) {
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const elsewhere = handsAt(_jewel);
  const wake = frameWake(rerender);
  if (elsewhere) detail.append(el('p', 'px-note', handsLine(elsewhere)));
  drawCombineTab(detail, {
    el, state: _jewel, provider: p, rerender,
    held: (key) => workOf(p.book, key),
    isOpen: p.gemsOpen?.(wake) === true && !!p.smelt,
    canPress: !short && !elsewhere && !chaining() && !_jewel.busy && !_jewel.crafting,
    paysLine: (work) => combineXpLine(work, professionName('jewelcrafting'), craftPayOf(p.book, 'jewelcrafting')),
    combine: async (work, times) => {
      _jewel.busy = true;
      rerender();
      await pressHost(() => p.smelt?.(work.id, times, { told: toldOn(_jewel, rerender) }), (res) => {
        _jewel.busy = false;
        _jewel.word = res?.text ?? null;
        rerender();
        showMade(_jewel, [res]);
      });
    },
    wake,
  });
}
/** The Sockets tab or the Socket Kits tab. @param {HTMLElement} detail @param {any} kit @param {() => void} rerender @param {any} bench */
function drawSockets(detail, { el }, rerender, bench) {
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const wake = frameWake(rerender);
  if (p.sockets?.isOpen(wake) !== true) {
    detail.append(el('p', 'px-note', t('account.refusal.profSocketsClosed', 'Nobody can try for a socket or make a Socket Kit right now.')));
    return;
  }
  const elsewhere = handsAt(_jewel);
  if (elsewhere) detail.append(el('p', 'px-note', handsLine(elsewhere)));
  const { rank = 0, specs = {} } = p.book.track('jewelcrafting') ?? {};
  const pays = /** @type {const} */ ([professionName('jewelcrafting'), craftPayOf(p.book, 'jewelcrafting')]);
  const held = (/** @type {string} */ key) => workOf(p.book, key);
  const openTab = (/** @type {string} */ tab) => { _jewel.tab = tab; _jewel.word = null; rerender(); };
  const page = {
    el, state: _jewel, provider: p, rank, isLapidary: specs[100] === 'lapidary', held, openTab, rerender, wake,
    canPress: !elsewhere && !chaining() && !_jewel.busy && !_jewel.crafting,
    goodsRow: (/** @type {HTMLElement} */ box, /** @type {readonly { key: string, n: number }[]} */ goods, /** @type {string} */ takes) =>
      goodsRow(box, el, goods, { state: _jewel, place: bench, takes }, rerender, wake),
  };
  if (_jewel.tab === 'sockets') {
    const run = async (/** @type {() => Promise<import('../../scenes/socketBenchHost.js').SocketAnswer>} */ ask) => {
      _jewel.busy = true;
      rerender();
      const { ok, opened, text } = await ask();
      _jewel.busy = false;
      if (opened === true) p.grindEar?.facet(true);
      else if (opened === false) p.benchEar?.broken();
      else if (ok) p.benchEar?.set();
      socketPicksOf(_jewel).told = { words: text, isGood: opened ?? ok };
      rerender();
    };
    drawSocketTab(detail, { ...page, page: () => _stationsPage, run: (ask) => void run(ask), payLine: (attempt) => socketXpLine(attempt, ...pays) });
    return;
  }
  drawKitTab(detail, {
    ...page,
    payLine: (attempt) => socketKitXpLine(attempt, ...pays),
    isReady: (box, goods) => {
      const chain = chainNote(box, el, p, p.book, goods);
      _jewel.chained = chain?.ok === true;
      const isPaid = refiningFeeNote(box, el, bench, 0, chain);
      return isPaid && (_jewel.chained || goods.every(({ key, n }) => held(key) >= n));
    },
    makeRow: (acts, { kit: made, gem, ore, goods, isReady }) => {
      const ask = Object.freeze({ id: made.id, heartwood: false, dye: null, gems: [`gem:${gem}`], ore });
      const make = el('button', 'act primary', _jewel.crafting ? benchBusyWord() : t('prof.kits.make', 'Make the kit'));
      make.type = 'button';
      make.disabled = !isReady;
      make.onclick = () => void askCraft(_jewel, rerender, ask, false);
      keepPress(_jewel, 'kit', make);
      acts.append(make);
      craftTimes(acts, el, _jewel, rerender, {
        ready: isReady, most: craftsHeld(goods, p.book, SOCKET_KITS_A_PRESS, purseHolds(bench, 0)),
        once: (run) => p.craft?.(made.id, craftOptions(ask, false, toldOn(_jewel, rerender), run)),
      });
    },
  });
}
/** What an opening came to, for the finished window: why the Essence did or did not come back.
 *  @param {{ slips: number, isSplit: boolean } | null} report the chipping's, or null for a stone cracked open
 *  @param {string | null} claimed what the claim of a clean opening said */
function openedWords(report, claimed) {
  if (claimed) return claimed;
  if (!report) return t('prof.refine.cracked', 'You cracked the stone open.');
  if (report.isSplit) return t('prof.refine.split', 'You ran out of blows, and the stone split by itself.');
  return t('prof.refine.slipped', '{n, plural, one {# slip} other {# slips}}, so the Essence is spent.', { n: report.slips });
}
/** The Unknown Gems tab, and the stone being chipped in its place. @param {HTMLElement} detail @param {any} kit @param {() => void} rerender @param {any} bench */
function drawRefining(detail, { el }, rerender, bench) {
  const p = /** @type {ProfPagesProvider} */ (_provider);
  const refining = /** @type {NonNullable<ProfPagesProvider['refining']>} */ (p.refining);
  const wake = frameWake(rerender);
  /** Shows the gem of an opening. @param {any} opening @param {any} report the chipping's, or null */
  const found = async (opening, report) => {
    const claim = report?.isClean ? await refining.claim(opening.stone.rid, report.blows) : null;
    _jewel.word = `${openedWords(report, claim?.text ?? null)} ${opening.text}`.trim();
    rerender();
    showMade(_jewel, [opening]);
  };
  if (_jewel.loop) {
    const crack = setDownButton(el, t('prof.refine.crackNow', 'Crack it open now'), () => {
      const { opening } = _jewel;
      endGame(_jewel);
      p.benchEar?.freed();
      void found(opening, null);
    });
    const box = el('div', 'prof-craft');
    box.append(_jewel.loop.draw(el), crack);
    detail.append(box);
    return;
  }
  if (refining.isOpen(wake) !== true) {
    detail.append(el('p', 'px-note', t('account.refusal.profRefiningClosed', 'Nobody can open Unknown Gems or trade gems in right now.')));
    return;
  }
  const elsewhere = handsAt(_jewel);
  if (elsewhere) detail.append(el('p', 'px-note', handsLine(elsewhere)));
  const picks = refinePicksOf(_jewel);
  if (!picks.isSettled) {
    picks.isSettled = true;
    refining.settle().then((came) => { if (came) wake(); }, () => {});
  }
  /** Asks the service for a work, with the bench's presses held. @template T @param {() => Promise<T>} ask @returns {Promise<T>} */
  const asked = async (ask) => {
    _jewel.busy = true;
    rerender();
    try { return await ask(); } finally { _jewel.busy = false; }
  };
  const open = async (/** @type {string} */ type, /** @type {boolean} */ isQuick) => {
    const opening = await asked(() => refining.open(type));
    if (!opening.ok || !opening.stone) {
      _jewel.word = opening.text;
      rerender();
    } else if (isQuick) {
      p.benchEar?.freed();
      await found(opening, null);
    } else {
      _jewel.word = null;
      _jewel.opening = opening;
      _jewel.loop = createChipping({
        opened: opening.stone,
        ear: p.benchEar ?? null,
        onEnd: (report) => { endGame(_jewel); void found(opening, report); },
        onGone: () => setGameDown(_jewel, stoneLeftLine()),
      });
      _jewel.act = _jewel.loop.act;
      rerender();
    }
  };
  const trade = async (/** @type {any[]} */ gems, /** @type {string} */ type) => {
    const answer = await asked(() => refining.trade(gems, type));
    Object.assign(picks, { trade: answer.ok ? [] : picks.trade, told: { words: answer.text, isGood: answer.ok } });
    _jewel.word = null;
    if (answer.ok) p.benchEar?.set();
    rerender();
    showMade(_jewel, [answer]);
  };
  drawUnknownTab(detail, {
    el, state: _jewel, provider: p, rerender, wake,
    rank: p.book.track('jewelcrafting')?.rank ?? 0,
    held: (key) => workOf(p.book, key),
    canPress: !elsewhere && !chaining() && !_jewel.busy && !_jewel.crafting,
    isCalm: getPref('gentleActs') === true,
    payLine: refineXpLine(professionName('jewelcrafting'), craftPayOf(p.book, 'jewelcrafting')),
    open: (type, isQuick) => void open(type, isQuick),
    trade: (gems, type) => void trade(gems, type),
    goodsRow: (box, goods, takes) => goodsRow(box, el, goods, { state: _jewel, place: bench, takes }, rerender, wake),
  });
}
/**
 * The jeweler's bench: a Pawn Shop's or a Gem Store's, its fee a piece, or the player's own home's.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 */
function drawJewellerBench(detail, rerender, kit) {
  const { el } = kit;
  const p = _provider;
  if (!p?.jeweller || !p.craft) return;
  const bench = p.jeweller();
  const isFree = FREE_TABS.includes(_jewel.tab);
  const shopWords = () => (isFree ? t('prof.page.jewel.shopFree', 'The jeweler\'s bench. Sockets, Socket Kits and Unknown Gems take no fee.') : t('prof.page.jewel.shop', 'The jeweler\'s bench - {fee} gold a piece.', { fee: bench?.fee ?? 0 }));
  const top = stationTop(detail, kit, {
    id: 'jeweller', state: _jewel, place: bench && isFree ? { ...bench, fee: 0 } : bench, head: t('prof.page.jewel', 'The Jeweler\'s Bench'), down: jewelDownLine(),
    away: t('prof.page.jewel.away', 'Jewelcrafting is done at a jeweler\'s bench: a Pawn Shop\'s or a Gem Store\'s ({fee} gold a piece), or your own home\'s.', { fee: JEWEL_FEE }),
    here: () => (bench?.kind === 'shop' ? shopWords() : t('prof.page.jewel.home', 'Your jeweler\'s bench.')),
  });
  if (!top) return;
  noteFirstUse('jewelcrafting');
  const tabs = JEWEL_TABS.filter(([id]) => !TAB_HOSTS[id] || p[TAB_HOSTS[id]]);
  const pick = (/** @type {string} */ id) => { _jewel.tab = id; _jewel.word = null; socketPicksOf(_jewel).told = null; refinePicksOf(_jewel).told = null; rerender(); };
  choiceRow(detail, el, tabs, { on: _jewel.tab, pick, isLocked: !!_jewel.act });
  if (_jewel.tab === 'combine') drawCombining(detail, kit, rerender, top.short);
  else if (_jewel.tab === 'refine') drawRefining(detail, kit, rerender, bench);
  else if (isFree) drawSockets(detail, kit, rerender, bench);
  else drawJewelry(detail, kit, rerender, bench, top.short);
  if (_jewel.word) detail.append(el('p', 'prof-word', _jewel.word));
}

// ─── PROF12: THE ALCHEMY STATION (bible/06-Systems/Professions-Arc.md 9.3, 37) ─────

/** What the station says away from one. */
const ALCHEMY_AWAY = 'Potions are mixed at an alchemy station: an Alchemist\'s or a Mages Guild hall ({fee} gold a mix), or your own home\'s. A Mortar and Pestle in your pack mixes anywhere.';
export const ALCHEMY_AWAY_LINE = formatMessage(ALCHEMY_AWAY, { fee: ALCHEMY_FEE });   // the English, as the tests compare it
const alchemyAwayLine = () => t('prof.page.alchemy.awayMortar', ALCHEMY_AWAY, { fee: ALCHEMY_FEE });
/** Tests: the station's state. */
export const _alchemyForTests = () => _alchemy;
/**
 * THE ALCHEMY STATION: its track, the door to the Potion Maker (potionMixer.js), where potions are mixed, and a
 * Transmuter's transmutations (two of a metal and a Mercury into the next). At an alchemy station (an Alchemist's, its
 * fee a mix, or the player's own home's), or anywhere with a Mortar and Pestle in the pack: the door alone. `door` the
 * menu's handoff: the page goes down for the window, and comes back where none opened.
 * @param {HTMLElement} detail @param {() => void} rerender
 * @param {{ el: Function, divider: (w: string) => HTMLElement, door?: (fn: () => any) => any }} kit
 */
function drawAlchemyStation(detail, rerender, kit) {
  const { el, divider } = kit;
  const p = _provider;
  if (!p?.alchemy || !p.mix) return;
  const book = p.book;
  const station = p.alchemy();
  detail.append(divider(t('prof.page.alchemy', 'The Alchemy Station')));
  if (!station && !worksWithOwnKit('alchemy')) {
    detail.append(el('p', 'px-note', alchemyAwayLine()));
    return;
  }
  const track = book.track('alchemy');
  const specs = track?.specs ?? {};
  detail.append(el('p', 'px-note', !station ? t('prof.page.alchemy.own', 'Your own Mortar and Pestle. No fee.') : station.kind === 'shop' ? t('prof.page.alchemy.shopMix', 'The alchemist\'s station - {fee} gold a mix.', { fee: station.fee }) : t('prof.page.alchemy.home', 'Your alchemy station.')));
  const short = station ? purseShort(station, 'alchemy') : null;
  if (short) detail.append(el('p', 'px-note prof-short', short));
  const { door } = kit;
  if (typeof p.openMixer === 'function' && door) {
    const open = el('button', 'act primary', t('prof.page.alchemy.open', 'Open the Potion Maker'));
    open.type = 'button';
    open.onclick = () => door(() => p.openMixer?.());
    detail.append(open);
  }
  // A TRANSMUTER'S TRANSMUTATIONS (3.3): two of a metal and a Mercury into the next up the ladder, at a station
  if (p.smelt && station) {
    if (specs[100] === TRANSMUTER.id) drawRefinery(detail, kit, rerender, TRANSMUTE_RECIPES, { state: _alchemy, picks: _alchemy, place: station, short });
    else detail.append(el('p', 'px-note', t('prof.page.alchemy.transmuter', 'A Transmuter (an Alchemy choice at 100) turns two of a metal and a Mercury into one of the next metal up: Tin, Copper, Silver, Gold, Platinum.')));
  }
  detail.append(el('p', 'px-note', t('prof.page.alchemy.sources', 'Herbs come from Herbalism, metals and gems from veins, and body parts from Hunting. Buy the rest at the Apothecaries\' counter. Your potions go to your pack.')));
  if (_alchemy.word) detail.append(el('p', 'prof-word', _alchemy.word));
}

// ─── PROF12: THE ENCHANTING STATION (bible/06-Systems/Professions-Arc.md 9.3, 37) ─────

const ENCHANT_AWAY = 'Disenchanting is done at an enchanting station: a Mages Guild hall ({fee} gold a piece), or your own home\'s. A crafted piece comes apart into Arcane Essence in your Stores.';
export const ENCHANT_AWAY_LINE = formatMessage(ENCHANT_AWAY, { fee: ENCHANT_FEE });   // the English, as the tests compare it
const enchantAwayLine = () => t('prof.page.enchant.away', ENCHANT_AWAY, { fee: ENCHANT_FEE });
/** Tests: the station's state. */
export const _enchantForTests = () => _enchant;
/** AUDIT PROF-541 B8: a piece whose Essence the Stores have no room for. The disenchant still goes ahead. */
export const ENCHANT_FULL_LINE = (room) => t('prof.page.enchant.full', 'Your Stores have room for {n} more Arcane Essence. The rest of this piece\'s Essence will be lost, but you still get the experience.', { n: Math.max(0, room) });
/** What a disenchant's answer adds when its Stores lost Essence: '' when they kept it all, or when the answer has no
 *  `kept` (a realm act that landed, or an older service). @param {any} answer the service's answer data @returns {string} */
export function disenchantLostText(answer) {
  if (!Number.isSafeInteger(answer?.kept) || !Number.isSafeInteger(answer?.essence)) return '';
  const lost = answer.essence - answer.kept;
  return lost > 0 ? ` ${t('prof.page.enchant.lost', 'Your Stores were full, so {n, number} of it was lost.', { n: lost })}` : '';
}
/** DISENCHANT-SAID: a piece whose points make no Essence - listed, greyed, and why (alchemyLaw ESSENCE_POINTS). */
export const ENCHANT_UNDER_LINE = (points) => t('prof.page.enchant.under', '{points, number} points. One Arcane Essence needs {per, number}.', { points, per: ESSENCE_POINTS });
/**
 * DISENCHANT-SAID (FIELD BUGS 2026-10-19f; the owner, 2026-10-19: "List them greyed with the reason"): THE PIECES THE
 * ENCHANTING STATION LISTS, made here and wired by the host (scenes/world.js `disenchantable`), never in it. A player's
 * private report: crafted greaves and pauldrons could not be disenchanted, and the station never said why. PROF12 (9.3,
 * 37) gives a piece its DFU template's enchantment points, one Essence a hundred - Greaves 50, either Pauldron 40, so
 * none at any metal (alchemyLaw piecePoints, essenceOf), and the service refuses them (`prof-no-essence`); the host's
 * list dropped them (`essence > 0`), and the page explained only an empty list. Now the list keeps them: the pack's
 * crafted pieces (a provenance and a recipe - loot never comes apart) that may leave the pack (tradePack tradeRefusal:
 * not worn, bound or a quest's; itemLock isLocked) and carry no market act (`kept`, the market's and the writs' hold),
 * each its points, its Essence (a Disenchanter's twice - `book`'s Enchanting at 50) and its recipe (AUDIT PROF12 E2: the
 * XP's tier). A piece whose form carries enchantment points but under a hundred stays on it with `essence` 0, and the
 * page greys it with the reason; a form with none at all (a dish, a tool, a Repair Kit, the mason's stone) is left off.
 * `loses` says what goes with the piece besides itself: the gems set in it for good.
 * @param {any[]|null|undefined} items the pack @param {{ kept?: (provenance: string) => boolean, book?: any }} [o]
 * @returns {Array<{ provenance: string, name: string, points: number, essence: number, recipe: string, loses?: string }>}
 */
export function disenchantableOf(items, { kept = () => false, book = null } = {}) {
  const disenchanter = book?.track?.('enchanting')?.specs?.[50] === DISENCHANTER;
  return (items ?? []).filter((it) => it?.provenance && typeof it.recipe === 'string' && !tradeRefusal(it) && !isLocked(it) && !kept(it.provenance))
    .map((it) => {
      const r = recipeById(it.recipe);
      const loses = lostGemLines(it).join(' ');
      const points = piecePoints(r, it.hand ?? null);   // as the service counts them: a jewel's Essence did not rise with its points
      return { provenance: it.provenance, name: itemLongName(it), points, essence: essenceOf(points, disenchanter), recipe: it.recipe, ...(loses ? { loses } : {}) };
    }).filter((x) => x.points > 0);
}
/** The parts of a list that a press changes by themselves: what stands over the rows, the rows, and the last word.
 *  @typedef {{ notes: HTMLElement, rows: HTMLElement, word: HTMLElement }} ListParts */
/** @param {HTMLElement} detail @param {Function} el @returns {ListParts} */
function listParts(detail, el) {
  const parts = { notes: el('div'), rows: el('div'), word: el('div') };
  detail.append(parts.notes, parts.rows, parts.word);
  return parts;
}
/**
 * The Enchanting Station: the pieces to take apart, and under them the Reforge with Essence. Only at a station: a Mages
 * Guild hall's, its fee a piece, or a home's. A pack can hold hundreds of pieces and each stands in both lists, so a
 * press brings the page up to date (`updateRows`) and never draws it again whole while it stands.
 * @param {HTMLElement} detail @param {() => void} rerender
 * @param {{ el: Function, divider: (w: string) => HTMLElement, changed?: (hadFocus: boolean) => void }} kit
 */
function drawEnchantingStation(detail, rerender, kit) {
  const p = _provider;
  if (!p?.enchanter || !p.disenchant || !p.disenchantable) return;
  if (!p.enchanter()) {
    detail.append(kit.divider(t('prof.page.enchant', 'The Enchanting Station')), kit.el('p', 'px-note', enchantAwayLine()));
    return;
  }
  const apart = listParts(detail, kit.el), reforge = listParts(detail, kit.el);
  const paint = () => {
    const station = p.enchanter();
    const rank = p.book.track('enchanting')?.rank ?? 0;
    const short = purseShort(station, 'enchanter');
    drawDisenchants(apart, update, kit, station, short);
    drawEssenceReforge(reforge, update, kit, rank, short);   // CRAFT4
  };
  const update = () => {
    // another page stands in this one's place, or the station is behind the player
    if (!detail.isConnected || !p.enchanter()) { rerender(); return; }
    const hadFocus = detail.contains(document.activeElement);
    paint();
    kit.changed?.(hadFocus);
  };
  paint();
}
/**
 * PROF12: the pack's crafted pieces (a provenance - loot is never disenchanted), each the Arcane Essence it would give (a
 * hundred of its enchantment points an Essence, a Disenchanter's twice) and the XP; Disenchant, pressed twice (the piece
 * is gone).
 * @param {ListParts} parts @param {() => void} update
 * @param {{ el: Function, divider: (w: string) => HTMLElement }} kit @param {any} station @param {string | null} short
 */
function drawDisenchants(parts, update, { el, divider }, station, short) {
  const p = _provider;
  const book = p.book;
  const detail = parts.notes;
  detail.replaceChildren(divider(t('prof.page.enchant', 'The Enchanting Station')));
  const track = book.track('enchanting');
  const rank = track?.rank ?? 0;
  const specs = track?.specs ?? {};
  const pct = enchantDiscountPct(rank, specs[50] ?? null);
  detail.append(el('p', 'px-note', [station.kind === 'shop' ? t('prof.page.enchant.shop', 'The guild\'s enchanter - {fee} gold a piece.', { fee: station.fee }) : t('prof.page.enchant.home', 'Your enchanting station.'),
    pct ? t('prof.page.enchant.pctAt', 'The item maker costs you {pct}% less.', { pct }) : ''].filter(Boolean).join(' ')));
  if (short) detail.append(el('p', 'px-note prof-short', short));
  const pieces = p.disenchantable();
  // AUDIT PROF-541 B8: the Essence's room - every origin counted, as the service counts it (storesFullIn's sum) -
  // FB1020h ESSENCE-LOOSE: its loose units too (storesRoomOf)
  const ess = book.store?.(ARCANE_ESSENCE.key) ?? { own: workOf(book, ARCANE_ESSENCE.key) };
  const room = storesRoomOf(book, ess);
  // DISENCHANT-SAID: said when no piece gives Essence - a piece listed under one stands greyed below, its reason beside it
  if (!pieces.some((pc) => pc.essence >= 1)) detail.append(el('p', 'px-note', t('prof.page.enchant.none', 'No crafted piece in your pack has enough enchantment to give Essence. Only pieces a player crafted online can be taken apart.')));
  // CRAFT-LIMIT-SAID: each piece's XP as the service credits it (the Firmament's percent on disenchantXp, under the room the
  // track has left), and the limit's line once where it holds one of them under what it earns
  const pay = craftPayOf(book, 'enchanting');
  // CLOTH-GEMS: a piece made wholly of cloth gives its XP only where its maker's own cloth made it and it was never sold
  // (alchemyLaw disenchantXp's `own`, the piece's bought_with on the service) - the station cannot see that, so it says the
  // figure such a piece gives and, once, the rule
  const ownXp = (/** @type {any} */ pc) => disenchantXp(recipeById(pc.recipe), rank, essenceOf(pc.points), true);
  const capped = capLine(professionName('enchanting'), pay, Math.max(0, ...pieces.map((pc) => paidXp(ownXp(pc), { pct: pay.pct }))));
  if (capped) detail.append(el('p', 'px-note', capped));
  if (pieces.some((pc) => pc.essence >= 1 && counterMade(recipeById(pc.recipe)))) detail.append(el('p', 'px-note', t('prof.page.enchant.cloth', 'A piece made only of cloth gives Enchanting experience only if nothing bought or looted went into it and it was never sold.')));
  const givesOf = (/** @type {any} */ pc) => {
    const base = essenceOf(pc.points);
    return { points: pc.points, essence: pc.essence, xp: paidXp(disenchantXp(recipeById(pc.recipe), rank, base, true), pay) };   // CLOTH-GEMS: an own piece's (the rule said above)
  };
  const drawPiece = (/** @type {any} */ pc) => {
    // DISENCHANT-SAID (the owner: "List them greyed with the reason"): a piece under one Essence - greyed, its reason, its
    // Disenchant never pressed (the service would refuse it: prof-no-essence)
    if (!(pc.essence >= 1)) {
      const row = el('div', 'prof-smelt prof-locked');
      const b = el('button', 'act', t('prof.page.enchant.go', 'Disenchant'));
      b.type = 'button';
      b.disabled = true;
      row.append(el('b', null, pc.name), el('span', 'prof-split', ENCHANT_UNDER_LINE(pc.points)), b);
      return row;
    }
    const row = el('div', 'prof-smelt');
    const gives = givesOf(pc);
    row.append(el('b', null, pc.name), el('span', 'prof-split', specs[50] === DISENCHANTER
      ? t('prof.page.enchant.givesTwo', '{points, number} points: {essence} Arcane Essence, +{xp} Enchanting experience (two for a Disenchanter)', gives)
      : t('prof.page.enchant.gives', '{points, number} points: {essence} Arcane Essence, +{xp} Enchanting experience', gives)));
    const b = el('button', 'act');
    b.type = 'button';
    // the Stores keep what fits and the rest is lost, said before the press - the XP is given whole, so the press stays open
    if (pc.essence > room) row.append(el('span', 'prof-short', ENCHANT_FULL_LINE(room)));
    if (pc.loses) row.append(el('span', 'prof-short', pc.loses));
    b.onclick = async () => {
      if (_enchant.busy) return;
      if (_enchant.armed !== pc.provenance) { _enchant.armed = pc.provenance; update(); return; }
      _enchant.busy = true; update();
      const res = await /** @type {any} */ (p.disenchant)(pc.provenance);
      _enchant.busy = false; _enchant.armed = null; _enchant.word = res?.text ?? null; update();
    };
    row.append(b);
    return row;
  };
  const rows = updateRows(parts.rows, pieces, {
    keyOf: (pc) => pc.provenance,
    saysOf: (pc) => JSON.stringify([pc.name, givesOf(pc), specs[50], pc.essence > room ? room : null, pc.loses]),
    draw: drawPiece,
  });
  // a press changes the words of one button and shuts them all, so neither is a reason to draw a row again
  for (const pc of pieces) {
    if (!(pc.essence >= 1)) continue;
    const b = /** @type {HTMLButtonElement} */ (rows.get(pc.provenance)?.querySelector('button'));
    const armed = _enchant.armed === pc.provenance;
    setWords(b, _enchant.busy && armed ? t('prof.page.enchant.busy', 'Taking it apart...') : armed ? t('prof.page.enchant.armed', 'Press again to destroy it') : t('prof.page.enchant.go', 'Disenchant'));
    b.disabled = _enchant.busy || !!short;
  }
  parts.word.replaceChildren(...(_enchant.word ? [el('p', 'prof-word', _enchant.word)] : []));
}
/** A button's words, set only where they change. @param {HTMLElement} button @param {string} words */
function setWords(button, words) {
  if (button.textContent !== words) button.textContent = words;
}

// ─── CRAFT4: THE TEMPER AND THE REFORGE WITH ESSENCE (bible/06-Systems/Professions-Arc.md 41.7) ─────

/** CRAFT5 (Professions-Arc 41.8): what a Repair Kit's box says - its work, and the reach its quality gives. */
export const KIT_REACH_LINE = 'A Repair Kit restores a quarter of the condition of a weapon or armor of its metal, once. It repairs up to three quarters, or nine tenths with a Superior or Masterwork kit.';
/** What the temper says it is, at the anvil and at the loom. */
export const TEMPER_HOW = (where) => (where === 'loom'
  ? 'A tailor tempers leather armor, Brigandine or a garment one grade better, up to Superior. It takes a found or made piece of Rare or below, half its recipe\'s main material, and that recipe\'s rank.'
  : 'A smith tempers a weapon or a piece of metal armor one grade better, up to Superior. It takes a found or made piece of Rare or below, half its recipe\'s ingots, and that recipe\'s rank.');
/** What the temper says with nothing to take. */
export const TEMPER_NONE = 'Nothing in your pack can be tempered here. Legendary, Aetheric, artifact and Sigil pieces can\'t be tempered, Superior and Masterwork pieces are already at the top, and worn pieces must be taken off first.';
/** Tests: the temper's state and the Reforge with Essence's. */
export const _temperForTests = () => _temper;
export const _essReforgeForTests = () => _essReforge;
/**
 * CRAFT4: THE TEMPER - at the anvil the smith's pieces of the pack (a weapon, plate, a shield, mail), at the loom the
 * tailor's (leather armour, Brigandine, a garment): each a quality step better, up to Superior, for half its recipe's main input
 * from the Stores (temperLaw temperCost) and the craft's XP, at the recipe's rank. Loot and made pieces alike, Rare or
 * below (law 7). Only where the station stands.
 * @param {HTMLElement} detail @param {() => void} rerender @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 * @param {'anvil'|'loom'} where
 */
function drawTemper(detail, rerender, { el, divider }, where) {
  const p = _provider;
  if (!p?.temperable || !p.temper) return;
  const station = (where === 'loom' ? p.loom?.() : p.forge?.()) ?? null;
  if (!station) return;
  const craft = where === 'loom' ? 'outfitting' : 'smithing';
  const book = p.book;
  const rank = book.track(craft)?.rank ?? 0;
  detail.append(divider(where === 'loom' ? 'Temper at the Loom' : 'Temper at the Anvil'), el('p', 'px-note', TEMPER_HOW(where)));
  const short = purseShort(station, where === 'loom' ? 'temperLoom' : 'temperAnvil');   // L10N4: purseShort takes the station, its sentence its own
  if (short) detail.append(el('p', 'px-note prof-short', short));
  const pieces = p.temperable(where);
  if (!pieces.length) detail.append(el('p', 'px-note', TEMPER_NONE));
  // CRAFT-LIMIT-SAID: each temper's XP as the service credits it (the Firmament's percent on temperXp, under the room the
  // track has left), and the limit's line once where it holds one of them under what it earns
  const pay = craftPayOf(book, craft);
  const tempered = pieces.map((pc) => recipeById(pc.recipe)).filter((r) => temperableRecipe(r));
  const held = capLine(professionName(craft), pay, Math.max(0, ...tempered.map((r) => paidXp(temperXp(r, rank), { pct: pay.pct }))));
  if (held) detail.append(el('p', 'px-note', held));
  for (const pc of pieces) {
    const r = recipeById(pc.recipe);
    if (!temperableRecipe(r)) continue;
    const cost = temperCost(r);
    const open = rank >= r.rank, have = workOf(book, cost.key) >= cost.n;
    const row = el('div', 'prof-smelt');
    row.append(el('b', null, pc.name), el('span', 'prof-split', `${QUALITY_NAMES[pc.quality]} to ${QUALITY_NAMES[pc.quality + 1]} - ${cost.n} ${p.name(cost.key)}, +${paidXp(temperXp(r, rank), pay)} ${professionName(craft)} XP`));
    if (open && !have) row.append(el('span', 'prof-short', `Needs ${cost.n} ${p.name(cost.key)}.`));
    const b = el('button', 'act', _temper.busy === pc.item ? 'Tempering...' : open ? 'Temper' : `${professionName(craft)} ${r.rank}`);
    b.type = 'button';
    b.disabled = !!_temper.busy || !!short || !open || !have || !!handsAt(null);
    b.onclick = async () => {
      if (_temper.busy) return;
      _temper.busy = pc.item; _temper.where = where; _temper.word = null; rerender();
      const res = await /** @type {any} */ (p.temper)(pc);
      _temper.busy = null; _temper.word = res?.text ?? null; rerender();
    };
    row.append(b);
    detail.append(row);
  }
  if (_temper.word && _temper.where === where) detail.append(el('p', 'prof-word', _temper.word));
}

/** What the Reforge with Essence says it is, and below its rank. */
/** REFORGE-REPLACE (the owner: "Replace, price rises"): a line is replaced by another kind, any line, the price doubling. */
export const ESSENCE_REFORGE_HOW = () => t('prof.page.reforge.how', 'An Enchanter replaces one line of a Magic piece with a line of another kind for {magic} Arcane Essence, or of a Rare piece for {rare}. Any line can be reforged, and each reforge doubles the price of the next on that piece.', { magic: REFORGE_ESSENCE.magic, rare: REFORGE_ESSENCE.rare });
export const ESSENCE_REFORGE_RANK_LINE = () => t('prof.page.reforge.rank', 'From Enchanting {rank}, you can replace one line of a Magic or Rare piece with a line of another kind here, for Arcane Essence.', { rank: REFORGE_RANK });   // REFORGE-REPLACE: a line replaced, never rolled again
export const ESSENCE_REFORGE_NONE = 'Nothing in your pack can be reforged. It takes an identified Magic or Rare piece you are not wearing.';
/**
 * CRAFT4: THE REFORGE WITH ESSENCE - at the enchanting station, an Enchanter of rank 50's: each known Magic and Rare piece
 * of the pack, each line it may replace (the Loot arc's own Reforge, lootRarity.js reforgeAffix), for 2 or 5 Arcane
 * Essence from the Stores - never gold's units - doubled for every reforge the piece has taken (REFORGE-REPLACE).
 * @param {ListParts} parts @param {() => void} update @param {{ el: Function, divider: (w: string) => HTMLElement }} kit
 * @param {number} rank @param {string|null} short
 */
function drawEssenceReforge(parts, update, { el, divider }, rank, short) {
  const p = _provider;
  if (!p?.reforgeable || !p.essenceReforge) return;
  const detail = parts.notes;
  detail.replaceChildren(divider('Reforge with Essence'));
  if (rank < REFORGE_RANK) { detail.append(el('p', 'px-note', ESSENCE_REFORGE_RANK_LINE())); return; }
  detail.append(el('p', 'px-note', ESSENCE_REFORGE_HOW()));
  const ess = p.book.store?.(ARCANE_ESSENCE.key) ?? { own: workOf(p.book, ARCANE_ESSENCE.key) };
  const have = (ess.own | 0) + (ess.bought | 0) + (ess.loose | 0);   // never gold's units, as the service spends - FB1020h ESSENCE-LOOSE: a station's, its loose too
  const pieces = p.reforgeable();
  if (!pieces.length) detail.append(el('p', 'px-note', ESSENCE_REFORGE_NONE));
  const costOf = (/** @type {any} */ pc) => reforgeEssence(pc.tier, reforgeCount(pc.item));   // REFORGE-REPLACE: its next reforge's, doubled for each it has taken
  const drawPiece = (/** @type {any} */ pc) => {
    const n = costOf(pc);
    const row = el('div', 'prof-smelt');
    row.append(el('b', null, pc.name), el('span', 'prof-split', `${n} Arcane Essence a line`));
    if (have < n) row.append(el('span', 'prof-short', `Needs ${n} Arcane Essence; your Stores hold ${have}.`));
    // FB1017 REFORGE-STACK: a press a line, in a block of their own under the piece - in the row's button track (one cell,
    // `.prof-smelt .act`) every press drew on the first and the name was squeezed to nothing
    const presses = el('div', 'prof-lines');
    for (const line of pc.lines) {
      const b = el('button', 'act');
      b.type = 'button';
      b.onclick = async () => {
        if (_essReforge.busy) return;
        _essReforge.busy = pc.item; _essReforge.word = null; update();
        const res = await /** @type {any} */ (p.essenceReforge)(pc, line.index);
        _essReforge.busy = null; _essReforge.word = res?.text ?? null; update();
      };
      const odds = rerollOdds(el, pc.item, line.index);   // a gem's affix: what it can become, before the player pays
      presses.append(b, ...(odds ? [odds] : []));
    }
    for (const index of spentAffixes(pc.item)) presses.append(el('p', 'px-note', affixLine(pc.item, index)), /** @type {HTMLElement} */ (rerollOdds(el, pc.item, index)));
    row.append(presses);
    return row;
  };
  const priced = pieces.filter(costOf);
  const rows = updateRows(parts.rows, priced, {
    keyOf: (pc) => pc.item,
    saysOf: (pc) => JSON.stringify([pc.name, costOf(pc), have < costOf(pc) ? have : null, pc.lines, pc.item.affixes]),
    draw: drawPiece,
  });
  for (const pc of priced) {
    const presses = [...(rows.get(pc.item)?.querySelectorAll('button') ?? [])];
    for (const [place, b] of presses.entries()) {
      setWords(b, _essReforge.busy === pc.item ? 'Reforging...' : `Reforge: ${pc.lines[place].text}`);
      b.disabled = !!_essReforge.busy || !!short || have < costOf(pc);
    }
  }
  parts.word.replaceChildren(...(_essReforge.word ? [el('p', 'prof-word', _essReforge.word)] : []));
}
