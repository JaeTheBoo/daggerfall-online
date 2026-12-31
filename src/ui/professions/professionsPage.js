// @ts-check
// The Professions page: the professions as tiles, the gathering ones apart from the crafts, each with its picture and its
// rank of 100. One click shows a profession's own page beside the tiles. A second click on a craft opens the window it
// is worked in (ui/professions/craftWindow.js), as its Open button does.
import { enchantDiscountPct } from '../../net/alchemyLaw.js';
import { accountRefusalText } from '../../net/accountClient.js';
import { xpPct } from '../../net/firmament/firmamentLaw.js';
import {
  CRAFTS_ABOVE_JOURNEYMAN,
  HIGH_HIDES_PER_DAY,
  PROFESSIONS,
  PROF_RANK_MAX,
  RESPEC,
  SPECIALISATIONS,
  SPEC_RANKS,
  SURVEYOR,
  TIER_RANKS,
  disciplineName,
  disciplinesOf,
  isCraftTrack,
  professionName,
  specDiscipline,
  specTrialShown,
  trackOf,
} from '../../net/professionLaw.js';
import { firmamentStats } from '../../systems/firmamentLive.js';
import { intlLocale, t } from '../../systems/textManager.js';
import { getPref, setPref } from '../../systems/uiPrefs.js';
import { DOUBLE_CLICK_MS, createClickPairs } from '../clickPairs.js';
import { limitRuleLine } from '../craftXpWords.js';
import { gradeNote, xpSources } from './craftHall.js';
import { drawSpecializePress, resetSpecializePress } from './craftSpecializePress.js';
import {
  CRAFT_HOW,
  ENCHANTING_HOW,
  GATHER_HOW,
  alchemyHow,
  craftDoor,
  craftsSpecializedIn,
  fishingHow,
  gatherHow,
  huntingHow,
  miningGroundLine,
  miningSurveyorLine,
  professionIcon,
  professionsProvider,
  rankWord,
  readStale,
  trackHeader,
  unlocksOf,
} from './profPages.js';
import { drawScrollPress } from './profScrollPress.js';

/** What the page is drawn with: the menu's own parts, and the door to a craft's window.
 * @typedef {{ el: (tag: string, className?: string | null, text?: string | null) => any, divider: (words: string) => HTMLElement,
 *   meter: (now: number, max: number, tone: string) => HTMLElement, openCraft?: (craft: string) => void }} PageKit */

/** The profession whose page shows. */
let selected = 'herbalism';
/** A changed perk pressed once, `rank|perk`: the second press buys it. */
let armedPerk = /** @type {string | null} */ (null);
/** Whether the armed card said its change was free. The second press buys what the card said, not what the clock says by then. */
let isArmedFree = false;
/** The last refusal of a perk, said under the cards. */
let refusal = /** @type {string | null} */ (null);
/** The clicks on the tiles, for the second that opens a craft. */
const clicks = createClickPairs();
/** The tiles and the page beside them, as last drawn. */
let drawn = /** @type {{ list: HTMLElement, pane: HTMLElement } | null} */ (null);
let showTimer = /** @type {ReturnType<typeof setTimeout> | undefined} */ (undefined);

/** Forgets what was armed and refused: a visit starts plain. */
export function resetProfessionsPage() {
  armedPerk = null;
  refusal = null;
  drawn = null;
  clearTimeout(showTimer);
  clicks.clear();
  resetSpecializePress();
}

/** Chooses the profession whose page shows, by it or by a discipline of it. @param {string} profession */
export function selectProfession(profession) {
  const track = trackOf(profession);
  if (!PROFESSIONS.some((one) => one.id === track)) return;
  selected = track;
  armedPerk = null;
}

/** What a perk waits for when its card is still locked (professionLaw.js `later`). */
const LATER_WORDS = Object.freeze({
  SEAT2: () => t('prof.page.later.seat2', 'Comes with the sieges'),
  SEAT2b: () => t('prof.page.later.seat2b', 'Comes with the fortifications'),
  'two-colour': () => t('prof.page.later.twoColour', 'Comes when cloth can take a second dye'),
  wagon: () => t('prof.page.later.wagon', 'Comes when wagons can be upgraded'),
});
/** @param {string} later */
const laterWords = (later) =>
  LATER_WORDS[/** @type {keyof typeof LATER_WORDS} */ (later)]?.() ??
  t('prof.page.later.any', 'Comes in a later update');

/** A moment as the player's language writes it, in UTC, the professions' clock. @param {number} seconds */
function utcMoment(seconds) {
  try {
    return new Intl.DateTimeFormat(intlLocale(), {
      day: 'numeric',
      month: 'short',
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
      timeZone: 'UTC',
      timeZoneName: 'short',
    }).format(new Date(seconds * 1000));
  } catch {
    return '';
  }
}

/**
 * The page.
 * @param {HTMLElement} detail @param {() => void} rerender @param {PageKit} kit
 */
export function drawProfessionsPage(detail, rerender, kit) {
  const host = professionsProvider();
  if (!host) return;
  readStale(host.book, rerender);
  const columns = kit.el('div', 'prof-cols');
  const pane = kit.el('div', 'prof-pane');
  const list = drawTiles(rerender, kit, host.book);
  columns.append(list, pane);
  drawn = { list, pane };
  drawProfession(pane, rerender, kit, host);
  detail.append(columns);
}

/** The box that scrolls what `node` stands in, or null. @param {HTMLElement} node */
function scrollerOf(node) {
  let box = node.parentElement;
  while (
    box &&
    !(box.scrollHeight > box.clientHeight && /auto|scroll/.test(globalThis.getComputedStyle(box).overflowY))
  )
    box = box.parentElement;
  return box;
}

/** Brings the page of the tile just chosen into view, from its top. On a narrow screen it stands under the tiles, and is
 *  brought up only when a second click can no longer come: until then the tile stays under the finger. */
function showPane() {
  clearTimeout(showTimer);
  if (!drawn?.pane.isConnected) return;
  const { list, pane } = drawn;
  const scroller = scrollerOf(pane);
  if (!scroller) return;
  const rise = () => pane.getBoundingClientRect().top - scroller.getBoundingClientRect().top;
  const isUnder = pane.getBoundingClientRect().top >= list.getBoundingClientRect().bottom;
  if (isUnder)
    showTimer = setTimeout(() => {
      if (pane.isConnected) scroller.scrollTop += rise();
    }, DOUBLE_CLICK_MS);
  else if (rise() < 0) scroller.scrollTop = 0;
}

/** The tiles of the gathering professions, then those of the crafts. @param {() => void} rerender @param {PageKit} kit
 *  @param {any} book */
function drawTiles(rerender, kit, book) {
  const { el, divider } = kit;
  const list = el('div', 'prof-list');
  const groups = [
    { kind: 'gathering', name: t('prof.page.gathering', 'Gathering') },
    { kind: 'crafting', name: t('prof.page.crafting', 'Crafting') },
  ];
  for (const { kind, name } of groups) {
    const tiles = el('div', 'prof-tiles');
    for (const profession of PROFESSIONS.filter((one) => one.kind === kind))
      tiles.append(professionTile(profession, rerender, kit, book));
    list.append(divider(name), tiles);
  }
  list.append(
    el(
      'p',
      'prof-hint',
      t('prof.page.tiles.hint', 'Click a profession to read about it. Double-click a craft to open it.'),
    ),
  );
  return list;
}

/** One profession's tile. @param {{ id: string, kind: string }} profession @param {() => void} rerender
 *  @param {PageKit} kit @param {any} book */
function professionTile({ id, kind }, rerender, { el, openCraft }, book) {
  const isSelected = id === selected;
  const tile = el('button', `prof-tile${isSelected ? ' on' : ''}`);
  tile.type = 'button';
  tile.setAttribute('data-dficon', professionIcon(id));
  tile.setAttribute('data-focus', `profession-${id}`);
  tile.setAttribute('aria-pressed', String(isSelected));
  tile.append(
    el('span', 'prof-tile-name', professionName(id)),
    el(
      'span',
      'prof-tile-rank',
      t('prof.page.tile.rank', '{rank, number} / {most, number}', { rank: book.track(id).rank, most: PROF_RANK_MAX }),
    ),
  );
  tile.onclick = (/** @type {MouseEvent} */ event) => {
    const isSecond = clicks.second(id, id, event) !== null;
    if (isSecond && kind === 'crafting' && openCraft) {
      clearTimeout(showTimer);
      openCraft(id);
      return;
    }
    selectProfession(id);
    rerender();
    showPane();
  };
  return tile;
}

/** The selected profession's own page. @param {HTMLElement} pane @param {() => void} rerender @param {PageKit} kit
 *  @param {any} host */
function drawProfession(pane, rerender, kit, host) {
  const { book } = host;
  const track = book.track(selected);
  pane.append(trackHeader(kit, book, selected));
  if (isCraftTrack(selected)) {
    if (kit.openCraft) pane.append(craftDoor(kit, selected, 'act primary prof-open'));
    drawSpecialization(pane, rerender, kit, host, track);
  }
  pane.append(kit.divider(t('prof.page.about', 'How it works')));
  drawToday(pane, kit, book);
  for (const words of howWords(track)) pane.append(kit.el('p', 'px-note', words));
  drawRaises(pane, kit, track);
  drawUnlocks(pane, kit, track);
  drawPerks(pane, rerender, kit, book, track);
  drawGentle(pane, rerender, kit);
}

/** A craft's place among the few that rise past rank 50: the rule, and the presses that take one or give it back.
 *  @param {HTMLElement} pane @param {() => void} rerender @param {PageKit} kit @param {any} host @param {any} track */
function drawSpecialization(pane, rerender, { el, divider }, host, track) {
  const places = craftsSpecializedIn(host.book.state.tracks);
  pane.append(
    divider(t('prof.page.specialization', 'Specialization')),
    el(
      'p',
      'prof-limit',
      t('prof.page.limit.places', 'Crafts you specialize in: {n, number} of {max, number}', {
        n: places.length,
        max: CRAFTS_ABOVE_JOURNEYMAN,
      }),
    ),
    el('p', 'prof-limit prof-rule', limitRuleLine(places)),
  );
  drawSpecializePress(pane, el, selected, host.book, rerender);
  drawScrollPress(pane, el, selected, track, rerender, host);
}

/** What the account gathered today with the selected profession. @param {HTMLElement} pane @param {PageKit} kit
 *  @param {any} book */
function drawToday(pane, { el }, book) {
  if (isCraftTrack(selected)) return;
  const { state } = book;
  const said = {
    hunting: () =>
      t(
        'prof.page.today.hides',
        'Today: {hides, plural, one {# hide} other {# hides}}, {high} of {highCap} of grades 5 and 6 (shared by all your characters)',
        {
          hides: state.hunt?.hides ?? 0,
          high: state.hunt?.high ?? 0,
          highCap: state.caps?.highHides ?? HIGH_HIDES_PER_DAY,
        },
      ),
    fishing: () =>
      t(
        'prof.page.today.hauls',
        'Today: {hauls, plural, one {# haul} other {# hauls}} (shared by all your characters)',
        {
          hauls: state.hauls ?? 0,
        },
      ),
  };
  const words =
    said[/** @type {keyof typeof said} */ (selected)]?.() ??
    t('prof.page.today.harvests', 'Today: {n, plural, one {# harvest} other {# harvests}}', {
      n: state.today?.[selected] ?? 0,
    });
  pane.append(el('p', 'prof-today', words));
}

/** How the selected profession is practised, a paragraph each. @param {any} track @returns {string[]} */
function howWords(track) {
  switch (selected) {
    case 'hunting':
      return [huntingHow()];
    case 'fishing':
      return [fishingHow()];
    case 'mining':
      return [
        gatherHow(selected),
        miningGroundLine(),
        ...(track.specs?.[100] === SURVEYOR ? [miningSurveyorLine()] : []),
      ];
    case 'enchanting':
      return [ENCHANTING_HOW(enchantDiscountPct(track.rank, track.specs?.[50] ?? null))];
    case 'alchemy':
      return [alchemyHow()];
    default:
      return Object.hasOwn(GATHER_HOW, selected)
        ? [gatherHow(selected)]
        : [CRAFT_HOW[/** @type {keyof typeof CRAFT_HOW} */ (selected)]()];
  }
}

/** A row of what and how much. @param {PageKit} kit @param {string} what @param {string} figure @param {string} className */
function statRow({ el }, what, figure, className) {
  const row = el('div', `px-stat ${className}`);
  row.append(el('span', 'k', what), el('span', 'v', figure));
  return row;
}

/** What raises the selected profession, and by how much at its rank. @param {HTMLElement} pane @param {PageKit} kit @param {any} track */
function drawRaises(pane, kit, track) {
  const rows = xpSources(selected, track.rank, { pct: xpPct(firmamentStats(), selected) });
  pane.append(
    kit.divider(t('prof.page.raises', 'What raises {profession}', { profession: professionName(selected) })),
    ...rows.map(([act, xp]) => statRow(kit, act, xp, 'prof-raise')),
  );
  const note = gradeNote(selected, track.rank);
  if (note) pane.append(kit.el('p', 'px-note', note));
}

/** What the selected profession unlocks, and the rank it opens at. @param {HTMLElement} pane @param {PageKit} kit @param {any} track */
function drawUnlocks(pane, kit, track) {
  const unlocks = unlocksOf(selected);
  if (!unlocks) return;
  pane.append(kit.divider(t('prof.page.unlocks', 'Unlocks')));
  for (const [what, tier, rank = TIER_RANKS[tier - 1]] of unlocks)
    pane.append(statRow(kit, what, rankWord(rank), track.rank >= rank ? '' : 'prof-locked'));
}

/** The perks at each rank that gives a choice, a card each, the chosen one lit. A changed mind is pressed twice.
 *  @param {HTMLElement} pane @param {() => void} rerender @param {PageKit} kit @param {any} book @param {any} track */
function drawPerks(pane, rerender, kit, book, track) {
  for (const rank of /** @type {readonly (50 | 100)[]} */ (SPEC_RANKS)) {
    pane.append(kit.divider(t('prof.page.perks.at', 'Perks at rank {rank}', { rank })));
    const perks = SPECIALISATIONS[selected][rank];
    const cards = kit.el('div', perks.length === 3 ? 'prof-specs three' : 'prof-specs');
    for (const perk of perks) cards.append(perkCard(perk, rank, rerender, kit, book, track));
    if (track.rank < rank)
      cards.append(kit.el('p', 'px-note', t('prof.page.specs.chosenAt', 'Chosen at {rank}.', { rank })));
    pane.append(cards);
  }
  if (refusal) pane.append(kit.el('p', 'prof-word', refusal));
}

/** One perk's card. @param {any} perk @param {50 | 100} rank @param {() => void} rerender @param {PageKit} kit @param {any} book
 *  @param {any} track */
function perkCard(perk, rank, rerender, { el }, book, track) {
  const now = Date.now() / 1000;
  const chosen = track.specs?.[rank] ?? null;
  const isChosen = chosen === perk.id;
  // the day of trial after a choice, the week shut after a paid change, and the one free change a craft's move gave
  const isTrial = !!chosen && specTrialShown(track, rank, now);
  const lockedUntil = Number(track.lock ?? 0) > now ? Number(track.lock) : null;
  const isFree = track.free?.includes(rank) === true;
  const isComing = track.respec?.to === perk.id && track.respec?.rank === rank;
  const isWaiting = !!chosen && (!!track.respec || lockedUntil !== null) && !isFree && !isTrial;
  const isLocked = track.rank < rank || !!perk.later;
  // a card armed free whose day ran out on the screen is armed no more: pressed again, it says its price first
  const isArmed = armedPerk === `${rank}|${perk.id}` && isArmedFree === isTrial;

  const card = el('button', `prof-spec${isChosen ? ' on' : ''}${isComing ? ' coming' : ''}`);
  card.type = 'button';
  card.disabled = isLocked || isChosen || isWaiting;
  card.append(el('b', null, perk.name), el('span', null, perk.text));
  if (disciplinesOf(selected).length > 1) card.append(el('i', 'prof-of', disciplineName(specDiscipline(perk.id))));
  /** @param {string} words */
  const say = (words) => card.append(el('i', 'prof-cost', words));
  if (perk.later) say(laterWords(perk.later));
  if (!isLocked && chosen && !isChosen && !isWaiting)
    say(changeWords({ isFree, isTrial, isArmed, until: track.trial?.[rank] }));
  if (isChosen && isWaiting && lockedUntil !== null)
    say(t('prof.page.specs.lockedUntil', 'Next change from {date}', { date: utcMoment(lockedUntil) }));
  if (isComing)
    say(
      t('prof.page.specs.inEffect', 'In effect from {date}', {
        date: new Date(track.respec.at * 1000).toUTCString().slice(0, 16),
      }),
    );
  card.onclick = async () => {
    if (chosen && !isArmed) {
      armedPerk = `${rank}|${perk.id}`;
      isArmedFree = isTrial;
      rerender();
      return;
    }
    armedPerk = null;
    const answer = await book.choose(selected, rank, perk.id, chosen ? { trial: isArmedFree } : {});
    refusal = answer?.ok ? null : accountRefusalText(answer?.error);
    rerender();
  };
  return card;
}

/** What a change to a perk costs, and what a second press does once it is armed.
 *  @param {{ isFree: boolean, isTrial: boolean, isArmed: boolean, until: number }} change */
function changeWords({ isFree, isTrial, isArmed, until }) {
  if (isFree || isTrial) {
    if (isArmed) return t('prof.page.specs.respecFreeArmed', 'Press again: free, in effect at once');
    if (isFree) return t('prof.page.specs.respecFree', 'Change: free, once');
    return t('prof.page.specs.respecTrial', 'Change: free until {date}', { date: utcMoment(until) });
  }
  if (!isArmed) return t('prof.page.specs.respec', 'Change: {cost, number} silver', { cost: RESPEC.marks });
  return t(
    'prof.page.specs.respecNowArmed',
    'Press again: {cost, number} silver, in effect at once. The next change waits {days, plural, one {# day} other {# days}}',
    { cost: RESPEC.marks, days: RESPEC.days },
  );
}

/** The choice of gentle work, which asks no timing. @param {HTMLElement} pane @param {() => void} rerender @param {PageKit} kit */
function drawGentle(pane, rerender, { el }) {
  const label = el('label', 'prof-gentle');
  const box = el('input');
  box.type = 'checkbox';
  box.checked = getPref('gentleActs') === true;
  box.onchange = () => {
    setPref('gentleActs', !!box.checked);
    rerender();
  };
  const words = t(
    'prof.page.gentle',
    'Gentle work: crafting and gathering need no timing, with no bruises, no glints to find and no bonus for clean work',
  );
  label.append(box, document.createTextNode(` ${words}`));
  pane.append(label);
}
