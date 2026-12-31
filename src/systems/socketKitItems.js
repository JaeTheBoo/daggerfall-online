// @ts-check
// A Socket Kit as an item: minted from its record, and what its card says. A kit holds one try for one socket
// (net/socketLaw.js), weighs nothing and has no quality. A Lapidary's names the gem its try gives back when it fails.
import { PROVENANCE_RE, SOCKET_KIT_KIND, makerMark, recipeById } from '../net/recipeLaw.js';
import { socketKitById, socketKitOf } from '../net/socketLaw.js';
import { mintCondition, setItemFields } from './item/itemTemplates.js';
import { GEM_NAMES } from './loot/gemGrades.js';
import './professions/profTemplates.js'; // it registers the kits' templates
import { t } from './textManager.js';

/** The item group a kit is minted in, a Repair Kit's. */
const KIT_GROUP = 'UselessItems2';

/** Whether an item is a Socket Kit. @param {any} item */
export const isSocketKit = (item) => item?.group === KIT_GROUP && socketKitOf(item) !== null;

/**
 * One kit as its record says it was made, or null for a recipe that is no kit's or an id that is no record's.
 * @param {{ recipe: string, maker?: string|null, gemBack?: string|null }} made @param {string} provenance
 */
export function mintSocketKit({ recipe, maker = null, gemBack = null }, provenance) {
  const kit = socketKitById(recipe);
  if (!kit || recipeById(recipe)?.kind !== SOCKET_KIT_KIND || !PROVENANCE_RE.test(provenance)) return null;
  const item = mintCondition(
    setItemFields({
      group: KIT_GROUP,
      templateIndex: kit.templateIndex,
      material: 0,
      flags: 0,
      variant: 0,
      message: 0,
      stackCount: 1,
    }),
  );
  item.name = kit.name;
  item.recipe = kit.id;
  item.provenance = provenance;
  const mark = makerMark(maker);
  if (mark) item.maker = mark;
  if (gemBack) item.gemBack = gemBack;
  return item;
}

/** What a kit's try is for, by the gear and the socket. @param {string} gear @param {number} nth */
export function socketWord(gear, nth) {
  if (gear === 'accessory') return t('socket.for.accessory', 'the socket of an accessory');
  const which = [
    t('socket.nth.first', 'the first socket'),
    t('socket.nth.second', 'the second socket'),
    t('socket.nth.third', 'the third socket'),
  ][nth - 1];
  return gear === 'weapon'
    ? t('socket.for.weapon', '{socket} of a weapon', { socket: which })
    : t('socket.for.armour', '{socket} of a piece of armor or a shield', { socket: which });
}

/** The lines a kit's card carries: the one try it holds, and the gem a Lapidary's gives back. Empty for any other item.
 *  @param {any} item @returns {string[]} */
export function socketKitLines(item) {
  const kit = isSocketKit(item) ? socketKitOf(item) : null;
  if (!kit) return [];
  const gem = GEM_NAMES[item.gemBack];
  return [
    t('socket.kit.holds', 'Holds one try for {what}.', { what: socketWord(kit.gear, kit.nth) }),
    ...(gem ? [t('socket.kit.gemBack', 'If the try fails, you get a {gem} back.', { gem })] : []),
  ];
}
