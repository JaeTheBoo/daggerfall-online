// @ts-check
// The Enchanting Station's list of what it can take apart: a card for each crafted piece of the pack with its picture, its
// stats and what it gives, as many of them chosen as the player likes, and one button that takes them all apart. The
// pieces come from disenchantPieces.js, what is chosen from disenchantPicks.js, and disenchantRun.js does the work.
import { ESSENCE_POINTS } from '../../../net/alchemyLaw.js';
import { itemLookRows } from '../../../systems/item/itemLook.js';
import { rarityAttr } from '../../../systems/loot/lootRarity.js';
import { t } from '../../../systems/textManager.js';
import { element } from '../../domElement.js';
import { repaintKeepingScroll } from '../../domRepaint.js';
import { tilesIn, WALK_KEYS, walkTiles } from '../../gridWalk.js';
import { SLOT_BOX } from '../../iconFit.js';
import { picOf, siftBar, siftEntries } from '../../packPicker.js';
import { virtualRows } from '../../virtualRows.js';
import { SETTLE_MS } from '../stationWindow.js';
import {
  chooseShown,
  chosenOf,
  givesEssence,
  stopRun,
  sweptPieces,
  tierWords,
  togglePiece,
  totalsOf,
} from './disenchantPicks.js';
import { runDisenchant } from './disenchantRun.js';

/** @typedef {import('./disenchantPicks.js').BenchPiece} BenchPiece */
/** The prefix of the focus keys, which keep the keyboard's place through a redraw. */
const FOCUS = 'disenchant';

/** What the list is drawn with. `picture` draws an item in a box of a side, or answers null while it is made; `room` is how
 *  much more Essence the Stores take and `xpRoom` how much more experience the track does; `fee` is the enchanter's gold
 *  for a piece and `purse` what the player carries (null where nobody says); `isShut` whether the station takes no press.
 *  @typedef {{ state: import('./disenchantPicks.js').DisenchantState, pieces: readonly BenchPiece[], room: number,
 *    xpRoom: number, fee: number, purse: number | null, isDoubled: boolean, isShut: boolean, rerender: () => void,
 *    picture: ((item: any, wake: () => void, box: number) => any) | null,
 *    disenchant: Parameters<typeof runDisenchant>[2] }} Bench */
/** Why a piece under one Essence is greyed. @param {number} points */
export const underOneLine = (points) =>
  t('prof.page.enchant.under', '{points, number} points. One Arcane Essence needs {per, number}.', {
    points,
    per: ESSENCE_POINTS,
  });
/** What the Stores have no room for. The pieces still come apart. @param {number} room @param {number} lost */
export const storesFullLine = (room, lost) =>
  t(
    'prof.page.enchant.fullMany',
    'Your Stores have room for {room, number} more Arcane Essence. {lost, number} of it will be lost, but you still get the experience.',
    { room, lost },
  );

/** What a piece gives. @param {BenchPiece} piece @param {boolean} isDoubled */
function givesWords({ points, essence, xp }, isDoubled) {
  const gives = { points, essence, xp };
  return isDoubled
    ? t(
        'prof.page.enchant.givesTwo',
        '{points, number} points: {essence} Arcane Essence, +{xp} Enchanting experience (two for a Disenchanter)',
        gives,
      )
    : t(
        'prof.page.enchant.gives',
        '{points, number} points: {essence} Arcane Essence, +{xp} Enchanting experience',
        gives,
      );
}

/** A button of the page. @param {string} look @param {string} words @param {string} focus @param {() => void} press */
function actButton(look, words, focus, press) {
  const button = element('button', look, words);
  button.type = 'button';
  button.setAttribute('data-focus', `${FOCUS}|${focus}`);
  button.onclick = press;
  return button;
}

/** A piece's picture, which draws itself again when it lands late. @param {BenchPiece} piece @param {Bench} bench */
function pictureBox(piece, { picture }) {
  const box = element('span', 'dis-picture');
  const paint = () => box.replaceChildren(picOf(piece.item, { picture, wake: paint }, SLOT_BOX.grid));
  paint();
  return box;
}

/** A piece's card: a button where the station takes it, else greyed with the reason. @param {BenchPiece} piece
 *  @param {Bench} bench */
function pieceCard(piece, bench) {
  const isOffered = givesEssence(piece);
  const card = element(isOffered ? 'button' : 'div', `packpick-tile dis-card${isOffered ? '' : ' off'}`);
  const tier = rarityAttr(piece.item);
  if (tier) card.setAttribute('data-rarity', tier);
  const look = itemLookRows(piece.item);
  const words = element('span', 'packpick-words');
  words.append(
    element('span', 'packpick-name', piece.name),
    ...(look?.rows.length ? [element('span', 'dis-stats', look.rows.join(' · '))] : []),
    ...(look?.magic ?? []).map((line) => element('span', 'dis-magic', line)),
    isOffered
      ? element('span', 'dis-gives', givesWords(piece, bench.isDoubled))
      : element('span', 'packpick-why', underOneLine(piece.points)),
    ...(piece.loses ? [element('span', 'packpick-why', piece.loses)] : []),
  );
  card.append(pictureBox(piece, bench), words);
  return card;
}

/**
 * The grid of cards. A long pack draws only the cards near what is on screen. `fill` draws those the sift leaves, `shown`
 * are they, and `paint` marks the ones chosen and the ones gone.
 * @param {Bench} bench @param {(provenance: string) => void} press
 */
function cardGrid(bench, press) {
  const { state, pieces } = bench;
  const grid = element('div', 'packpick-grid dis-grid');
  /** @type {Map<string, HTMLElement>} */
  const cards = new Map();
  /** @type {BenchPiece[]} */
  let shown = [];
  let rows = /** @type {ReturnType<typeof virtualRows> | null} */ (null);

  /** @param {string} provenance @param {HTMLElement} card */
  const mark = (provenance, card) => {
    const isChosen = state.chosen.has(provenance);
    card.classList.toggle('on', isChosen);
    card.classList.toggle('gone', state.run?.gone.has(provenance) ?? false);
    card.setAttribute('aria-pressed', String(isChosen));
  };
  const build = (/** @type {BenchPiece} */ piece) => {
    const card = pieceCard(piece, bench);
    if (!givesEssence(piece)) return card;
    const { provenance } = piece;
    card.setAttribute('type', 'button');
    card.setAttribute('tabindex', '-1');
    card.setAttribute('data-focus', `${FOCUS}|${provenance}`);
    card.onclick = () => press(provenance);
    card.onkeydown = (event) => {
      if (!WALK_KEYS.includes(event.key)) return;
      event.preventDefault();
      event.stopPropagation();
      walkTiles(grid, card, event.key);
    };
    cards.set(provenance, card);
    mark(provenance, card);
    return card;
  };
  /** One card is the grid's stop of the Tab key, whichever are drawn. */
  const keepTabStop = () => {
    const tiles = tilesIn(grid);
    if (!tiles.some((tile) => tile.getAttribute('tabindex') === '0')) tiles[0]?.setAttribute('tabindex', '0');
  };
  const heights = {
    get: (/** @type {BenchPiece} */ { provenance }) => state.heights.get(provenance),
    set: (/** @type {BenchPiece} */ { provenance }, /** @type {number} */ height) =>
      state.heights.set(provenance, height),
  };
  const fill = () => {
    rows?.dispose();
    cards.clear();
    grid.replaceChildren();
    // the pieces that give Essence first: what is greyed can only be read
    shown = siftEntries(
      [...pieces.filter(givesEssence), ...pieces.filter((piece) => !givesEssence(piece))],
      state.sift,
    );
    if (shown.length) rows = virtualRows(grid, shown, build, { onAim: keepTabStop, sizes: heights });
    else grid.append(element('p', 'px-note packpick-none', t('pack.pick.none', 'Nothing in your pack matches.')));
    keepTabStop();
  };
  const settle = () => {
    // the list stands in the page only now: its heights are known, so it can go back to where it was scrolled
    rows?.sync({ draw: false });
    grid.scrollTop = state.sift.top;
    rows?.sync();
  };
  grid.addEventListener('scroll', () => {
    state.sift.top = grid.scrollTop;
  });
  const resized = globalThis.ResizeObserver
    ? new globalThis.ResizeObserver(() => rows?.sync({ remeasure: true }))
    : null;
  resized?.observe(grid);
  fill();
  Promise.resolve().then(settle);
  return {
    grid,
    fill,
    settle,
    shown: () => shown,
    paint: () => {
      grid.classList.toggle('busy', !!state.run);
      for (const [provenance, card] of cards) mark(provenance, card);
    },
    letGo: () => {
      rows?.dispose();
      resized?.disconnect();
    },
  };
}

/** The lines over the button: what is chosen and what it comes to, or what the run is at. @param {Bench} bench
 *  @param {readonly BenchPiece[]} chosen @param {readonly BenchPiece[]} shown @returns {HTMLElement[]} */
function footLines({ state, room, xpRoom, fee, purse }, chosen, shown) {
  const line = (/** @type {string} */ words, look = '') => element('p', `px-note${look}`, words);
  const { run } = state;
  if (run) {
    const progress = element('progress', 'dis-progress');
    Object.assign(progress, { max: run.of, value: run.gone.size });
    return [
      line(
        t('prof.page.enchant.running', 'Taking apart {at} of {of}: {name}', { at: run.at, of: run.of, name: run.name }),
      ),
      progress,
      ...(run.waits ? [line(run.waits)] : []),
    ];
  }
  if (!chosen.length)
    return [
      line(
        t('prof.page.enchant.hint', 'Choose the pieces to take apart. Pieces you wear or have locked are not listed.'),
      ),
    ];
  const totals = totalsOf(chosen, { room, xpRoom, fee });
  const tiers = tierWords(chosen);
  const hidden = chosen.filter((piece) => !shown.includes(piece)).length;
  const isShort = purse !== null && totals.gold > purse;
  return [
    line(
      t(
        'prof.page.enchant.chosen',
        '{n, plural, one {# piece} other {# pieces}} chosen: {essence, number} Arcane Essence, up to +{xp, number} Enchanting experience.',
        { n: totals.count, essence: totals.essence, xp: totals.xp },
      ),
      ' dis-total',
    ),
    ...(tiers ? [line(tiers)] : []),
    ...(hidden
      ? [
          line(
            t(
              'prof.page.enchant.hidden',
              '{n, plural, one {# chosen piece is} other {# chosen pieces are}} not shown by your search.',
              { n: hidden },
            ),
            ' prof-short',
          ),
        ]
      : []),
    ...(totals.withGems
      ? [
          line(
            t(
              'prof.page.enchant.gems',
              '{n, plural, one {# chosen piece holds a set gem. The gem is destroyed with it.} other {# chosen pieces hold set gems. The gems are destroyed with them.}}',
              { n: totals.withGems },
            ),
            ' prof-short',
          ),
        ]
      : []),
    ...(totals.lost ? [line(storesFullLine(room, totals.lost), ' prof-short')] : []),
    ...(totals.gold
      ? [
          line(
            t('prof.page.enchant.cost', 'The enchanter asks {gold, number} gold for them. You carry {have, number}.', {
              gold: totals.gold,
              have: purse ?? 0,
            }),
            isShort ? ' prof-short' : '',
          ),
        ]
      : []),
  ];
}

/** What the button under the list says. @param {Bench['state']} state @param {number} count how many are chosen */
function goWords(state, count) {
  if (!count) return t('prof.page.enchant.go', 'Disenchant');
  return state.armedAt === null
    ? t('prof.page.enchant.goMany', 'Disenchant {n, plural, one {# piece} other {# pieces}}', { n: count })
    : t('prof.page.enchant.armedMany', 'Press again to destroy {n, plural, one {# piece} other {# pieces}}', {
        n: count,
      });
}

/** Draws the list into its part of the station's page, in the place of the one drawn before. @param {HTMLElement} part
 *  holds this list and nothing else @param {Bench} bench */
export function drawDisenchantBench(part, bench) {
  const { state, pieces, fee, purse, isShut } = bench;
  state.letListGo();
  if (!pieces.length) {
    part.replaceChildren();
    return;
  }
  const offered = pieces.filter(givesEssence);
  const box = element('div', 'packpick dis-bench');
  const cards = cardGrid(bench, (provenance) => {
    if (state.run) return;
    togglePiece(state, provenance);
    paint();
  });
  state.letListGo = cards.letGo;
  const count = element('span', 'packpick-count');
  const said = element('div', 'dis-said');
  said.setAttribute('aria-live', 'polite');

  const all = actButton('act', t('prof.page.enchant.all', 'Choose all shown'), 'all', () => {
    chooseShown(state, cards.shown());
    paint();
  });
  const none = actButton('act', t('prof.page.enchant.clear', 'Choose none'), 'none', () => {
    state.chosen.clear();
    state.armedAt = null;
    paint();
  });
  // Two presses, the second no sooner than a double click could bring it: what is taken apart never comes back.
  const go = actButton('act primary', '', 'go', () => {
    const chosen = chosenOf(state, pieces);
    if (state.run || !chosen.length) return;
    if (state.armedAt === null) {
      state.armedAt = performance.now();
      paint();
    } else if (performance.now() - state.armedAt >= SETTLE_MS) runDisenchant(state, chosen, bench.disenchant);
  });
  const stop = actButton('act', '', 'stop', () => stopRun(state));

  function paint() {
    const chosen = chosenOf(state, pieces);
    const shown = cards.shown();
    const isRunning = !!state.run;
    const isPaid = purse === null || purse >= chosen.length * fee;
    cards.paint();
    count.textContent = t('pack.pick.some', '{shown, number} of {n, number}', {
      shown: shown.filter(givesEssence).length,
      n: offered.length,
    });
    said.replaceChildren(...footLines(bench, chosen, shown));
    all.disabled = isRunning || sweptPieces(shown).every(({ provenance }) => state.chosen.has(provenance));
    none.disabled = isRunning || !chosen.length;
    go.hidden = isRunning;
    go.disabled = isShut || !chosen.length || !isPaid;
    go.textContent = goWords(state, chosen.length);
    stop.hidden = !isRunning;
    stop.disabled = state.run?.isStopping ?? false;
    stop.textContent = stop.disabled
      ? t('prof.page.enchant.stopping', 'Stopping after this piece...')
      : t('prof.page.enchant.stop', 'Stop');
  }

  if (!offered.length) box.append(cards.grid);
  else {
    const refill = () => {
      state.sift.top = 0;
      cards.fill();
      cards.settle();
      paint();
    };
    const sift = siftBar(
      { sift: state.sift, focus: FOCUS },
      offered.map(({ item }) => item),
      refill,
      count,
    );
    const choose = element('div', 'dis-choose');
    choose.append(all, none);
    if (sweptPieces(offered).length < offered.length)
      choose.append(
        element(
          'span',
          'dis-spares',
          t(
            'prof.page.enchant.spares',
            'Choose all leaves out Legendary pieces and pieces with a gem set in them. Choose those by hand.',
          ),
        ),
      );
    const acts = element('div', 'dis-acts');
    acts.append(go, stop);
    const foot = element('div', 'dis-foot');
    foot.append(said, acts);
    box.append(sift, choose, cards.grid, foot);
  }
  state.redraw = bench.rerender;
  state.paint = paint;
  // painted first, so the focus never goes to a button that the run hides
  paint();
  repaintKeepingScroll(part, () => part.replaceChildren(box), { focus: true });
}
