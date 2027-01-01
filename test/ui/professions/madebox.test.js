// The finished-pieces window: what was just made, over the station's page. Which things share a card, its title and the
// lines under the cards; the window itself, its keys and its presses; and the stations that open it, drawn for real over
// the real Worker. The words are ui/professions/madeItems.js, the window madeBox.js, its cards madeShow.js.
import { keydown as dispatchKeydown } from '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0, sessionStorageOf } from '../../accountDb.mjs';
import { hostText } from '../../hostText.mjs';
import { drawStationPages, pickGem } from '../../craftStation.mjs';
import { accountProf, SESSION_KEY } from '../../../src/net/accountClient.js';
import { createProfBook } from '../../../src/net/profBook.js';
import { utcDay } from '../../../src/net/marksLaw.js';
import { MASTER_CATALYSTS, masterKeysOf } from '../../../src/net/masterLaw.js';
import { professionName, xpForRank } from '../../../src/net/professionLaw.js';
import { recipeById } from '../../../src/net/recipeLaw.js';
import { mintMaterialItem } from '../../../src/systems/professions/profItems.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { element } from '../../../src/ui/domElement.js';
import { openMadeBox } from '../../../src/ui/professions/madeBox.js';
import { SETTLE_MS, stationWindowOpen } from '../../../src/ui/professions/stationWindow.js';
import { MADE_BOX_CSS } from '../../../src/ui/professions/madeBoxStyle.js';
import {
  madeByCraft,
  madeByMix,
  madeByWork,
  madeCards,
  madeNotes,
  madeTitle,
  storedMade,
} from '../../../src/ui/professions/madeItems.js';
import { showMade } from '../../../src/ui/professions/madeShow.js';
import { MIX_KEYS, PotionMixerWindow } from '../../../src/ui/professions/potionMixer.js';
import { resetProfPages, setProfessionsPages } from '../../../src/ui/professions/profPages.js';
import { dropPresses, keepPress, pressAgain } from '../../../src/ui/professions/stationPresses.js';

const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const LONGSWORD = 'longsword:iron';
const body = globalThis.document.body;

/** A browser's keydown, with the stop the window's handler calls (the minimal DOM's event has the other two). */
const keydown = (key, extra = {}) =>
  dispatchKeydown(key, undefined, {
    stopImmediatePropagation() {
      this.stopped = true;
    },
    ...extra,
  });

/** The service's answer to a craft of `recipe`, its pieces of `quality`. */
const craftAnswer = (recipe, { quality = 2, count = 1, xp = 60, seed = 7 } = {}) => ({
  recipe,
  quality,
  seed,
  count,
  xp,
  maker: 'Mac',
  pieces: [{ provenance: '0000000000000001', record: null }],
});
const crafted = (recipe, answer = {}) => madeByCraft(recipeById(recipe), craftAnswer(recipe, answer), 'Smithing');

/** The window's clock, moved by hand while `run` runs. */
async function withClock(t, run) {
  let now = 1000;
  t.mock.method(globalThis.performance, 'now', () => now);
  await run({ pass: (ms) => (now += ms) });
}

const boxOf = () => body.children.find((node) => node.classList?.contains('made-box')) ?? null;
const buttonsOf = () => [...boxOf().querySelectorAll('button')];
const titleOf = () => boxOf().querySelector('.made-title').textContent;
const notesOf = () => [...boxOf().querySelectorAll('.made-note')].map((note) => note.textContent);

/** A page in the body, and the window over it with `cards` cards. */
function standBox({ cards = 1, again = null, notes = [] } = {}) {
  const page = element('div', 'page');
  const inside = element('div');
  page.append(inside);
  body.append(page);
  openMadeBox({
    title: 'Your new piece',
    cards: Array.from({ length: cards }, () => element('li', 'made-card')),
    notes,
    again,
    page: inside,
  });
  return { page, inside };
}

// ─── WHAT SHARES A CARD, AND THE WORDS ───────────────────────────────

test('goods that stack share one card with their number, a piece with a quality has its own, and two servings of a dish share one', () => {
  const ingots = madeByWork('ingot:iron', 12, 30, 'Smithing');
  assert.deepEqual(
    madeCards(ingots.items).map((card) => card.count),
    [12],
    'one press, one card',
  );
  assert.deepEqual(
    madeCards([...ingots.items, ...madeByWork('ingot:iron', 3, 8, 'Smithing').items]).map((card) => [
      card.count,
      card.item.stackCount,
    ]),
    [[15, 15]],
  );
  assert.equal(
    madeCards([...ingots.items, ...madeByWork('ingot:steel', 1, 8, 'Smithing').items]).length,
    2,
    'two metals are two goods',
  );

  const swords = [crafted(LONGSWORD), crafted(LONGSWORD), crafted(LONGSWORD, { quality: 4 })].flatMap(
    (made) => made.items,
  );
  assert.equal(madeCards(swords).length, 3, 'two of one quality are still two pieces');

  const arrows = crafted('arrows:north', { count: 20 });
  assert.equal(madeCards(arrows.items).length, 1);
  const stews = [crafted('stew:north'), crafted('stew:north')].flatMap((made) => made.items);
  assert.deepEqual(
    madeCards(stews).map((card) => card.count),
    [2],
  );
  assert.equal(madeCards([...stews, ...crafted('tart:north').items]).length, 2, 'two dishes are two goods');
  assert.deepEqual(madeCards([]), []);
});

test('a work that made nothing shows nothing, and a Ram Kit, which goes to the Stores, is counted apart from the pieces', () => {
  assert.deepEqual(madeByWork('ingot:iron', 0, 0, 'Smithing').items, []);
  assert.deepEqual(madeByMix({ record: null, made: 0, xp: 5 }, 'Alchemy').items, [], 'a mix no potion came out of');
  const ram = madeByCraft(recipeById('ramkit:oak'), craftAnswer('ramkit:oak'), 'Building');
  assert.deepEqual([ram.items, ram.stored], [[], { key: 'work:ram', count: 1 }]);
  assert.deepEqual(storedMade([{ ok: true, made: ram }, { ok: false }, { ok: true, made: ram }]), {
    key: 'work:ram',
    count: 2,
  });
  assert.equal(storedMade([{ ok: true, made: crafted(LONGSWORD) }, null]), null);
});

test('the title counts what was made, as pieces where each has a quality and as items where one does not', () => {
  const sword = madeCards(crafted(LONGSWORD).items);
  const ingots = madeCards(madeByWork('ingot:iron', 12, 30, 'Smithing').items);
  assert.equal(madeTitle(sword), 'Your new piece');
  assert.equal(madeTitle([...sword, ...sword, ...sword]), 'Your 3 new pieces');
  assert.equal(madeTitle(madeCards(madeByWork('ingot:iron', 1, 3, 'Smithing').items)), 'Your new item');
  assert.equal(madeTitle(ingots), 'Your 12 new items');
  assert.equal(madeTitle([], 1), 'Your new item', 'a Ram Kit');
});

test("one craft says the station's word; more say what they paid in all, and where they stopped, how many and why", () => {
  const made = { ok: true, text: 'You made it.', made: crafted(LONGSWORD) };
  const refused = { ok: false, text: 'You are short of Iron Ingots.' };
  assert.deepEqual(madeNotes({ answers: [made], asked: 1, word: 'You made it.' }), ['You made it.']);
  assert.deepEqual(madeNotes({ answers: [made], asked: 1, word: null }), []);
  assert.deepEqual(madeNotes({ answers: [made, made], asked: 2, word: 'x' }), ['+120 Smithing experience in all.']);
  assert.deepEqual(madeNotes({ answers: [made, made, refused], asked: 5, word: 'x' }), [
    'Made 2 of 5.',
    refused.text,
    '+120 Smithing experience in all.',
  ]);
  const unpaid = { ok: true, text: 'You made it.', made: crafted(LONGSWORD, { xp: 0 }) };
  assert.deepEqual(
    madeNotes({ answers: [unpaid, unpaid], asked: 2, word: 'x' }),
    ['You made it.'],
    'a track that takes no more says its last word, never +0',
  );
  assert.deepEqual(
    madeNotes({ answers: [unpaid, null], asked: 2, word: 'x' }),
    ['Made 1 of 2.'],
    'an answer that never came',
  );
});

// ─── THE WINDOW ──────────────────────────────────────────────────────

test('the window holds the page under it still, takes every key, and closes by Escape, its button or a press beside it, never in its first moment', async (t) => {
  await withClock(t, async ({ pass }) => {
    const listening = (at) => {
      const heard = keydown('w');
      assert.equal(heard.stopped, at);
    };
    const ways = {
      Escape: () => keydown('Escape'),
      Close: () => buttonsOf().at(-1).click(),
      beside: () => {
        const press = { stopPropagation() {}, target: boxOf() };
        boxOf().dispatch('pointerdown', { ...press });
        boxOf().dispatch('click', { ...press });
      },
    };
    for (const [name, close] of Object.entries(ways)) {
      const { page } = standBox();
      assert.equal(boxOf().getAttribute('role'), 'dialog');
      assert.equal(page.hasAttribute('inert'), true, `${name}: the page is held`);
      listening(true);
      close();
      assert.equal(stationWindowOpen(), true, `${name}: the last strike of a small game does not close it`);
      pass(SETTLE_MS);
      close();
      assert.deepEqual([stationWindowOpen(), boxOf(), page.hasAttribute('inert')], [false, null, false], name);
      listening(false);
      page.remove();
    }
  });
});

test('a held Escape does not close it, a press inside it does not, and one that began inside and ended beside it does not', async (t) => {
  await withClock(t, async ({ pass }) => {
    const { page } = standBox();
    pass(SETTLE_MS);
    keydown('Escape', { repeat: true });
    const inside = boxOf().querySelector('.card');
    boxOf().dispatch('pointerdown', { stopPropagation() {}, target: inside });
    boxOf().dispatch('click', { stopPropagation() {}, target: inside });
    boxOf().dispatch('click', { stopPropagation() {}, target: boxOf() });
    assert.equal(stationWindowOpen(), true);
    keydown('Escape');
    assert.equal(stationWindowOpen(), false);
    page.remove();
  });
});

test('one card is one wide, two are two, three and more are three across, and a phone reads them in one column', () => {
  for (const [cards, width] of [
    [1, 'one'],
    [2, 'two'],
    [3, 'three'],
    [10, 'three'],
  ]) {
    const { page } = standBox({ cards });
    assert.equal(boxOf().classList.contains(width), true, `${cards} cards`);
    assert.equal(boxOf().querySelectorAll('.made-card').length, cards);
    page.remove();
  }
  assert.match(
    MADE_BOX_CSS,
    /\.made-cards \{[^}]*grid-template-columns: minmax\(0, 1fr\)/,
    'one column, until the screen is wide',
  );
  assert.match(
    MADE_BOX_CSS,
    /@media \(min-width: 700px\) \{[^@]*\.made-box\.three \.made-cards \{ grid-template-columns: repeat\(3,/,
  );
});

test('the window makes the same again through its own button, which is off where the page no longer offers the press and absent where there is none', async (t) => {
  await withClock(t, async ({ pass }) => {
    let made = 0;
    let canRun = true;
    const again = { words: () => 'Craft x5', canRun: () => canRun, run: () => made++, button: () => null };
    const first = standBox({ again });
    assert.deepEqual(
      buttonsOf().map((button) => button.textContent),
      ['Craft x5 again', 'Close'],
    );
    buttonsOf()[0].click();
    assert.deepEqual([made, stationWindowOpen()], [0, true], 'never in its first moment');
    pass(SETTLE_MS);
    keydown('Tab');
    assert.equal(globalThis.document.activeElement, buttonsOf()[0], 'Tab walks its own buttons');
    keydown('Tab');
    assert.equal(globalThis.document.activeElement, buttonsOf()[1]);
    keydown('Tab', { shiftKey: true });
    assert.equal(globalThis.document.activeElement, buttonsOf()[0]);
    buttonsOf()[0].click();
    assert.deepEqual([made, stationWindowOpen()], [1, false]);
    canRun = false;
    const second = standBox({ again });
    assert.equal(buttonsOf()[0].disabled, true);
    const third = standBox();
    assert.deepEqual(
      buttonsOf().map((button) => button.textContent),
      ['Close'],
      'the new window stands in place of the old',
    );
    assert.equal(body.children.filter((node) => node.classList?.contains('made-box')).length, 1);
    pass(SETTLE_MS);
    keydown('Escape');
    for (const { page } of [first, second, third]) page.remove();
  });
});

test("a station's press is found again by its name on the page drawn anew, and one let go is not", () => {
  const state = { word: null };
  const drawn = (words, ran) => {
    const button = element('button', 'act', words);
    button.onclick = ran;
    body.append(button);
    keepPress(state, 'craft', button);
    return button;
  };
  const ran = [];
  const first = drawn('Craft', () => ran.push('first'));
  assert.equal(pressAgain(state), null, 'nothing pressed yet');
  first.click();
  const again = pressAgain(state);
  first.remove();
  assert.deepEqual([again.words(), again.canRun(), again.button()], ['', false, null], 'the button gone from the page');
  const second = drawn('Craft', () => ran.push('second'));
  assert.deepEqual([again.words(), again.canRun(), again.button()], ['Craft', true, second]);
  again.run();
  assert.deepEqual(ran, ['first', 'second']);
  second.disabled = true;
  assert.equal(again.canRun(), false);
  dropPresses(state);
  assert.equal(pressAgain(state), null);
  second.remove();
});

test("the cards are the pack's own item cards, a stack's number in its name; a Ram Kit shows its picture and its name", () => {
  const entity = { items: [], equip: null };
  const host = { entity, name: (key) => `the ${key}`, picture: () => null };
  const press = { asked: 1, word: null, again: null, page: null };
  showMade({ ...press, answers: [{ ok: true, made: madeByWork('ingot:iron', 12, 30, 'Smithing') }] }, host);
  const name = mintMaterialItem('ingot:iron').name;
  assert.equal(boxOf().querySelector('h3').textContent, `${name} x12`);
  assert.doesNotMatch(boxOf().textContent, /12 of them/, 'the number is said once');
  const ram = madeByCraft(recipeById('ramkit:oak'), craftAnswer('ramkit:oak'), 'Building');
  showMade({ ...press, answers: [{ ok: true, made: ram }] }, host);
  assert.deepEqual([titleOf(), boxOf().querySelector('h3').textContent], ['Your new item', 'the work:ram']);
  boxOf().remove();
});

test('nothing made opens nothing', () => {
  const standing = stationWindowOpen();
  const before = boxOf();
  showMade(
    { answers: [{ ok: false, text: 'no' }, null], asked: 1, word: 'no', again: null, page: null },
    { entity: {}, name: String, picture: () => null },
  );
  assert.deepEqual([stationWindowOpen(), boxOf()], [standing, before]);
});

// ─── THE STATIONS ────────────────────────────────────────────────────

const el = (tag, className, words) => element(tag, className ?? '', words ?? undefined);
const kit = { el, divider: (words) => el('h3', null, words), meter: () => el('div') };

/** What `times` crafts of a recipe spend, by material. @param {string} recipe @param {number} times */
const goodsFor = (recipe, times) =>
  Object.fromEntries(recipeById(recipe).inputs.map((input) => [input.key, input.n * times]));

/** The stations over the real Worker at a home: the craft and the smelt as the professions' host answers them, and every
 *  press's answer to the window kept in `shown`. */
async function standStations(t, { rank = 60, held = {} } = {}) {
  t.mock.method(Date, 'now', () => NOON * 1000);
  setPref('gentleActs', false);
  resetProfPages();
  const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = service.env.DB._raw;
  const mac = await service.seated('Mac');
  raw
    .prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)')
    .run(mac.id, mac.character, 'smithing', xpForRank(rank));
  for (const [key, count] of Object.entries(held)) {
    raw
      .prepare('INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?)')
      .run(mac.id, mac.character, key, 'own', count);
  }
  const store = new Map();
  const book = createProfBook({
    door: accountProf({ fetch: service.fetch, storage: sessionStorageOf(SESSION_KEY, mac) }),
    storage: { getItem: (key) => store.get(key) ?? null, setItem: (key, value) => store.set(key, String(value)) },
    character: () => mac.character,
    now: () => NOON * 1000,
    sleep: () => Promise.resolve(),
  });
  assert.equal((await book.refresh()).ok, true);
  const shown = [];
  let craftsLeft = Infinity;
  /** The craft or smelt on its way: a press hands none back. */
  let onItsWay = Promise.resolve();
  const answered = async () => {
    const answer = await onItsWay;
    await new Promise((resolve) => setTimeout(resolve, 0));
    return answer;
  };
  const home = () => ({ kind: 'home', fee: 0 });
  const craft = async (recipe, { clean, heartwood = false, ...more }) => {
    if (craftsLeft-- < 1) return { ok: false, text: 'The goods are gone.' };
    const answer = await book.craft(recipe, { clean, heartwood, name: 'Mac', ...more }, () => {});
    if (!answer.ok) return { ok: false, text: answer.error };
    return { ok: true, text: 'made', made: madeByCraft(recipeById(recipe), answer.data, 'Smithing') };
  };
  const smelt = async (recipe, count) => {
    const answer = await book.smelt(recipe, count, { clean: false });
    return answer.ok
      ? { ok: true, text: 'smelted', made: madeByWork(recipe, answer.data.count, answer.data.xp, 'Smithing') }
      : { ok: false, text: answer.error };
  };
  setProfessionsPages({
    book,
    name: (key) => key,
    forge: home,
    gemsOpen: () => true,
    heatBand: () => 1,
    purse: () => 1e9,
    showMade: (press) => shown.push(press),
    craft: (recipe, how) => (onItsWay = craft(recipe, how)),
    smelt: (recipe, count) => (onItsWay = smelt(recipe, count)),
  });
  let page = null;
  /** Whether the player still looks at the page: the menu draws another tab's in its place. */
  let isHere = true;
  const draw = () => {
    if (!isHere) return;
    page?.remove?.();
    page = el('div');
    body.append(page);
    drawStationPages(page, draw, kit);
  };
  const leave = () => {
    isHere = false;
    page.remove();
  };
  draw();
  const station = (title) =>
    [...page.querySelectorAll('.prof-station')].find((node) => node.querySelector('h3')?.textContent === title);
  const button = (title, words) =>
    [...station(title).querySelectorAll('button')].find((node) => node.textContent.startsWith(words));
  /** Presses a station's button, and waits for the service's answer and for the page drawn after it. */
  const press = async (title, words) => {
    const node = button(title, words);
    assert.ok(node, `${title}: ${words}`);
    await node.onclick();
    await answered();
  };
  const done = () => {
    setProfessionsPages(null);
    resetProfPages();
    page?.remove?.();
  };
  return {
    shown,
    station,
    button,
    press,
    answered,
    leave,
    done,
    page: () => page,
    refuseAfter: (crafts) => (craftsLeft = crafts),
  };
}

test('the anvil shows what a craft made once the page is drawn after it, and the window can press the same button again', async (t) => {
  const stand = await standStations(t, { held: goodsFor('dagger:iron', 2) });
  try {
    await stand.press('The Anvil', 'Dagger');
    await stand.press('The Anvil', 'Quick craft');
    assert.equal(stand.shown.length, 1);
    const [{ answers, asked, word, again, page }] = stand.shown;
    assert.deepEqual([answers.length, answers[0].made.items[0].recipe, asked, word], [1, 'dagger:iron', 1, 'made']);
    assert.equal(page, stand.station('The Anvil'), 'the page drawn after the craft');
    assert.deepEqual(
      [again.words(), again.canRun(), again.button()],
      ['Quick craft', true, stand.button('The Anvil', 'Quick craft')],
    );
  } finally {
    stand.done();
  }
});

test('Craft x N shows every piece in one window, and one that stops partway hands on the refusal it stopped at', async (t) => {
  const stand = await standStations(t, { held: goodsFor('dagger:iron', 5) });
  try {
    await stand.press('The Anvil', 'Dagger');
    await stand.press('The Anvil', 'Craft x2');
    assert.deepEqual(
      stand.shown.map((press) => [press.asked, press.answers.map((answer) => answer.ok)]),
      [[2, [true, true]]],
    );
    assert.match(
      madeNotes(stand.shown[0]).join('|'),
      /^\+[\d,]+ Smithing experience in all\.$/,
      'the whole run paid, in one line',
    );
    assert.equal(stand.shown[0].again.words(), 'Craft x2');
    // the second of the next two is refused: the goods went on another device meanwhile
    stand.refuseAfter(1);
    await stand.press('The Anvil', 'Craft x2');
    const { asked, answers } = stand.shown[1];
    assert.deepEqual(
      [asked, answers.map((answer) => answer.ok), madeNotes(stand.shown[1]).slice(0, 2)],
      [2, [true, false], ['Made 1 of 2.', 'The goods are gone.']],
    );
  } finally {
    stand.done();
  }
});

test('the forge shows what it smelted', async (t) => {
  const stand = await standStations(t, { held: { 'metal:iron': 8 } });
  try {
    await stand.press('The Forge', 'ingot:iron');
    await stand.press('The Forge', 'Refine');
    const made = stand.shown[0].answers[0].made;
    assert.deepEqual([made.items.length, made.items[0].stackCount], [1, 1]);
    assert.equal(stand.shown[0].again.words(), 'Refine');
  } finally {
    stand.done();
  }
});

test("a Master's work is shown too, with no button to make another: it is one a day", async (t) => {
  const recipe = recipeById('longsword:daedric');
  const gems = ['gem:perfect-ruby', 'gem:perfect-emerald', 'gem:perfect-sapphire'];
  const goods = [
    ...recipe.inputs.map((input) => [input.key, input.n]),
    ...MASTER_CATALYSTS.map((catalyst) => [catalyst.key, catalyst.n]),
    ...gems.map((gem) => [gem, 1]),
  ];
  const held = {};
  for (const [key, count] of goods) held[key] = (held[key] ?? 0) + count;
  const stand = await standStations(t, { rank: 100, held });
  try {
    await stand.press('The Anvil', 'Longsword');
    await stand.press('The Anvil', 'Daedric');
    const anvil = {
      sockets: () =>
        [...stand.station('The Anvil').querySelectorAll('button')].filter((button) =>
          button.className.includes('gem-socket'),
        ),
    };
    gems.forEach((gem, place) => pickGem(anvil, place, gem));
    const choices = () => [...stand.station('The Anvil').querySelectorAll('select')];
    const chosen = ['damage', 'leech', 'stat:intelligence'];
    for (const [at, line] of chosen.entries()) {
      choices()[at].value = line;
      choices()[at].onchange();
    }
    await stand.station('The Anvil').querySelector('.prof-master-go').onclick();
    assert.equal(stand.shown.length, 1);
    assert.deepEqual(masterKeysOf(stand.shown[0].answers[0].made.items[0].affixes), chosen);
    assert.equal(stand.shown[0].again, null);
  } finally {
    stand.done();
  }
});

test('a craft whose answer comes after the player left the page shows no window: the piece is in the pack', async (t) => {
  const ways = {
    'another tab': (stand) => stand.leave(),
    'the menu closed and opened again': (stand) => {
      stand.leave();
      resetProfPages();
    },
  };
  for (const [name, leave] of Object.entries(ways)) {
    const stand = await standStations(t, { held: goodsFor('dagger:iron', 1) });
    try {
      await stand.press('The Anvil', 'Dagger');
      stand.button('The Anvil', 'Quick craft').onclick();
      leave(stand);
      assert.equal((await stand.answered()).ok, true, 'the piece was made');
      assert.equal(stand.shown.length, 0, name);
    } finally {
      stand.done();
    }
  }
});

test('the Potion Maker shows its potions, mixes the same again, and shows nothing once it is shut', async () => {
  const keys = MIX_KEYS.map((ingredient) => ingredient.key);
  const shown = [];
  let mixes = 0;
  const provider = {
    book: { track: () => ({ rank: 100, specs: {} }), workable: () => 50, state: { made: { effects: new Set() } } },
    name: (key) => key,
    purse: () => 500,
    alchemy: () => ({ kind: 'home', fee: 0 }),
    mixer: () => ({ intelligence: 60, luck: 50 }),
    apparatus: () => [],
    showMade: (press) => shown.push(press),
    mix: async (_keys, tries) => {
      mixes++;
      const { potion } = maker.preview();
      return {
        ok: true,
        text: 'mixed',
        made: madeByMix({ record: potion.record, made: tries, worth: 5, xp: 9 }, 'Alchemy'),
      };
    },
  };
  const maker = new PotionMixerWindow({ p: provider });
  const pair = keys
    .flatMap((one, at) => keys.slice(at + 1).map((other) => [one, other]))
    .find((slots) => {
      maker.slots = slots;
      return maker.canMix();
    });
  assert.ok(pair, 'two ingredients that make a potion');
  maker.setTries(3);
  await maker.mix();
  assert.equal(shown.length, 1);
  assert.deepEqual(
    [shown[0].word, shown[0].asked, shown[0].again.words(), shown[0].again.canRun()],
    ['mixed', 1, 'Mix', true],
  );
  assert.deepEqual(
    madeCards(shown[0].answers[0].made.items).map((card) => card.count),
    [3],
    'three of one potion, one card',
  );
  shown[0].again.run();
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.deepEqual([mixes, shown.length], [2, 2]);
  const late = maker.mix();
  maker.close();
  await late;
  assert.deepEqual([mixes, shown.length], [3, 2], 'the potions are in the pack; no window over a maker that is gone');
});

test("the professions' host hands the stations the window, and every craft, work and mix answers what it made", () => {
  const host = hostText('src/scenes/professionsHost.js');
  assert.match(host, /showMade: \(press\) => showMade\(press, \{ entity: playerEntity,/);
  assert.match(
    host,
    /const pieces = madeByCraft\(rec, r\.data, st\.xp\);\n.*\n\s+return \{ ok: true, text: .*, made: pieces \};/,
  );
  assert.match(host, /, made: madeByWork\(out, made, r\.data\.xp, xpWord\) \};/);
  assert.match(host, /, made: madeByMix\(r\.data, professionName\('alchemy'\)\) \};/);
  assert.equal(professionName('alchemy'), 'Alchemy');
});
