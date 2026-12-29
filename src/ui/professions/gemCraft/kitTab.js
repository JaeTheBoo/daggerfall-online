// @ts-check
// The Socket Kits tab of the jeweler's bench: the First, Second or Third kit, the gear it is for, the chance it gives,
// and what goes into one. A kit is one try, which anyone can make on their own piece.
import { recipeById } from '../../../net/recipeLaw.js';
import { SOCKET_GEAR, socketKitFor } from '../../../net/socketLaw.js';
import { t } from '../../../systems/textManager.js';
import { piecePictureNode } from './shownPiece.js';
import { chosenGoods, pickKit, socketPicksOf } from './socketPicks.js';
import { kitWord, moreWords, oddsWords, socketGearWord } from './socketWords.js';
import { drawTryGoods } from './tryGoods.js';

/** @typedef {import('../../../net/socketLaw.js').SocketKit} SocketKit */
/** @typedef {import('./tryGoods.js').SocketPage} SocketPage */
/** What the tab asks besides: what a kit pays, whether its goods are held or can be refined, and the presses.
 *  @typedef {SocketPage & { payLine: (attempt: any) => string,
 *    isReady: (box: HTMLElement, goods: readonly { key: string, n: number }[]) => boolean,
 *    makeRow: (acts: HTMLElement, make: { kit: SocketKit, gem: string, ore: string | null, isReady: boolean,
 *      goods: readonly { key: string, n: number }[] }) => void }} KitTab */

/** The three kits, by the socket each is for. */
const KIT_PLACES = Object.freeze([1, 2, 3]);
/** The piece whose picture stands for each kind of gear, by its recipe. */
const GEAR_SHOWN = Object.freeze({
  weapon: 'waraxe:steel',
  armour: 'kiteshield:steel',
  accessory: 'amulet:platinum:set',
});
/** The side of a tile's picture, in the page's pixels. */
const TILE_PICTURE = 60;

/** The gear a kit of this place can be for. @param {number} nth */
const fitsWords = (nth) =>
  SOCKET_GEAR.filter((gear) => socketKitFor(gear, nth))
    .map((gear) => socketGearWord(/** @type {import('../../../net/socketLaw.js').SocketGear} */ (gear)))
    .join(', ');

/** The kits and the gear, a tile each. @param {HTMLElement} box @param {KitTab} page */
function kitTiles(box, page) {
  const { el, state, provider, wake, rerender } = page;
  const picks = socketPicksOf(state);
  /** @param {string} title @param {readonly { recipe: string, words: string, note: string, isOn: boolean, isOff: boolean, pick: any }[]} choices */
  const row = (title, choices) => {
    const tiles = el('div', 'prof-tiles');
    for (const { recipe, words, note, isOn, isOff, pick } of choices) {
      const tile = el('button', `prof-family${isOn ? ' on' : ''}`);
      tile.type = 'button';
      tile.disabled = isOff;
      tile.setAttribute('aria-pressed', String(isOn));
      const picture = piecePictureNode(recipeById(recipe), { el, provider, wake, box: TILE_PICTURE });
      tile.append(...(picture ? [picture] : []), el('b', null, words), el('span', null, note));
      tile.onclick = () => {
        pickKit(picks, pick);
        rerender();
      };
      tiles.append(tile);
    }
    box.append(el('b', 'gem-head', title), tiles);
  };
  const { nth: chosenPlace, gear: chosenGear } = picks.kit;
  row(
    t('prof.kits.kit', 'Socket Kit'),
    KIT_PLACES.map((nth) => ({
      recipe: /** @type {SocketKit} */ (socketKitFor('weapon', nth)).id,
      words: kitWord(nth),
      note: fitsWords(nth),
      isOn: nth === chosenPlace,
      isOff: false,
      pick: { nth },
    })),
  );
  row(
    t('prof.kits.gear', 'Gear it is for'),
    /** @type {import('../../../net/socketLaw.js').SocketGear[]} */ ([...SOCKET_GEAR]).map((gear) => ({
      recipe: GEAR_SHOWN[gear],
      words: socketGearWord(gear),
      note: socketKitFor(gear, chosenPlace)
        ? t('prof.kits.held', 'You hold {n}', { n: provider.sockets.kits(gear, chosenPlace).length })
        : t('prof.kits.noSocket', 'Has no such socket'),
      isOn: gear === chosenGear,
      isOff: !socketKitFor(gear, chosenPlace),
      pick: { gear },
    })),
  );
}

/** Draws the tab. @param {HTMLElement} detail @param {KitTab} page */
export function drawKitTab(detail, page) {
  const { el, state, rank, held, canPress, isLapidary } = page;
  const picks = socketPicksOf(state);
  const box = el('div', 'prof-craft');
  detail.append(box);
  kitTiles(box, page);
  const kit = /** @type {SocketKit} */ (socketKitFor(picks.kit.gear, picks.kit.nth));
  const { attempt } = kit;
  const first = { attempt, fails: 0, isHard: false };
  const chance = el('p', 'gem-points');
  chance.append(
    el('strong', null, oddsWords(first)),
    el(
      'span',
      null,
      t('prof.kits.chance', 'chance, and {more} more for each failed try on that piece', { more: moreWords(first) }),
    ),
  );
  box.append(
    el('b', 'gem-head', kit.name),
    chance,
    el(
      'p',
      'px-note',
      t('prof.kits.one', "One kit is one try. A Masterwork, a Master's work or an Aetheric piece has half the chance."),
    ),
    el(
      'p',
      'px-note',
      t(
        'prof.kits.anyone',
        "Anyone can use it at a jeweler's bench, at any rank. It can be stored, traded, sold and ordered.",
      ),
    ),
  );
  const chosen = chosenGoods(picks, attempt, held);
  drawTryGoods(box, page, { attempt, chosen, picks, title: t('prof.kits.uses', 'Each kit uses up') });
  const hasGoods = page.isReady(box, chosen.goods);
  box.append(el('p', 'px-note', page.payLine(attempt)));
  if (isLapidary)
    box.append(el('p', 'px-note', t('prof.kits.lapidary', "A Lapidary's kit gives its gem back when the try fails.")));
  const isOpen = rank >= attempt.rank;
  if (!isOpen)
    box.append(
      el(
        'p',
        'px-note prof-short',
        t('prof.kits.rank', 'This kit opens at Jewelcrafting rank {rank}.', { rank: attempt.rank }),
      ),
    );
  const acts = el('div', 'prof-acts');
  page.makeRow(acts, {
    kit,
    gem: chosen.gem,
    ore: chosen.ore,
    goods: chosen.goods,
    isReady: canPress && isOpen && hasGoods,
  });
  const toPieces = el('button', 'act', t('prof.kits.toPieces', 'Use a kit on a piece'));
  toPieces.type = 'button';
  toPieces.onclick = () => {
    /** @type {import('../../../scenes/socketBenchHost.js').SocketPiece[]} */
    const pieces = page.provider.sockets.pieces();
    const wants = pieces.find(({ next, why }) => !why && next?.gear === kit.gear && next.nth === kit.nth);
    if (wants) Object.assign(picks, { piece: wants.id, told: null });
    page.openTab('sockets');
  };
  acts.append(toPieces);
  box.append(acts);
}
