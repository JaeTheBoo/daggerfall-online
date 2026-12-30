// @ts-check
// The special gems a character wears, on the pack window's figure: a row for the weapon's, the armour's and the
// accessories', each with how many work of how many may, and a tile a gem. A press turns one on or off. Worn techniques
// are not here: each takes a key press, so all of them always work.
import { t } from '../systems/textManager.js';
import { GEMS_AT_ONCE } from '../systems/specialGems/gemPicks.js';
import { gemEffectName, effectSentence } from '../systems/specialGems/effectWords.js';
import { chosenGems, toggleGem, wornGems } from '../systems/specialGems/workingGems.js';
import { computeEntityMods } from '../systems/entityMods.js';
import { element } from './domElement.js';
import { SPECIAL_GEM_RINGS } from './socketWells.js';

/** @typedef {import('../net/specialGemLaw.js').SpecialGem} SpecialGem */
/** @typedef {import('../systems/specialGems/gemPicks.js').GemPlace} GemPlace */

/** Each place's word with its count. @type {Readonly<Record<GemPlace, (count: { on: number, most: number }) => string>>} */
const PLACE_LINES = Object.freeze({
  weapon: (count) => t('gem.strip.weapon', 'Weapon gems: {on} of {most} work', count),
  armour: (count) => t('gem.strip.armour', 'Armor gems: {on} of {most} work', count),
  accessory: (count) => t('gem.strip.accessory', 'Accessory gems: {on} of {most} work', count),
});

/** One gem's tile: its picture and its effect's name, lit while it works. @param {SpecialGem} gem @param {boolean} works
 *  @param {Node | null} picture @param {() => void} onPress */
function gemTile(gem, works, picture, onPress) {
  const tile = /** @type {HTMLButtonElement} */ (element('button', 'gemtile'));
  const name = gemEffectName(gem.effect);
  tile.type = 'button';
  tile.style.setProperty?.('--ring', SPECIAL_GEM_RINGS[gem.rarity]);
  tile.setAttribute('aria-pressed', String(works));
  tile.title = `${effectSentence(gem.effect)} ${works ? t('gem.strip.turnOff', 'Press to turn it off.') : t('gem.strip.turnOn', 'Press to turn it on.')}`;
  if (picture) tile.append(picture);
  tile.append(element('span', '', name));
  tile.onclick = (event) => {
    event.stopPropagation();
    onPress();
  };
  return tile;
}

/**
 * The figure's strip with the worn special gems on it.
 * @param {any} wearer @param {HTMLElement | null} strip what the strip holds already, or null
 * @param {{ picture?: (id: string) => Node | null, onToggled: () => void }} how a gem's picture by its id, and what is told
 *   once a press changed which gems work
 * @returns {HTMLElement | null} the strip to show, or null with nothing on it
 */
export function withGemTiles(wearer, strip, { picture = () => null, onToggled }) {
  const worn = wornGems(wearer);
  if (!worn.length) return strip;
  const working = chosenGems(wearer);
  const shown = strip ?? element('div', 'setstrip');
  for (const place of /** @type {GemPlace[]} */ (Object.keys(GEMS_AT_ONCE))) {
    const here = worn.filter((gem) => gem.type === place);
    if (!here.length) continue;
    const on = working.filter((gem) => gem.type === place).length;
    const tiles = element('div', 'gemtiles');
    tiles.append(
      ...here.map((gem) =>
        gemTile(gem, working.includes(gem), picture(gem.id), () => {
          if (!toggleGem(wearer, gem.effect)) return;
          computeEntityMods(wearer);
          onToggled();
        }),
      ),
    );
    shown.append(element('p', 'tradeoff-head', PLACE_LINES[place]({ on, most: GEMS_AT_ONCE[place] })), tiles);
  }
  return shown;
}
