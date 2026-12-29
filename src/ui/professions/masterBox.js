// @ts-check
// The Master's work in a station's craft box, for a Master of the recipe's craft whose sockets hold three Perfect gems: an
// affix to choose from each gem, the goods and the catalysts it takes, the day's one, and the last work's card. The service
// decides (server-account/src/masterWork.js). This asks through the station's own craft door, as any craft does.
import {
  MASTER_RANK,
  MASTER_LINES,
  MASTER_CATALYSTS,
  masterRecipe,
  masterTrackOf,
  masterGemOf,
  masterOptions,
  masterChoiceRefusal,
  masterBand,
} from '../../net/masterLaw.js';
import { recipeInputs } from '../../net/recipeLaw.js';
import { chainPlan, chainNeeded, storesRoom } from '../../net/chainLaw.js';
import { affixLabel } from '../../systems/loot/lootRarity.js';
import { mintPieces } from '../../systems/smithItems.js';
import { itemLongName } from '../../systems/item/itemInfo.js';
import { t } from '../../systems/textManager.js';
import { gemThemeWord, rangeWords } from './gemCraft/gemCraftWords.js';
import { kindOfKey } from './gemCraft/gemPicks.js';

/** Each station's choice, by its name: the piece and the gems it was made for, and its affixes' keys ('' unchosen).
 *  @type {Map<string, { piece: string, lines: string[] }>} */
const _picks = new Map();
/** A fresh visit starts plain (profPages.js resetProfPages). */
export function resetMasterBoxes() {
  _picks.clear();
}

/** The affixes chosen at a station for a recipe and its gems, one a gem, '' where none is chosen. Another recipe or other
 *  gems start empty. @param {string} station @param {any} r @param {readonly string[]} gems @returns {string[]} */
export function masterPicks(station, r, gems) {
  const piece = [r.id, ...gems].join(' ');
  const was = _picks.get(station);
  if (was?.piece === piece) return was.lines;
  const lines = Array.from({ length: MASTER_LINES }, () => '');
  _picks.set(station, { piece, lines });
  return lines;
}

/** Where a catalyst comes from, by its row's pursuit - '' for a pursuit with no word yet (its row still shows). */
const pursuitWord = (/** @type {string} */ p) =>
  p === 'gathering'
    ? t('prof.master.from.gathering', "Logging's rarest find")
    : p === 'sea'
      ? t('prof.master.from.sea', 'nets hauled at sea')
      : p === 'enchanting'
        ? t('prof.master.from.enchanting', 'Enchanting')
        : '';

/** An option's words: its affix at the Legendary band's two ends ("+20 to 40% damage"). @param {{ id: string, param?: any }} option */
export function masterOptionWords(option) {
  const band = masterBand(option.id);
  return band ? rangeWords(option, band) : option.id;
}

/** What a station may work of a key: everything held, of any origin (profBook.js workable). */
const workOf = (/** @type {any} */ book, /** @type {string} */ k) =>
  Math.max(0, (typeof book?.workable === 'function' ? book.workable(k) : book?.held?.(k)) | 0);

/** The catalysts a Master's work asks, each against what a station may work of it. No recipe that takes a Master's work
 *  spends one of them, so none is counted twice. @param {(key: string) => number} workable
 *  @returns {{ key: string, need: number, have: number, pursuit: string }[]} */
export const masterNeeds = (workable) =>
  MASTER_CATALYSTS.map(({ key, n, pursuit }) => ({ key, need: n, have: Math.max(0, workable(key) | 0), pursuit }));

/** The goods it spends: its recipe's own, with no Heartwood or Joiner's hand to spare one, and its gems.
 *  @param {any} r @param {any} book @param {readonly string[]} gems @returns {{ key: string, n: number, have: number }[]} */
export const masterGoods = (r, book, gems) =>
  recipeInputs(r, { gems }).map(({ key, n }) => ({ key, n, have: workOf(book, key) }));

/** Whether the works the book runs first make the goods it lacks from raw. @param {any} r @param {any} book @param {readonly string[]} gems */
function goodsFromRaw(r, book, gems) {
  const inputs = recipeInputs(r, { gems });
  const held = (/** @type {string} */ k) => workOf(book, k);
  if (typeof book?.track !== 'function' || typeof book?.store !== 'function' || !chainNeeded(inputs, held))
    return false;
  return chainPlan(inputs, held, { track: (p) => book.track(p), room: (k) => storesRoom(book.store(k)) }).ok === true;
}

/** The choice of one gem's affix. An affix another gem gives is greyed, and so is a second spell affix.
 *  @param {Function} el @param {any} r @param {{ gem: string, at: number, picks: string[], gems: readonly string[], isBusy: boolean, rerender: () => void, name: (key: string) => string }} choice */
function gemChoice(el, r, { gem, at, picks, gems, isBusy, rerender, name }) {
  const label = el('label', 'prof-master-line');
  label.append(
    el('span', null, t('prof.master.gem', '{gem}: {theme}', { gem: name(gem), theme: gemThemeWord(kindOfKey(gem)) })),
  );
  const select = /** @type {HTMLSelectElement} */ (el('select', 'prof-master-pick'));
  select.disabled = isBusy;
  const none = /** @type {HTMLOptionElement} */ (el('option', null, t('prof.master.chooseAffix', 'Choose an affix')));
  none.value = '';
  select.append(none);
  const others = picks.filter((_, other) => other !== at);
  const hasSpell = picks.some(
    (key, other) => other !== at && masterOptions(r, gems[other]).some((option) => option.key === key && option.spell),
  );
  for (const option of masterOptions(r, gem)) {
    const row = /** @type {HTMLOptionElement} */ (el('option', null, masterOptionWords(option)));
    row.value = option.key;
    row.disabled = others.includes(option.key) || (option.spell && hasSpell);
    select.append(row);
  }
  select.value = picks[at];
  select.onchange = () => {
    picks[at] = select.value;
    rerender();
  };
  label.append(select);
  return label;
}

/**
 * Draws the box where the recipe takes a Master's work and its craft is at Master. Answers its section, or null for none.
 * @param {HTMLElement} box @param {any} kit @param {any} r
 * @param {object} station
 * @param {string} station.station its name, which its choice is kept by
 * @param {any} station.book @param {any} station.state its page state (`crafting`, `word`)
 * @param {readonly string[]} station.gems the gems set in the sockets, by their keys
 * @param {boolean} station.free whether the station takes a press now, its goods aside
 * @param {() => void} station.rerender @param {(key: string) => string} station.name
 * @param {(lines: string[]) => Promise<any>} station.go the craft door, with the affixes chosen
 * @param {(answer: any) => void} [station.show] the window of what it made
 */
export function drawMasterBox(box, kit, r, { station, book, state, gems, free, rerender, name, go, show }) {
  const { el } = kit;
  if (!masterRecipe(r) || (book?.track?.(masterTrackOf(r))?.rank ?? 0) < MASTER_RANK) return null;
  const section = el('section', 'prof-master');
  section.append(
    el('b', 'prof-master-head', t('prof.master.head', "Master's work")),
    el(
      'p',
      'px-note',
      t(
        'prof.master.what',
        'A Legendary piece with one affix you choose from each gem. Their values roll in the Legendary band. It has no Legendary power.',
      ),
    ),
  );
  box.append(section);
  const lastCard = () => masterCard(kit, book?.state?.master?.last, r);
  if (gems.length !== MASTER_LINES || !gems.every((gem) => masterGemOf(gem))) {
    section.append(
      el('p', 'px-note', t('prof.master.needsGems', 'It takes three Perfect gems. Set them in the sockets above.')),
    );
    const card = lastCard();
    if (card) section.append(card);
    return section;
  }
  const isBusy = state.crafting === true;
  const picks = masterPicks(station, r, gems);
  const choices = el('div', 'prof-master-lines');
  choices.append(...gems.map((gem, at) => gemChoice(el, r, { gem, at, picks, gems, isBusy, rerender, name })));
  section.append(
    choices,
    el('p', 'px-note', t('prof.master.takes', "It takes these goods, the station's fee and these catalysts:")),
  );
  const goods = masterGoods(r, book, gems);
  for (const { key, n, have } of goods) {
    const words = t('prof.page.craft.input', '{name} {have} / {need} ({held} stored)', {
      name: name(key),
      have: Math.min(have, n),
      need: n,
      held: have,
    });
    section.append(el('div', `prof-input prof-master-good${have >= n ? '' : ' prof-short'}`, words));
  }
  const needs = masterNeeds((key) => workOf(book, key));
  for (const { key, need, have, pursuit } of needs) {
    const where = pursuitWord(pursuit);
    const words = where
      ? t('prof.master.catalyst', '{name} {have} / {need} ({where})', { name: name(key), have, need, where })
      : t('prof.master.catalystBare', '{name} {have} / {need}', { name: name(key), have, need });
    section.append(el('div', `prof-input prof-master-cat${have >= need ? '' : ' prof-short'}`, words));
  }
  const isMade = book?.state?.master?.made === true;
  section.append(
    el(
      'p',
      `px-note${isMade ? ' prof-short' : ''}`,
      isMade
        ? t('prof.master.madeToday', "Today's Master's work is made. The next can be made after midnight UTC.")
        : t('prof.master.oneADay', "One Master's work a day."),
    ),
  );
  const canMake =
    free &&
    !isMade &&
    !isBusy &&
    masterChoiceRefusal(r, gems, picks) === null &&
    needs.every(({ need, have }) => have >= need) &&
    (goods.every(({ n, have }) => have >= n) || goodsFromRaw(r, book, gems));
  const button = /** @type {HTMLButtonElement} */ (
    el(
      'button',
      'act primary prof-master-go',
      isBusy ? t('prof.master.making', 'Making...') : t('prof.master.go', "Make the Master's work"),
    )
  );
  button.type = 'button';
  button.disabled = !canMake;
  button.onclick = async () => {
    if (button.disabled) return;
    state.crafting = true;
    state.pressed = null; // one a day: the window offers no second
    rerender();
    const res = await go([...picks]);
    state.crafting = false;
    state.word = res?.text ?? null;
    rerender();
    show?.(res);
  };
  section.append(button);
  const card = lastCard();
  if (card) section.append(card);
  return section;
}

/** The card of the last Master's work of this recipe: its name as the pack names it, its tier, and its affixes at the values
 *  the service rolled. Null for none, or one of another recipe. @param {any} kit @param {any} last @param {any} r */
export function masterCard(kit, last, r) {
  if (!last || last.recipe !== r.id || !Array.isArray(last.lines)) return null;
  const { el } = kit;
  const card = el('div', 'prof-master-card');
  card.setAttribute('role', 'status');
  let piece = null;
  try {
    piece = mintPieces(last)[0] ?? null;
  } catch {
    piece = null;
  }
  card.append(
    el('b', 'prof-master-name', piece ? itemLongName(piece) : r.name),
    el('span', 'prof-master-tier', t('prof.master.legendary', 'Legendary')),
  );
  const list = el('ul', 'prof-master-got');
  for (const a of last.lines) list.append(el('li', null, affixLabel(a)));
  card.append(list);
  return card;
}
