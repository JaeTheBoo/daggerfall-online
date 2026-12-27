// @ts-check
// The held map's card for a pixel's ore: what its veins can be - its climate's base table (net/nodeLaw.js VEIN_TABLES),
// the rare ores its region holds (net/regionalNodes.js) and its province's richness - and what its dungeons' deep veins
// can be, its climate's own deep ore among them (a woodland dungeon's Moonstone). Every word is read off the law that
// stands the veins, so the card cannot promise an ore the ground would not give. Its words go through the text core, the
// ores' and the lands' names DFU's own.
import { VEIN_TABLES, dungeonVeinTable } from '../net/nodeLaw.js';
import { regionalDraws, mainSourceOres, REGIONAL_DEFAULTS } from '../net/regionalNodes.js';
import { richness } from '../net/provinceNodes.js';
import { materialLabel } from '../systems/professions/profItems.js';
import { REGION_NAMES } from '../formats/mapsTables.js';
import { t } from '../systems/textManager.js';

export const ORE_TIP_TITLE = 'Ore here';

/** An ore as the card names it: DFU's own name, a new ore's without its "Ore" ("Mithril", "Dwarven") and Raw
 *  Stalhrim's without its "Raw", so a province's line fits the card. */
export const oreWord = (key) => materialLabel(key).replace(/ Ore$/, '').replace(/^Raw /, '');

/**
 * The card for one pixel, `{ title, lines }` (ui/eventMapMarks.js readTip's shape), or null where no vein stands (the
 * sea, and every climate without a table).
 * @param {{ climate: number, region?: number|null, tables?: import('../net/regionalNodes.js').RegionalTables }} p the
 *   pixel's climate and region, as the map reads them, and the regional tables in force
 */
export function oreMapTip({ climate, region = null, tables = REGIONAL_DEFAULTS }) {
  const own = VEIN_TABLES[climate];
  if (!own) return null;
  const at = Number.isInteger(region) ? /** @type {number} */ (region) : null;
  const words = (/** @type {readonly string[]} */ keys) => keys.map(oreWord).join(', ');
  const lines = [t('ore.tip.veins', 'Veins: {ores}', { ores: words(own) })];
  const rare = regionalDraws('vein', climate, at, false, tables).map((draw) => draw.material);
  if (rare.length) lines.push(t('ore.tip.rare', 'Rare veins: {ores}', { ores: words(rare) }));
  const mainSource = mainSourceOres(at, tables).filter((ore) => rare.includes(ore));
  if (mainSource.length) lines.push(t('ore.tip.mainSource', 'Main source of {ores}', { ores: words(mainSource) }));
  const rich = at !== null ? richness(at, 'vein') : 1;
  if (rich > 1)
    lines.push(
      t('ore.tip.rich', '{land}: {n}x the veins', { land: REGION_NAMES[/** @type {number} */ (at)], n: rich }),
    );
  lines.push(t('ore.tip.dungeons', 'Dungeons: {ores}', { ores: words(dungeonVeinTable(climate)) }));
  return { title: t('ore.tip.title', ORE_TIP_TITLE), lines };
}
