// @ts-check
// The held map's card for a pixel's ore: what its veins can be - its climate's base table (net/nodeLaw.js VEIN_TABLES),
// the rare ores its region holds (net/regionalNodes.js) and its province's richness - and what its dungeons' deep veins
// can be. Every word is read off the law that stands the veins, so the card cannot promise an ore the ground would not
// give. A dungeon's deep veins draw their whole table on anyone's word; only its climate's own ore (deepClimateOres: a
// woodland dungeon's Moonstone) waits on that dungeon's witnesses, and the card says so. Its words go through the text
// core, the ores' and the lands' names DFU's own.
import { VEIN_TABLES, DUNGEON_VEINS, deepClimateOres, WITNESS } from '../net/nodeLaw.js';
import { regionalDraws, mainSourceOres } from '../net/regionalNodes.js';
import { richness } from '../net/provinceNodes.js';
import { materialLabel } from '../systems/professions/profItems.js';
import { REGION_NAMES } from '../formats/mapsTables.js';
import { t, intlLocale } from '../systems/textManager.js';

export const ORE_TIP_TITLE = 'Ore here';
/** The rule a dungeon's own ore waits on, in English (`{n}` WITNESS.confirm), said under the dungeon's line. */
const WITNESS_RULE = 'Witnessed once {n} players with accounts at least a week old gather here';
/** A climate's deep ore, which waits on the dungeon's own witnesses. */
const DEEP_ONLY = '{ores} only in witnessed dungeons';

/** An ore as the card names it: DFU's own name, a new ore's without its "Ore" ("Mithril", "Dwarven Scrap"). */
export const oreWord = (key) => materialLabel(key).replace(/ Ore$/, '');
/** "Gold", "Gold or Ebony", "Gold, Platinum or Mithril" - in another language, its own (Intl.ListFormat's disjunction). */
const orList = (words) => {
  if (words.length < 2) return words.join('');
  const loc = intlLocale();
  if (!String(loc).startsWith('en')) {
    try {
      return new Intl.ListFormat(loc, { type: 'disjunction' }).format(words);
    } catch {
      /* the English below */
    }
  }
  return `${words.slice(0, -1).join(', ')} or ${words[words.length - 1]}`;
};

/**
 * The card for one pixel, `{ title, lines }` (ui/eventMapMarks.js readTip's shape), or null where no vein stands (the
 * sea, and every climate without a table).
 * @param {{ climate: number, region?: number|null }} p the pixel's climate and region, as the map reads them
 */
export function oreMapTip({ climate, region = null }) {
  const own = VEIN_TABLES[climate];
  if (!own) return null;
  const at = Number.isInteger(region) ? /** @type {number} */ (region) : null;
  const words = (/** @type {readonly string[]} */ keys) => keys.map(oreWord).join(', ');
  const lines = [t('ore.tip.veins', 'Veins: {ores}', { ores: words(own) })];
  const rare = regionalDraws('vein', climate, at).map((draw) => draw.material);
  if (rare.length) lines.push(t('ore.tip.rare', 'Rare veins: {ores}', { ores: words(rare) }));
  const mainSource = mainSourceOres(at).filter((ore) => rare.includes(ore));
  if (mainSource.length) lines.push(t('ore.tip.mainSource', 'Main source of {ores}', { ores: words(mainSource) }));
  const rich = at !== null ? richness(at, 'vein') : 1;
  if (rich > 1)
    lines.push(
      t('ore.tip.rich', '{land}: {n}x the veins', { land: REGION_NAMES[/** @type {number} */ (at)], n: rich }),
    );
  lines.push(t('ore.tip.dungeons', 'Dungeons: {ores}', { ores: words(DUNGEON_VEINS) }));
  const deep = deepClimateOres(climate).map(oreWord);
  if (deep.length)
    lines.push(
      t('ore.tip.deepOnly', DEEP_ONLY, { ores: orList(deep) }),
      t('ore.tip.rule', WITNESS_RULE, { n: WITNESS.confirm }),
    );
  return { title: t('ore.tip.title', ORE_TIP_TITLE), lines };
}
