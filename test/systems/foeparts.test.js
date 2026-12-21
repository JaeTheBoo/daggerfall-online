// Every foe carries its own part (src/systems/loot/foeParts.js): each kind's parts at their rarity's chance, a boss's
// twice that to 50, Gravetar on Skyrim's ground alone, and a herb of the ground by the kind's chance. Every die rolls,
// whatever it finds, so what rolls after it is the same.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  FOE_PARTS,
  FOE_BOSSES,
  PART_CHANCE_BY_TIER,
  BOSS_PART_MOST,
  HERB_CHANCE,
  foeHerbChance,
  partChance,
  partFoundIn,
  herbFind,
  groundHerb,
  rollFoeFinds,
  carryFoeFinds,
} from '../../src/systems/loot/foeParts.js';
import { MOBILE_TYPES as M } from '../../src/characters/mobile/mobileTypes.js';
import { EXPANSION_KINDS as X } from '../../src/systems/foeLoreNames.js';
import { DWARVEN_DRAGON_ID } from '../../src/characters/dwarvenDragonId.js';
import { mixIngredientOf } from '../../src/net/mixLaw.js';
import { regionOfTheatre, REGION_RACES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { findGroupOf } from '../../src/systems/loot/foeParts.js';
import { PILE_INGREDIENTS, GRANDMASTER_HOMES } from '../../src/systems/loot/dungeonFinds.js';
import { HERB_KEYS } from '../../src/net/professionLaw.js';
import { GROUP_TEMPLATE_INDICES } from '../../src/systems/item/itemTemplatesData.js';
import { templateGroups } from '../../src/systems/item/itemLaw.js';
import { graph } from '../importGraph.mjs';

/** Each foe's parts and their chances, as the design's table gives them. */
const DESIGN = {
  [M.Rat]: "Rat Meat 40",
  [M.Imp]: "Daedra's Heart 5",
  [M.GiantBat]: 'Small Tooth 40',
  [M.GrizzlyBear]: 'Big Tooth 40',
  [M.SabertoothTiger]: 'Big Tooth 40',
  [M.Spider]: "Spider's Venom 25",
  [M.Orc]: "Orc's Blood 25",
  [M.Centaur]: 'Nymph Hair 15',
  [M.Werewolf]: "Werewolf's Blood 25",
  [M.Nymph]: 'Nymph Hair 15',
  [M.Slaughterfish]: 'Small Tooth 40',
  [M.OrcSergeant]: "Orc's Blood 25",
  [M.Harpy]: "Gryphon's Feather 15",
  [M.Wereboar]: "Wereboar's Tusk 25",
  [M.SkeletalWarrior]: 'Bonemeal 40, Gravetar 15',
  [M.Giant]: "Giant's Blood 15",
  [M.Zombie]: "Gravedust 40, Ghoul's Tongue 25",
  [M.Ghost]: 'Ectoplasm 25',
  [M.Mummy]: 'Mummy Wrappings 25, Gravedust 40',
  [M.GiantScorpion]: 'Giant Scorpion Stinger 25',
  [M.OrcShaman]: "Orc's Blood 25",
  [M.Gargoyle]: 'Lodestone 25',
  [M.Wraith]: 'Wraith Essence 15',
  [M.OrcWarlord]: "Orc's Blood 50",
  [M.FrostDaedra]: "Frost Salts 10, Daedra's Heart 5",
  [M.FireDaedra]: "Fire Salts 10, Daedra's Heart 5",
  [M.Daedroth]: "Daedra Skin 10, Daedra's Heart 5",
  [M.Vampire]: 'Vampire Dust 5',
  [M.DaedraSeducer]: "Void Salts 5, Daedra's Heart 5",
  [M.VampireAncient]: 'Vampire Dust 10',
  [M.DaedraLord]: "Daedra's Heart 10, Void Salts 10",
  [M.Lich]: 'Lich Dust 5, Ectoplasm 25',
  [M.AncientLich]: 'Lich Dust 10, Ectoplasm 50',
  [M.Dragonling]: "Fairy Dragon's Scales 15",
  [M.Dragonling_Alternate]: "Fairy Dragon's Scales 15",
  [M.FireAtronach]: 'Fire Salts 10',
  [M.IronAtronach]: 'Iron 40',
  [M.FleshAtronach]: 'Ichor 25',
  [M.IceAtronach]: 'Frost Salts 10',
  [M.Dreugh]: 'Dreugh Wax 10',
  [M.Lamia]: 'Snake Venom 40',
  [X.Homunculus]: "Daedra's Heart 5",
  [X.Bat]: 'Small Tooth 40',
  [X.Medusa]: 'Gorgon Snake 15',
  [X.Wolf]: 'Medium Tooth 40',
  [X.SnowWolf]: 'Medium Tooth 40',
  [X.HellHound]: 'Fire Salts 10',
  [X.Grotesque]: 'Lodestone 25',
  [X.SkeletalSoldier]: 'Bonemeal 40, Gravetar 15',
  [X.Dog]: 'Medium Tooth 40',
  [X.Nymph]: 'Nymph Hair 15',
  [X.Minotaur]: 'Ivory 25',
  [X.IronGolem]: 'Iron 40',
  [X.BloodSpider]: "Spider's Venom 25",
  [X.Troll]: "Troll's Blood 15",
  [X.GloomWraith]: 'Wraith Essence 15',
  [X.FadedGhost]: 'Ectoplasm 25',
  [X.VengefulKingLysandus]: 'Ectoplasm 50, Wraith Essence 30',
  [X.FireDaemon]: "Fire Salts 10, Daedra's Heart 5",
  [X.Ghoul]: "Ghoul's Tongue 25",
  [X.Boar]: 'Medium Tooth 40',
  [X.LandDreugh]: 'Dreugh Wax 10',
  [X.MountainLion]: 'Big Tooth 40',
  [X.Mudcrab]: 'Crab Meat 40',
  [X.Ogre]: 'Big Tooth 40',
  [X.WillOWisp]: 'Ectoplasm 25',
  [X.IceGolem]: 'Frost Salts 10',
  [X.DremoraChurl]: "Daedra's Heart 5",
  [X.StoneGolem]: 'Lodestone 25',
  [X.DireGhoul]: "Ghoul's Tongue 25",
  [X.Scamp]: 'Scamp Skin 25',
  [X.CenturionSphere]: 'Scrap Metal 15',
  [X.SteamCenturion]: 'Scrap Metal 15',
  [X.NecromancerAcolyte]: 'Bonemeal 40',
  [X.NecromancerGlaivier]: 'Bonemeal 40',
  [X.NecromancerAssassin]: 'Bonemeal 40',
  [DWARVEN_DRAGON_ID]: 'Scrap Metal 30',
};

const SKYRIM = regionOfTheatre(3);
const MORROWIND = regionOfTheatre(4);
/** A Bay region of each side: a Breton one's plants are the first group's, a Redguard one's the second's. */
const BRETON = REGION_RACES.findIndex((race, region) => region < BAY_REGION_COUNT && race !== 1);
const REDGUARD = REGION_RACES.findIndex((race, region) => region < BAY_REGION_COUNT && race === 1);
/** Red Berries: a plant of both of DFU's groups. Corkbulb Root: a new herb. */
const RED_BERRIES = 16;
const CORKBULB = 745;

/** Dice that answer `values` in turn, then the last again; `count()` says how many were rolled. @param {number[]} values */
function dice(...values) {
  let n = 0;
  const rolls = () => values[Math.min(n++, values.length - 1)];
  return Object.assign(rolls, { count: () => n });
}

test("every foe's own parts are the design's, each at its rarity's chance, a boss's doubled to 50 (mutants: a part dropped or moved; a chance off its tier; a boss not doubled; the cap gone)", () => {
  const shown = Object.fromEntries(
    [...FOE_PARTS].map(([kind, parts]) => [kind, parts.map((part) => `${mixIngredientOf(part)?.name} ${partChance(part, kind)}`).join(', ')]),
  );
  assert.deepEqual(shown, DESIGN);
  assert.deepEqual(PART_CHANCE_BY_TIER, [40, 25, 15, 10, 5]);
  // a boss with a Common part is held at the most
  assert.equal(partChance(728, M.OrcWarlord), BOSS_PART_MOST);
  assert.equal(partChance(728, M.Rat), 40);
  assert.equal(FOE_BOSSES.size, 6);
  // people carry no part of their own, nor does the Spriggan
  for (const kind of [M.Mage, M.Knight, M.Healer, X.Goblin, X.Druid, M.Spriggan]) assert.equal(FOE_PARTS.has(kind), false, String(kind));
});

test("a herb is carried by spirits of the wild 25, its folk 10, other people, Orcs and Goblins 2, and no beast, dead, Daedra or construct (mutants: a kind moved; people left out)", () => {
  assert.deepEqual(HERB_CHANCE, { spirit: 25, wild: 10, people: 2 });
  const chances = (kinds) => kinds.map((kind) => foeHerbChance(kind));
  assert.deepEqual(chances([M.Spriggan, M.Nymph, X.Nymph, X.WillOWisp]), [25, 25, 25, 25]);
  assert.deepEqual(chances([M.Healer, M.Ranger, X.Druid, X.RogueDruid, X.WitchDefender, M.OrcShaman, M.Centaur, X.LizardMan, X.LizardWarrior]), Array(9).fill(10));
  assert.deepEqual(chances([M.Orc, M.OrcSergeant, M.OrcWarlord, X.Goblin, M.Mage, M.Knight_CityWatch, X.NecromancerAcolyte, X.ArcherRider]), Array(8).fill(2));
  assert.deepEqual(chances([M.Rat, X.Wolf, M.Zombie, M.Lich, M.Daedroth, M.IronAtronach, X.CenturionSphere, DWARVEN_DRAGON_ID]), Array(8).fill(0));
});

test('Gravetar is found on Skyrim\'s ground alone, every other part anywhere (mutants: the province unread; another province taken)', () => {
  assert.equal(partFoundIn(734, SKYRIM), true);
  for (const region of [BRETON, MORROWIND, null]) assert.equal(partFoundIn(734, region), false, String(region));
  for (const region of [BRETON, MORROWIND, SKYRIM, null]) assert.equal(partFoundIn(720, region), true, String(region));
});

test("a body's finds: each part on its own die, then a herb's die and its draw; every die rolls whatever it finds (mutants: a die skipped on a miss; the herb drawn without its die; the ground's region unread)", () => {
  const skyrim = { herbs: [{ herb: CORKBULB, tier: 1, weight: 1 }], region: SKYRIM };
  const warrior = dice(0);
  assert.deepEqual(rollFoeFinds(M.SkeletalWarrior, skyrim, warrior).map((find) => find.templateIndex), [720, 734]);
  assert.equal(warrior.count(), 2, 'two parts, no herb');
  const bay = dice(0);
  assert.deepEqual(rollFoeFinds(M.SkeletalWarrior, { herbs: null, region: BRETON }, bay).map((find) => find.templateIndex), [720], 'Gravetar rolled, and not found off Skyrim');
  assert.equal(bay.count(), 2);
  const missed = dice(0.999);
  assert.deepEqual(rollFoeFinds(M.Orc, skyrim, missed), []);
  assert.equal(missed.count(), 3, "the Orc's blood, its herb and the herb's draw");
  const orc = dice(0.1, 0.01, 0.5);
  assert.deepEqual(rollFoeFinds(M.Orc, skyrim, orc), [{ group: 'CreatureIngredients1', templateIndex: 61 }, { group: 'UselessItems2', templateIndex: CORKBULB }]);
  // a herb carried on ground that grows none, or with no ground, is no find; its dice still roll
  for (const ground of [{ herbs: [], region: SKYRIM }, null]) {
    const sprite = dice(0);
    assert.deepEqual(rollFoeFinds(M.Spriggan, ground, sprite), []);
    assert.equal(sprite.count(), 2);
  }
  // a part's die over its chance finds nothing: a Lich's dust at 5 in 100
  assert.deepEqual(rollFoeFinds(M.Lich, null, dice(0.05, 0.249)).map((find) => find.templateIndex), [39]);
});

test("a herb find is a Daggerfall plant in its one group, as a patch gives it, and any other herb in its template's (mutants: a new herb in a plant's group)", () => {
  assert.deepEqual(herbFind(RED_BERRIES, BRETON), { group: 'PlantIngredients1', templateIndex: RED_BERRIES });
  assert.deepEqual(herbFind(RED_BERRIES, REDGUARD), { group: 'PlantIngredients1', templateIndex: RED_BERRIES }, 'one ingredient north and south');
  assert.deepEqual(herbFind(CORKBULB, MORROWIND), { group: 'UselessItems2', templateIndex: CORKBULB });
  const herbs = [{ herb: RED_BERRIES, tier: 1, weight: 1 }, { herb: CORKBULB, tier: 5, weight: 1 }];
  assert.equal(groundHerb({ herbs, region: BRETON }, () => 0)?.templateIndex, RED_BERRIES, 'the draw by rarity: the Common first');
  assert.equal(groundHerb({ herbs, region: BRETON }, () => 0.999)?.templateIndex, CORKBULB);
  assert.equal(groundHerb(null, () => 0), null);
});

test("a body's finds come after its cap, and the cap grows by them, so none is cut and a player's bonus keeps its room (mutants: the cap left; the finds unminted)", () => {
  const body = { items: [{ group: 'Currency', templateIndex: 276, stackCount: 5 }], lootCap: 3 };
  const added = carryFoeFinds(body, M.Rat, null, () => 0);
  assert.equal(added.length, 1);
  assert.equal(body.items.length, 2);
  assert.equal(body.lootCap, 4);
  assert.equal(added[0].name, 'Rat Meat', 'minted with its template\'s name');
  assert.ok(added[0].value > 0, 'and its value');
  const uncapped = { items: [] };
  carryFoeFinds(uncapped, M.Rat, null, () => 0);
  assert.equal('lootCap' in uncapped, false, 'a body with no cap gets none');
});

test('a find is minted in the group the item law reads for its template, and no find loads the law', () => {
  const templates = new Set([
    ...[...FOE_PARTS.values()].flat(),
    ...PILE_INGREDIENTS.map((p) => p.template),
    ...GRANDMASTER_HOMES.values(),
    ...HERB_KEYS.map((key) => Number(key.slice('herb:'.length))),
    ...GROUP_TEMPLATE_INDICES.PlantIngredients1,
    ...GROUP_TEMPLATE_INDICES.PlantIngredients2,
  ]);
  assert.ok(templates.size > 100, `every template a find gives (${templates.size})`);
  for (const t of templates) assert.equal(findGroupOf(t), templateGroups(t)[0], `template ${t}`);
  // the law registers itself on the wire as it loads, so a module under the hosts that loads it changes what a
  // record must be wherever that module goes
  for (const entry of ['src/systems/loot/foeParts.js', 'src/systems/loot/dungeonFinds.js']) {
    assert.equal(graph(entry).includes('src/systems/item/itemLaw.js'), false, `${entry} loads the item law`);
  }
});
