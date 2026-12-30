// @ts-check
// The Sockets tab of the jeweler's bench: a piece from the pack, its sockets open and closed, and the try for the next
// one, by hand or with a Socket Kit. The host lists the pieces and makes the try (scenes/socketBenchHost.js).
import { socketAverageTries, socketKitFor } from '../../../net/socketLaw.js';
import { MASTERWORK, QUALITY_NAMES } from '../../../net/recipeLaw.js';
import { SOCKET_EMPTY, socketCount, socketsOf, rarityOf, tierLabel } from '../../../systems/loot/lootRarity.js';
import { imprintFillsSocket, socketMost } from '../../../systems/loot/socketGear.js';
import { itemLongName } from '../../../systems/item/itemInfo.js';
import { specialGemSample } from '../../../systems/gems.js';
import { readSetGem } from '../../../systems/specialGems/setGems.js';
import { setGemText } from '../../../systems/specialGems/specialGemWords.js';
import { t } from '../../../systems/textManager.js';
import { pictureNode } from '../../menu/menuGlyphs.js';
import { SPECIAL_GEM_RINGS } from '../../socketWells.js';
import { openGemSet } from './gemSetWindow.js';
import { chosenGoods, pickKit, socketPicksOf } from './socketPicks.js';
import { addedWords, kitWord, moreWords, oddsWords, socketGearWord, socketRowWord } from './socketWords.js';
import { drawTryGoods } from './tryGoods.js';

/** @typedef {import('../../../scenes/socketBenchHost.js').SocketPiece} SocketPiece */
/** @typedef {import('./tryGoods.js').SocketPage} SocketPage */
/** What the tab asks besides: `payLine` says what a try pays, `run` makes one, by hand or with a kit, or sets a gem, and
 *  `page` is what a window stands over.
 *  @typedef {SocketPage & { payLine: (attempt: any) => string, run: (ask: () => Promise<any>) => void,
 *    page: () => Element | null }} SocketTab */

/** The side of a piece's picture on its tile and on the bench, in the page's pixels. */
const TILE_PICTURE = 46;
const BENCH_PICTURE = 160;
/** The side of a set gem's picture in its well. */
const WELL_PICTURE = 26;

/** What a piece is, under its name: its quality and its tier. @param {any} item */
const makeWords = (item) =>
  [item.quality >= MASTERWORK ? QUALITY_NAMES[MASTERWORK] : '', rarityOf(item) === 'common' ? '' : tierLabel(item)]
    .filter(Boolean)
    .join(' ');
/** @param {SocketPage} page @param {any} item @param {number} box */
const pictureOf = ({ el, provider, wake }, item, box) =>
  pictureNode(provider.itemPicture?.(item, wake, box) ?? null, el, 'gem-piece-picture');

/** The pack's pieces, a tile each. The list keeps its place through a redraw. @param {HTMLElement} box @param {SocketTab} page
 *  @param {readonly SocketPiece[]} pieces @param {SocketPiece} chosen */
function pieceTiles(box, page, pieces, chosen) {
  const { el, state, rerender } = page;
  const picks = socketPicksOf(state);
  const list = el('div', 'prof-tiles socket-pieces');
  for (const piece of pieces) {
    const tile = el('button', `prof-family${piece === chosen ? ' on' : ''}`);
    tile.type = 'button';
    tile.setAttribute('aria-pressed', String(piece === chosen));
    const picture = pictureOf(page, piece.item, TILE_PICTURE);
    const open = t('prof.sockets.count', '{open} of {most} sockets', {
      open: socketCount(piece.item),
      most: socketMost(piece.item),
    });
    tile.append(
      ...(picture ? [picture] : []),
      el('b', null, piece.name),
      el('span', null, [makeWords(piece.item), open].filter(Boolean).join(', ')),
    );
    tile.onclick = () => {
      Object.assign(picks, { piece: piece.id, told: null });
      rerender();
    };
    list.append(tile);
  }
  list.onscroll = () => {
    picks.scroll = list.scrollTop;
  };
  globalThis.requestAnimationFrame?.(() => {
    list.scrollTop = picks.scroll;
  });
  box.append(el('b', 'gem-head', t('prof.sockets.piece', 'Piece to work on')), list);
}

/** What an open socket holds: `words`, its special `gem`, and whether it is empty.
 *  @typedef {{ words: string, gem: import('../../../net/specialGemLaw.js').SpecialGem | null, isEmpty: boolean }} OpenSocket */
/** Each open socket of a piece, its imprint gem's first. @param {any} item @returns {OpenSocket[]} */
const openSocketsOf = (item) => [
  ...(imprintFillsSocket(item)
    ? [{ words: t('prof.sockets.imprint', 'Holds an imprint gem.'), gem: null, isEmpty: false }]
    : []),
  ...socketsOf(item).map((/** @type {string} */ held) => {
    const gem = readSetGem(held)?.gem ?? null;
    const isEmpty = held === SOCKET_EMPTY;
    if (gem) return { words: setGemText(gem), gem, isEmpty };
    return { words: isEmpty ? t('prof.sockets.open', 'Open.') : t('prof.sockets.filled', 'Holds a gem.'), gem, isEmpty };
  }),
];
/** A socket's round well: shut, empty, or with its special gem in a ring of its rarity's colour.
 *  @param {SocketTab} page @param {OpenSocket | undefined} socket */
function socketWell(page, socket) {
  const well = page.el('span', `socket-well${socket ? '' : ' shut'}`);
  if (!socket?.gem) return well;
  well.style.setProperty?.('--ring', SPECIAL_GEM_RINGS[socket.gem.rarity]);
  well.classList.add('set');
  const picture = pictureOf(page, specialGemSample(socket.gem.id), WELL_PICTURE);
  if (picture) well.append(picture);
  return well;
}
/** The press that sets a special gem, on the piece's first empty socket. @param {SocketTab} page @param {any} item @param {string} name */
function setGemPress({ el, provider, canPress, run, page }, item, name) {
  const gems = provider.sockets.gemsFor(item);
  const press = el('button', 'act', t('prof.gemSet.press', 'Set a gem ({n})', { n: gems.length }));
  press.type = 'button';
  press.disabled = !canPress || !gems.length;
  press.onclick = () =>
    openGemSet({ name, gems, provider, page: page(), setGem: (gem) => run(() => provider.sockets.setGem(item, gem)) });
  return press;
}

/** The piece on the bench, with a row for each socket it can have. @param {HTMLElement} box @param {SocketTab} page @param {SocketPiece} piece */
function pieceView(box, page, { item, name }) {
  const { el } = page;
  const bench = el('div', 'socket-bench');
  const stand = el('div', 'socket-stand');
  const picture = pictureOf(page, item, BENCH_PICTURE);
  stand.append(...(picture ? [picture] : []), el('b', null, itemLongName(item)), el('span', null, makeWords(item)));
  const rows = el('ul', 'socket-rows');
  const open = openSocketsOf(item);
  const firstEmpty = open.findIndex(({ isEmpty }) => isEmpty);
  for (let at = 0; at < socketMost(item); at++) {
    const row = el('li', at < open.length ? null : 'closed');
    const words = el('div');
    const is =
      open[at]?.words ??
      (at === open.length
        ? t('prof.sockets.next', 'Closed. The next one to open.')
        : t('prof.sockets.closed', 'Closed.'));
    words.append(el('b', null, socketRowWord(at + 1)), el('small', null, is));
    if (at === firstEmpty) words.append(setGemPress(page, item, name));
    row.append(socketWell(page, open[at]), words);
    rows.append(row);
  }
  bench.append(stand, rows);
  box.append(bench);
}

/** The chance of the next try, and what the failed ones added to it. @param {HTMLElement} box @param {Function} el @param {NonNullable<SocketPiece['next']>} next */
function oddsRow(box, el, next) {
  const { attempt, fails, isHard } = next;
  const row = el('p', 'gem-points');
  const words = fails
    ? t(
        'prof.sockets.chanceAdded',
        'chance: {first}, and {added} for {n, plural, one {# failed try} other {# failed tries}}',
        { first: oddsWords({ attempt, fails: 0, isHard }), added: addedWords(next), n: fails },
      )
    : t('prof.sockets.chance', 'chance');
  row.append(el('strong', null, oddsWords(next)), el('span', null, words));
  const facts = [
    t('prof.sockets.noHarm', 'A failed try never harms the piece, and raises the chance of the next one by {more}.', {
      more: moreWords(next),
    }),
    t('prof.sockets.average', 'From here it takes about {n} tries on average.', {
      n: socketAverageTries(attempt, fails, isHard).toFixed(1),
    }),
    ...(isHard
      ? [
          t(
            'prof.sockets.hard',
            "A Masterwork, a Master's work or an Aetheric piece has half the chance of other gear.",
          ),
        ]
      : []),
  ];
  box.append(row, ...facts.map((fact) => el('p', 'px-note', fact)));
}

/** The try for the piece's next socket. @param {HTMLElement} box @param {SocketTab} page @param {SocketPiece} piece */
function tryPanel(box, page, { item, next, why }) {
  const { el, state, provider, rank, held, canPress, isLapidary } = page;
  const picks = socketPicksOf(state);
  if (!next || why) {
    const words =
      why === 'full'
        ? t('prof.sockets.full', 'Every socket of this piece is open.')
        : t('prof.sockets.unknown', 'This piece is not identified yet.');
    box.append(el('p', 'px-note', words));
    return;
  }
  const { attempt, gear, nth } = next;
  oddsRow(box, el, next);
  const chosen = chosenGoods(picks, attempt, held);
  drawTryGoods(box, page, { attempt, chosen, picks, title: t('prof.sockets.uses', 'Each try uses up') });
  box.append(el('p', 'px-note', page.payLine(attempt)));
  if (isLapidary)
    box.append(el('p', 'px-note', t('prof.sockets.lapidary', 'A Lapidary keeps the gem when a try fails.')));
  if (rank < attempt.rank)
    box.append(
      el(
        'p',
        'px-note prof-short',
        t(
          'prof.sockets.rank',
          'Your own hands can try for this socket at Jewelcrafting rank {rank}. A Socket Kit works at any rank.',
          { rank: attempt.rank },
        ),
      ),
    );
  const kits = provider.sockets.kits(gear, nth).length;
  const acts = el('div', 'prof-acts');
  /** @param {string} look @param {string} words @param {boolean} isReady @param {() => void} run */
  const press = (look, words, isReady, run) => {
    const button = el('button', look, words);
    button.type = 'button';
    button.disabled = !isReady;
    button.onclick = run;
    acts.append(button);
  };
  press(
    'act primary',
    t('prof.sockets.try', 'Try for the socket'),
    canPress && rank >= attempt.rank && chosen.isHeld,
    () => page.run(() => provider.sockets.tryByHand(item, { gem: chosen.gem, ore: chosen.ore })),
  );
  press('act', t('prof.sockets.useKit', 'Use a Socket Kit ({n})', { n: kits }), canPress && kits > 0, () =>
    page.run(() => provider.sockets.tryWithKit(item)),
  );
  press('act', t('prof.sockets.toKits', 'Make Socket Kits'), true, () => {
    pickKit(picks, { gear, nth });
    page.openTab('kits');
  });
  const kit = socketKitFor(gear, nth);
  if (kit)
    box.append(
      el(
        'p',
        'px-note',
        t('prof.sockets.takes', 'This socket takes a {kit}, made for this kind of gear: {gear}. Anyone can use one.', {
          kit: kitWord(nth),
          gear: socketGearWord(gear),
        }),
      ),
    );
  box.append(acts);
}

/** Draws the tab. @param {HTMLElement} detail @param {SocketTab} page */
export function drawSocketTab(detail, page) {
  const { el, state, provider } = page;
  const picks = socketPicksOf(state);
  const pieces = /** @type {SocketPiece[]} */ (provider.sockets.pieces());
  if (!pieces.length) {
    detail.append(
      el(
        'p',
        'px-note',
        t(
          'prof.sockets.none',
          'You carry no weapon, armor or accessory that takes a socket. Artifacts, quest items, clothing and arrows take none.',
        ),
      ),
    );
    return;
  }
  const chosen = pieces.find(({ id }) => id === picks.piece) ?? pieces[0];
  picks.piece = chosen.id;
  const box = el('div', 'prof-craft');
  detail.append(box);
  pieceTiles(box, page, pieces, chosen);
  pieceView(box, page, chosen);
  if (picks.told) {
    const told = el('p', `socket-told${picks.told.isGood ? '' : ' bad'}`, picks.told.words);
    told.setAttribute('role', 'status');
    box.append(told);
  }
  tryPanel(box, page, chosen);
}
