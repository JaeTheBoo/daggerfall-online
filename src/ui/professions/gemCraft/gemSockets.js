// @ts-check
// The top of a gem craft's box: the piece's three sockets on a curve, the first at the top, and under them the piece as it
// will look in the material chosen. A socket is pressed to choose its gem.
import { gemPlaces, TOOL_PLACE_RANKS } from '../../../net/recipeLaw.js';
import { t } from '../../../systems/textManager.js';
import { pictureNode } from '../../menu/menuGlyphs.js';
import { gemThemeWord } from './gemCraftWords.js';
import { openGemPicker, placeWord } from './gemPicker.js';
import { gemPicksOf, gemsLeft, gemsSet, kindOfKey, PLACES_MOST } from './gemPicks.js';
import { gemGlowTone } from './gemTones.js';
import { piecePictureNode, shownPoints } from './shownPiece.js';

/** The side of the piece's picture and of a socket's gem, in the page's pixels. */
const PIECE_BOX = 112;
const GEM_BOX = 48;

/** What a station's page hands the parts of its gem craft. `el` makes an element; `list` is the station's recipes, the
 *  piece's other materials among them; `state` its page state; `rank` the crafter's and `spec50` the choice at 50; `isOpen` whether gems
 *  may be set now, `isLocked` while a small game runs; `held` how many of a good the station may use; `rerender` draws the
 *  page again, and `wake` is told when a late picture lands.
 * @typedef {{ el: Function, recipe: any, list: readonly any[], state: any, rank: number, spec50: string | null, isOpen: boolean,
 *   isLocked: boolean, dye?: number | null, provider: any, held: (key: string) => number, page: Element | null,
 *   rerender: () => void, wake: () => void }} GemCraft */

/** The word under a closed socket: the rank that opens a tool's, or the first material that opens it. @param {GemCraft} craft
 *  @param {number} place */
function closedWord({ recipe, list }, place) {
  if (recipe.kind === 'tool')
    return t('prof.gem.place.opensAtRank', 'Opens at rank {rank}', { rank: TOOL_PLACE_RANKS[place] });
  const opens = list.find((other) => other.product === recipe.product && gemPlaces(other) > place);
  return opens
    ? t('prof.gem.place.opens', 'Opens with {material}', { material: opens.madeOf })
    : t('prof.gem.place.closed', 'Closed');
}

/** One socket. @param {GemCraft} craft @param {number} place */
function socket(craft, place) {
  const { el, recipe, state, provider, held, isLocked, page, rank, rerender, wake } = craft;
  const isClosed = place >= gemPlaces(recipe, rank);
  const key = isClosed ? null : gemPicksOf(state).places[place];
  const isShort = key !== null && gemsLeft(state, recipe, place, key, held, rank) === 0;
  const name = placeWord(place);
  const node = el('div', `gem-place gem-place-${place + 1}`);
  const button = el('button', `gem-socket${key ? ' filled' : isClosed ? ' closed' : ''}${isShort ? ' short' : ''}`);
  button.type = 'button';
  button.disabled = isClosed || isLocked;
  const words = isClosed
    ? closedWord(craft, place)
    : isShort
      ? t('prof.gem.place.short', 'You have none left')
      : key
        ? gemThemeWord(kindOfKey(key), recipe)
        : t('prof.gem.place.choose', 'Choose a gem');
  const title = key ? provider.name(key) : name;
  button.setAttribute(
    'aria-label',
    key ? t('prof.gem.place.change', '{place}: {gem}. Change it', { place: name, gem: title }) : `${name}. ${words}`,
  );
  if (key) {
    button.style.setProperty?.('--glow', gemGlowTone(kindOfKey(key)));
    const picture = pictureNode(provider.picture?.(key, wake, GEM_BOX) ?? null, el, 'gem-socket-picture');
    button.append(...(picture ? [picture] : []));
  } else button.append(el('span', isClosed ? 'gem-bars' : 'gem-plus', isClosed ? '' : '+'));
  button.onclick = () => openGemPicker({ state, recipe, place, held, provider, page, rank, rerender });
  node.append(button, el('b', null, title), el('span', null, words));
  return node;
}

/** Draws the sockets and the piece. @param {HTMLElement} box @param {GemCraft} craft */
export function drawGemSockets(box, craft) {
  const { el, recipe, state, rank, spec50, isOpen, wake, dye = null, provider } = craft;
  const arc = el('div', 'gem-arc');
  if (isOpen)
    arc.append(el('div', 'gem-curve'), ...Array.from({ length: PLACES_MOST }, (_, place) => socket(craft, place)));
  else arc.classList.add('plain');
  const piece = el('div', 'gem-piece');
  const picture = piecePictureNode(recipe, { el, provider, wake, box: PIECE_BOX, dye });
  const stand = el('div', 'gem-pedestal');
  stand.append(...(picture ? [picture] : []));
  piece.append(
    stand,
    el('b', null, recipe.name),
    ...(recipe.kind === 'tool'
      ? [] // a tool is no piece for the item maker
      : [
          el(
            'span',
            null,
            t('prof.page.jewel.points', '{pts, number} enchantment points', { pts: shownPoints(recipe, spec50).total }),
          ),
        ]),
    el(
      'span',
      null,
      gemsSet(state, recipe, isOpen, rank).length
        ? t('prof.gem.usually.set', 'Usually Magic or Rare')
        : t('prof.gem.usually.none', 'Usually Magic: three Minor affixes'),
    ),
  );
  arc.append(piece);
  box.append(arc);
}
