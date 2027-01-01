// The Reforge's Imprint page (src/ui/reforgeImprintPage.js): a Legendary's card offers each gem its power can go in and
// asks before it destroys, a Rare's card offers each imprint gem that suits it and asks before it sets one, and a press
// that cannot be done says why. Only one card is ever on the page.
import '../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { mountReforgeWindow } from '../../src/ui/reforgeWindow.js';
import { REFORGE_CSS } from '../../src/ui/enhanced/enhancedPlusStyle.js';
import { makeImprintGem, setImprintGem } from '../../src/systems/loot/lootImprint.js';
import { imprintLostLine, powerSentence } from '../../src/systems/loot/imprintGemWords.js';
import { isImprintGem } from '../../src/systems/loot/imprintGem.js';
import { mintGem } from '../../src/systems/gems.js';
import { setImprintGemSwitch } from '../../src/net/imprintGemSwitch.js';
import { setGemText } from '../../src/systems/specialGems/specialGemWords.js';
import { withDom } from '../invdrag.mjs';
import { gemOfEffect, setGems } from '../specialGemPieces.mjs';
import { freshImprints, imprintGem, legendary, makings, masterWork, rareWeapon } from '../imprintPieces.mjs';

const realLocation = globalThis.location;
beforeEach(() => {
  freshImprints();
  globalThis.location = /** @type {any} */ ({ search: '?online=1&skin=enhanced' });
});
afterEach(() => {
  freshImprints();
  globalThis.location = realLocation;
});

const textOf = (/** @type {any} */ node) => `${node.textContent ?? ''}${(node.children ?? []).map(textOf).join('')}`;

/** The page over a pack of `items`: what is on it, what was pressed, and what was shown. @param {any[]} items
 *  @param {(page: any) => void} act @param {{ gold?: number, deps?: any }} [options] */
function onPage(items, act, { gold = 6_000, deps = {} } = {}) {
  withDom((dom) => {
    const me = { isPlayer: true, items, goldPieces: gold };
    const host = dom.mk('div');
    dom.body.append(host);
    /** @type {any[]} */
    const calls = [];
    /** @type {any[]} */
    const shown = [];
    const view = mountReforgeWindow(host, {
      page: 'imprint',
      items: () => me.items,
      payer: () => me,
      gold: () => me.goldPieces,
      picture: () => null,
      nameOf: (/** @type {any} */ item) => item.title ?? item.name,
      reforge: () => ({ ok: false }),
      salvage: () => ({ ok: false }),
      imprintMake: (/** @type {any} */ item, /** @type {string} */ stoneId) => (
        calls.push(['make', item, stoneId]),
        makeImprintGem(item, stoneId, me)
      ),
      imprintSet: (/** @type {any} */ item, /** @type {any} */ gem) => (
        calls.push(['set', item, gem]),
        setImprintGem(item, gem, me)
      ),
      showGem: (/** @type {any} */ gem, /** @type {string} */ words) => shown.push([gem, words]),
      ...deps,
    });
    const all = (/** @type {string} */ selector) => host.querySelectorAll(selector);
    const page = {
      me,
      calls,
      shown,
      view,
      all,
      choices: () => all('.imprint-choice'),
      card: () => {
        assert.equal(all('.broker-card').length, 1, 'one card on the page');
        return textOf(all('.broker-card')[0]);
      },
      note: () => all('.broker-note')[0].textContent,
      press: (/** @type {any} */ button) => button.onclick({ stopPropagation() {} }),
      pick: (/** @type {string} */ name) =>
        all('.broker-offer')
          .find((/** @type {any} */ row) => textOf(row).includes(name))
          .onclick({ stopPropagation() {} }),
      pressesOf: (/** @type {any} */ choice) => choice.querySelectorAll('.imprint-press'),
    };
    try {
      act(page);
    } finally {
      view.unmount();
    }
  });
}

test("a Legendary's card offers each fine gem held, and asks before it destroys; Keep lets it go, and the second press makes the gem and shows it", () => {
  const blade = legendary();
  onPage([blade, ...makings(25), mintGem('perfect-jade'), mintGem('ruby')], (page) => {
    assert.ok(page.card().includes(`Silent Death: ${powerSentence('nightwhisper')}`), 'its power, whole');
    assert.deepEqual(
      page
        .choices()
        .map((/** @type {any} */ row) => [row.dataset.gem, row.dataset.gemGrade, row.children[0].textContent]),
      [
        ['flawless-ruby', 'flawless', 'Flawless Ruby (1)'],
        ['perfect-jade', 'perfect', 'Perfect Jade (1)'],
      ],
    );
    const jade = () => page.choices()[1];
    page.press(page.pressesOf(jade())[0]);
    assert.deepEqual(page.calls, [], 'the first press only asks');
    assert.match(
      page.note(),
      /^Destroy .+ for an imprint gem of Silent Death\? It uses up one Perfect Jade, 20 Welkynd Shards and 5,?000 gold\. The Legendary is gone for good\.$/,
    );
    assert.deepEqual(
      page.pressesOf(jade()).map((/** @type {any} */ press) => press.textContent),
      ['Destroy it', 'Keep'],
    );
    assert.equal(page.pressesOf(page.choices()[0]).length, 1, 'the other gem is not asked about');
    page.press(page.pressesOf(jade())[1]);
    assert.equal(page.pressesOf(jade()).length, 1, 'Keep lets the question go');
    page.press(page.pressesOf(jade())[0]);
    page.press(page.pressesOf(jade())[0]);
    assert.deepEqual(page.calls, [['make', blade, 'perfect-jade']]);
    const gem = page.me.items.find(isImprintGem);
    const words = `${blade.name} is destroyed. You have an Imprint Gem: Silent Death.`;
    assert.deepEqual([page.note(), page.shown], [words, [[gem, words]]]);
    assert.deepEqual(
      page.all('.imprint-held').map((/** @type {any} */ row) => row.dataset.record),
      ['nightwhisper'],
    );
  });
});

test("the server's answer names no gem: the page finds the new one in the pack", async () => {
  const blade = legendary();
  const [had, made] = [imprintGem('wyrmbane'), imprintGem()];
  /** @type {any[]} */
  const seen = [];
  const answer = Promise.resolve({ ok: true });
  onPage(
    [blade, had, ...makings()],
    (page) => {
      seen.push(page);
      page.press(page.pressesOf(page.choices()[0])[0]);
      page.press(page.pressesOf(page.choices()[0])[0]);
      page.me.items = [had, made];
    },
    { deps: { imprintMake: () => answer } },
  );
  await answer;
  await null;
  assert.deepEqual(
    seen[0].shown.map((/** @type {any[]} */ [gem]) => gem),
    [made],
  );
});

test('with no fine gem, too few shards or too little gold, the press says why and does nothing', () => {
  const says = (/** @type {any[]} */ goods, /** @type {number} */ gold) => {
    /** @type {string[]} */
    let said = [];
    onPage(
      [legendary(), ...goods],
      (page) => {
        const [press] = page.pressesOf(page.choices()[0]);
        page.press(press);
        assert.deepEqual([page.calls, press.getAttribute('aria-disabled')], [[], 'true']);
        said = [press.textContent, page.note()];
      },
      { gold },
    );
    return said;
  };
  assert.deepEqual(says([makings(25)[0], mintGem('ruby')], 9_000), [
    'No gem',
    'You need a Flawless or Perfect gem of any kind',
  ]);
  assert.equal(says(makings(3), 9_000)[1], 'Not enough Welkynd Shards');
  assert.equal(says(makings(25), 10)[1], 'Not enough gold');
});

test("a Rare's card offers each gem that suits it, and asks before it sets one for good; then it says its power, and the page has one card however often it is drawn", () => {
  const sword = Object.assign(rareWeapon('sword'), { title: 'Sword of Tests' });
  const [death, bound, treads] = [
    imprintGem(),
    imprintGem('graveward', 'bound', { bound: true }),
    imprintGem('wayrest-treads'),
  ];
  onPage([sword, death, bound, treads], (page) => {
    assert.deepEqual(
      page.choices().map((/** @type {any} */ row) => row.dataset.record),
      ['nightwhisper', 'graveward'],
      'no boots’ power on a sword',
    );
    page.press(page.pressesOf(page.choices()[1])[0]);
    assert.match(
      page.note(),
      /^Set the Imprint Gem: .+ in Sword of Tests\? It is free.+ The gem is bound to you, so the piece will be bound to you too\.$/,
    );
    page.press(page.pressesOf(page.choices()[0])[0]);
    assert.doesNotMatch(page.note(), /bound/, 'another gem, another question');
    assert.deepEqual(page.calls, []);
    assert.equal(page.pressesOf(page.choices()[0])[0].textContent, 'Set for good');
    page.press(page.pressesOf(page.choices()[0])[0]);
    assert.deepEqual(page.calls, [['set', sword, death]]);
    assert.equal(page.note(), 'Sword of Tests now has Silent Death.');
    page.view.repaint();
    assert.ok(page.card().includes('Imprint: Silent Death') && page.card().includes('A piece can take only one power.'));
    assert.deepEqual(page.choices(), []);
  });
});

test("an older Master's work is listed with the Rares, and its card sets a gem in it", () => {
  const work = Object.assign(masterWork('longsword:daedric', { isOlder: true, sockets: ['empty'] }), {
    title: 'Sword of a Master',
  });
  const gem = imprintGem();
  onPage([legendary(), rareWeapon(), work, gem], (page) => {
    assert.ok(page.all('.broker-offers').map(textOf).join().includes("Rares and Master's works in your pack"));
    page.pick('Sword of a Master');
    assert.deepEqual(
      page.choices().map((/** @type {any} */ row) => row.dataset.record),
      ['nightwhisper'],
    );
    page.press(page.pressesOf(page.choices()[0])[0]);
    page.press(page.pressesOf(page.choices()[0])[0]);
    assert.deepEqual(page.calls, [['set', work, gem]]);
    page.view.repaint();
    assert.ok(page.card().includes('Imprint: Silent Death') && page.card().includes('A piece can take only one power.'));
  });
});

test('a Rare with no socket, or a pack with no gem for it, says so', () => {
  const bare = Object.assign(rareWeapon('bare', { sockets: [] }), { title: 'Bare Sword' });
  onPage([bare, imprintGem()], (page) => {
    assert.ok(textOf(page.all('.broker-offer')[1]).includes('No empty socket'));
    const [press] = page.pressesOf(page.choices()[0]);
    page.press(press);
    assert.deepEqual(
      [press.textContent, page.note(), page.calls],
      ['No socket', 'It has no empty socket. A Jeweler can open one', []],
    );
  });
  onPage([rareWeapon(), imprintGem('wayrest-treads')], (page) => {
    assert.ok(page.card().includes('You have no imprint gem that this piece can take.'));
  });
});

test('the page of an empty pack says what each part is for, and a closed switch closes each press', () => {
  onPage([], (page) => {
    const words = page.all('.broker-offers').map(textOf).join();
    assert.ok(words.includes('No Legendary in your pack.') && words.includes("No Rare or Master's work in your pack."));
    assert.equal(page.all('.broker-card').length, 0);
  });
  setImprintGemSwitch(() => false);
  onPage([legendary(), rareWeapon(), imprintGem(), ...makings()], (page) => {
    const [make] = page.pressesOf(page.choices()[0]);
    page.press(make);
    assert.deepEqual([make.textContent, page.note()], ['Closed', 'Imprint gems are closed for now']);
  });
});

test('the Salvage page says the gem set in a piece is destroyed with it, and says nothing of one with none', () => {
  const withGem = Object.assign(rareWeapon('one'), { title: 'Sword of One' });
  const gem = imprintGem();
  assert.equal(setImprintGem(withGem, gem, { items: [withGem, gem] }).ok, true);
  const plain = Object.assign(rareWeapon('two'), { title: 'Sword of Two' });
  onPage([withGem, plain], (page) => {
    page.press(page.all('.reforge-tab').find((/** @type {any} */ tab) => tab.dataset.page === 'salvage'));
    const breaks = () =>
      page.all('.broker-buy').filter((/** @type {any} */ press) => ['Salvage', 'Break it'].includes(press.textContent));
    page.press(breaks()[0]);
    assert.equal(page.note(), `Break Sword of One for 3 Welkynd Shards? It is gone for good. ${imprintLostLine()}`);
    assert.equal(breaks()[0].getAttribute('aria-label'), page.note());
    page.press(breaks()[1]);
    assert.equal(page.note(), 'Break Sword of Two for 3 Welkynd Shards? It is gone for good.');
  });
});

test('the Sockets page names a special gem set in a piece and what it does, with no press to take it out', () => {
  globalThis.location = /** @type {any} */ ({ search: '?skin=enhanced' });
  const sword = Object.assign(setGems(rareWeapon('one'), ['firebrand']), { title: 'Sword of One' });
  onPage(
    [sword],
    (page) => {
      const lines = page.all('.socket-gem');
      assert.deepEqual([lines.length, textOf(lines[0])], [1, setGemText(gemOfEffect('firebrand'))]);
      assert.equal(lines[0].querySelectorAll('button').length, 0);
      assert.match(textOf(page.all('.broker-offer')[0]), /Pyrope$/);
    },
    { deps: { page: 'sockets' } },
  );
});

test("the rows are laid out: a held gem's words beside its picture, with no press to point at", () => {
  assert.match(REFORGE_CSS, /\.broker-offer\.imprint-held > \.broker-offer-body \{ grid-column: 2 \/ -1; \}/);
  assert.match(REFORGE_CSS, /\.broker-offer\.imprint-held \{ cursor: default; \}/);
});
