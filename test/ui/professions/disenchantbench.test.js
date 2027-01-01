// The Enchanting Station's cards: what each shows, choosing any number of them, what they come to, and the one request
// that takes them all apart.
import test from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later, openPage } from '../../craftStation.mjs';
import { craftedPiece, disenchantBench, pressAnswer, runDone } from '../../disenchantStation.mjs';
import { keydown } from '../../chargenDom.mjs';
import { STORES_MAX } from '../../../src/net/professionLaw.js';
import { DISENCHANT_MOST } from '../../../src/net/stationLaw.js';
import { LEGENDARIES } from '../../../src/systems/loot/lootRarity.js';
import { imprintLostLine } from '../../../src/systems/loot/imprintGemWords.js';
import { storesFullLine } from '../../../src/ui/professions/disenchant/disenchantBench.js';
import { disenchantableOf } from '../../../src/ui/professions/disenchant/disenchantPieces.js';
import { freshDisenchant, totalsOf } from '../../../src/ui/professions/disenchant/disenchantPicks.js';
import { runDisenchant, runWords } from '../../../src/ui/professions/disenchant/disenchantRun.js';
import { forgetStationWords, resetProfPages } from '../../../src/ui/professions/profPages.js';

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
 * The station's page over a pack that loses the pieces taken apart. `refuse` names why a piece stays, null to let it go as
 * the service would; `stop` is why the press itself is refused; `hold` waits before the answer. `asked` holds the recipes of
 * each request.
 */
function station(
  pack,
  { at = HOME, purse = 1000, held = {}, refuse = () => null, stop = null, hold = async () => {} } = {},
) {
  const asked = [];
  const host = hostStations({
    held,
    stations: { enchanter: at },
    over: {
      purse: () => purse,
      disenchantable: () => disenchantableOf(pack, { book: host?.book }),
      disenchant: async (provenances, told) => {
        const pieces = pack.filter((one) => provenances.includes(one.provenance));
        asked.push(pieces.map(({ recipe }) => recipe));
        await hold(told);
        if (stop) return pressAnswer([], { text: stop });
        const gone = pieces.filter((piece) => !refuse(piece));
        const stays = pieces.filter((piece) => refuse(piece));
        pack.splice(0, pack.length, ...pack.filter((piece) => !gone.includes(piece)));
        const essence = gone.reduce((total, { recipe }) => total + GIVES[recipe], 0);
        return pressAnswer(
          gone.map(({ provenance }) => provenance),
          {
            gave: gone.length ? { essence, xp: gone.length * XP_A_PIECE } : null,
            paid: gone.length * at.fee,
            refused: stays.map((piece) => ({ provenance: piece.provenance, text: refuse(piece) })),
          },
        );
      },
    },
  });
  const page = openPage();
  return { page, bench: disenchantBench(page.root), asked };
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
  assert.deepEqual(asked, [['cuirass:iron', 'boots:iron']]);
  page.close();
});

test('all the chosen pieces go in one request, and the page says so meanwhile and then what all of it came to', async () => {
  const pack = [cuirass(), boots(), sword()];
  const seen = [];
  let bench = null;
  const stand = station(pack, {
    at: HALL,
    hold: async () => {
      await later(1);
      seen.push([bench.said(), bench.button('go').disabled, bench.button('all').disabled]);
    },
  });
  bench = stand.bench;
  bench.choose('Iron Cuirass', 'Iron Boots', 'Iron Longsword');
  bench.pressTwice();
  bench.choose('Iron Longsword');
  assert.equal(bench.isChosen('Iron Longsword'), true, 'a card pressed during the press changes nothing');
  bench.press('go');
  await runDone();
  assert.deepEqual(stand.asked, [['cuirass:iron', 'boots:iron', 'longsword:iron']]);
  assert.deepEqual(seen, [[['Taking apart 3 pieces...'], true, true]]);
  assert.deepEqual(pack, []);
  assert.deepEqual(bench.words(), [
    'Took apart 3 of 3 pieces for 11 Arcane Essence and +30 Enchanting experience.',
    'You paid the enchanter 150 gold.',
  ]);
  stand.page.close();
});

test('one piece taken apart is named', async () => {
  const { page, bench } = station([cuirass()]);
  bench.choose('Iron Cuirass');
  bench.pressTwice();
  await runDone();
  assert.deepEqual(bench.words(), ['Iron Cuirass came apart into 4 Arcane Essence and +10 Enchanting experience.']);
  page.close();
});

test('a piece refused for itself is named, and the rest are taken apart', async () => {
  const { page, bench } = station([cuirass(), boots(), sword()], {
    refuse: (piece) => (piece.recipe === 'boots:iron' ? 'It is for sale.' : null),
  });
  bench.press('all');
  bench.pressTwice();
  await runDone();
  assert.deepEqual(bench.words(), [
    'Took apart 2 of 3 pieces for 10 Arcane Essence and +20 Enchanting experience.',
    'Iron Boots: It is for sale.',
  ]);
  assert.equal(bench.button('go').disabled, true, 'the refused piece is let go');
  assert.deepEqual(bench.said(), bench.words(), 'said beside the button, in the place of the hint');
  bench.choose('Iron Boots');
  assert.deepEqual(bench.words(), [], 'the next choice takes the words away');
  assert.match(bench.said()[0], /^1 piece chosen: /);
  page.close();
});

test('a refusal of the press itself is said, and every piece stays chosen', async () => {
  const pack = [cuirass(), boots()];
  const { page, bench } = station(pack, { stop: 'The realm did not answer.' });
  bench.press('all');
  bench.pressTwice();
  await runDone();
  assert.equal(pack.length, 2);
  assert.deepEqual(bench.words(), ['The realm did not answer.']);
  assert.deepEqual([bench.isChosen('Iron Cuirass'), bench.isChosen('Iron Boots')], [true, true]);
  page.close();
});

test('a page closed before the answer says nothing of it on the next visit', async () => {
  const { page, bench } = station([cuirass(), boots()], {
    hold: async () => {
      resetProfPages();
    },
  });
  bench.choose('Iron Cuirass');
  bench.pressTwice();
  await later(1);
  page.draw();
  assert.deepEqual(bench.words(), []);
  assert.equal(bench.button('go').textContent, 'Disenchant', 'nothing chosen');
  page.close();
});

test('the last piece taken apart leaves its words on a page with no cards', async () => {
  const { page, bench } = station([cuirass()]);
  bench.choose('Iron Cuirass');
  bench.pressTwice();
  await runDone();
  assert.equal(bench.cards().length, 0);
  assert.equal(bench.words().length, 1);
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

/** Some pieces of the list, named and worth the same. @param {...string} names */
const listed = (...names) => names.map((name) => ({ provenance: name, name, essence: 4, xp: 40, item: {} }));

test('the words of a press count a lost answer at what the list said, the Essence the Stores lost, and a refusal once', () => {
  const text = 'It is for sale.';
  const pieces = listed('A', 'B', 'C', 'D');
  const refused = [
    { provenance: 'C', text },
    { provenance: 'D', text },
  ];
  assert.deepEqual(
    runWords(pieces, [pressAnswer(['A']), pressAnswer(['B'], { gave: { essence: 4, kept: 1, xp: 20 }, refused })]),
    [
      'Took apart 2 of 4 pieces for 8 Arcane Essence and +60 Enchanting experience.',
      'Your Stores were full, so 3 of it was lost.',
      'C, D: It is for sale.',
    ],
  );
  assert.deepEqual(runWords(listed('C', 'D'), [pressAnswer([], { refused })]), ['C, D: It is for sale.']);
  assert.deepEqual(runWords(listed('C'), [pressAnswer([], { refused: refused.slice(0, 1) })]), [text], 'one: no name');
});

test('a piece an earlier press took is said so, and a long line of names is cut short', () => {
  const names = ['A', 'B', 'C', 'D', 'E', 'F', 'G'];
  assert.deepEqual(runWords(listed(...names), [pressAnswer([], { already: names, paid: 350 })]), [
    'You paid the enchanter 350 gold.',
    'A, B, C, D, E and 2 more: Already disenchanted. The Essence is in your Stores.',
  ]);
});

test('a pack past what one request holds goes in several, one after another, and a refused press stops them', async () => {
  const pieces = listed(...Array.from({ length: 2 * DISENCHANT_MOST + 1 }, (_, place) => `piece ${place}`));
  const sizes = [];
  const state = freshDisenchant();
  const choose = () => pieces.forEach(({ provenance }) => state.chosen.add(provenance));
  choose();
  await runDisenchant(state, pieces, async (provenances) => {
    sizes.push(provenances.length);
    return pressAnswer(provenances);
  });
  assert.deepEqual(sizes, [DISENCHANT_MOST, DISENCHANT_MOST, 1]);
  assert.equal(state.chosen.size, 0);
  assert.match(state.word[0], /^Took apart 1001 of 1001 pieces/);

  choose();
  let requests = 0;
  await runDisenchant(state, pieces, async (provenances) => {
    requests += 1;
    return requests === 1 ? pressAnswer(provenances) : pressAnswer([], { text: 'The realm did not answer.' });
  });
  assert.equal(requests, 2, 'nothing asked after the refusal');
  assert.equal(state.chosen.size, DISENCHANT_MOST + 1, 'what was not taken apart stays chosen');
  assert.equal(state.word.at(-1), 'The realm did not answer.');

  requests = 0;
  state.word = null;
  await runDisenchant(state, pieces, async (provenances) => {
    requests += 1;
    state.run = null;
    return pressAnswer(provenances);
  });
  assert.deepEqual([requests, state.word], [1, null], 'the page closed meanwhile: nothing more asked, nothing said');
});
