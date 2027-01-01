// The Sockets and the Socket Kits tabs of the jeweler's bench, drawn into the stand-in document over the bench's own host
// (src/scenes/socketBenchHost.js) and a stand-in book that answers each try as it is told.
import test from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later, openPage } from '../craftStation.mjs';
import { gemOfEffect } from '../specialGemPieces.mjs';
import { freshRecord } from '../gemRecords.mjs';
import { freshImprints, rareWeapon } from '../imprintPieces.mjs';
import { armorOfMaterial, weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { socketKitById } from '../../src/net/socketLaw.js';
import { createSocketBench } from '../../src/scenes/socketBenchHost.js';
import { mintSpecialGem } from '../../src/systems/gems.js';
import { mintSocketKit } from '../../src/systems/socketKitItems.js';
import { craftedLines } from '../../src/ui/item/craftedLines.js';
import { resetProfPages } from '../../src/ui/professions/profPages.js';
import { SETTLE_MS } from '../../src/ui/professions/stationWindow.js';

const LONGSWORD = 120;
const CLAYMORE = 122;
const CUIRASS = 102;
const IRON = 0;
const OPEN = 'empty';
/** Goods for a few tries of every kind, with only the Jade of the Chipped gems and only the Ebony of the ores. */
const GOODS = {
  'metal:silver': 30,
  'metal:gold': 9,
  'metal:platinum': 9,
  'metal:brass': 9,
  'gem:chipped-jade': 4,
  'gem:ruby': 3,
  'gem:flawless-emerald': 2,
  'ore:ebony': 2,
  'essence:arcane': 900,
};
const piece = (item, uid, more = {}) => Object.assign(item, { uid, isIdentified: true }, more);
const sword = (uid, more, template = LONGSWORD) => piece(weaponOfMaterial(template, IRON), uid, more);
const cuirass = (uid, more) => piece(armorOfMaterial(CUIRASS, IRON), uid, more);
const recordId = (number) => number.toString(16).padStart(16, '0');

/**
 * The bench's page on one of its tabs, over a pack of `items`. `opened` is what the service answers each try, in order.
 * @param {{ items?: any[], opened?: boolean[], rank?: number, spec100?: string | null, isOpen?: boolean, held?: any, refuse?: string }} setup
 */
function stand({ items = [], opened = [], rank = 80, spec100 = null, isOpen = true, held = GOODS, refuse } = {}) {
  const player = { characterId: 'c', items };
  /** @type {any[]} */
  const tries = [];
  const book = {
    regional: { socketsOpen: () => isOpen },
    refresh: async () => ({ ok: true }),
    socket: async (attempt) => {
      tries.push(attempt);
      if (refuse) return { ok: false, error: refuse };
      const { gear, nth, fails, hard, kit = null } = attempt;
      const data = { gear, nth, fails, hard, opened: opened.shift() === true, xp: kit ? 0 : 20, kept: null };
      return { ok: true, data };
    },
  };
  const sockets = createSocketBench({
    book,
    player,
    session: { transact: async (/** @type {any} */ act) => act({ id: 'r0', lease: 'l0', seq: 1 }) },
    atBench: () => true,
    checkpoint: () => {},
    changed: () => {},
    isKept: () => false,
  });
  /** @type {(boolean | 'set')[]} */
  const heard = [];
  const { calls } = hostStations({
    held,
    ranks: { jewelcrafting: rank },
    specs: { jewelcrafting: { 50: null, 100: spec100 } },
    over: {
      sockets,
      grindEar: { facet: (isGood) => heard.push(isGood) },
      benchEar: { broken: () => heard.push(false), set: () => heard.push('set') },
    },
  });
  return { player, tries, heard, calls };
}
/** The page with one of the bench's tabs open. @param {string} word */
function openTab(word) {
  const page = openPage();
  page.choice(word).onclick();
  return page;
}
const button = (page, start) => page.buttons().find((one) => one.textContent.startsWith(start));
/** Presses a button and waits for its answer to be drawn. */
async function press(page, start) {
  const one = button(page, start);
  assert.equal(one?.disabled, false, `${start} can be pressed`);
  one.onclick();
  await later(5);
}
const wells = (page) =>
  page.nodes('li').map((row) => [row.querySelector('b').textContent, row.querySelector('small').textContent]);

test('the tabs: Sockets and Socket Kits stand between the two others, and are not there where the world has no such bench', () => {
  stand({ items: [sword('u1')] });
  const page = openPage();
  const tabs = ['Make jewelry', 'Sockets', 'Socket Kits', 'Combine gems'];
  assert.deepEqual(
    tabs.map((word) => page.choice(word)?.textContent ?? null),
    tabs,
  );
  page.close();
  hostStations({ ranks: { jewelcrafting: 80 } });
  const older = openPage();
  assert.equal(older.choice('Socket Kits'), null);
  assert.ok(older.choice('Combine gems'));
  older.close();
});

test('the Sockets tab: a piece, its open and closed sockets, the chance with what failed tries added, and what a try uses up', () => {
  const tried = sword('u2', { sockets: [OPEN], socketFails: 3 }, CLAYMORE);
  stand({ items: [sword('u1'), tried, cuirass('u3', { sockets: [OPEN, OPEN] })] });
  const page = openTab('Sockets');
  assert.deepEqual(wells(page), [
    ['First socket', 'Closed. The next one to open.'],
    ['Second socket', 'Closed.'],
    ['Third socket', 'Closed.'],
  ]);
  assert.match(page.text(), /40%chance/);
  assert.match(page.text(), /raises the chance of the next one by 5%/);
  assert.match(page.text(), /metal:silver 3 \/ 3 \(30 stored\)/);
  assert.match(page.text(), /gem:chipped-jade 1 \/ 1/, 'the first kind held, until the player picks one');
  assert.match(page.text(), /A try pays 20 Jewelcrafting experience/);
  page.choice('Iron Claymore').onclick();
  assert.deepEqual(wells(page)[0], ['First socket', 'Open.']);
  assert.match(page.text(), /16%chance: 10%, and 6% for 3 failed tries/);
  assert.match(page.text(), /Second Socket Kit, made for this kind of gear: Weapon/);
  page.choice('Leather Cuirass').onclick();
  assert.match(page.text(), /Every socket of this piece is open\./);
  assert.equal(button(page, 'Try for the socket'), undefined);
  page.close();
});

test("the Sockets tab: an imprint gem fills one of its piece's sockets, so the next try is for the one after it", () => {
  freshImprints();
  stand({
    items: [Object.assign(rareWeapon('one', { template: CLAYMORE, sockets: [] }), { imprint: 'nightwhisper' })],
  });
  const page = openTab('Sockets');
  assert.deepEqual(wells(page), [
    ['First socket', 'Holds an imprint gem.'],
    ['Second socket', 'Closed. The next one to open.'],
    ['Third socket', 'Closed.'],
  ]);
  assert.match(page.text(), /Second Socket Kit, made for this kind of gear: Weapon/);
  page.close();
});

test('the Sockets tab: a pack with nothing to work on says so, and the closed switch closes both tabs', () => {
  stand({ items: [mintSocketKit({ recipe: 'socket-kit-weapon:silver', maker: 'Ann' }, recordId(1))] });
  const page = openTab('Sockets');
  assert.match(page.text(), /You carry no weapon, armor or accessory that takes a socket\./);
  page.close();
  for (const tab of ['Sockets', 'Socket Kits']) {
    stand({ items: [sword('u1')], isOpen: false });
    const shut = openTab(tab);
    assert.match(shut.text(), /Nobody can try for a socket or make a Socket Kit right now\./);
    assert.equal(button(shut, 'Try for the socket') ?? button(shut, 'Make the kit'), undefined);
    shut.close();
  }
});

test('a try by hand: the gem picked goes to the service, a failed try raises the chance, and the next one opens the socket', async () => {
  const one = sword('u1');
  const { tries, heard } = stand({
    items: [one],
    opened: [false, true],
    held: { ...GOODS, 'gem:chipped-sapphire': 1 },
  });
  const page = openTab('Sockets');
  const gem = page.buttons().find((tile) => tile.getAttribute('aria-label')?.startsWith('gem:chipped-sapphire'));
  gem.onclick();
  await press(page, 'Try for the socket');
  assert.deepEqual(tries[0], { gear: 'weapon', nth: 1, fails: 0, hard: false, gem: 'chipped-sapphire', ore: null });
  assert.equal(one.socketFails, 1);
  assert.match(page.text(), /The try failed\. The next one has a chance of 45%\. \(\+20 Jewelcrafting experience\)/);
  await press(page, 'Try for the socket');
  assert.deepEqual([one.sockets, one.socketFails, heard], [[OPEN], undefined, [false, true]]);
  assert.match(page.text(), /Your Iron Longsword has a new open socket\./);
  page.choice('Iron Longsword').onclick();
  assert.doesNotMatch(page.text(), /has a new open socket/, 'the last answer goes when a piece is picked');
  page.close();
});

test('a refused try says why, and the piece stays as it was', async () => {
  const one = sword('u1');
  const { heard } = stand({ items: [one], refuse: 'prof-materials' });
  const page = openTab('Sockets');
  await press(page, 'Try for the socket');
  const told = page.nodes('p').find((line) => line.className.includes('socket-told'));
  assert.ok(told.textContent.length > 0 && told.className.includes('bad'));
  assert.deepEqual([one.sockets, one.socketFails, heard], [undefined, undefined, []]);
  page.close();
});

test('a rank short of the socket: no try by hand, but a Socket Kit works, and it leaves the pack', async () => {
  const one = sword('u1', { sockets: [OPEN, OPEN] });
  const kit = mintSocketKit({ recipe: 'socket-kit-weapon:platinum', maker: 'Ann' }, recordId(7));
  const { player, tries } = stand({ items: [one, kit], opened: [true], rank: 69 });
  const page = openTab('Sockets');
  assert.match(page.text(), /Your own hands can try for this socket at Jewelcrafting rank 70\./);
  assert.equal(button(page, 'Try for the socket').disabled, true);
  await press(page, 'Use a Socket Kit (1)');
  assert.deepEqual(tries, [{ gear: 'weapon', nth: 3, fails: 0, hard: false, kit: recordId(7) }]);
  assert.deepEqual([one.sockets.length, player.items], [3, [one]]);
  page.close();
});

test('goods too few: no try by hand and no kit made, and a third socket asks for one of the three ores', () => {
  stand({ items: [sword('u1', { sockets: [OPEN, OPEN] })], held: { ...GOODS, 'ore:ebony': 0 } });
  const page = openTab('Sockets');
  assert.match(page.text(), /ore:adamantium 0 \/ 1/);
  assert.equal(button(page, 'Try for the socket').disabled, true);
  button(page, 'Make Socket Kits').onclick();
  assert.match(page.text(), /Third Socket Kit \(Weapon\)/, 'the tab opens at the kit the piece needs');
  assert.equal(button(page, 'Make the kit').disabled, true);
  page.close();
});

test('the Socket Kits tab: each kit with the gear it can be for, its chance, and a kit made with the gem and the ore picked', async () => {
  const { calls } = stand({ items: [] });
  const page = openTab('Socket Kits');
  assert.match(page.text(), /First Socket Kit \(Weapon\)40%chance, and 5% more for each failed try on that piece/);
  page.choice('Accessory').onclick();
  assert.match(page.text(), /First Socket Kit \(Accessory\)25%chance, and 3% more/);
  page.choice('Third Socket Kit').onclick();
  assert.match(page.text(), /Third Socket Kit \(Weapon\)2%chance, and 0\.5% more/, 'the only gear with a third socket');
  assert.deepEqual([page.choice('Accessory').disabled, page.choice('Armor or shield').disabled], [true, true]);
  assert.match(page.text(), /120 Jewelcrafting experience for each kit\./);
  await press(page, 'Make the kit');
  const [{ kind, id, asked }] = calls;
  assert.deepEqual(
    [kind, id, asked.gems, asked.ore],
    ['craft', 'socket-kit-weapon:platinum', ['gem:flawless-emerald'], 'ore:ebony'],
  );
  page.close();
});

test('kits made at one press: as many as the goods make, and never more than ten', async () => {
  const { calls } = stand({ held: { 'metal:silver': 90, 'metal:brass': 30, 'gem:chipped-ruby': 40 } });
  const page = openTab('Socket Kits');
  const count = page.nodes('input').find((input) => input.className.includes('prof-qty'));
  assert.equal(count.max, '10');
  count.value = '40';
  count.oninput();
  button(page, 'Craft x').onclick();
  await later(60);
  assert.equal(calls.length, 10);
  assert.ok(calls.every(({ id, asked }) => id === 'socket-kit-weapon:silver' && asked.gems[0] === 'gem:chipped-ruby'));
  page.close();
});

test('from a kit to a piece that takes it: the Sockets tab opens at that piece', () => {
  stand({ items: [sword('u1'), cuirass('u2')] });
  const page = openTab('Socket Kits');
  page.choice('Armor or shield').onclick();
  button(page, 'Use a kit on a piece').onclick();
  assert.equal(page.choice('Leather Cuirass').getAttribute('aria-pressed'), 'true');
  resetProfPages();
  page.close();
});

test('a Lapidary and a hard piece are told what differs for them', () => {
  const master = sword('u1', { quality: 4 });
  stand({ items: [master], spec100: 'lapidary' });
  const page = openTab('Sockets');
  assert.match(page.text(), /A Lapidary keeps the gem when a try fails\./);
  assert.match(page.text(), /20%chance/);
  assert.match(page.text(), /raises the chance of the next one by 2\.5%/);
  page.choice('Socket Kits').onclick();
  assert.match(page.text(), /A Lapidary's kit gives its gem back when the try fails\./);
  page.close();
  stand({ items: [sword('u1')], spec100: 'master-jeweller' });
  const other = openTab('Sockets');
  assert.doesNotMatch(other.text(), /Lapidary|has half the chance/);
  other.close();
});

test("a kit's card: the try it holds, and the gem a Lapidary's gives back; a plain sword's card has no such line", () => {
  const plain = mintSocketKit({ recipe: 'socket-kit-armour:gold', maker: 'Ann' }, recordId(1));
  assert.ok(craftedLines(plain).includes('Holds one try for the second socket of a piece of armor or a shield.'));
  const kept = mintSocketKit({ recipe: 'socket-kit-accessory:gold', maker: 'Ann', gemBack: 'ruby' }, recordId(2));
  assert.deepEqual(craftedLines(kept).slice(-2), [
    'Holds one try for the socket of an accessory.',
    'If the try fails, you get a Ruby back.',
  ]);
  assert.deepEqual(craftedLines(sword('u1')), []);
  assert.ok(socketKitById(kept.recipe), 'the kit is one the law knows');
});

test('a special gem set from the bench: the list has the gems the piece takes, a question comes first, and the socket shows the gem after', async () => {
  const one = sword('u1', { rarity: 'rare', sockets: [OPEN] });
  const loose = (/** @type {string} */ effect) => mintSpecialGem(gemOfEffect(effect).id, freshRecord());
  const [brand, mind, ringGem] = [loose('firebrand'), loose('mindOfFire'), loose('wayfinder')];
  const { player } = stand({ items: [one, brand, mind, ringGem] });
  const page = openTab('Sockets');
  /** The window over the page, once it takes presses. */
  const windowNow = async () => {
    await later(SETTLE_MS + 20);
    return [...document.body.querySelectorAll('.made-box')].at(-1);
  };
  button(page, 'Set a gem (2)').onclick();
  const rows = (await windowNow()).querySelectorAll('.refine-gem');
  assert.deepEqual(
    rows.map((row) => row.querySelector('.refine-name').querySelector('small').textContent),
    [brand.name, mind.name],
  );
  rows[0].onclick();
  const asked = await windowNow();
  assert.match(asked.textContent, /Set the Pyrope in Iron Longsword\?.*It is free, and it is for good/);
  const word = (/** @type {string} */ words) =>
    asked.querySelectorAll('button').find((one) => one.textContent === words);
  assert.deepEqual([one.sockets, player.items.length], [[OPEN], 4], 'nothing is set before the answer');
  word('Set it for good').onclick();
  await later(5);
  assert.deepEqual([one.sockets, player.items], [[`pyrope:${brand.provenance}`], [one, mind, ringGem]]);
  assert.match(page.text(), /Iron Longsword now has Firebrand\./);
  assert.match(wells(page)[0][1], /^Pyrope, Firebrand: /);
  assert.equal(button(page, 'Set a gem'), undefined, 'no empty socket, no press');
  page.close();
});
