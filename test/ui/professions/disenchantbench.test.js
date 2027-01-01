// The Enchanting Station's cards: what each shows, choosing any number of them, what they come to, and the run that takes
// them apart one after another.
import test from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later, openPage } from '../../craftStation.mjs';
import { craftedPiece, disenchantBench, runDone } from '../../disenchantStation.mjs';
import { keydown } from '../../chargenDom.mjs';
import { STORES_MAX } from '../../../src/net/professionLaw.js';
import { LEGENDARIES } from '../../../src/systems/loot/lootRarity.js';
import { imprintLostLine } from '../../../src/systems/loot/imprintGemWords.js';
import { storesFullLine } from '../../../src/ui/professions/disenchant/disenchantBench.js';
import { disenchantableOf } from '../../../src/ui/professions/disenchant/disenchantPieces.js';
import { totalsOf } from '../../../src/ui/professions/disenchant/disenchantPicks.js';
import { runWords } from '../../../src/ui/professions/disenchant/disenchantRun.js';
import {
  forgetStationWords,
  profActUnderWay,
  resetProfPages,
  setDownProfAct,
} from '../../../src/ui/professions/profPages.js';

const HALL_FEE = 50;
const HOME = Object.freeze({ kind: 'home', fee: 0 });
const HALL = Object.freeze({ kind: 'shop', fee: HALL_FEE });

/** Crafted pieces by their names in the list, of some tiers. */
const cuirass = () => craftedPiece('cuirass:iron');
const boots = () => craftedPiece('boots:iron');
const sword = () => craftedPiece('longsword:iron');
const greaves = () => craftedPiece('greaves:iron');
const ofTier = (piece, rarity) => Object.assign(piece, { rarity, isIdentified: true });
const withImprint = (piece) =>
  Object.assign(ofTier(piece, 'rare'), { imprint: LEGENDARIES.find(({ group }) => group === 'Armor').id });

/** What a piece gives the Stores, and a service that takes it so. */
const GIVES = Object.freeze({ 'cuirass:iron': 4, 'boots:iron': 1, 'longsword:iron': 6 });
const XP_A_PIECE = 10;

/**
 * The station's page over a pack that loses each piece taken apart. `answer` may refuse a piece, answering null to let it
 * go as the service would; `hold` waits before each answer.
 */
function station(pack, { at = HOME, purse = 1000, held = {}, answer = () => null, hold = async () => {} } = {}) {
  const asked = [];
  let underWay = 0;
  let mostAtOnce = 0;
  const host = hostStations({
    held,
    stations: { enchanter: at },
    over: {
      purse: () => purse,
      disenchantable: () => disenchantableOf(pack, { book: host?.book }),
      disenchant: async (provenance, told) => {
        const piece = pack.find((one) => one.provenance === provenance);
        asked.push(piece.recipe);
        underWay += 1;
        mostAtOnce = Math.max(mostAtOnce, underWay);
        await hold(told);
        underWay -= 1;
        const refusal = answer(piece);
        if (refusal) return { ok: false, text: 'refused', ...refusal };
        pack.splice(pack.indexOf(piece), 1);
        const essence = GIVES[piece.recipe];
        return { ok: true, text: `${piece.recipe} apart`, gave: { essence, xp: XP_A_PIECE }, paid: at.fee };
      },
    },
  });
  const page = openPage();
  return { page, bench: disenchantBench(page.root), asked, mostAtOnce: () => mostAtOnce };
}

test('a card shows the piece its picture, name, stats, affixes and what it gives, in the colour of its tier', () => {
  const plain = cuirass();
  const rare = ofTier(sword(), 'rare');
  rare.affixes = [];
  const { page, bench } = station([plain, rare]);
  const card = bench.card('Iron Cuirass');
  assert.equal(card.querySelectorAll('.dis-picture')[0].children.length, 1, 'a picture, or its stand-in');
  assert.match(card.querySelector('.dis-stats').textContent, /Armour: \+\d+.*Material: Iron.*Weight: /);
  assert.match(bench.gives('Iron Cuirass'), /^400 points: 4 Arcane Essence, \+\d+ Enchanting experience$/);
  assert.equal(card.getAttribute('data-rarity') ?? null, null);
  const rareCard = bench.cards().find((one) => one.getAttribute('data-rarity') === 'rare');
  assert.ok(rareCard, "the rare sword's card wears its tier");
  assert.deepEqual(
    rareCard.querySelectorAll('.dis-magic').map((line) => line.textContent),
    ['Rare'],
  );
  page.close();
});

test('any number of cards are chosen, and the button says how many and what they come to', () => {
  const { page, bench } = station([cuirass(), boots(), ofTier(sword(), 'magic'), greaves()], { at: HALL });
  assert.equal(bench.button('go').disabled, true, 'nothing chosen: nothing to press');
  bench.choose('Iron Cuirass', 'Iron Boots');
  assert.deepEqual([bench.isChosen('Iron Cuirass'), bench.isChosen('Iron Boots')], [true, true]);
  assert.match(bench.said()[0], /^2 pieces chosen: 5 Arcane Essence, up to \+\d+ Enchanting experience\.$/);
  assert.ok(bench.said().includes('The enchanter asks 100 gold for them. You carry 1,000.'));
  assert.equal(bench.button('go').textContent, 'Disenchant 2 pieces');
  bench.choose('Iron Boots');
  assert.match(bench.said()[0], /^1 piece chosen: 4 Arcane Essence/);
  bench.press('all');
  assert.match(bench.said()[0], /^3 pieces chosen: 11 Arcane Essence/);
  assert.ok(bench.said().includes('1 Magic'), 'the tiers among them');
  assert.equal(bench.button('all').disabled, true, 'all of them chosen');
  bench.press('none');
  assert.equal(bench.button('go').disabled, true);
  assert.equal(bench.cards().filter((card) => card.getAttribute('aria-pressed') === 'true').length, 0);
  page.close();
});

test('choosing all leaves out Legendary pieces and pieces with a gem set in them, which are chosen by hand', () => {
  const gemmed = withImprint(cuirass());
  const legendary = ofTier(boots(), 'legendary');
  const { page, bench } = station([gemmed, legendary, sword()]);
  assert.match(page.text(), /Choose all leaves out Legendary pieces and pieces with a gem set in them\./);
  bench.press('all');
  const chosen = bench.cards().filter((card) => card.getAttribute('aria-pressed') === 'true');
  assert.deepEqual(
    chosen.map((card) => card.querySelector('.packpick-name').textContent),
    ['Iron Longsword'],
  );
  assert.ok(!bench.said().some((line) => line.includes('set gem')));
  const gemmedCard = bench.cards().find((card) => card.textContent.includes(imprintLostLine()));
  gemmedCard.click();
  assert.ok(bench.said().includes('1 chosen piece holds a set gem. The gem is destroyed with it.'));
  page.close();

  const spareless = station([sword()]);
  assert.doesNotMatch(spareless.page.text(), /Choose all leaves out/, 'nothing left out: nothing said');
  spareless.page.close();
});

test('a search narrows what choosing all takes, and a chosen piece it hides is said', async () => {
  const { page, bench } = station([cuirass(), boots(), sword()]);
  bench.choose('Iron Longsword');
  await bench.search('boots');
  assert.deepEqual(bench.names(), ['Iron Boots']);
  bench.press('all');
  assert.match(bench.said()[0], /^2 pieces chosen: 7 Arcane Essence/, 'the hidden sword still chosen, the cuirass not');
  assert.ok(bench.said().includes('1 chosen piece is not shown by your search.'));
  page.close();
});

test('the chosen pieces are destroyed on a second press alone, and never by a double click or after a change', async () => {
  const { page, bench, asked } = station([cuirass(), boots()]);
  bench.choose('Iron Cuirass');
  bench.press('go');
  assert.equal(bench.button('go').textContent, 'Press again to destroy 1 piece');
  bench.press('go');
  await later();
  assert.deepEqual(asked, [], 'a double click: still asked for the second press');
  bench.choose('Iron Boots');
  assert.equal(bench.button('go').textContent, 'Disenchant 2 pieces', 'the choice changed: both presses again');
  bench.pressTwice();
  await runDone();
  assert.deepEqual(asked, ['cuirass:iron', 'boots:iron']);
  page.close();
});

test('a run asks for one piece at a time, says where it is, and then what all of it came to', async () => {
  const pack = [cuirass(), boots(), sword()];
  const seen = [];
  let bench = null;
  const stand = station(pack, {
    at: HALL,
    hold: async () => {
      await later(1);
      seen.push([bench.said()[0], bench.button('go').hidden, bench.button('all').disabled, profActUnderWay()]);
    },
  });
  bench = stand.bench;
  bench.choose('Iron Cuirass', 'Iron Boots', 'Iron Longsword');
  bench.pressTwice();
  bench.choose('Iron Longsword');
  assert.equal(bench.isChosen('Iron Longsword'), true, 'a card pressed during the run changes nothing');
  await runDone();
  assert.deepEqual(seen, [
    ['Taking apart 1 of 3: Iron Cuirass', true, true, true],
    ['Taking apart 2 of 3: Iron Boots', true, true, true],
    ['Taking apart 3 of 3: Iron Longsword', true, true, true],
  ]);
  assert.equal(stand.mostAtOnce(), 1);
  assert.deepEqual(pack, []);
  assert.deepEqual(bench.words(), [
    'Took apart 3 of 3 pieces for 11 Arcane Essence and +30 Enchanting experience.',
    'You paid the enchanter 150 gold.',
  ]);
  assert.equal(profActUnderWay(), false);
  stand.page.close();
});

test("one piece taken apart says the station's own word", async () => {
  const { page, bench } = station([cuirass()]);
  bench.choose('Iron Cuirass');
  bench.pressTwice();
  await runDone();
  assert.deepEqual(bench.words(), ['cuirass:iron apart']);
  page.close();
});

test('a piece refused for itself is passed over and named, and the rest are taken apart', async () => {
  const { page, bench, asked } = station([cuirass(), boots(), sword()], {
    answer: (piece) => (piece.recipe === 'boots:iron' ? { error: 'prof-piece-busy', text: 'It is for sale.' } : null),
  });
  bench.press('all');
  bench.pressTwice();
  await runDone();
  assert.equal(asked.length, 3);
  assert.deepEqual(bench.words(), [
    'Took apart 2 of 3 pieces for 10 Arcane Essence and +20 Enchanting experience.',
    'Iron Boots: It is for sale.',
  ]);
  assert.equal(bench.button('go').disabled, true, 'the refused piece is let go');
  page.close();
});

test('a refusal every piece would meet ends the run, and what was not taken apart stays chosen', async () => {
  const { page, bench, asked } = station([cuirass(), boots(), sword()], {
    answer: (piece) => (piece.recipe === 'boots:iron' ? { error: 'offline', text: 'The realm did not answer.' } : null),
  });
  bench.press('all');
  bench.pressTwice();
  await runDone();
  assert.deepEqual(asked, ['cuirass:iron', 'boots:iron']);
  assert.deepEqual(bench.words(), [
    'Took apart 1 of 3 pieces for 4 Arcane Essence and +10 Enchanting experience.',
    'The realm did not answer.',
  ]);
  assert.deepEqual([bench.isChosen('Iron Boots'), bench.isChosen('Iron Longsword')], [true, true]);
  page.close();
});

for (const [how, stop] of [
  ['its button', ({ bench }) => bench.press('stop')],
  ['Escape', () => assert.equal(setDownProfAct(), true)],
])
  test(`a run stopped by ${how} ends after the piece it is at`, async () => {
    let stand = null;
    const pack = [cuirass(), boots(), sword()];
    const hold = async () => {
      if (stand.asked.length < 2) return;
      stop(stand);
      assert.equal(stand.bench.button('stop').textContent, 'Stopping after this piece...');
      assert.equal(stand.bench.button('stop').disabled, true);
    };
    stand = station(pack, { hold });
    stand.bench.press('all');
    stand.bench.pressTwice();
    await runDone();
    assert.deepEqual(stand.asked, ['cuirass:iron', 'boots:iron']);
    assert.match(stand.bench.words()[0], /^Took apart 2 of 3 pieces/);
    assert.equal(stand.bench.isChosen('Iron Longsword'), true);
    assert.equal(setDownProfAct(), false, 'nothing left to stop');
    stand.page.close();
  });

test('a page closed in the middle of a run asks for no more pieces, and says nothing on the next visit', async () => {
  const { page, bench, asked } = station([cuirass(), boots()], {
    hold: async () => {
      resetProfPages();
    },
  });
  bench.press('all');
  bench.pressTwice();
  await later(1);
  page.draw();
  assert.deepEqual(asked, ['cuirass:iron']);
  assert.deepEqual(bench.words(), []);
  assert.equal(bench.button('go').textContent, 'Disenchant', 'nothing chosen');
  page.close();
});

test("a window opened again holds no piece chosen before, and waits for the station's fee are said", async () => {
  const { page, bench } = station([cuirass(), boots()], {
    hold: async (told) => {
      told('The realm is busy. Your fee goes through in a moment.');
      assert.ok(bench.said().includes('The realm is busy. Your fee goes through in a moment.'));
    },
  });
  bench.press('all');
  forgetStationWords();
  page.draw();
  assert.equal(bench.button('go').disabled, true);
  bench.choose('Iron Boots');
  bench.pressTwice();
  await runDone();
  assert.deepEqual(bench.names(), ['Iron Cuirass']);
  page.close();
});

test('a purse short of the whole fee shuts the button, and a station at home asks nothing', () => {
  const poor = station([cuirass(), boots()], { at: HALL, purse: HALL_FEE });
  poor.bench.choose('Iron Cuirass');
  assert.equal(poor.bench.button('go').disabled, false, 'enough for one');
  poor.bench.choose('Iron Boots');
  assert.equal(poor.bench.button('go').disabled, true, 'not for two');
  assert.ok(poor.bench.said().includes('The enchanter asks 100 gold for them. You carry 50.'));
  poor.page.close();
  const home = station([cuirass(), boots()], { purse: 0 });
  home.bench.press('all');
  assert.equal(home.bench.button('go').disabled, false);
  assert.ok(!home.bench.said().some((line) => line.includes('gold')));
  home.page.close();
});

test('Essence past the room in the Stores is said for all the chosen pieces together, and the button stays open', () => {
  const room = 5;
  const { page, bench } = station([cuirass(), boots(), sword()], { held: { 'essence:arcane': STORES_MAX - room } });
  bench.choose('Iron Cuirass', 'Iron Boots');
  assert.ok(!bench.said().some((line) => line.includes('room')), 'five fit');
  bench.choose('Iron Longsword');
  assert.ok(bench.said().includes(storesFullLine(room, 6)));
  assert.equal(bench.button('go').disabled, false);
  page.close();
});

test('the arrow keys walk the cards, and the Tab key stops at one of them', () => {
  const { page, bench } = station([cuirass(), boots(), sword(), greaves()]);
  const stops = () => bench.cards().filter((card) => card.getAttribute('tabindex') === '0');
  assert.equal(stops().length, 1);
  stops()[0].focus();
  keydown('End');
  assert.equal(document.activeElement, bench.card('Iron Longsword'), 'the last that can be chosen');
  assert.deepEqual(stops(), [bench.card('Iron Longsword')]);
  page.close();
});

test('the totals stop at the room the Stores and the track have', () => {
  const pieces = [
    { essence: 4, xp: 40 },
    { essence: 6, xp: 60, loses: 'a gem' },
  ];
  assert.deepEqual(totalsOf(pieces, { room: 7, xpRoom: 70, fee: HALL_FEE }), {
    count: 2,
    essence: 10,
    lost: 3,
    xp: 70,
    gold: 100,
    withGems: 1,
  });
  assert.deepEqual(totalsOf([], { room: 7, xpRoom: Infinity, fee: HALL_FEE }), {
    count: 0,
    essence: 0,
    lost: 0,
    xp: 0,
    gold: 0,
    withGems: 0,
  });
});

test('the words of a run count a lost answer at what the list said, the Essence the Stores lost, and a refusal once', () => {
  const piece = (name) => ({ name, essence: 4, xp: 40 });
  const refusal = { ok: false, text: 'It is for sale.', error: 'prof-piece-busy' };
  const words = runWords(
    [
      { piece: piece('A'), answer: { ok: true, text: '', gave: null } },
      { piece: piece('B'), answer: { ok: true, text: '', gave: { essence: 4, kept: 1, xp: 20 } } },
      { piece: piece('C'), answer: refusal },
      { piece: piece('D'), answer: refusal },
    ],
    4,
  );
  assert.deepEqual(words, [
    'Took apart 2 of 4 pieces for 8 Arcane Essence and +60 Enchanting experience.',
    'Your Stores were full, so 3 of it was lost.',
    'C, D: It is for sale.',
  ]);
  assert.deepEqual(
    runWords(
      [
        { piece: piece('A'), answer: refusal },
        { piece: piece('B'), answer: refusal },
      ],
      2,
    ),
    ['A, B: It is for sale.'],
  );
});
