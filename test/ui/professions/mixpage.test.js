// The Mix page at an alchemy station, drawn for real over the real Worker (test/accountDb.mjs) and a book that reads it:
// the ingredients the Stores hold, each with the effects the mixer's rank shows; the effect filter; the mortar; the
// potion the law makes of them, an effect the mixer cannot see yet as "?"; its chance, worth and XP; the tries and the
// maker's name, which the word filter reads first; Mix through the book's door, its potions minted once and its word
// said. Then the cards (an ingredient's effect boxes by rank, a mixed bottle's lines), the mix's words, and the brew
// the station no longer makes. The law is net/mixLaw.js; the page ui/professions/mixPage.js.
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0, sessionStorageOf } from '../../accountDb.mjs';
import { freshSave } from '../../realmSeat.mjs';
import { accountProf, accountRefusalText, SESSION_KEY } from '../../../src/net/accountClient.js';
import { createProfBook } from '../../../src/net/profBook.js';
import { utcDay } from '../../../src/net/marksLaw.js';
import { ALCHEMY_RANK_XP, alchemyDiscoveryXp } from '../../../src/net/alchemyRanks.js';
import { MIX_APPARATUS, MIX_EFFECTS, MIX_INGREDIENTS } from '../../../src/net/mixTables.js';
import {
  MIX_INGREDIENTS_MOST,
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
  mixToolsOf,
  mixValue,
  mixXp,
} from '../../../src/net/mixLaw.js';
import {
  setProfessionsPages,
  drawCraftingPage,
  resetProfPages,
  ALCHEMY_AWAY_LINE,
} from '../../../src/ui/professions/profPages.js';
import { MIX_KEYS, _mixForTests, mixEffectsSeen, mixErrorLine } from '../../../src/ui/professions/mixPage.js';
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
import { gradedPotion } from '../../../src/net/potionGrades.js';
import { mintMadeWord } from '../../../src/net/realm/madeGrant.js';
import { alchemyCard } from '../../../src/ui/alchemyCard.js';
import { ARMOUR_CSS } from '../../../src/ui/enhanced/enhancedPlusStyle.js';
import {
  potionsMadeOf,
  potionsMadeText,
  mixDoneText,
  mixedText,
  mixItems,
  mixedPotionOf,
} from '../../../src/systems/alchemyItems.js';
import { shownItemName } from '../../../src/systems/item/itemInfo.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { maskText } from '../../../src/net/nameFilter.js';
import { MIX_EFFECT_WORDS, mixEffectWord } from '../../../src/systems/mixEffectNames.js';

const DAY = 86_400;
const NOON = utcDay(T0) * DAY + 12 * 3600;
const noWait = () => Promise.resolve();
const memStorage = () => {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) };
};
const el = (tag, cls, text) => {
  const n = document.createElement(tag);
  if (cls) n.className = cls;
  if (text != null) n.textContent = text;
  return n;
};
const kit = { el, divider: (w) => el('h3', null, w), meter: () => el('div', 'px-meter') };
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

/** The Crafting page at a home alchemy station over `book`: Mix asks the book, its potions minted into `minted`; `more` the provider's other doors. */
function standPage(book, mixer, more = {}) {
  resetProfPages();
  setPref('gentleActs', false);
  const asked = [],
    minted = [];
  setProfessionsPages({
    book,
    name: (k) => k,
    purse: () => 1e9,
    alchemy: () => ({ kind: 'home', fee: 0 }),
    mixer: () => mixer,
    mix: async (keys, tries, name) => {
      asked.push([keys, tries, name]);
      const r = await book.mix(keys, tries, name, {}, (data) => minted.push(...(potionsMadeOf(data) ?? [])));
      return { ok: r.ok, text: r.ok ? mixDoneText(r.data) : accountRefusalText(r.error) };
    },
    ...more,
  });
  let root = null;
  const draw = () => {
    root?.remove?.();
    root = el('div');
    document.body.append(root);
    drawCraftingPage(root, draw, kit);
  };
  draw();
  const station = () => {
    const s = [...root.querySelectorAll('.prof-station')].find(
      (x) => x.querySelector('h3')?.textContent === 'The Alchemy Station',
    );
    assert.ok(s, 'the alchemy station');
    return s;
  };
  const rows = () => [...station().querySelectorAll('.prof-recipe')].map((r) => r.textContent);
  const row = (key) => {
    const r = [...station().querySelectorAll('.prof-recipe')].find((x) => x.querySelector('b')?.textContent === key);
    assert.ok(r, `the row ${key}`);
    return r;
  };
  const mortar = () => station().querySelector('.prof-craft');
  const notes = () => [...mortar().querySelectorAll('p')].map((p) => p.textContent);
  const button = (label) => [...station().querySelectorAll('button')].find((b) => b.textContent === label) ?? null;
  return {
    draw,
    station,
    rows,
    row,
    mortar,
    notes,
    button,
    asked,
    minted,
    done: () => {
      setProfessionsPages(null);
      root?.remove?.();
    },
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

test("THE MIX PAGE, end to end: the held ingredients with the effects a rank-50 mixer sees; every one the Stores keep, filtered by an effect; Red Berries and Root Bulb in the mortar make the law's Restore Health, its chance, worth and XP with the discovery; the name filter blocks a name and Mix with it; a clean name and three tries go through the book's door, three bottles minted under the name, the word said, the effect noted found; the page then says no discovery and the tries the Stores still allow (mutants: the rank's shown effects unread; the filter; the preview's stats; the discovery; the name check; the tries sent)", async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { book, give, mixer } = await standMixer();
    give('p1:16', 5);
    give('p1:13', 5);
    await book.refresh();
    const page = standPage(book, mixer);
    assert.deepEqual(
      page.rows(),
      ['p1:135 held - Restore Health, Resist Common Disease, ?, ?', 'p1:165 held - Restore Health, Resist Shock, ?, ?'],
      'the held ones alone, two effects each seen at rank 50',
    );
    page.button('Show ingredients you do not hold').onclick();
    assert.equal(page.rows().length, MIX_KEYS.length, 'every key the Stores keep');
    const pick = page.station().querySelector('select');
    assert.equal(pick.children[0].textContent, 'Any effect');
    pick.value = 'restoreHealth';
    pick.onchange();
    const healing = MIX_KEYS.filter((x) => ingredientEffectsSeen(x.template, 50).includes('restoreHealth'));
    assert.equal(page.rows().length, healing.length, 'the ones that show Restore Health at 50');
    assert.ok(healing.length > 2 && healing.length < MIX_KEYS.length);
    pick.value = '';
    pick.onchange();
    page.button('Show ingredients you do not hold').onclick();
    page.row('p1:16').onclick();
    page.row('p1:13').onclick();
    assert.deepEqual(_mixForTests().slots, ['p1:16', 'p1:13']);
    const law = mixPotion({ templates: [16, 13], tools: STATION, rank: 50, ...mixer });
    assert.deepEqual(law.record, { e: [['restoreHealth', 41, 0]] });
    const each = mixXp({ effects: 1, templates: [16, 13], rank: 50 });
    const notes = page.notes();
    assert.ok(notes.includes('Restore Health 41'), notes.join('|'));
    assert.ok(
      notes.includes(
        `Each try comes out at ${Math.floor(law.successPct)}%. Each potion is worth ${mixValue(law.factor, STATION.mortar, 8, false)} gold. ` +
          `${each} Alchemy experience a potion that comes out, and ${alchemyDiscoveryXp(50)} for its new effects.`,
      ),
      notes.join('|'),
    );
    const name = page.station().querySelector('.prof-search');
    const tries = page.station().querySelector('.prof-qty');
    assert.equal(tries.value, '5', 'as many as the Stores allow');
    const caught = mixNameRefusal('Tonic for an ass');
    assert.ok(caught);
    name.value = 'Tonic for an ass';
    name.oninput();
    assert.ok(page.notes().includes(`The name filter blocks "${caught}".`));
    assert.equal(page.button('Mix').disabled, true, 'no Mix under a blocked name');
    page.station().querySelector('.prof-search').value = 'Second Wind';
    page.station().querySelector('.prof-search').oninput();
    page.station().querySelector('.prof-qty').value = '3';
    page.station().querySelector('.prof-qty').oninput();
    const go = page.button('Mix');
    assert.equal(go.disabled, false);
    await steered(0, () => go.onclick());
    assert.deepEqual(page.asked, [[['p1:16', 'p1:13'], 3, 'Second Wind']]);
    const record = { ...law.record, n: 'Second Wind' };
    assert.equal(page.minted.length, 3, 'three bottles, minted once');
    assert.deepEqual(page.minted[0].mix, record);
    assert.equal(shownItemName(page.minted[0]), 'Second Wind', "its maker's name");
    const word = page.station().querySelector('.prof-word')?.textContent;
    assert.equal(
      word,
      `You mixed 3 potions: Second Wind. +${3 * each + alchemyDiscoveryXp(50)} Alchemy experience. You found a new effect.`,
    );
    assert.deepEqual([...book.state.made.effects], ['restoreHealth'], 'the book notes the effect found');
    page.draw();
    assert.ok(
      page
        .notes()
        .includes(
          `Each try comes out at ${Math.floor(law.successPct)}%. Each potion is worth ${mixValue(law.factor, STATION.mortar, 8, false)} gold. ${each} Alchemy experience a potion that comes out.`,
        ),
      'no discovery the second time',
    );
    assert.equal(page.station().querySelector('.prof-qty').value, '2', 'the two the Stores still hold');
    page.done();
  } finally {
    Date.now = realNow;
    resetProfPages();
  }
});

test('THE MIX PAGE\'s mortar: an effect the mixer cannot see yet is "?"; an unheld ingredient is short and Mix waits; one ingredient twice, or two sharing nothing, are said and never sent; four at most; Take out; an unheld good the Apothecaries sell offers their counter (mutants: the unseen effect named; the shortfall unread; the error lines; the four; the counter unoffered)', async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { book, give, mixer } = await standMixer();
    give('p1:13', 5);
    await book.refresh();
    const stocked = [];
    const stock = async (key, n, counter) => (stocked.push([key, n, counter]), { ok: true, text: '' });
    const page = standPage(book, mixer, { stock });
    page.button('Show ingredients you do not hold').onclick();
    // Twigs and Root Bulb share Burden and Drain Agility, the third and fourth effects of each: unseen at rank 50
    const [twigs, bulb] = pairWhere((a, b) => a.template === 8 && b.template === 13);
    assert.deepEqual(
      twigs.effects.filter((e) => bulb.effects.includes(e)),
      ['burden', 'drainAgility'],
    );
    assert.deepEqual([twigs.effects.indexOf('burden'), bulb.effects.indexOf('burden')], [2, 2]);
    page.row('p1:8').onclick();
    page.row('p1:13').onclick();
    assert.deepEqual([...mixEffectsSeen([8, 13], 50)], [], 'nothing they share is seen');
    assert.deepEqual([...mixEffectsSeen([8, 13], 75)], ['burden'], 'the third at 75');
    const notes = page.notes();
    assert.equal(notes.filter((n) => n === '? An effect you cannot see yet').length, 2, notes.join('|'));
    assert.ok(!notes.some((n) => /^(Burden|Drain Agility)/.test(n)), 'never named');
    assert.ok(notes.includes('You need one of each ingredient for each potion.'));
    assert.equal(page.button('Mix').disabled, true, 'no Twigs held');
    assert.ok(page.mortar().querySelector('.prof-short'), 'the unheld one marked short');
    page.button('Take out').onclick();
    assert.deepEqual(_mixForTests().slots, ['p1:13']);
    page.row('p1:13').onclick();
    // one ingredient under both its groups' keys
    page.row('p1:16').onclick();
    page.row('p2:16').onclick();
    assert.equal(mixPotion({ templates: [16, 16], tools: STATION, rank: 50, ...mixer }).error, 'same');
    assert.ok(page.notes().includes(mixErrorLine('same')));
    assert.equal(mixErrorLine('same'), 'Each ingredient can go in only once.');
    assert.equal(page.button('Mix'), null, 'nothing to mix');
    page.row('p1:16').onclick();
    page.row('p2:16').onclick();
    page.row('gem:ruby').onclick();
    page.row('gem:sapphire').onclick();
    assert.ok(page.notes().includes('These ingredients share no effect. Nothing is spent.'));
    for (const key of ['p1:13', 'p1:16', 'gem:diamond']) page.row(key).onclick();
    assert.equal(_mixForTests().slots.length, MIX_INGREDIENTS_MOST, 'four at most');
    assert.equal(page.asked.length, 0, 'nothing sent');
    // an unheld good the Apothecaries sell: its line offers their counter; a held herb's line and an unsold one's none
    _mixForTests().slots = [];
    for (const key of ['reagent:troll-blood', 'p1:13', 'p1:8']) page.row(key).onclick();
    const buys = [...page.mortar().querySelectorAll('button')].filter((b) => b.textContent.startsWith('Buy'));
    assert.deepEqual(
      buys.map((b) => b.parentNode?.querySelector('span')?.textContent),
      ['reagent:troll-blood (0 held)'],
    );
    assert.match(buys[0].textContent, /^Buy 1 from the Apothecaries - /);
    await buys[0].onclick();
    assert.deepEqual(stocked, [['reagent:troll-blood', 1, 'apothecaries']]);
    page.done();
  } finally {
    Date.now = realNow;
    resetProfPages();
  }
});

test('THE CARDS: an ingredient\'s four effect boxes one under another, one shown at Alchemy 0, two at 50, three at 75, four at 90, the rest "?", a helpful one green and a harmful one red; none offline or on another item; a mixed bottle\'s lines, a harmful one marked, "Named by its maker" under a named one; a caught name starred; the line\'s four forms (mutants: the rank\'s thresholds; the harmful mark; the boxes\' colours; the boxes side by side; the named line; the name unmasked)', () => {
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
    const lines = [...card.querySelectorAll('.alch-fx')];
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

test("THE APPARATUS: at a station the pack's Journeyman Mortar and Pestle and Master Alembic are named and make the preview, and the service's potion is the preview; away from one the pack's own Mortar mixes at no fee, with no counter and no lend; with no Mortar the page says where potions are mixed (mutants: the page's tools; the lend away; the away flag sent; the away line)", async () => {
  const realNow = Date.now;
  Date.now = () => NOON * 1000;
  try {
    const { book, give, mixer } = await standMixer({ pack: [701, 706] });
    give('p1:16', 5);
    give('p1:13', 5);
    await book.refresh();
    const page = standPage(book, mixer, { apparatus: () => [701, 706] });
    assert.ok(page.station().textContent.includes('Apparatus: Journeyman Mortar and Pestle, Master Alembic.'));
    page.row('p1:16').onclick();
    page.row('p1:13').onclick();
    const tools = mixToolsOf([701, 706], true);
    const law = mixPotion({ templates: [16, 13], tools, rank: 50, ...mixer });
    assert.notDeepEqual(law.record, mixPotion({ templates: [16, 13], tools: STATION, rank: 50, ...mixer }).record);
    const strength = law.record.e[0][1];
    assert.ok(page.notes().includes(`Restore Health ${strength}`), page.notes().join('|'));
    await steered(0, () => page.button('Mix').onclick());
    assert.deepEqual(page.minted[0].mix, law.record, "the service mixed with the record's pack, as the page showed");
    page.done();
    give('p1:16', 5);
    give('p1:13', 5);
    await book.refresh();

    const asked = [];
    const away = standPage(book, mixer, {
      alchemy: () => null,
      apparatus: () => [701],
      stock: async () => ({ ok: true, text: '' }),
      mix: async (keys, tries, name) => {
        asked.push(keys);
        const r = await book.mix(keys, tries, name, { away: true }, () => {});
        return { ok: r.ok, text: r.ok ? mixDoneText(r.data) : accountRefusalText(r.error) };
      },
    });
    const text = away.station().textContent;
    assert.ok(text.includes('Your own Mortar and Pestle. No fee.'), text);
    assert.ok(text.includes('Apparatus: Journeyman Mortar and Pestle.'), 'no lend away from a station');
    assert.ok(!text.includes(ALCHEMY_AWAY_LINE));
    away.button('Show ingredients you do not hold').onclick();
    away.row('reagent:troll-blood').onclick();
    away.row('p1:13').onclick();
    assert.ok(![...away.mortar().querySelectorAll('button')].some((b) => b.textContent.startsWith('Buy')), 'no counter');
    _mixForTests().slots = ['p1:16', 'p1:13'];
    away.draw();
    const own = mixPotion({ templates: [16, 13], tools: mixToolsOf([701]), rank: 50, ...mixer });
    assert.ok(away.notes().includes(`Restore Health ${own.record.e[0][1]}`), away.notes().join('|'));
    await steered(0, () => away.button('Mix').onclick());
    assert.equal(asked.length, 1);
    assert.match(away.station().querySelector('.prof-word')?.textContent ?? '', /^You mixed 5 potions/);
    away.done();

    const bare = standPage(book, mixer, { alchemy: () => null, apparatus: () => [704, 708] });
    assert.ok(bare.station().textContent.includes(ALCHEMY_AWAY_LINE), 'an Alembic and a Retort mix nothing alone');
    assert.equal(bare.station().querySelector('.prof-craft'), null);
    bare.done();
  } finally {
    Date.now = realNow;
    resetProfPages();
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
      'The station no longer brews the 20 classic recipes. Mix your potions on the Crafting page.',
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

test('UNKNOWN POTIONS: a potion\'s effect reads from the rank where two of its own ingredients show it, and a seller\'s or a caster\'s from the lowest where any two do; the Mix page\'s "?" is the bottle\'s at every rank; an unread effect is "?" on the card, never marked harmful, and the potion an Unknown Potion in the pack too, unless its maker named it; no rank reads nothing (mutants: the ranks dropped; a rank at the floor; the lowest one, not the second; the check blind to the floor or the ranks; the made word dropping them or reading past them; the name, the lines and the card blind to the rank; a hidden harm marked; no rank reading all; the unread line undimmed)', (t) => {
  t.after(() => setMixRank(null));
  assert.equal(mixReadFloor('restoreHealth'), 0, 'Restore Health reads from the start');
  assert.equal(mixReadFloor('fortifyWillpower'), 50);
  assert.equal(mixReadFloor('weaknessToPoison'), 90);
  assert.equal(mixReadFromOf([8, 13], 'burden'), 75, 'the second of two places, as the page needs two');

  // every pair the Stores can mix, at every rank: the page's "?" is exactly the bottle's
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
        const seen = mixEffectsSeen(templates, rank);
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
    return !('error' in p) && p.record.e.length >= 2 && p.record.e.some((r) => r.length === 4) && p.record.e.some((r) => r.length === 3);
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
  assert.deepEqual(lines.map((l) => l.hidden), unread);
  assert.ok(lines.every((l) => !l.hidden || (l.text === '?' && l.harmful === false)), 'an unread harm is not marked');
  assert.deepEqual(
    [...alchemyCard(item).querySelectorAll('.alch-fx')].map((p) => [p.className, p.textContent]),
    record.e.map((row, i) =>
      unread[i]
        ? ['alch-fx hid', '?']
        : [mixEffectById(row[0])?.harmful ? 'alch-fx harm' : 'alch-fx', mixEffectLine(row)],
    ),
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
  assert.match(ARMOUR_CSS, /\.card \.alch \.alch-fx\.hid \{ color: #9c937d; \}/);

  // a seller's or a caster's bottle, of no ingredients: from its effect's floor
  const willpower = gradedPotion('fortifyWillpower', 2);
  const shelf = mixedPotionOf(mixGoodOf(willpower.record, 1, willpower.value));
  setMixRank(() => 49);
  assert.equal(shownItemName(shelf), 'Unknown Potion');
  assert.deepEqual(mixedPotionLines(shelf).lines.map((l) => l.text), ['?']);
  setMixRank(() => 50);
  assert.equal(shownItemName(shelf), 'Potion of Fortify Willpower');
  // a hidden harm says nothing of its harm: no red, not even a dim one
  assert.equal(mixReadFloor('drainEndurance'), 50);
  const sap = gradedPotion('drainEndurance', 2);
  const sapped = mixedPotionOf(mixGoodOf(sap.record, 1, sap.value));
  setMixRank(() => 49);
  assert.deepEqual(mixedPotionLines(sapped).lines, [{ text: '?', harmful: false, hidden: true }]);
  assert.equal(alchemyCard(sapped).querySelector('.alch-fx').className, 'alch-fx hid');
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
