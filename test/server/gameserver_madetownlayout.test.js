// A capital past the Bay that a town pack lays out: the page keys its rooms with the packs that carry a block of its
// grid, so the judge reads the building the player stands in. Alinor's Mages Guild stands at record 9 of block (2,6)
// under Beautiful Cities, where Daggerfall's own blocks hold a house; a key with no layout made the spell maker refuse
// there. Its own file, so no other test has installed the continent in this process first.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup } from '../../game-server/src/actVerdict.js';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { madeTown, madeBuildingType } from '../../game-server/src/madeBuildings.js';
import { openTownPacks } from '../../game-server/src/interiors.js';
import { configureLayoutPins, layoutStampOfVisit, LAYOUT_MOD_VERSIONS } from '../../src/systems/layoutPins.js';
import { interiorLocationKey } from '../../src/world/interior/interiorShared.js';
import { capitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { SPELLBOOK_TEMPLATE_INDEX, blankEffectSettings, buildCustomSpell, updateAllowedButtons, enforceSelected, flagOfIndex } from '../../src/systems/spell/spellMaker.js';
import { SPELL_MAKER_EFFECTS } from '../../src/systems/spell/spellEffects.js';
import { madeRows, spellMakeRefusal } from '../../src/systems/spell/spellActs.js';
import { setChapterSheet, chapterSheetWire } from '../../src/systems/chapterAct.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ALINOR = capitalPlaceId(3);
/** Block (2,6), record 9: Alinor's Mages Guild under Beautiful Cities. */
const GUILD = (2 << 16) | (6 << 8) | 9;
const CITIES = 'beautiful-cities';

/** A mage with the gold, the skill and the spellbook to make a spell. */
function mage() {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  e._online = true;
  e.skills = new Array(35).fill(40);
  e.goldPieces = 50_000_000;
  e.items = [{ group: 'MiscItems', templateIndex: SPELLBOOK_TEMPLATE_INDEX }];
  e.spells = [];
  return e;
}

/** The spell maker's act for a Light spell, as the page sends it from the room `at`. @param {string} at */
function lightSpellAct(at) {
  const light = SPELL_MAKER_EFFECTS.find((e) => e.key === '15,255'); // Light
  const slots = [{ type: light.type, subType: light.subType, key: light.key, settings: blankEffectSettings() }];
  const { targets, elements } = updateAllowedButtons(slots);
  const element = [0, 1, 2, 3, 4].find((l) => elements & flagOfIndex(l));
  const spell = buildCustomSpell({ slots, rangeType: enforceSelected(0, targets), element, name: 'Glow', icon: 5, index: -1 });
  return { e: madeRows(spell), r: spell.rangeType, l: spell.element, m: 'Glow', c: 5, f: 1, g: 'MagesGuild', i: '00000000000000a1', at };
}

test('made town layout: a capital past the Bay that Beautiful Cities lays out keys its rooms with that pack, so the judge reads its Mages Guild and makes the spell', { skip, timeout: 600_000 }, async () => {
  await judgeSetup({ arena2: ARENA2 });
  const files = loadGameFiles(ARENA2);
  openTownPacks(files);
  configureLayoutPins({ vendorOn: (v) => v === CITIES, vendorVersion: (v) => LAYOUT_MOD_VERSIONS[v] });
  const town = madeTown(files, ALINOR, 2);
  assert.ok(town?.exterior?.exteriorData, 'Alinor stands under Beautiful Cities');
  const stamp = layoutStampOfVisit(ALINOR, town);
  assert.equal(stamp, `${CITIES}@${LAYOUT_MOD_VERSIONS[CITIES]}`, 'the page stamps the town with the pack that lays out its blocks');
  const room = interiorLocationKey(ALINOR, GUILD, stamp);
  const bare = interiorLocationKey(ALINOR, GUILD, null);
  assert.equal(madeBuildingType(files, room), BUILDING_TYPES.GuildHall, 'the judge reads the Mages Guild the player stands in');
  assert.equal(madeBuildingType(files, bare), BUILDING_TYPES.House4, 'a key with no layout names a house');
  setChapterSheet(chapterSheetWire({ week: 1, chapters: [] }, 1));
  try {
    assert.equal(spellMakeRefusal(mage(), lightSpellAct(room)), null, 'the spell maker makes the spell');
    assert.ok(spellMakeRefusal(mage(), lightSpellAct(bare)), 'and refuses it in the house');
  } finally {
    setChapterSheet(null);
  }
});
