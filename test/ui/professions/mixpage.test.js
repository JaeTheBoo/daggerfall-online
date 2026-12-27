// The Potion Maker online, over the real Worker (test/accountDb.mjs) and a book that reads it: the ingredients held,
// found by an effect the mixer can read; the cauldron; the potion the law makes of them, an effect the mixer cannot read
// yet as "?", its name, picture, chance, worth and XP; the apparatus of each kind chosen; the tries and the maker's name,
// which the word filter reads first; Mix through the book's door, its potions minted once and its word said. Then the
// cards (an ingredient's effect boxes by rank, a mixed bottle's lines), the mix's words, and the brew the station no
// longer makes. The law is net/mixLaw.js; the window ui/professions/potionMixer.js.
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0, sessionStorageOf } from '../../accountDb.mjs';
import { freshSave } from '../../realmSeat.mjs';
import { accountProf, accountRefusalText, SESSION_KEY } from '../../../src/net/accountClient.js';
import { createProfBook } from '../../../src/net/profBook.js';
import { utcDay } from '../../../src/net/marksLaw.js';
import { alchemyDiscoveryXp, ALCHEMY_RANK_XP } from '../../../src/net/alchemyRanks.js';
import { MIX_APPARATUS, MIX_EFFECTS, MIX_INGREDIENTS } from '../../../src/net/mixTables.js';
import {
  MIX_INGREDIENTS_MOST,
  MIX_NAME_MAX,
  mixEffectById,
  mixGoodOf,
  mixReadFloor,
  mixReadFrom,
  mixReadFromOf,
  mixRecordOfGood,
  mixRecordOk,
  mixKeysOf,
  mixNameRefusal,
  mixPotion,
  mixToolsChosen,
  mixToolsOf,
  mixValue,
  mixXp,
} from '../../../src/net/mixLaw.js';
import {
  MIX_KEYS,
  POTION_MIXER_PORT,
  PotionMixerWindow,
  effectMatches,
  ingredientMatches,
  mixErrorLine,
} from '../../../src/ui/professions/potionMixer.js';
import {
  setMixRank,
  mixRank,
  ingredientEffectsSeen,
  mixEffectLine,
  mixEffectName,
  mixPotionName,
  mixedPotionLines,
  mixRowRead,
} from '../../../src/systems/mixShown.js';
import { mixNoMortarText } from '../../../src/systems/professions/mixApparatus.js';
import { gradedPotion } from '../../../src/net/potionGrades.js';
import { mintMadeWord } from '../../../src/net/realm/madeGrant.js';
import { alchemyCard } from '../../../src/ui/alchemyCard.js';
import { ARMOUR_CSS } from '../../../src/ui/enhanced/enhancedPlusStyle.js';
import { _portNodeForTests } from '../../../src/ui/enhanced/enhancedPort.js';
import { PORT_CSS } from '../../../src/ui/enhanced/enhancedPortStyle.js';
import {
  potionsMadeOf,
  potionsMadeText,
  mixDoneText,
  mixedText,
  mixItems,
  mixedPotionOf,
} from '../../../src/systems/alchemyItems.js';
import { shownItemName } from '../../../src/systems/item/itemInfo.js';
import { maskText } from '../../../src/net/nameFilter.js';
import { MIX_EFFECT_WORDS, mixEffectWord } from '../../../src/systems/mixEffectNames.js';

const DAY = 86_400;
const NOON = utcDay(T0) * DAY + 12 * 3600;
const noWait = () => Promise.resolve();
const memStorage = () => {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) };
};
const STATION = mixToolsOf([], true);
const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
/** The service's dice steered: every four-byte draw all `b` while `fn` runs - 0 the lowest roll. */
async function steered(b, fn) {
  globalThis.crypto.getRandomValues = (arr) =>
    arr.byteLength === 4 ? (new Uint8Array(arr.buffer, arr.byteOffset, 4).fill(b), arr) : realRandom(arr);
  try {
    return await fn();
  } finally {
    globalThis.crypto.getRandomValues = realRandom;
  }
}

/** The pack's pieces of `templates`, as a record and the live pack hold them. @param {number[]} templates */
const packOf = (templates) =>
  templates.map((templateIndex) => ({ templateIndex, group: 'UselessItems2', name: `piece ${templateIndex}` }));

/** A mixer on the real Worker: its record's Intelligence, Luck and pack, its Alchemy rank, its Stores, and a book reading it. */
async function standMixer({ rank = 50, intelligence = 60, luck = 50, pack = [] } = {}) {
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac', {
    save: freshSave({ name: 'Mac', stats: { ...freshSave().stats, intelligence, luck }, items: packOf(pack) }),
  });
  raw
    .prepare(
      `INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'alchemy', ?, NULL, NULL, ?)
      ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp`,
    )
    .run(mac.id, mac.character, ALCHEMY_RANK_XP[rank], NOON);
  const give = (m, qty) =>
    raw
      .prepare(
        `INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)
        ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`,
      )
      .run(mac.id, mac.character, m, qty);
  const door = accountProf({ fetch: s.fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({
    door,
    storage: memStorage(),
    character: () => mac.character,
    now: () => NOON * 1000,
    sleep: noWait,
  });
  return { s, raw, mac, give, book, mixer: { intelligence, luck } };
}

/** The provider over the real book at a home station: Mix asks the book, its potions minted into `minted`. */
function bookProvider(book, mixer, more = {}) {
  const asked = [];
  const minted = [];
  const p = {
    book,
    name: (k) => k,
    purse: () => 1e9,
    alchemy: () => ({ kind: 'home', fee: 0 }),
    mixer: () => mixer,
    mix: async (keys, tries, name, use) => {
      asked.push([keys, tries, name, use]);
      const r = await book.mix(keys, tries, name, { use }, (data) => minted.push(...(potionsMadeOf(data) ?? [])));
      return { ok: r.ok, text: r.ok ? mixDoneText(r.data) : accountRefusalText(r.error) };
    },
    ...more,
  };
  return { p, asked, minted };
}

/** A provider over a stub book: `held` what a mix may work of each key, `rank` the Alchemy rank; every Mix asked kept. */
function stubProvider({ held = new Map(), rank = 50, specs = {}, more = {} } = {}) {
  const asked = [];
  const p = {
    book: {
      track: () => ({ rank, specs }),
      workable: (k) => held.get(k) ?? 0,
      state: { made: { effects: new Set() } },
    },
    name: (k) => k,
    purse: () => 500,
    alchemy: () => ({ kind: 'home', fee: 0 }),
    mixer: () => ({ intelligence: 60, luck: 50 }),
    apparatus: () => [],
    mix: async (...a) => (asked.push(a), { ok: true, text: 'mixed' }),
    ...more,
  };
  return { p, asked };
}

/** The Potion Maker over `p`, read as the port reads its view. */
function standMaker(p) {
  let closed = 0;
  const w = new PotionMixerWindow({ p, onClose: () => closed++ });
  const view = () => POTION_MIXER_PORT.view(w);
  const blocks = () => {
    const out = [];
    const walk = (b) => {
      out.push(b);
      if (b.type === 'cols') for (const col of b.cols) col.forEach(walk);
    };
    view().blocks.forEach(walk);
    return out;
  };
  const tiles = (key) => blocks().find((b) => b.type === 'tiles' && b.key === key) ?? null;
  const labels = (key) => tiles(key)?.items.map((x) => x.label) ?? null;
  const tile = (key, label) => {
    const x = tiles(key)?.items.find((it) => it.label === label);
    assert.ok(x, `the ${key} tile ${label}`);
    return x;
  };
  const input = (key) => blocks().find((b) => b.type === 'input' && b.key === key);
  const texts = () => blocks().filter((b) => b.type === 'text');
  return {
    w,
    view,
    tiles,
    labels,
    tile,
    input,
    effects: () => texts()[0].rows.map((r) => [r.text, r.cls]),
    effectsBox: () => texts()[0].cls ?? null,
    order: () => blocks().map((b) => (b.type === 'text' && b.rows[0]?.cls === 'word' ? 'word' : b.type)),
    notes: () => texts()[1].rows.map((r) => r.text),
    word: () => texts()[2]?.rows[0] ?? null,
    picture: () => blocks().find((b) => b.type === 'picture'),
    spinner: () => blocks().find((b) => b.type === 'spinner'),
    mixButton: () => blocks().find((b) => b.type === 'actions').items[0],
    closed: () => closed,
  };
}

/** Two keyed ingredients and their one shared effect, where `pick` holds. */
function pairWhere(pick) {
  const keyed = MIX_INGREDIENTS.filter((i) => mixKeysOf(i.template).length > 0);
  for (const a of keyed)
    for (const b of keyed)
      if (a.template < b.template) {
        const shared = a.effects.filter((e) => b.effects.includes(e));
        if (pick(a, b, shared)) return [a, b];
      }
  throw new Error('no such pair');
}

/** The effects two or more of `templates` show at `rank`: what the mixer can read of their potion. */
function seenTwice(templates, rank) {
  const seen = new Map();
  for (const template of templates)
    for (const id of ingredientEffectsSeen(template, rank) ?? []) if (id) seen.set(id, (seen.get(id) ?? 0) + 1);
  return new Set([...seen].filter(([, n]) => n >= 2).map(([id]) => id));
}

test("THE POTION MAKER, end to end: the held ingredients, each with its card; Red Berries and Root Bulb in the cauldron make the law's Restore Health, named, pictured, its chance, worth and XP with the discovery; one try until more are set, never past what the Stores allow; a name the filter blocks stops Mix; Mix asks the book once, three bottles minted under the maker's name, its word just above Mix; the cauldron stays (mutants: the effect line; the notes; the tries; the tries starting at the most; the filter; the name unsent; the word under Mix)", async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { book, give, mixer } = await standMixer();
    give('p1:16', 5);
    give('p1:13', 5);
    await book.refresh();
    const { p, asked, minted } = bookProvider(book, mixer);
    const m = standMaker(p);
    const v = m.view();
    assert.deepEqual([v.title, v.sub, v.foot.map((f) => f.label)], ['Potion Maker', 'Your alchemy station.', ['Exit']]);
    assert.deepEqual(
      m.tiles('ingr').items.map((x) => [x.label, x.badge, typeof x.hover, x.on]),
      [
        ['p1:13', 5, 'function', false],
        ['p1:16', 5, 'function', false],
      ],
      'the held ones alone, each its count and its card',
    );
    assert.equal(m.w.itemOf('p1:16').templateIndex, 16, "the card is Red Berries', DFU's own ingredient");
    assert.deepEqual(m.effects(), [['Put two to four ingredients in the cauldron.', 'note']]);
    assert.equal(m.mixButton().disabled, true);
    m.tile('ingr', 'p1:16').act();
    m.tile('ingr', 'p1:13').act();
    assert.deepEqual(m.labels('pot'), ['p1:16', 'p1:13']);
    assert.deepEqual(
      m.tiles('ingr').items.map((x) => x.on),
      [true, true],
    );
    const law = mixPotion({ templates: [16, 13], tools: STATION, rank: 50, ...mixer });
    assert.deepEqual(law.record, { e: [['restoreHealth', 41, 0]] });
    assert.deepEqual(m.effects(), [['Restore Health 41', 'good']]);
    assert.deepEqual(
      [m.input('mix-name').placeholder, m.input('mix-name').max],
      ['Potion of Restore Health', MIX_NAME_MAX],
    );
    assert.equal(m.picture().cls, 'mix-potion');
    const each = mixXp({ effects: 1, templates: [16, 13], rank: 50 });
    const worth = mixValue(law.factor, STATION.mortar, 8, false);
    assert.deepEqual(m.notes(), [
      `Each try comes out at ${Math.floor(law.successPct)}%. Each potion is worth ${worth} gold.`,
      `${each} Alchemy experience a potion that comes out, and ${alchemyDiscoveryXp(50)} for its new effects.`,
    ]);
    assert.equal(m.spinner().value, 1, 'one try until more are set');
    m.spinner().set(99);
    assert.equal(m.spinner().value, 5, 'never more than the Stores allow');
    const caught = mixNameRefusal('Tonic for an ass');
    assert.ok(caught);
    m.input('mix-name').act('Tonic for an ass');
    assert.ok(m.notes().includes(`The name filter blocks "${caught}".`));
    assert.equal(m.mixButton().disabled, true, 'no Mix under a blocked name');
    m.input('mix-name').act('Second Wind');
    m.spinner().set(3);
    assert.equal(m.mixButton().disabled, false);
    await steered(0, () => m.w.mix());
    assert.deepEqual(asked, [[['p1:16', 'p1:13'], 3, 'Second Wind', []]], 'no apparatus of its own to choose');
    const record = { ...law.record, n: 'Second Wind' };
    assert.equal(minted.length, 3, 'three bottles, minted once');
    assert.deepEqual(minted[0].mix, record);
    assert.equal(shownItemName(minted[0]), 'Second Wind', "its maker's name");
    assert.deepEqual(m.word(), {
      text: `You mixed 3 potions: Second Wind. +${3 * each + alchemyDiscoveryXp(50)} Alchemy experience. You found a new effect.`,
      cls: 'word',
    });
    const order = m.order();
    assert.equal(order.indexOf('word'), order.indexOf('actions') - 1, 'the word just above the Mix button');
    assert.deepEqual([...book.state.made.effects], ['restoreHealth'], 'the book notes the effect found');
    assert.deepEqual(m.labels('pot'), ['p1:16', 'p1:13'], 'the cauldron stays for the next');
    assert.equal(m.notes()[1], `${each} Alchemy experience a potion that comes out.`, 'no discovery the second time');
    assert.equal(m.spinner().value, 2, 'the two the Stores still hold');
    m.w.input('Escape');
    assert.deepEqual([m.w.done, m.closed()], [true, 1], 'Escape closes it');
  } finally {
    Date.now = realNow;
  }
});

test('THE CAULDRON: each effect in a box, one the mixer cannot read yet a "?" under those it can, and the potion an Unknown Potion, read rank by rank; one ingredient twice, or two sharing nothing, are said and never sent; four at most; Take out; a spent one stops Mix; the fee the purse cannot meet; Enter mixes (mutants: the "?" read; the same-ingredient check; the four; the short purse)', async () => {
  const held = new Map([
    ['p1:8', 1],
    ['p1:13', 5],
    ['p1:16', 5],
    ['gem:ruby', 2],
    ['gem:sapphire', 2],
    ['gem:diamond', 2],
  ]);
  // Twigs and Root Bulb share Burden and Drain Agility, the third and fourth effects of each
  const [twigs, bulb] = pairWhere((a, b) => a.template === 8 && b.template === 13);
  assert.deepEqual(
    twigs.effects.filter((e) => bulb.effects.includes(e)),
    ['burden', 'drainAgility'],
  );
  for (const [rank, read] of [
    [50, []],
    [75, ['burden']],
    [90, ['burden', 'drainAgility']],
  ]) {
    const { p } = stubProvider({ held, rank });
    const m = standMaker(p);
    m.w.add('p1:8');
    m.w.add('p1:13');
    const { potion } = /** @type {any} */ (m.w.preview());
    const shown = potion.record.e.map((row) => mixRowRead(row, rank));
    assert.deepEqual(
      potion.record.e
        .filter((row, i) => shown[i])
        .map(([id]) => id)
        .sort(),
      read,
      `rank ${rank}`,
    );
    const rows = potion.record.e.map((row, i) =>
      shown[i] ? [mixEffectLine(row), mixEffectById(row[0])?.harmful ? 'harm' : 'good'] : ['?', 'hid'],
    );
    assert.deepEqual(
      m.effects(),
      [...rows.filter(([, cls]) => cls !== 'hid'), ...rows.filter(([, cls]) => cls === 'hid')],
      `rank ${rank}: the effects read, then a "?" for each one unread, never named`,
    );
    assert.equal(m.effectsBox(), 'boxes', 'each in its box');
    assert.equal(
      m.input('mix-name').placeholder,
      shown.every(Boolean) ? `Potion of ${mixEffectName(potion.record.e[0][0])}` : 'Unknown Potion',
    );
  }
  const { p, asked } = stubProvider({ held, rank: 50 });
  const m = standMaker(p);
  m.w.add('p1:16');
  m.w.add('p1:16');
  assert.deepEqual(m.w.slots, ['p1:16'], 'one ingredient once');
  assert.equal(m.word()?.text, mixErrorLine('same'));
  assert.equal(mixErrorLine('same'), 'Each ingredient can go in only once.');
  m.tile('pot', 'p1:16').act();
  assert.deepEqual(m.w.slots, [], 'Take out');
  m.tile('ingr', 'gem:ruby').act();
  m.tile('ingr', 'gem:sapphire').act();
  assert.deepEqual(m.effects(), [['These ingredients share no effect. Nothing is spent.', 'harm']]);
  assert.equal(m.effectsBox(), null, 'a word, not a box');
  assert.deepEqual([m.mixButton().disabled, m.spinner().disabled], [true, true]);
  await m.w.mix();
  assert.equal(asked.length, 0, 'nothing sent');
  for (const key of ['p1:13', 'p1:16', 'gem:diamond']) m.tile('ingr', key).act();
  assert.equal(m.w.slots.length, MIX_INGREDIENTS_MOST, 'four at most');
  assert.deepEqual(
    m
      .tiles('ingr')
      .items.filter((x) => x.disabled)
      .map((x) => x.label),
    ['gem:diamond', 'p1:8'].filter((k) => !m.w.slots.includes(k)),
    'the rest wait while the cauldron is full',
  );
  assert.deepEqual(m.view().blocks[0].items[1], ['In the cauldron', '4 / 4']);
  // a spent one: the cauldron keeps it, and Mix waits
  const rich = stubProvider({ held, rank: 90 });
  const spent = standMaker(rich.p);
  spent.w.add('p1:8');
  spent.w.add('p1:13');
  spent.w.input('Enter');
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(rich.asked, [[['p1:8', 'p1:13'], 1, null, []]], 'Enter mixes');
  held.set('p1:8', 0);
  assert.ok(spent.notes().includes('You need one of each ingredient for each potion.'));
  assert.equal(spent.tile('pot', 'p1:8').badge, 0);
  assert.equal(spent.mixButton().disabled, true);
  // an alchemist's fee the purse cannot meet
  held.set('p1:8', 1);
  const shop = stubProvider({ held, rank: 90, more: { alchemy: () => ({ kind: 'shop', fee: 25 }), purse: () => 10 } });
  const paid = standMaker(shop.p);
  paid.w.add('p1:8');
  paid.w.add('p1:13');
  assert.equal(paid.view().sub, "The alchemist's station - 25 gold a mix.");
  assert.deepEqual(paid.view().blocks[0].items[0], ['Gold', '10']);
  assert.ok(paid.notes().includes('The alchemist asks 25 gold a mix; you carry 10.'));
  assert.equal(paid.mixButton().disabled, true);
});

test('THE SEARCH: each word typed begins a word of an effect\'s name, in order and in any case - "For" finds every Fortify effect, "Fortify At" Fortify Attack; an ingredient answers only by the effects its mixer can read, so one whose match is still "?" is not listed (mutants: the order; the word start; an unread effect matched; the search unread)', () => {
  assert.equal(effectMatches('For', 'Fortify Attack'), true);
  assert.equal(effectMatches('Fortify At', 'Fortify Attack'), true);
  assert.equal(effectMatches('Fortify At', 'Fortify Strength'), false);
  assert.equal(effectMatches('fortify at', 'Fortify Attack'), true, 'any case');
  assert.equal(effectMatches('At', 'Fortify Attack'), true, 'a later word');
  assert.equal(effectMatches('ort', 'Fortify Attack'), false, 'the start of a word only');
  assert.equal(effectMatches('Attack Fortify', 'Fortify Attack'), false, 'in order');
  assert.equal(effectMatches('  ', 'Cure Poison'), true, 'an empty search answers all');
  assert.equal(effectMatches('C.re', 'Cure Poison'), false, 'a dot is a dot');
  assert.equal(effectMatches('(', 'Cure Poison'), false, 'what a search cannot parse answers none');
  // Red Berries: Restore Health, Resist Shock, Chameleon, Drain Magicka - one more read at 50, 75 and 90
  assert.equal(ingredientMatches(16, 'Drain Ma', 75), false, 'its fourth effect is "?" at 75');
  assert.equal(ingredientMatches(16, 'Drain Ma', 90), true);
  assert.equal(ingredientMatches(16, '', 0), true);
  const all = new Map(MIX_KEYS.map((x) => [x.key, 1]));
  const found = (rank, query) => {
    const m = standMaker(stubProvider({ held: all, rank }).p);
    m.input('mix-search').act(query);
    return m.tiles('ingr');
  };
  for (const rank of [0, 50, 90]) {
    const fortify = found(rank, 'For').items.map((x) => x.label);
    const attack = found(rank, 'Fortify At').items.map((x) => x.label);
    const reads = (key, id) => ingredientEffectsSeen(MIX_KEYS.find((x) => x.key === key).template, rank).includes(id);
    assert.ok(attack.length > 0 && attack.every((key) => reads(key, 'fortifyAttack')), `rank ${rank}`);
    assert.ok(attack.every((key) => fortify.includes(key)));
    assert.ok(
      fortify.every((key) =>
        ingredientEffectsSeen(MIX_KEYS.find((x) => x.key === key).template, rank).some((id) =>
          mixEffectName(id ?? '').startsWith('Fortify'),
        ),
      ),
    );
    const hidden = MIX_KEYS.filter(
      (x) =>
        !ingredientEffectsSeen(x.template, rank).includes('fortifyAttack') &&
        MIX_INGREDIENTS.find((i) => i.template === x.template).effects.includes('fortifyAttack'),
    );
    assert.ok(
      hidden.every((x) => !attack.includes(x.key)),
      `rank ${rank}: an unread Fortify Attack is not listed`,
    );
  }
  assert.ok(found(0, 'For').items.length < found(90, 'For').items.length, 'more read as the rank grows');
  const none = found(50, 'Drain Ma');
  assert.ok(!none.items.some((x) => x.label === 'p1:16'));
  assert.equal(found(50, 'zzz').empty, 'No ingredient you hold shows that effect yet.');
  assert.equal(
    standMaker(stubProvider().p).tiles('ingr').empty,
    'You hold no ingredient that matches. Gather herbs, hunt, or buy at the counter.',
  );
});

test("THE APPARATUS: four boxes, the best of each kind the pack holds by default; a box's choices are each grade held, a station's lent Mortar and Pestle, and None for the others; the choice makes the preview and rides the ask; away from a station no lend, and no Mortar mixes nothing (mutants: the default; the lend; None; the choice unsent)", () => {
  const held = new Map([
    ['p1:16', 5],
    ['p1:13', 5],
  ]);
  const { p, asked } = stubProvider({ held, more: { apparatus: () => [701, 702, 706] } });
  const m = standMaker(p);
  const boxes = () => m.tiles('tools').items.map((x) => [x.label, x.sub, typeof x.hover]);
  assert.deepEqual(boxes(), [
    ['Mortar and Pestle', 'Master', 'function'],
    ['Alembic', 'Master', 'function'],
    ['Retort', 'None', 'object'],
    ['Calcinator', 'None', 'object'],
  ]);
  assert.equal(m.tiles('tools').cls, 'apparatus');
  assert.deepEqual(m.w.use(), [702, 706]);
  m.tile('tools', 'Mortar and Pestle').act();
  assert.deepEqual(
    m.tiles('choices').items.map((x) => [x.label, x.on]),
    [
      ['Master Mortar and Pestle', true],
      ['Journeyman Mortar and Pestle', false],
      ["the station's Apprentice Mortar and Pestle", false],
    ],
  );
  m.tile('choices', 'Journeyman Mortar and Pestle').act();
  assert.equal(m.tiles('choices'), null, 'chosen, the choices shut');
  assert.deepEqual([m.w.use(), boxes()[0][1]], [[701, 706], 'Journeyman']);
  m.w.add('p1:16');
  m.w.add('p1:13');
  const shown = () => m.effects()[0][0];
  const lawOf = (use) =>
    mixPotion({
      templates: [16, 13],
      tools: mixToolsChosen([701, 702, 706], use, true),
      rank: 50,
      intelligence: 60,
      luck: 50,
    });
  assert.equal(shown(), mixEffectLine(lawOf([701, 706]).record.e[0]));
  m.tile('tools', 'Alembic').act();
  assert.deepEqual(
    m.tiles('choices').items.map((x) => x.label),
    ['Master Alembic', 'None'],
  );
  m.tile('choices', 'None').act();
  assert.deepEqual(m.w.use(), [701]);
  assert.equal(shown(), mixEffectLine(lawOf([701]).record.e[0]));
  assert.notEqual(lawOf([701]).record.e[0][1], lawOf([702]).record.e[0][1], 'the Mortar chosen changes the potion');
  m.tile('tools', 'Mortar and Pestle').act();
  m.tile('choices', "the station's Apprentice Mortar and Pestle").act();
  assert.deepEqual([m.w.use(), boxes()[0]], [[], ['Mortar and Pestle', 'Apprentice', 'object']]);
  m.tile('tools', 'Mortar and Pestle').act();
  m.tile('tools', 'Mortar and Pestle').act();
  assert.equal(m.tiles('choices'), null, 'a second press shuts the choices');
  m.w.chosen.mortar = 701;
  void m.w.mix();
  assert.deepEqual(asked.at(-1)[3], [701], 'the choice rides the ask');
  // the one chosen sold since: the best held stands for it
  p.apparatus = () => [702];
  assert.deepEqual(m.w.use(), [702]);

  const away = standMaker(stubProvider({ held, more: { alchemy: () => null, apparatus: () => [701] } }).p);
  assert.equal(away.view().sub, 'Your own Mortar and Pestle. No fee.');
  away.tile('tools', 'Mortar and Pestle').act();
  assert.deepEqual(
    away.tiles('choices').items.map((x) => x.label),
    ['Journeyman Mortar and Pestle'],
    'no lend away from a station',
  );
  const bare = standMaker(stubProvider({ held, more: { alchemy: () => null, apparatus: () => [704, 708] } }).p);
  assert.equal(bare.view().sub, mixNoMortarText());
  bare.w.add('p1:16');
  bare.w.add('p1:13');
  assert.deepEqual(bare.effects(), [[mixNoMortarText(), 'harm']], 'an Alembic and a Retort mix nothing alone');
  assert.equal(bare.mixButton().disabled, true);
});

test("THE SERVICE'S APPARATUS: at a station the record's Journeyman Mortar and Pestle and Master Alembic make the potion the Potion Maker showed; a choice of the record's mixes with it; one the record lacks, two of a kind or no list is refused and nothing is spent (mutants: `use` unread; the held check; the refusal's words)", async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { s, raw, mac, book, give, mixer } = await standMixer({ pack: [701, 706] });
    give('p1:16', 5);
    give('p1:13', 5);
    await book.refresh();
    const { p, minted } = bookProvider(book, mixer, { apparatus: () => [701, 706] });
    const m = standMaker(p);
    m.w.add('p1:16');
    m.w.add('p1:13');
    const law = mixPotion({ templates: [16, 13], tools: mixToolsOf([701, 706], true), rank: 50, ...mixer });
    assert.notDeepEqual(law.record, mixPotion({ templates: [16, 13], tools: STATION, rank: 50, ...mixer }).record);
    assert.deepEqual(m.effects(), [[mixEffectLine(law.record.e[0]), 'good']]);
    m.spinner().set(1);
    await steered(0, () => m.w.mix());
    assert.deepEqual(minted[0].mix, law.record, "the service mixed with the record's pack, as the window showed");
    m.w.choose('alembic', 0);
    await steered(0, () => m.w.mix());
    const own = mixPotion({ templates: [16, 13], tools: mixToolsChosen([701, 706], [701], true), rank: 50, ...mixer });
    assert.deepEqual(minted.at(-1).mix, own.record, 'the Alembic set aside');
    const stock = () =>
      Number(raw.prepare('SELECT qty FROM prof_stores WHERE player = ? AND material = ?').get(mac.id, 'p1:16').qty);
    const before = stock();
    for (const use of [[702], [701, 701], [700, 701, 704, 708, 712]]) {
      const r = await book.mix(['p1:16', 'p1:13'], 1, null, { use }, () => {});
      assert.deepEqual([r.ok, r.error], [false, 'mix-tools'], JSON.stringify(use));
    }
    const odd = await s.call(
      '/v1/prof/mix',
      { character: mac.character, keys: ['p1:16', 'p1:13'], tries: 1, rid: 'odd-use-1', use: '701' },
      mac.secret,
    );
    assert.equal(odd.body.error, 'bad-mix');
    assert.equal(stock(), before, 'nothing spent');
    assert.equal(accountRefusalText('mix-tools'), 'Your pack no longer holds the apparatus you chose. Choose again.');
  } finally {
    Date.now = realNow;
  }
});

test("THE PORT'S BOX AND CARDS: a typed box's every change goes to its act, its placeholder, length and value set; a tile with a card takes no browser tip, one without keeps it; a text row keeps its colour and a block its class; the Potion Maker's rows are coloured and its boxes bordered; its bottle drawn at its own size with no frame, and no frame while the cauldron is empty (mutants: the act unwired; the tip kept over the card; the class dropped; the block's class dropped; the boxes unbordered; the bottle squashed; the bottle framed; the empty frame kept)", () => {
  const typed = [];
  const box = _portNodeForTests({
    type: 'input',
    key: 'mix-name',
    value: 'Brew',
    placeholder: 'Potion of X',
    max: 31,
    act: (v) => typed.push(v),
  });
  const field = box.node.querySelector('input');
  assert.deepEqual(
    [field.className, field.placeholder, field.maxLength, field.value, field.dataset.focus, field.dataset.i],
    ['port-input', 'Potion of X', 31, 'Brew', 'mix-name', '0'],
  );
  box.acts[Number(field.dataset.i)]('Second Wind');
  assert.deepEqual(typed, ['Second Wind']);
  const shown = [];
  const tiles = _portNodeForTests({
    type: 'tiles',
    cls: 'apparatus',
    items: [
      { label: 'Red Berries', hover: (n) => shown.push(n), act: () => {} },
      { label: 'Retort', sub: 'None', act: () => {} },
    ],
  });
  assert.match(tiles.node.className, /port-tiles-wrap apparatus/);
  const [carded, plain] = tiles.node.querySelectorAll('.port-tile');
  assert.deepEqual([carded.dataset.h, carded.title ?? ''], ['0', '']);
  tiles.hovers[0](carded);
  assert.deepEqual(shown, [carded]);
  assert.equal(plain.title, 'Retort - None');
  const rows = _portNodeForTests({ type: 'text', cls: 'boxes', rows: [{ text: '?', cls: 'hid' }, 'plain'] });
  assert.equal(rows.node.className, 'port-text boxes');
  assert.equal(_portNodeForTests({ type: 'text', rows: ['plain'] }).node.className, 'port-text');
  assert.match(PORT_CSS, /\.port-text\.boxes \{[^}]*flex-direction: column;/);
  assert.match(PORT_CSS, /\.port-text\.boxes p \{[^}]*border: 1px solid/);
  const bottle = _portNodeForTests({ type: 'picture', src: 'data:,', alt: '', cls: 'mix-potion' });
  assert.equal(bottle.node.className, 'port-picture mix-potion');
  assert.match(PORT_CSS, /\.port-host \.port-picture\.mix-potion img \{ width: auto; height: auto; border: 0; box-shadow: none; \}/);
  assert.match(PORT_CSS, /\.port-host \.port-picture\.mix-potion \.port-pictureword \{[^}]*border: 0; box-shadow: none;/);
  assert.deepEqual(
    rows.node.querySelectorAll('p').map((n) => [n.className ?? '', n.textContent]),
    [
      ['hid', '?'],
      ['', 'plain'],
    ],
  );
  for (const cls of ['good', 'harm', 'hid', 'note', 'word'])
    assert.match(PORT_CSS, new RegExp(`\\.port-text p\\.${cls}`));
  assert.doesNotThrow(() => POTION_MIXER_PORT.hoverOut());
});

test("THE CARDS: an ingredient's four effect boxes one under another, one shown at Alchemy 0, two at 50, three at 75, four at 90, the rest \"?\", a helpful one green and a harmful one red; none offline or on another item; a mixed bottle's effects in the same boxes, a harmful one marked, \"Named by its maker\" under a named one; a caught name starred; the line's four forms (mutants: the rank's thresholds; the harmful mark; the boxes' colours; the boxes side by side; the named line; the name unmasked)", () => {
  try {
    setMixRank(null);
    assert.equal(mixRank(), null);
    assert.equal(alchemyCard({ templateIndex: 16 }), null, 'offline: no boxes');
    const names = ['Restore Health', 'Resist Shock', 'Chameleon', 'Drain Magicka'];
    const kinds = ['good', 'good', 'good', 'harm'];
    assert.deepEqual(
      ingredientEffectsSeen(16, 100).map((id) => (mixEffectById(id)?.harmful ? 'harm' : 'good')),
      kinds,
      'the law: Drain Magicka alone harms',
    );
    for (const [rank, shown] of [
      [0, 1],
      [49, 1],
      [50, 2],
      [74, 2],
      [75, 3],
      [89, 3],
      [90, 4],
      [100, 4],
    ]) {
      setMixRank(() => rank);
      const card = alchemyCard({ templateIndex: 16 });
      assert.deepEqual(
        [...card.querySelectorAll('.alch-box')].map((b) => b.textContent),
        names.map((w, i) => (i < shown ? w : '?')),
        `rank ${rank}`,
      );
      assert.equal(card.querySelectorAll('.hid').length, 4 - shown);
      assert.deepEqual(
        [...card.querySelectorAll('.alch-box')].map((b) => b.className),
        kinds.map((kind, i) => (i < shown ? `alch-box ${kind}` : 'alch-box hid')),
        `rank ${rank}: a helpful effect green, a harmful one red, a hidden one plain`,
      );
    }
    // one under another, in the kit's green and red
    assert.match(ARMOUR_CSS, /\.card \.alch-boxes \{[^}]*flex-direction: column;/);
    assert.match(ARMOUR_CSS, /\.card \.alch \.good \{ color: #74d9a0; \}/);
    assert.match(ARMOUR_CSS, /\.card \.alch \.harm \{ color: #d98074; \}/);
    const other = Array.from({ length: 300 }, (_, i) => i).find((i) => !MIX_INGREDIENTS.some((x) => x.template === i));
    assert.equal(alchemyCard({ templateIndex: other }), null, 'no ingredient, no boxes');
    // a bottle with a helpful and a harmful effect
    const harmful = (id) => mixEffectById(id)?.harmful === true;
    const [a, b] = pairWhere((x, y, shared) => shared.some(harmful) && shared.some((id) => !harmful(id)));
    const potion = mixPotion({
      templates: [a.template, b.template],
      tools: STATION,
      rank: 100,
      intelligence: 100,
      luck: 100,
    });
    assert.ok(potion.record.e.length >= 2);
    const card = alchemyCard({ mix: potion.record });
    assert.equal(card.className, 'alch alch-boxes', "one under another, as an ingredient's");
    const lines = [...card.querySelectorAll('.alch-box')];
    assert.deepEqual(
      lines.map((p) => p.textContent),
      potion.record.e.map((row) => mixEffectLine(row)),
    );
    assert.deepEqual(
      lines.map((p) => p.className.includes('harm')),
      potion.record.e.map(([id]) => harmful(id)),
    );
    assert.equal(card.querySelector('.alch-named'), null);
    assert.equal(mixPotionName(potion.record), `Potion of ${mixEffectName(potion.record.e[0][0])}`);
    const named = { ...potion.record, n: 'Second Wind' };
    assert.equal(alchemyCard({ mix: named }).querySelector('.alch-named').textContent, 'Named by its maker');
    assert.deepEqual(mixedPotionLines({ mix: named }).named, true);
    // a maker's name the word filter catches is starred wherever the bottle is named
    assert.notEqual(maskText('Tonic for an ass'), 'Tonic for an ass');
    assert.equal(mixPotionName({ ...potion.record, n: 'Tonic for an ass' }), maskText('Tonic for an ass'));
    assert.equal(mixedPotionLines({ templateIndex: 16 }), null);
    assert.equal(mixEffectLine(['restoreHealth', 41, 0]), 'Restore Health 41');
    assert.equal(mixEffectLine(['fortifyStrength', 12, 12]), 'Fortify Strength 12 for 60 seconds');
    assert.equal(mixEffectLine(['levitate', 0, 12]), 'Levitate for 60 seconds');
    assert.equal(mixEffectLine(['curePoison', 0, 0]), 'Cure Poison');
  } finally {
    setMixRank(null);
  }
});

test("THE BOOK'S MIX: `away` rides the ask, so a record with no Mortar and Pestle is refused away from a station and lent one at it; `land` lands a checkpoint first, and only when asked (mutants: the away flag unsent; land unread; land always)", async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { s, mac, give } = await standMixer();
    give('p1:16', 5);
    give('p1:13', 5);
    let flushed = 0;
    const carry = {
      held: () => 0,
      heldAll: () => 0,
      room: () => 0,
      mint: () => ({ bag: 0, pack: 0, left: 0 }),
      take: () => ({ taken: 0, back() {} }),
      flush: () => (flushed++, true),
    };
    const book = createProfBook({
      door: accountProf({ fetch: s.fetch, storage: sessionStorageOf(SESSION_KEY, mac) }),
      storage: memStorage(),
      character: () => mac.character,
      now: () => NOON * 1000,
      sleep: noWait,
      carry,
    });
    await book.refresh();
    const away = await book.mix(['p1:16', 'p1:13'], 1, null, { away: true, land: () => true }, () => {});
    assert.deepEqual([away.ok, away.error, flushed], [false, 'mix-mortar', 1], 'saved first, then refused away');
    const at = await steered(0, () => book.mix(['p1:16', 'p1:13'], 1, null, { land: () => false }, () => {}));
    assert.equal(at.ok, true, JSON.stringify(at));
    assert.equal(flushed, 1, 'no checkpoint where the record holds the pack');
  } finally {
    Date.now = realNow;
  }
});

test("A MIX'S WORDS: the potions an answer makes - a brew's, a mix's, none for another; what the mix says of none made, a failed try, a Brewer's seconds and Frugal's kept ingredients; the XP, a discovery and the fee; with no rank, an Unknown Potion (mutants: the brew read as a mix; each clause)", (t) => {
  setMixRank(() => 0);
  t.after(() => setMixRank(null));
  const record = { e: [['restoreHealth', 41, 0]] };
  const mixed = {
    record,
    tries: 3,
    made: 3,
    failed: 0,
    keys: ['p1:16', 'p1:13'],
    spent: [3, 3],
    worth: 9,
    xp: 70,
    found: 1,
  };
  assert.equal(potionsMadeOf(mixed).length, 3);
  assert.deepEqual(potionsMadeOf(mixed)[0].mix, record);
  assert.equal(potionsMadeOf({ potion: 'healing', count: 1 }).length, 1, 'a brew answered again still mints');
  assert.equal(potionsMadeOf({ ok: true, recipe: 'dagger:iron' }), null);
  assert.deepEqual(mixItems({ record: { e: [] }, made: 2, worth: 1 }), [], 'never a bottle of no effect');
  assert.equal(potionsMadeText(mixed), 'You mixed 3 potions: Potion of Restore Health.');
  assert.equal(mixedText({ ...mixed, made: 0, failed: 3 }), 'No potion came out of the mix.');
  assert.equal(
    mixedText({ ...mixed, tries: 4, made: 4, failed: 1, spent: [3, 4] }),
    'You mixed 4 potions: Potion of Restore Health. One try did not come out. One potion came out twice. Frugal kept an ingredient.',
  );
  assert.equal(
    mixDoneText(mixed, 5),
    'You mixed 3 potions: Potion of Restore Health. +70 Alchemy experience. You found a new effect. You paid the alchemist 5 gold.',
  );
  assert.equal(
    mixDoneText({ ...mixed, found: 0 }),
    'You mixed 3 potions: Potion of Restore Health. +70 Alchemy experience.',
  );
  setMixRank(null);
  assert.equal(potionsMadeText(mixed), 'You mixed 3 potions: Unknown Potion.');
});

test('THE BREW, RETIRED: a new brew is refused and nothing moves; one the service decided before is answered from its row, so its potions still mint; the refusal says where potions are made now (mutants: the brew decided anew; the row unread)', async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { s, raw, mac, give } = await standMixer();
    give('p1:16', 5);
    const brew = (rid) =>
      s.call(
        '/v1/prof/brew',
        { character: mac.character, recipe: 'healing', keys: ['p1:16', 'p1:13'], rid },
        mac.secret,
      );
    const r = await brew('brew-new');
    assert.equal(r.body.error, 'prof-brew-retired', JSON.stringify(r.body));
    assert.equal(
      Number(raw.prepare('SELECT qty FROM prof_stores WHERE player = ? AND material = ?').get(mac.id, 'p1:16').qty),
      5,
    );
    raw
      .prepare(
        `INSERT INTO prof_brews (player, rid, char_id, potion, keys, count, potent, unbruised, steps, xp, first, at, n, witnessed)
        VALUES (?, 'brew-old', ?, 'healing', '["p1:16"]', 2, 0, 0, 0, 30, 0, ?, 'n-old', 1)`,
      )
      .run(mac.id, mac.character, NOON);
    const again = await brew('brew-old');
    assert.deepEqual(
      [again.body.ok, again.body.repeat, again.body.potion, again.body.count],
      [true, true, 'healing', 2],
    );
    assert.equal(potionsMadeOf(again.body).length, 2);
    assert.equal(
      accountRefusalText('prof-brew-retired'),
      'The station no longer brews the 20 classic recipes. Mix your potions in the Potion Maker.',
    );
  } finally {
    Date.now = realNow;
  }
});

test("THE EFFECTS' NAMES: every effect of the table has its own line in the text tables, in the table's order, its English the table's name; an effect with no line says the English it is given (mutants: a line's English; its key; the table's own lines)", () => {
  assert.deepEqual(
    MIX_EFFECT_WORDS,
    MIX_EFFECTS.map((e) => e.id),
  );
  assert.deepEqual(
    MIX_EFFECTS.map((e) => mixEffectWord(e.id, '')),
    MIX_EFFECTS.map((e) => e.name),
  );
  assert.deepEqual([mixEffectWord('telekinesis', 'Telekinesis'), mixEffectWord('toString', 'x')], ['Telekinesis', 'x']);
  assert.equal(mixEffectName('fortifyStrength'), 'Fortify Strength');
});

test("UNKNOWN POTIONS: a potion's effect reads from the rank where two of its own ingredients show it, and a seller's or a caster's from the lowest where any two do; the Potion Maker's \"?\" is the bottle's at every rank; an unread effect is \"?\" on the card, never marked harmful, and the potion an Unknown Potion in the pack too, unless its maker named it; no rank reads nothing (mutants: the ranks dropped; a rank at the floor; the lowest one, not the second; the check blind to the floor or the ranks; the made word dropping them or reading past them; the name, the lines and the card blind to the rank; a hidden harm marked; no rank reading all; the unread line undimmed; the unread not last)", (t) => {
  t.after(() => setMixRank(null));
  assert.equal(mixReadFloor('restoreHealth'), 0, 'Restore Health reads from the start');
  assert.equal(mixReadFloor('fortifyWillpower'), 50);
  assert.equal(mixReadFloor('weaknessToPoison'), 90);
  assert.equal(mixReadFromOf([8, 13], 'burden'), 75, 'the second of two places, as the Potion Maker needs two');

  // every pair the Stores can mix, at every rank: the window's "?" is exactly the bottle's
  const keyed = MIX_INGREDIENTS.filter((i) => mixKeysOf(i.template).length > 0);
  let own = 0;
  let mixes = 0;
  for (const a of keyed)
    for (const b of keyed) {
      if (a.template >= b.template) continue;
      const templates = [a.template, b.template];
      const potion = mixPotion({ templates, tools: STATION, rank: 100, intelligence: 100, luck: 100 });
      if ('error' in potion) continue;
      mixes++;
      assert.ok(mixRecordOk(potion.record), `${templates}`);
      for (const row of potion.record.e) {
        if (row.length === 4) own++;
        assert.equal(mixReadFrom(row), mixReadFromOf(templates, row[0]), `${templates} ${row[0]}`);
      }
      for (const rank of [0, 49, 50, 74, 75, 89, 90]) {
        const seen = seenTwice(templates, rank);
        assert.deepEqual(
          potion.record.e.map((row) => mixRowRead(row, rank)),
          potion.record.e.map(([id]) => seen.has(id)),
          `${templates} at ${rank}`,
        );
      }
    }
  assert.ok(mixes > 500 && own > 50, `${mixes} mixes, ${own} rows with a rank of their own`);

  // a bottle the reader cannot read all of
  const strong = (x, y) => mixPotion({ templates: [x, y], tools: STATION, rank: 100, intelligence: 100, luck: 100 });
  const [a, b] = pairWhere((x, y) => {
    const p = strong(x.template, y.template);
    return (
      !('error' in p) &&
      p.record.e.length >= 2 &&
      p.record.e.some((r) => r.length === 4) &&
      p.record.e.some((r) => r.length === 3)
    );
  });
  const { record } = /** @type {any} */ (strong(a.template, b.template));
  const high = Math.max(...record.e.map(mixReadFrom));
  const below = high - 1;
  const item = mixedPotionOf(mixGoodOf(record, 1, 5));
  assert.deepEqual(item.mix, record, 'the made word carries the ranks');
  setMixRank(() => below);
  assert.equal(mixPotionName(record), 'Unknown Potion');
  assert.equal(shownItemName(item), 'Unknown Potion', 'the pack says it too');
  const unread = record.e.map((row) => mixReadFrom(row) > below);
  assert.ok(unread.some(Boolean) && unread.some((u) => !u));
  const lines = mixedPotionLines(item).lines;
  const last = (flags) => [...flags.filter((u) => !u), ...flags.filter(Boolean)];
  assert.deepEqual(
    lines.map((l) => l.hidden),
    last(unread),
    'the effects read, then the unread',
  );
  const early = { e: record.e.map((row, i) => (i === 0 ? [row[0], row[1], row[2], 90] : row.slice(0, 3))) };
  assert.ok(mixRecordOk(early));
  const firstUnread = early.e.map((row) => mixReadFrom(row) > 89);
  assert.ok(firstUnread[0] && firstUnread.some((u) => !u), 'the record unread first');
  assert.deepEqual(
    mixedPotionLines({ mix: early }, 89).lines.map((l) => l.hidden),
    last(firstUnread),
    'the unread last, wherever the record has it',
  );
  assert.ok(
    lines.every((l) => !l.hidden || (l.text === '?' && l.harmful === false)),
    'an unread harm is not marked',
  );
  const boxes = record.e.map((row, i) =>
    unread[i]
      ? ['alch-box hid', '?']
      : [mixEffectById(row[0])?.harmful ? 'alch-box harm' : 'alch-box good', mixEffectLine(row)],
  );
  assert.deepEqual(
    [...alchemyCard(item).querySelectorAll('.alch-box')].map((p) => [p.className, p.textContent]),
    [...boxes.filter(([c]) => c !== 'alch-box hid'), ...boxes.filter(([c]) => c === 'alch-box hid')],
    'each effect in its box, the unread ones under the rest',
  );
  const named = { ...record, n: 'Second Wind' };
  assert.equal(mixPotionName(named), 'Second Wind', "a maker's name stands, read or not");
  assert.equal(alchemyCard({ mix: named }).querySelectorAll('.hid').length, unread.filter(Boolean).length);
  setMixRank(() => high);
  assert.equal(mixPotionName(record), `Potion of ${mixEffectName(record.e[0][0])}`, 'read whole, it is named');
  assert.equal(alchemyCard(item).querySelectorAll('.hid').length, 0);
  setMixRank(null);
  assert.equal(mixPotionName(record), 'Unknown Potion', 'no rank reads nothing');
  assert.ok(mixedPotionLines(item).lines.every((l) => l.hidden));
  assert.match(ARMOUR_CSS, /\.card \.alch-box\.hid \{ color: #9c937d;/);

  // a seller's or a caster's bottle, of no ingredients: from its effect's floor
  const willpower = gradedPotion('fortifyWillpower', 2);
  const shelf = mixedPotionOf(mixGoodOf(willpower.record, 1, willpower.value));
  setMixRank(() => 49);
  assert.equal(shownItemName(shelf), 'Unknown Potion');
  assert.deepEqual(
    mixedPotionLines(shelf).lines.map((l) => l.text),
    ['?'],
  );
  setMixRank(() => 50);
  assert.equal(shownItemName(shelf), 'Potion of Fortify Willpower');
  // a hidden harm says nothing of its harm: no red, not even a dim one
  assert.equal(mixReadFloor('drainEndurance'), 50);
  const sap = gradedPotion('drainEndurance', 2);
  const sapped = mixedPotionOf(mixGoodOf(sap.record, 1, sap.value));
  setMixRank(() => 49);
  assert.deepEqual(mixedPotionLines(sapped).lines, [{ text: '?', harmful: false, hidden: true }]);
  assert.equal(alchemyCard(sapped).querySelector('.alch-box').className, 'alch-box hid');
  setMixRank(() => 50);
  assert.equal(mixedPotionLines(sapped).lines[0].harmful, true, 'read, it is marked');
  setMixRank(() => 0);
  const health = gradedPotion('restoreHealth', 0);
  assert.equal(shownItemName(mixedPotionOf(mixGoodOf(health.record, 1, health.value))), 'Potion of Restore Health');

  // the record carries a rank only above its floor, and only one that shows an effect; the good packs them in one number
  const [hp] = health.record.e;
  const [wp] = willpower.record.e;
  assert.equal(mixRecordOk({ e: [[...hp, 50]] }), true);
  assert.equal(mixRecordOk({ e: [[...hp, 0]] }), false, 'never at the floor');
  assert.equal(mixRecordOk({ e: [[...hp, 60]] }), false, 'only a rank that shows an effect');
  assert.equal(mixRecordOk({ e: [[...wp, 50]] }), false, "Fortify Willpower's floor is 50");
  assert.equal(mixRecordOk({ e: [[...wp, 75]] }), true);
  const good = mixGoodOf({ e: [hp, [...wp, 75]] }, 1, 1);
  assert.equal(good.length, 6);
  assert.equal(good[5], 2 * 4, "the second row's digit: 75's place");
  assert.deepEqual(mixRecordOfGood(good), { e: [hp, [...wp, 75]] });
  assert.equal(mixGoodOf({ e: [hp] }, 1, 1).length, 5, 'none where every row reads from its floor');
  const five = mixGoodOf({ e: [hp] }, 1, 1);
  assert.equal(mixRecordOfGood([...five, 0]), null);
  assert.equal(mixRecordOfGood([...five, 4]), null, 'no digit past its rows');
  assert.deepEqual(mixRecordOfGood([...five, 1]), { e: [[...hp, 50]] }, "digit 1: 50, above Restore Health's floor");
  assert.equal(mixRecordOfGood([...mixGoodOf({ e: [wp] }, 1, 1), 1]), null, 'a rank at the floor is refused');
});

test('UNKNOWN POTIONS: the made word of the longest mix there is, at the best apparatus and with a 31-letter name, still fits the word (mutant: the ranks a number a row)', async () => {
  const { subtle } = globalThis.crypto;
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const potion = /** @type {any} */ (
    mixPotion({
      templates: [737, 771, 772, 779],
      tools: mixToolsOf(MIX_APPARATUS.map((tool) => tool.template)),
      rank: 100,
      intelligence: 200,
      luck: 200,
      spec50: 'distiller',
      spec100: 'masterAlchemist',
    })
  );
  assert.equal(potion.record.e.length, 8, 'eight effects, most with a rank of their own');
  assert.ok(potion.record.e.filter((r) => r.length === 4).length >= 6);
  for (const name of ['A'.repeat(31), 'é'.repeat(31)]) {
    const g = mixGoodOf({ ...potion.record, n: name }, 40, 10000);
    // an account's id is 24 characters (accounts.js mintId), a character's a UUID
    const word = await mintMadeWord(
      { m: '0123456789abcdef', s: 'a'.repeat(24), h: 'b'.repeat(36), w: 'mix', g: [g] },
      keys.privateKey,
      { subtle, nowS: 1_800_000_000 },
    );
    assert.ok(word, `the word for ${name.slice(0, 3)}... fits`);
  }
});
