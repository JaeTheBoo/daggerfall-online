// @ts-check
// A gem as a button: its picture, and how many of it the player can use. The Combine tab lays them out by kind and
// grade, and the socket tabs one a kind, with the ores of a third socket beside them.
import { t } from '../../../systems/textManager.js';
import { pictureNode } from '../../menu/menuGlyphs.js';

/**
 * One gem's button.
 * @param {string} key the good's key in the Stores
 * @param {{ el: Function, provider: any, wake: () => void }} page the page's element maker, its host, and what a late picture tells
 * @param {{ count: number, isOn: boolean, isDisabled: boolean, isNamed?: boolean, pick: () => void }} tile `isNamed` writes
 *   the good's name on it, for goods whose pictures are alike
 */
export function gemTile(key, { el, provider, wake }, { count, isOn, isDisabled, isNamed = false, pick }) {
  const tile = el('button', `gem-tile${isOn ? ' on' : ''}`);
  tile.type = 'button';
  tile.disabled = isDisabled;
  tile.setAttribute('aria-pressed', String(isOn));
  tile.setAttribute('aria-label', t('prof.gem.pick.tile', '{gem}, {n} left', { gem: provider.name(key), n: count }));
  const picture = pictureNode(provider.picture?.(key, wake) ?? null, el, 'gem-tile-picture');
  tile.append(
    ...(picture ? [picture] : []),
    ...(isNamed ? [el('b', null, provider.name(key))] : []),
    el('span', null, String(count)),
  );
  tile.onclick = pick;
  return tile;
}
