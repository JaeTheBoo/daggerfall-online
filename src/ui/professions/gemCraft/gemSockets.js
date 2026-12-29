// @ts-check
// The top of a gem craft's box: the piece's three sockets on a curve, the first at the top, and under them the piece as it
// will look in the material chosen. A socket is pressed to choose its gem.
import { gemPlaces } from '../../../net/recipeLaw.js';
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

/**
 * What a station's page hands the parts of its gem craft.
 * @typedef {object} GemCraft
 * @property {Function} el makes an element: its tag, its class, its words
 * @property {any} recipe @property {readonly any[]} list the station's recipes, the piece's other materials among them
 * @property {any} state the station's page state @property {string | null} spec50 the crafter's choice at 50
 * @property {boolean} isOpen whether the crafter may set gems now @property {boolean} isLocked while a small game runs
 * @property {number | null} [dye] a garment's dye
 * @property {any} provider the pages' host @property {(key: string) => number} held how many of a good the station may use
 * @property {Element | null} page @property {() => void} rerender draws the page again
 * @property {() => void} wake told when a late picture lands
 */

/** The word under a closed socket: the first material that opens it. @param {GemCraft} craft @param {number} place */
function closedWord({ recipe, list }, place) {
  const opens = list.find((other) => other.product === recipe.product && gemPlaces(other) > place);
  return opens
    ? t('prof.gem.place.opens', 'Opens with {material}', { material: opens.madeOf })
    : t('prof.gem.place.closed', 'Closed');
}

/** One socket. @param {GemCraft} craft @param {number} place */
function socket(craft, place) {
  const { el, recipe, state, provider, held, isLocked, page, rerender, wake } = craft;
  const isClosed = place >= gemPlaces(recipe);
  const key = isClosed ? null : gemPicksOf(state).places[place];
  const isShort = key !== null && gemsLeft(state, recipe, place, key, held) === 0;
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
        ? gemThemeWord(kindOfKey(key))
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
  button.onclick = () => openGemPicker({ state, recipe, place, held, provider, page, rerender });
  node.append(button, el('b', null, title), el('span', null, words));
  return node;
}

/** Draws the sockets and the piece. @param {HTMLElement} box @param {GemCraft} craft */
export function drawGemSockets(box, craft) {
  const { el, recipe, state, spec50, isOpen, wake, dye = null, provider } = craft;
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
    el(
      'span',
      null,
      t('prof.page.jewel.points', '{pts, number} enchantment points', { pts: shownPoints(recipe, spec50).total }),
    ),
    el(
      'span',
      null,
      gemsSet(state, recipe, isOpen).length
        ? t('prof.gem.usually.set', 'Usually Magic or Rare')
        : t('prof.gem.usually.none', 'Usually Magic: three Minor affixes'),
    ),
  );
  arc.append(piece);
  box.append(arc);
}
