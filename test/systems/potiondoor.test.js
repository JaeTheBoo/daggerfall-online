// THE POTION MAKER ONLINE: Daggerfall's own maker everywhere, its mix the client's - DFU's potion minted, the pack
// spent, no service asked - and it earns no Alchemy experience. Online it says so and where potions are mixed: the
// Crafting page at an alchemy station (ui/professions/mixPage.js). Offline it is the maker as it is, nothing said. The
// Mages Guild hall is an alchemy station, as an Alchemist's is. Built from the producers: DFU's own window
// (ui/potionMakerWindow.js) on the hooks the host builds (scenes/potionMakerHost.js), the professions pages' door
// (ui/professions/profPages.js potionMakerDoor) and DFU's own items (profItems.js mintMaterialItem).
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
import { potionMakerHooks, POTION_DOOR_WORDS } from '../../src/scenes/potionMakerHost.js';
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

test('THE POTION MAKER ONLINE, at an alchemy station or away from one: the pack\'s Healing mixed is DFU\'s - its potion minted, the four spent, nothing asked - and it says it earns no Alchemy experience and to mix on the Crafting page; offline nothing is said; an empty-handed player is refused (mutants: the word dropped; the door read offline)', () => {
  try {
    for (const station of [true, false]) {
      const asked = pagesOpen({ station });
      assert.ok(potionMakerDoor(), 'the pages are shown');
      const player = { items: carried(HEALING), wagonItems: [], goldPieces: 500 };
      const w = new PotionMakerWindow(potionMakerHooks({ player, icons: ICONS }));
      assert.deepEqual(w.ingredients().map((it) => it.stores ?? 'carried'), ['carried', 'carried', 'carried', 'carried'], 'the pack alone, never the Stores');
      w._fillFrom(recipe('healing'));
      w._mix();
      assert.deepEqual(rows(w), [POTION_MIXED, POTION_DOOR_WORDS.away()], station ? 'at a station' : 'away');
      assert.deepEqual([player.items.length, player.items[0].potionRecipeKey, asked.length], [1, potionById('healing').key, 0], 'DFU\'s own potion, the four spent, nothing asked');
    }
    assert.equal(
      POTION_DOOR_WORDS.away(),
      "A potion made here earns no Alchemy experience. Mix potions on the Crafting page at an alchemy station: an Alchemist's, a Mages Guild hall or your own home.",
    );
    setProfessionsPages(null);
    assert.equal(potionMakerDoor(), false);
    const player = { items: carried(HEALING), wagonItems: [], goldPieces: 500 };
    const off = new PotionMakerWindow(potionMakerHooks({ player, icons: ICONS }));
    off._fillFrom(recipe('healing'));
    off._mix();
    assert.deepEqual(rows(off), [POTION_MIXED], 'nothing said offline');
    assert.equal(player.items.length, 1);
    assert.equal(potionMakerHooks({ player: { items: [] }, icons: ICONS }).stocked(), false, 'MakePotionService\'s refusal: nothing carried');
    assert.equal(potionMakerHooks({ player: { items: carried(['p1:16']) }, icons: ICONS }).stocked(), true);
  } finally {
    setProfessionsPages(null);
    resetProfPages();
  }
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

test('POTION-DOOR the Mages Guild hall is an alchemy station (worldModes alchemyHere): its Make Potions\' maker is the classic one there, the Mix page beside it at the Alchemist\'s fee; another guild\'s hall (a temple\'s) is none; the enchanting station there as it was; the host builds the maker on the module\'s hooks and the empty-handed refusal reads them (mutants: the hall unasked; the fee the enchanter\'s; any guild\'s hall a station)', () => {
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
});
