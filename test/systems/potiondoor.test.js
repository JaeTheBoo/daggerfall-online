// THE POTION MAKER'S DOOR: online, where the professions are this account's, every potion maker is Morrowind's mix
// (ui/professions/potionMixer.js), opened by scenes/potionMixerHost.js in the mode's slot. Offline, Daggerfall's own
// maker opens as it is: DFU's potion minted, the pack spent, no service asked, nothing said. The Mages Guild hall is an
// alchemy station, as an Alchemist's is. Built from the producers: DFU's own window (ui/potionMakerWindow.js) on the
// hooks the host builds (scenes/potionMakerHost.js), the professions pages' door (ui/professions/profPages.js
// potionMakerDoor) and DFU's own items (profItems.js mintMaterialItem).
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { parse } from 'acorn';

import { ALCHEMY_FEE, ENCHANT_FEE } from '../../src/net/professionLaw.js';
import { potionById } from '../../src/net/alchemyLaw.js';
import { POTION_RECIPES } from '../../src/systems/potions.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { GUILD_GROUPS } from '../../src/formats/factionFile.js';
import { PotionMakerWindow, POTION_MIXED } from '../../src/ui/potionMakerWindow.js';
import { potionMakerHooks } from '../../src/scenes/potionMakerHost.js';
import { createPotionMixerHost, openPotionMixer } from '../../src/scenes/potionMixerHost.js';
import { PotionMixerWindow, POTION_MIXER_PORT } from '../../src/ui/professions/potionMixer.js';
import { setProfessionsPages, resetProfPages, potionMakerDoor } from '../../src/ui/professions/profPages.js';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const ICONS = { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() };
const recipe = (name) => POTION_RECIPES.find((r) => r.name === name);
const HEALING = ['p1:16', 'reagent:troll-blood', 'reagent:elixir-vitae', 'metal:mercury'];
const carried = (keys) => keys.map((k) => mintMaterialItem(k));
const rows = (w) => (w.box?.rows ?? []).map((r) => r.text);

/** The professions pages open (a book whose state is open), at an alchemy station or away; every act they are asked kept. */
function pagesOpen({ station }) {
  resetProfPages();
  const asked = [];
  const act = (name) => async (...a) => {
    asked.push([name, ...a]);
    return { ok: true, text: '' };
  };
  setProfessionsPages({
    book: { state: { open: true }, track: () => null, held: () => 0 },
    name: (k) => k,
    alchemy: () => (station ? { kind: 'shop', fee: ALCHEMY_FEE } : null),
    mix: act('mix'),
    withdraw: act('withdraw'),
  });
  return asked;
}

test('THE POTION MAKER\'S DOOR online, at an alchemy station or away from one: the Potion Maker, Morrowind\'s mix, mounted in the mode\'s slot and taken out by its own Exit; the Crafting page\'s button opens the same; offline none, and Daggerfall\'s own maker mixes DFU\'s Healing, nothing said', () => {
  try {
    const player = { items: carried(HEALING), wagonItems: [], goldPieces: 500 };
    const mounted = [];
    const closed = [];
    const host = createPotionMixerHost({ mount: (win) => (mounted.push(win), win), close: (win) => closed.push(win), entity: () => player });
    for (const station of [true, false]) {
      const asked = pagesOpen({ station });
      assert.ok(potionMakerDoor(), 'the pages are shown');
      assert.equal(host.online(), true, station ? 'at a station' : 'away');
      const win = host.open();
      assert.ok(win instanceof PotionMixerWindow, 'the mix, not the classic maker');
      assert.equal(win.__port, POTION_MIXER_PORT.kind, 'in the enhanced port');
      assert.equal(win.entity, player, 'the player read when it opens');
      assert.equal(mounted.at(-1), win, 'mounted in the slot');
      win.close();
      assert.deepEqual([closed.at(-1), win.done], [win, true], 'its Exit takes it out');
      assert.equal(asked.length, 0, 'nothing asked by opening');
    }
    assert.ok(openPotionMixer() instanceof PotionMixerWindow, 'the Crafting page\'s button opens the same window');
    setProfessionsPages({ book: { state: { open: false }, track: () => null, held: () => 0 }, mix: async () => ({ ok: true, text: '' }) });
    assert.deepEqual([potionMakerDoor(), host.online(), host.open()], [false, false, null], 'the pages closed: no mix, though a provider stands');
    setProfessionsPages(null);
    assert.equal(potionMakerDoor(), false);
    assert.deepEqual([host.online(), host.open(), openPotionMixer()], [false, null, null], 'offline: no mix');
    const off = new PotionMakerWindow(potionMakerHooks({ player, icons: ICONS }));
    off._fillFrom(recipe('healing'));
    off._mix();
    assert.deepEqual(rows(off), [POTION_MIXED], 'nothing said offline');
    assert.deepEqual([player.items.length, player.items[0].potionRecipeKey], [1, potionById('healing').key], 'DFU\'s own potion, the four spent');
    assert.equal(potionMakerHooks({ player: { items: [] }, icons: ICONS }).stocked(), false, 'MakePotionService\'s refusal: nothing carried');
    assert.equal(potionMakerHooks({ player: { items: carried(['p1:16']) }, icons: ICONS }).stocked(), true);
  } finally {
    setProfessionsPages(null);
    resetProfPages();
  }
});

test('THE REALM\'S ASK, where acts go through a home: the classic mix is asked once, its word said while it is asked; the pot neither filled nor emptied meanwhile; an answer that mixed empties it, one that refused keeps it and says why (mutants: asked twice; the pot touched; the pot kept)', async () => {
  const player = { items: carried(HEALING), wagonItems: [], goldPieces: 500 };
  let asks = 0;
  let answer = null;
  const ask = () => {
    asks++;
    return { wait: 'Asking the realm...', answer: new Promise((r) => { answer = r; }) };
  };
  const w = new PotionMakerWindow({ ...potionMakerHooks({ player, icons: ICONS }), mixAsk: ask });
  w._fillFrom(recipe('healing'));
  assert.equal(w.cauldron.length, 4);
  w._mix();
  assert.deepEqual([asks, rows(w)], [1, ['Asking the realm...']]);
  w._mix();
  assert.equal(asks, 1, 'one ask at a time');
  w._removeFromCauldron(0);
  w._addToCauldron(mintMaterialItem('p1:16'));
  w._fillFrom(recipe('healing'));
  assert.equal(w.cauldron.length, 4, 'the pot untouched while it is asked');
  answer({ ok: true, text: '' });
  await new Promise((r) => setImmediate(r));
  assert.deepEqual([w.cauldron.length, rows(w)], [0, [POTION_MIXED]], 'mixed: the pot emptied');
  assert.equal(player.items.length, 4, 'the realm spends, never the window\'s walk');
  w._fillFrom(recipe('healing'));
  w._mix();
  answer({ ok: false, text: 'The realm refused.' });
  await new Promise((r) => setImmediate(r));
  assert.deepEqual([asks, w.cauldron.length, rows(w)], [2, 4, ['The realm refused.']], 'refused: the pot kept');
});

// ─── THE MAGES GUILD, AN ALCHEMY STATION ─────────────────────────────

const M = src('src/scenes/worldModes.js');
const AST = parse(M, { ecmaVersion: 'latest', sourceType: 'module' });
/** A method of the object createWorldModes returns, by name, as source. */
function method(name) {
  const walk = (n) => {
    if (!n || typeof n !== 'object') return null;
    if (n.type === 'Property' && n.key?.name === name && n.method) return `function ${M.slice(n.value.start, n.value.end)}`;
    for (const v of Object.values(n)) {
      if (Array.isArray(v)) { for (const c of v) { const f = walk(c); if (f) return f; } } else if (v && typeof v === 'object') { const f = walk(v); if (f) return f; }
    }
    return null;
  };
  const f = walk(AST);
  assert.ok(f, `worldModes.js has ${name}`);
  return f;
}

test('POTION-DOOR the Mages Guild hall is an alchemy station (worldModes alchemyHere): its Make Potions online is the Potion Maker at the Alchemist\'s fee, the classic maker offline; another guild\'s hall (a temple\'s) is none; the enchanting station there as it was; the host opens the Potion Maker before the classic maker, which it builds on the module\'s hooks, its empty-handed refusal read off them (mutants: the hall unasked; the fee the enchanter\'s; any guild\'s hall a station)', () => {
  const ask = (q, group, type = BUILDING_TYPES.GuildHall) => Function('mode', 'interiorBuilding', 'BUILDING_TYPES', 'GUILD_GROUPS', 'ALCHEMY_FEE', 'ENCHANT_FEE', 'guildGroupOfFaction', 'townTalk',
    'stationOwnerHere', 'hallMemberHere', 'interiorDecor', 'caravanGuestStation', `return (${method(q)})();`)(
    'interior', { buildingType: type, factionId: 40, insideOpenShop: true }, BUILDING_TYPES, GUILD_GROUPS, ALCHEMY_FEE, ENCHANT_FEE, () => group, { factionDict: {} },
    () => false, () => false, { list: () => [] }, () => null);
  assert.deepEqual(ask('alchemyHere', GUILD_GROUPS.MagesGuild), { kind: 'shop', fee: ALCHEMY_FEE });
  assert.deepEqual(ask('enchantHere', GUILD_GROUPS.MagesGuild), { kind: 'shop', fee: ENCHANT_FEE });
  const other = Object.values(GUILD_GROUPS).find((g) => g !== GUILD_GROUPS.MagesGuild);
  assert.equal(ask('alchemyHere', other), null, 'a temple\'s hall offers Make Potions and is no station');
  assert.deepEqual(ask('alchemyHere', null, BUILDING_TYPES.Alchemist), { kind: 'shop', fee: ALCHEMY_FEE }, 'the Alchemist\'s as it was');
  // the host: the window on the module's hooks, its refusal read off them (HOST-SPLIT: none of the hooks in the host)
  assert.match(M, /const hooks = potionMakerHooks\(\{ player: playerEntity, surface: surfacePlayer, icons: \{ getTexture, uploadRecord, textures: renderer\.textures \}, onClose: \(\) => closeSpellWindow\(potionWin\) \}\);\n\s+if \(!hooks\.stocked\(\)\) return \{ rows: rows\(NO_POTION_INGREDIENTS\), closesWindow: true \};\n\s+potionWin = enhancedWindow\(new PotionMakerWindow\(hooks\), 'potionMaker'\);/);
  assert.doesNotMatch(M, /addPotion: \(recipe, key\) =>|recipeKeys: \(\) =>/, 'the hooks are the module\'s');
  const mixer = M.indexOf("if (destination === 'guildServicePotionMaker' && mixerHost.online()) return mixerHost.open();");
  assert.ok(mixer > 0 && mixer < M.indexOf("if (destination === 'guildServicePotionMaker' && potionArtLoaded()"), 'online, the Potion Maker opens first');
  assert.match(M, /const mixerHost = createPotionMixerHost\(\{ mount: mountServiceWindow, close: closeSpellWindow, entity: \(\) => playerEntity \}\);/);
});
