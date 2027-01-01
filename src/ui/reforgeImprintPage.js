// @ts-check
// The Reforge's Imprint page: the Legendaries of the pack, each made into an imprint gem here, the gems held, and the
// pieces one can be set in. The window (reforgeWindow.js) draws the frame and keeps what is picked and what is asked.
import { gemGrade, imprintLine, legendaryById, tierLabel } from '../systems/loot/lootRarity.js';
import { GEM_NAMES } from '../systems/loot/gemGrades.js';
import { isImprintGem } from '../systems/loot/imprintGem.js';
import { takesImprint } from '../systems/loot/imprintHome.js';
import {
  IMPRINT_PRICE,
  hasRoomForImprint,
  imprintMakeRefusal,
  imprintSetRefusal,
  imprintStonesHeld,
} from '../systems/loot/lootImprint.js';
import {
  imprintMadeText,
  imprintMakeAsk,
  imprintMakeRefused,
  imprintSetAskLines,
  imprintSetRefused,
  imprintSetText,
  powerNameOf,
  powerSentence,
} from '../systems/loot/imprintGemWords.js';
import { isBoundByNature } from '../systems/item/itemBound.js';
import { itemIsIdentified } from '../systems/item/itemKnown.js';
import { craftSettled } from '../systems/item/craftDoor.js';
import { t } from '../systems/textManager.js';
import { markSocketFrame } from './socketWells.js';
import { refusePress } from './brokerWindow.js';

/** How the window draws: rows go in `list` and the picked piece's card in `side`. `frameOf` answers a row's picture in
 *  its frame, `heading` a line over rows, and `label` a press's word or why not. `pressable` makes a row a press.
 *  @typedef {{ el: (tag: string, cls?: string | null, text?: string | null) => HTMLElement, list: HTMLElement,
 *   side: HTMLElement, nameOf: (item: any) => string, frameOf: (item: any) => HTMLElement,
 *   heading: (text: string) => HTMLElement, pressable: (row: HTMLElement, pick: () => void) => void,
 *   priceText: (price: { shards: number, gold: number }) => string,
 *   label: (why: string | null, price: any, have: any, verb: string) => string }} PageFrame */

/** A refused press's word where the Reforge has none that fits. @type {Readonly<Record<string, () => string>>} */
const SHORT_WORDS = Object.freeze({
  shut: () => t('reforge.imprint.closed', 'Closed'),
  socket: () => t('reforge.imprint.noSocket', 'No socket'),
  stone: () => t('reforge.imprint.noStone', 'No gem'),
  locked: () => t('reforge.imbue.locked', 'Locked'),
  gems: () => t('reforge.imbue.gemSet', 'Gem set'),
});

/** What the window keeps for the page: the row `picked`, and the press that waits for its second one (`isAsked`), which
 *  `ask` sets and `keep` lets go. `settle` says a press's last word and `refused` why one does nothing.
 *  @typedef {{ picked: any, pick: (item: any) => void, isAsked: (item: any, detail: any) => boolean,
 *   ask: (item: any, detail: any, question: string) => void, keep: () => void,
 *   settle: (isDone: boolean, words: string) => void, refused: (reason: string) => void }} PageState */
/** Whether a Legendary can become a gem at some time: it has a power. @param {any} item @param {any} player */
const canBecomeGem = (item, player) =>
  item?.rarity === 'legendary' && !['off', 'not'].includes(imprintMakeRefusal(item, null, player) ?? '');

/** What the row of a piece that takes a gem says of its place for one. @param {any} item */
function placeWords(item) {
  if (!itemIsIdentified(item)) return t('reforge.gain.word.unknown', 'Not identified');
  const place = imprintLine(item)
    ? t('reforge.imprint.has', 'Imprinted')
    : hasRoomForImprint(item)
      ? t('reforge.imprint.room', 'Empty socket')
      : t('reforge.imprint.noRoom', 'No empty socket');
  return `${tierLabel(item)} · ${place}`;
}

/** A row that opens its piece's card. @param {PageFrame & PageState} view @param {any} item @param {string} words @param {string} price */
function addPieceRow(view, item, words, price) {
  const { el } = view;
  const row = el('li', `broker-offer${item === view.picked ? ' on' : ''}`);
  row.dataset.rarity = item.rarity;
  const text = el('div', 'broker-offer-body');
  text.append(el('span', 'broker-name', view.nameOf(item)), el('span', 'broker-set', words));
  row.append(view.frameOf(item), text, el('span', 'broker-price', price));
  view.pressable(row, () => view.pick(item));
  view.list.append(row);
}

/** A gem held. Its hover card says what its power does (imprintTip.js), as the row's own words say it to a screen
 *  reader. @param {PageFrame & PageState} view @param {any} gem */
function addGemRow({ el, list, frameOf }, gem) {
  const recordId = gem.imprint;
  const words = [
    t('reforge.imprint.of', 'The power of {legendary}', { legendary: legendaryById(recordId)?.name ?? '' }),
    ...(isBoundByNature(gem) ? [t('reforge.imprint.bound', 'Bound to you')] : []),
  ].join(' · ');
  const row = el('li', 'broker-offer imprint-held');
  row.dataset.record = recordId;
  row.dataset.gemUid = gem.uid ?? '';
  row.setAttribute('tabindex', '0');
  row.setAttribute('aria-label', [powerNameOf(recordId), words, powerSentence(recordId)].join('. '));
  const text = el('div', 'broker-offer-body');
  text.append(el('span', 'broker-name', powerNameOf(recordId)), el('span', 'broker-set', words));
  row.append(markSocketFrame(frameOf(gem), gem), text);
  list.append(row);
}

/** The picked piece's card, with its name, its tier and more lines. Answers the list of lines, and adds `note` under it.
 *  @param {PageFrame & PageState} view @param {any} item @param {string[]} words @param {string} [note] */
function addCard({ el, side, nameOf }, item, words, note) {
  const card = el('div', 'card broker-card imprint-card');
  card.dataset.rarity = item.rarity;
  const lines = el('ul', 'rarity');
  lines.append(...[tierLabel(item), ...words].map((line) => el('li', null, line)));
  card.append(el('h3', null, nameOf(item)), lines, ...(note ? [el('p', 'boundline', note)] : []));
  side.append(card);
  return lines;
}

/** The host's two presses, and the window that shows a made gem.
 *  @typedef {{ imprintMake?: (item: any, stoneId: string) => any, imprintSet?: (item: any, gem: any) => any,
 *   showGem?: (gem: any, words: string) => void }} ImprintPageDeps */
/** One drawing of the page: its window, its presses and the pack. @typedef {{ view: PageFrame & PageState,
 *   deps: ImprintPageDeps, items: any[], player: any, have: { shards: number, gold: number } }} ImprintPage */
/** Adds the press that lets a question go. @param {PageFrame & PageState} view @param {HTMLElement} row */
function addKeepPress({ el, keep }, row) {
  const button = el('button', 'act broker-buy imprint-press imprint-keep', t('inventory.destroy.keep', 'Keep'));
  button.setAttribute('type', 'button');
  button.onclick = (event) => {
    event.stopPropagation();
    keep();
  };
  row.append(button);
}

/** A press that asks first. `detail` is what it is about besides its piece: a gem's id, or the imprint gem itself.
 *  @typedef {{ detail: any, why: string | null, reason: string, verb: string, sure: string, says: string,
 *   question: string, run: () => void }} AskedPress */
/** Adds a press that asks before it does anything, and beside it, once asked, the one that lets the question go.
 *  @param {ImprintPage} page @param {HTMLElement} row @param {any} item @param {AskedPress} press */
function addAskedPress({ view, have }, row, item, { detail, why, reason, verb, sure, says, question, run }) {
  const { el } = view;
  const isAsked = !why && view.isAsked(item, detail);
  const words =
    why && SHORT_WORDS[why] ? SHORT_WORDS[why]() : view.label(why, IMPRINT_PRICE, have, isAsked ? sure : verb);
  const button = el('button', 'act broker-buy imprint-press', words);
  button.setAttribute('type', 'button');
  button.setAttribute('aria-label', why ? `${says}: ${reason}` : isAsked ? question : `${verb}: ${says}`);
  button.onclick = (event) => {
    event.stopPropagation();
    if (isAsked) run();
    else view.ask(item, detail, question);
  };
  if (why) refusePress(button, reason, view.refused);
  row.append(button);
  if (isAsked) addKeepPress(view, row);
}

/** Makes the gem, says so, and shows it. @param {ImprintPage} page @param {any} item @param {string} stoneId */
function makeGem({ view, deps, items, player }, item, stoneId) {
  const name = view.nameOf(item);
  const heldBefore = new Set(items.filter(isImprintGem).map((gem) => gem.uid));
  craftSettled(deps.imprintMake?.(item, stoneId) ?? { ok: false, reason: 'not' }, (done) => {
    if (!done?.ok) return view.settle(false, imprintMakeRefused(done ?? {}));
    // the realm answers with the pack, not the gem: it is the one that was not there before
    const isNew = (/** @type {any} */ held) => isImprintGem(held) && !heldBefore.has(held.uid);
    const gem = done.gem ?? player.items.find(isNew) ?? null;
    const words = imprintMadeText(name, gem ?? { imprint: item.legendary });
    view.settle(true, words);
    if (gem) deps.showGem?.(gem, words);
  });
}

/** The card of a Legendary: its power, and a press for each gem its power can go in. @param {ImprintPage} page @param {any} item */
function addLegendaryCard(page, item) {
  const { view, player } = page;
  const recordId = item.legendary;
  const price = view.priceText(IMPRINT_PRICE);
  const lines = addCard(
    view,
    item,
    [`${powerNameOf(recordId)}: ${powerSentence(recordId)}`],
    t(
      'reforge.imprint.makeNote',
      'The gem costs {price}, the Legendary and one Flawless or Perfect gem of any kind. A bound Legendary makes a bound gem.',
      { price },
    ),
  );
  const stones = imprintStonesHeld(player);
  // with no gem to use, one row says so and its press says why
  for (const stone of stones.length ? stones : [null]) {
    const stoneId = stone?.id ?? '';
    const why = imprintMakeRefusal(item, stoneId, player);
    const says = stone ? `${GEM_NAMES[stoneId]} (${stone.count})` : imprintMakeRefused({ reason: 'stone' });
    const row = view.el('li', 'imprint-choice');
    if (stone) {
      row.dataset.gem = stoneId;
      row.dataset.gemGrade = gemGrade(stoneId) ?? '';
    }
    row.append(view.el('span', null, says));
    addAskedPress(page, row, item, {
      detail: stoneId,
      why,
      reason: imprintMakeRefused({ reason: why }),
      verb: t('reforge.imprint.make', 'Make Gem'),
      sure: t('reforge.gain.confirm', 'Destroy it'),
      says,
      question: imprintMakeAsk(view.nameOf(item), recordId, stoneId, price),
      run: () => makeGem(page, item, stoneId),
    });
    lines.append(row);
  }
}

/** The card of a piece that takes a gem: the power it has, or a press for each gem of the pack that suits it.
 *  @param {ImprintPage} page @param {any} item */
function addHomeCard(page, item) {
  const { view, deps, items } = page;
  const power = imprintLine(item);
  if (power) {
    addCard(view, item, [power], t('reforge.imprint.once', 'A piece can take only one power.'));
    return;
  }
  const suited = items.filter((gem) => isImprintGem(gem) && imprintSetRefusal(item, gem) !== 'fit');
  const none = t('reforge.imprint.none', 'You have no imprint gem that this piece can take.');
  const lines = addCard(
    view,
    item,
    suited.length ? [] : [none],
    t('reforge.imprint.setNote', 'A gem is free to set, and it cannot be taken out. A piece can take only one power.'),
  );
  const name = view.nameOf(item);
  for (const gem of suited) {
    const recordId = gem.imprint;
    const why = imprintSetRefusal(item, gem);
    const says = `${powerNameOf(recordId)}: ${powerSentence(recordId)}`;
    const row = view.el('li', 'imprint-choice');
    row.dataset.record = recordId;
    row.append(view.el('span', null, says));
    addAskedPress(page, row, item, {
      detail: gem,
      why,
      reason: imprintSetRefused({ reason: why }),
      verb: t('reforge.imprint.set', 'Set Gem'),
      sure: t('reforge.imprint.setSure', 'Set for good'),
      says,
      question: imprintSetAskLines(name, gem, { binds: isBoundByNature(gem) && !isBoundByNature(item) }).join(' '),
      run: () =>
        craftSettled(deps.imprintSet?.(item, gem) ?? { ok: false, reason: 'not' }, (done) =>
          view.settle(!!done?.ok, done?.ok ? imprintSetText(name, recordId) : imprintSetRefused(done ?? {})),
        ),
    });
    lines.append(row);
  }
}

/** Draws the page: its rows, and the card of the piece picked, the first one where none is. @param {ImprintPage} page */
export function drawImprintPage(page) {
  const { view, items, player } = page;
  const legendaries = items.filter((item) => canBecomeGem(item, player));
  const gems = items.filter(isImprintGem);
  const homes = items.filter(takesImprint);
  const pieces = [...legendaries, ...homes];
  if (!pieces.includes(view.picked)) view.picked = pieces[0] ?? null;

  const head = (/** @type {string} */ words) => view.list.append(view.heading(words));
  head(
    legendaries.length
      ? t('reforge.imprint.legendaries', 'Legendaries in your pack')
      : t(
          'reforge.imprint.noLegendary',
          'No Legendary in your pack. One can be destroyed here for a gem that holds its power.',
        ),
  );
  for (const item of legendaries)
    addPieceRow(view, item, `${tierLabel(item)} · ${powerNameOf(item.legendary)}`, view.priceText(IMPRINT_PRICE));
  if (gems.length) head(t('reforge.imprint.gems', 'Imprint gems in your pack'));
  for (const gem of gems) addGemRow(view, gem);
  head(
    homes.length
      ? t('reforge.imprint.rares', "Rares and Master's works in your pack")
      : t(
          'reforge.imprint.noRare',
          "No Rare or Master's work in your pack. An imprint gem goes in a socket of one.",
        ),
  );
  for (const item of homes) addPieceRow(view, item, placeWords(item), '');

  if (!view.picked) return;
  if (takesImprint(view.picked)) addHomeCard(page, view.picked);
  else addLegendaryCard(page, view.picked);
}
