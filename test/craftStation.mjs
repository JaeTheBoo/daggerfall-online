// The crafting stations' pages for the tests: a stand-in book and host, the pages drawn into the stand-in document, and a
// player's hand at the grinding wheel.
import './chargenDom.mjs';
import assert from 'node:assert/strict';
import { trackOf, xpForRank } from '../src/net/professionLaw.js';
import { setPref } from '../src/systems/uiPrefs.js';
import { CRAFT_TRACKS } from '../src/ui/professions/craftHall.js';
import { drawProfessionsPage, resetProfessionsPage, selectProfession } from '../src/ui/professions/professionsPage.js';
import {
  _jewelForTests,
  craftStations,
  drawStation,
  resetProfPages,
  setProfessionsPages,
} from '../src/ui/professions/profPages.js';

/** A moment for the promises and the page's frames. @param {number} [ms] */
export const later = (ms = 0) => new Promise((resolve) => setTimeout(resolve, ms));

const el = (tag, cls, text) => {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
};
const kit = { el, divider: (word) => el('h3', null, word), meter: () => el('div') };

/**
 * The host of the stations' pages: what is held, the crafts' ranks and choices, and every craft and work asked.
 * @param {{ held?: Record<string, number>, ranks?: Record<string, number>, specs?: Record<string, any>, stations?: Record<string, any>,
 *   gemsOpen?: boolean, answer?: (kind: string, id: string, asked: any) => any, over?: any }} [setup]
 */
export function hostStations({
  held: heldAtFirst = {},
  ranks = {},
  specs = {},
  stations = { jeweller: { kind: 'home', fee: 0 } },
  gemsOpen = true,
  answer = () => ({ ok: true, text: 'made' }),
  over = {},
} = {}) {
  resetProfPages();
  setPref('gentleActs', false);
  const held = new Map(Object.entries(heldAtFirst));
  const track = (profession) => {
    const id = trackOf(profession);
    const rank = ranks[id] ?? 0;
    return { profession: id, xp: xpForRank(rank), rank, specs: specs[id] ?? { 50: null, 100: null } };
  };
  const book = {
    state: {
      open: true,
      day: 1,
      character: 'c',
      account: 'a',
      readAt: Date.now(),
      stores: new Map(),
      tracks: new Map(Object.keys(ranks).map((id) => [id, track(id)])),
      today: {},
      caps: {},
      hunt: { hides: 0, high: 0 },
    },
    stale: () => false,
    refresh: async () => ({ ok: true }),
    held: (key) => held.get(key) ?? 0,
    store: (key) => ({ material: key, own: held.get(key) ?? 0, bought: 0 }),
    track,
    materials: () => [],
    pendingWithdrawals: 0,
    pendingCrafts: 0,
    choose: async () => ({ ok: true }),
  };
  /** @type {{ kind: string, id: string, asked: any }[]} */
  const calls = [];
  const asks = (kind) => async (id, asked) => {
    calls.push({ kind, id, asked });
    return answer(kind, id, asked);
  };
  setProfessionsPages({
    book,
    name: (key) => key,
    withdraw: async () => ({ ok: true, text: '' }),
    ...Object.fromEntries(Object.entries(stations).map(([name, station]) => [name, () => station])),
    purse: () => 1000,
    gemsOpen: () => gemsOpen,
    craft: asks('craft'),
    smelt: asks('smelt'),
    ...over,
  });
  return { book, calls, held };
}

/** Every station's page, as the crafts' windows draw them, one under the other, each a section of its own.
 *  @param {any} detail @param {() => void} rerender @param {any} kit */
export function drawStationPages(detail, rerender, kit) {
  for (const craft of CRAFT_TRACKS)
    for (const { id } of craftStations(craft)) {
      const section = kit.el('section', 'prof-station');
      section.setAttribute('data-station', id);
      detail.append(section);
      drawStation(id, section, rerender, kit);
    }
}

/** A page drawn into the document: the stations' unless another is named. @param {Function} [drawPage] */
export function openPage(drawPage = drawStationPages) {
  let root = null;
  const draw = () => {
    root?.remove?.();
    root = el('div');
    document.body.append(root);
    drawPage(root, draw, kit);
  };
  draw();
  const nodes = (selector) => [...root.querySelectorAll(selector)];
  const buttons = () => nodes('button');
  const named = (cls, word) =>
    buttons().find((button) => button.className.includes(cls) && button.textContent.startsWith(word)) ?? null;
  return {
    draw,
    nodes,
    buttons,
    text: () => root.textContent,
    root: () => root,
    button: (word) => buttons().find((button) => button.textContent === word) ?? null,
    /** A pattern's card, and a tab, a family, a material or a dye. */
    pattern: (word) => named('prof-recipe', word),
    choice: (word) => named('prof-family', word),
    /** The three sockets, from the first. */
    sockets: () => nodes('button').filter((button) => button.className.includes('gem-socket')),
    close: () => {
      root?.remove?.();
      setProfessionsPages(null);
    },
  };
}

/**
 * A station's refining, pressed as a player does: its list, a good's card, what it is made from, and the box's presses.
 * @param {() => any} page the drawn pages @param {string} station
 */
export function refinery(page, station) {
  const section = () =>
    [...page().querySelectorAll('.prof-station')].find((one) => one.getAttribute('data-station') === station);
  const buttons = () => [...section().querySelectorAll('button')];
  const cards = () => buttons().filter((button) => button.className.includes('prof-recipe'));
  const box = () => section().querySelector('.prof-craft');
  const inBox = (selector) => [...(box()?.querySelectorAll(selector) ?? [])];
  const pressIn = (list, words, what) => {
    const button = list.find((one) => one.textContent.startsWith(words));
    assert.ok(button, `${station}: ${what} ${words}`);
    button.onclick();
  };
  return {
    /** Opens the list, at a station that makes gear too. */
    open: () => pressIn(buttons(), 'Refining', 'the list'),
    /** The goods' names, a card each. */
    goods: () => cards().map((card) => card.querySelector('b').textContent),
    card: (good) => cards().find((card) => card.textContent.startsWith(good)) ?? null,
    pick: (good) => pressIn(cards(), good, 'a card of'),
    from: (source) => pressIn(inBox('.prof-made')[0]?.querySelectorAll('button') ?? [], source, 'a source'),
    /** What each source's picture is of. */
    sources: () =>
      inBox('.prof-made')[0]
        .querySelectorAll('img')
        .map((picture) => picture.getAttribute('src')),
    /** The box's button of these words. */
    button: (words) => inBox('button').find((button) => button.textContent === words) ?? null,
    count: () => inBox('input')[0] ?? null,
    text: () => box()?.textContent ?? '',
    notes: () => inBox('p').map((note) => note.textContent),
  };
}

/** The Professions page drawn into the document with a profession chosen. @param {string} profession */
export function openProfession(profession) {
  resetProfessionsPage();
  selectProfession(profession);
  return openPage(drawProfessionsPage);
}

/** Sets a gem in a place through its window. @param {ReturnType<typeof openPage>} page @param {number} place @param {string} key */
export function pickGem(page, place, key) {
  page.sockets()[place].onclick();
  const tiles = [...document.body.querySelectorAll('button')].filter((button) => button.className.includes('gem-tile'));
  const tile = tiles.find((button) => button.getAttribute('aria-label')?.startsWith(`${key},`));
  assert.ok(tile, `the window shows ${key}`);
  assert.equal(tile.disabled, false, `${key} can be set`);
  tile.onclick();
}

const FRAME_S = 1 / 240;
/** One facet ground, with the page's frames standing still: let go in the light, or held until the stone lifts itself.
 *  @param {any} act @param {boolean} [isClean] */
export function grindFacet(act, isClean = true) {
  while (act.state.phase !== 'ready') act.tick(FRAME_S);
  const { stone } = act.state;
  const facets = stone.verdicts.length;
  act.press();
  while (stone.verdicts.length === facets && !(isClean && act.above <= 0)) act.tick(FRAME_S);
  if (isClean) act.release();
  assert.equal(stone.verdicts[facets], isClean ? 'clean' : 'deep');
}
/** Every stone of the piece ground, `spoiled` of the facets too deep. @param {number} [spoiled] */
export async function grindAll(spoiled = 0) {
  const { act } = _jewelForTests();
  assert.ok(act, 'the wheel turns');
  for (let left = spoiled; !act.state.done;) {
    if (act.state.phase === 'shown') act.tick(FRAME_S);
    else grindFacet(act, left-- <= 0);
  }
  await crafted();
}
/** Waits until the craft the wheel asked is answered. */
export async function crafted() {
  for (let tries = 0; tries < 200 && (_jewelForTests().act || _jewelForTests().crafting); tries += 1) await later(5);
  await later();
}
