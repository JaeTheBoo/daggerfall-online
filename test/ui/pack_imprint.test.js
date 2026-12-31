// Imprint gems in the pack (src/ui/enhanced/enhancedInventory.js, packGems.js, packQuestion.js) and the wells that
// show them (src/ui/socketWells.js): a Rare's open socket lists the imprint gems it can take, a gem's own card says where
// it can go, each asks before it sets one for good, and breaking a piece says the gem in it goes too.
import '../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { BATCH_LABEL, mountEnhancedInventory, sweepSpares } from '../../src/ui/enhanced/enhancedInventory.js';
import { openPackQuestion } from '../../src/ui/enhanced/packQuestion.js';
import { IMPRINT_GRADE, IMPRINT_RING, markSocketFrame, socketWells } from '../../src/ui/socketWells.js';
import { imprintLostLine, imprintsLostLine, powerSentence } from '../../src/systems/loot/imprintGemWords.js';
import { setImprintGem } from '../../src/systems/loot/lootImprint.js';
import { setGem } from '../../src/systems/loot/lootRarity.js';
import { mintGem } from '../../src/systems/gems.js';
import { itemLongName } from '../../src/systems/item/itemInfo.js';
import { withDom } from '../invdrag.mjs';
import { freshImprints, imprintGem, rareGarment, rareWeapon } from '../imprintPieces.mjs';

const realLocation = globalThis.location;
/** Play online or offline, as the page's address says it. @param {boolean} isOnline */
const playOnline = (isOnline) => {
  globalThis.location = /** @type {any} */ ({ search: `?skin=enhanced${isOnline ? '&online=1' : ''}` });
};
beforeEach(() => {
  freshImprints();
  playOnline(true);
});
afterEach(() => {
  freshImprints();
  globalThis.location = realLocation;
});

const textOf = (/** @type {any} */ node) => `${node.textContent ?? ''}${(node.children ?? []).map(textOf).join('')}`;
/** A piece with `gem`'s power set in it. @param {any} item @param {any} [gem] */
const imprinted = (item, gem = imprintGem()) => {
  assert.equal(setImprintGem(item, gem, { items: [item, gem] }).ok, true);
  return item;
};

/** The pack over `items`: how to open a piece's card, what is on it, and the question over it.
 *  @param {any[]} items @param {(pack: any) => void} act */
function withPack(items, act) {
  withDom((dom) => {
    const host = dom.mk('div');
    dom.body.append(host);
    const stats = { strength: 50, endurance: 48 };
    const me = { isPlayer: true, name: 'Tester', career: { name: 'Spellsword' }, stats, items, goldPieces: 10 };
    const view = mountEnhancedInventory(host, {
      entity: me,
      items: () => me.items,
      onExit: () => {},
      dropItem: () => {},
    });
    let at = 0;
    const press = (/** @type {any} */ button) =>
      button.onclick({ timeStamp: (at += 5000), detail: 1, stopPropagation() {} });
    const rowOf = (/** @type {any} */ item) => {
      const shown = () => host.querySelectorAll('.itemrow').find((/** @type {any} */ row) => row._padItem === item);
      for (const tab of [null, ...host.querySelectorAll('.packtab')]) {
        tab?.onclick();
        if (shown()) return shown();
      }
      return null;
    };
    const pack = {
      me,
      host,
      press,
      rowOf,
      open: (/** @type {any} */ item) => press(rowOf(item)),
      wells: () => host.querySelectorAll('.sock-well').filter((/** @type {any} */ well) => well.closest('.packdetail')),
      picks: () => host.querySelectorAll('.sock-pick'),
      act: (/** @type {string} */ words, root = host) =>
        root.querySelectorAll('.act').find((/** @type {any} */ button) => button.textContent.startsWith(words)) ?? null,
      question: () => dom.doc.querySelectorAll('.inv-dismantle')[0] ?? null,
      notice: () => JSON.parse(/** @type {any} */ (globalThis).__pack()).notice,
    };
    try {
      act(pack);
    } finally {
      view.unmount();
    }
  });
}

test("a Rare's open socket lists the imprint gems it can take, asks, and sets the one picked for good", () => {
  const sword = rareWeapon();
  const [death, treads] = [imprintGem(), imprintGem('wayrest-treads')];
  withPack([sword, death, treads, mintGem('ruby')], (pack) => {
    pack.open(sword);
    pack.press(pack.wells()[0]);
    assert.deepEqual(
      pack.picks().map(textOf),
      [`Silent Death${powerSentence('nightwhisper')}`],
      'no ordinary gem, no boots’ power',
    );
    pack.press(pack.picks()[0]);
    assert.equal(sword.imprint, undefined, 'asked first');
    const name = itemLongName(sword);
    assert.ok(
      textOf(pack.question()).includes(`Set the Imprint Gem: Silent Death in ${name}?It is free, and it is for good`),
    );
    pack.press(pack.act('Keep', pack.question()));
    assert.deepEqual([pack.question(), sword.imprint], [null, undefined], 'Keep keeps both');
    pack.press(pack.picks()[0]);
    pack.press(pack.act('Set it', pack.question()));
    assert.deepEqual([sword.imprint, pack.me.items.includes(death)], ['nightwhisper', false]);
    assert.equal(pack.notice(), `${itemLongName(sword)} now has Silent Death.`);
    const [well] = pack.wells();
    assert.deepEqual(
      [pack.wells().length, well.dataset.gemGrade, well.onclick ?? null],
      [1, IMPRINT_GRADE, null],
      'its well is no press',
    );
    assert.match(well.getAttribute('title'), /^Imprint Gem: Silent Death\. /);
  });
});

test("with no gem for it the socket says so, and an ordinary gem's well and a Magic piece's open nothing online", () => {
  withPack([rareWeapon()], (pack) => {
    pack.open(pack.me.items[0]);
    pack.press(pack.wells()[0]);
    assert.equal(pack.picks().length, 0);
    assert.ok(textOf(pack.host).includes('You have no gem that this piece can take.'));
  });
  const sword = rareWeapon('two', { sockets: ['empty', 'empty'] });
  setGem(sword, 'ruby', 0);
  withPack([sword, imprintGem()], (pack) => {
    pack.open(sword);
    assert.deepEqual(
      pack.wells().map((/** @type {any} */ well) => typeof well.onclick),
      ['object', 'function'],
    );
  });
  const done = imprinted(rareWeapon('done', { sockets: ['empty', 'empty'] }));
  withPack([done, imprintGem()], (pack) => {
    pack.open(done);
    const open = pack.wells().filter((/** @type {any} */ well) => well.onclick);
    assert.equal(open.length, 1, 'the empty socket still takes a special gem');
    pack.press(open[0]);
    assert.equal(pack.picks().length, 0, 'one power a piece');
  });
});

test('Rare clothing shows its one socket, and it takes an imprint gem', () => {
  const gown = rareGarment(182 + 9);
  const gem = imprintGem('pilgrims-sandals');
  withPack([gown, gem], (pack) => {
    pack.open(gown);
    assert.deepEqual(
      pack.wells().map((/** @type {any} */ well) => well.getAttribute('title')),
      ['Socket for an Imprint Gem: empty'],
    );
    pack.press(pack.wells()[0]);
    assert.equal(pack.picks().length, 1);
    pack.press(pack.picks()[0]);
    pack.press(pack.act('Set it', pack.question()));
    assert.equal(gown.imprint, 'pilgrims-sandals');
  });
});

test('offline an open socket offers imprint gems and ordinary ones, each in its own list', () => {
  playOnline(false);
  const sword = rareWeapon();
  withPack([sword, imprintGem(), mintGem('ruby')], (pack) => {
    pack.open(sword);
    pack.press(pack.wells()[0]);
    assert.deepEqual(
      pack.picks().map((/** @type {any} */ pick) => pick.dataset.gemGrade),
      [IMPRINT_GRADE, 'plain'],
    );
  });
});

test("a gem's own card says where it can go, and sets it there once asked; one with no home offers nothing", () => {
  const [sword, bow] = [rareWeapon('s'), rareWeapon('b', { template: 129 })];
  const gem = imprintGem('stormcaller', 'bound', { bound: true });
  withPack([sword, bow, gem], (pack) => {
    pack.open(gem);
    pack.press(pack.act('Set in...'));
    const homes = pack.host.querySelectorAll('.gem-home');
    assert.deepEqual(
      homes.map((/** @type {any} */ home) => home.textContent),
      [`Set in ${itemLongName(bow)}`],
      'an arrow’s power, a bow',
    );
    pack.press(homes[0]);
    assert.ok(textOf(pack.question()).includes('so the piece will be bound to you too.'));
    pack.press(pack.act('Set it', pack.question()));
    assert.deepEqual([bow.imprint, bow.bound, pack.me.items], ['stormcaller', true, [sword, bow]]);
  });
  withPack([rareWeapon('s2'), imprintGem('stormcaller')], (pack) => {
    pack.open(pack.me.items[1]);
    assert.equal(pack.act('Set in...'), null);
  });
});

test('salvage says the gem set in a piece is destroyed too, one piece or many, and no sweep takes such a piece', () => {
  const [one, two, plain] = [imprinted(rareWeapon('one')), imprinted(rareWeapon('two')), rareWeapon('plain')];
  assert.deepEqual([one, two, plain].map(sweepSpares), [true, true, false]);
  withPack([one, two, plain], (pack) => {
    pack.open(one);
    pack.press(pack.act('Salvage'));
    assert.ok(textOf(pack.question()).includes(imprintLostLine()));
    pack.press(pack.act('Keep', pack.question()));
    pack.open(plain);
    pack.press(pack.act('Salvage'));
    assert.ok(!textOf(pack.question()).includes('imprint gem'), 'a piece with none says nothing');
    pack.press(pack.act('Keep', pack.question()));
    pack.press(pack.act(BATCH_LABEL));
    assert.equal(pack.act('All Rare').textContent, 'All Rare (1)');
    pack.press(pack.act('All Rare'));
    pack.press(pack.rowOf(one));
    pack.press(pack.rowOf(two));
    pack.press(pack.act('Salvage 3'));
    assert.ok(textOf(pack.question()).includes(imprintsLostLine(2)));
    assert.equal(imprintsLostLine(2), '2 of them hold an imprint gem. It is destroyed too.');
    assert.match(imprintsLostLine(1), /^1 of them holds /);
  });
});

test('the wells and the tile: an imprint gem first, in its own orange, then the other sockets', () => {
  withDom((dom) => {
    const sword = imprinted(rareWeapon('w', { sockets: ['empty', 'empty'] }));
    /** @type {string[]} */
    const drawn = [];
    const row = /** @type {any} */ (
      socketWells(sword, {
        imprintPicture: (id) => (drawn.push(id), dom.mk('img')),
        onWell: () => assert.fail('no press'),
      })
    );
    assert.deepEqual(drawn, ['nightwhisper']);
    assert.equal(row.getAttribute('aria-label'), '2 sockets');
    const wells = row.querySelectorAll('.sock-well');
    assert.deepEqual(
      wells.map((/** @type {any} */ well) => [well.tagName, well.dataset.gemGrade ?? null]),
      [
        ['SPAN', IMPRINT_GRADE],
        ['BUTTON', null],
      ],
    );
    const tile = markSocketFrame(dom.mk('div'), sword);
    assert.equal(tile.dataset.sockets, '2');
    assert.deepEqual(
      tile.querySelectorAll('.sock-pips')[0].children.map((/** @type {any} */ pip) => pip.dataset.gemGrade ?? null),
      [IMPRINT_GRADE, null],
    );
    assert.equal(
      markSocketFrame(dom.mk('div'), imprintGem()).dataset.gemGrade,
      IMPRINT_GRADE,
      'a loose gem has the ring',
    );
    assert.equal(IMPRINT_RING, '#e07a2e');
  });
});

/** The question with its document listeners kept, so a key and a press beside it can be sent. @param {(asked: any) => void} act */
function withQuestion(act) {
  withDom((dom) => {
    /** @type {Map<string, any>} */
    const listeners = new Map();
    dom.doc.addEventListener = (/** @type {string} */ type, /** @type {any} */ listener) =>
      listeners.set(type, listener);
    dom.doc.removeEventListener = (/** @type {string} */ type) => listeners.delete(type);
    const later = globalThis.setTimeout;
    globalThis.setTimeout = /** @type {any} */ ((/** @type {() => void} */ run) => (run(), 0));
    const heard = { yes: 0, closed: 0 };
    try {
      const { node, off } = openPackQuestion({
        kind: 'inv-test',
        label: 'Do it',
        lines: ['Sure?', { text: 'One, Two', className: 'names' }],
        yes: 'Do it',
        onYes: () => (heard.yes += 1),
        guard: (button) => button,
        close: () => (heard.closed += 1),
      });
      node.contains = (/** @type {any} */ other) => dom.all(node).includes(other);
      const event = (/** @type {any} */ more) => ({ preventDefault() {}, stopPropagation() {}, ...more });
      act({
        node,
        off,
        heard,
        listeners,
        key: (key, code = '') => listeners.get('keydown')(event({ key, code })),
        point: (target) => listeners.get('pointerdown')(event({ target })),
      });
    } finally {
      globalThis.setTimeout = later;
    }
  });
}

test('the question: Y does it; N, Enter, Escape and a press beside the card keep; another key is nobody’s', () => {
  withQuestion(({ node, heard, key, point, listeners, off }) => {
    assert.deepEqual(
      ['role', 'aria-label', 'aria-modal'].map((name) => node.getAttribute(name)),
      ['alertdialog', 'Do it', 'true'],
    );
    assert.ok(node.className.includes('inv-dismantle inv-test'));
    assert.deepEqual(
      node.querySelectorAll('p').map((/** @type {any} */ line) => [line.textContent, line.className]),
      [
        ['Sure?', 'center'],
        ['One, Two', 'center names'],
      ],
    );
    key('a', 'KeyA');
    point(node.querySelectorAll('.act')[1]);
    assert.deepEqual(heard, { yes: 0, closed: 0 });
    key('n', 'KeyN');
    key('Enter');
    key('Escape');
    key('Enter', 'NumpadEnter');
    point(node);
    assert.deepEqual(heard, { yes: 0, closed: 5 });
    key('y', 'KeyY');
    assert.deepEqual(heard, { yes: 1, closed: 6 }, 'closed before it is done');
    off();
    assert.equal(listeners.size, 0, 'and its listeners go with it');
  });
});
