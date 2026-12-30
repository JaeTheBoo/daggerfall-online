// The affixes of the gathering tools: twenty of them, each on the tools it is for. A found tool rolls them by its rarity,
// a Legendary one is a named record filled to five, and no other gear holds one. While their switch is off, or with no
// word of it, no new tool has any and no door of loot adds one.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { setNewAffixBook } from '../../src/net/newAffixSwitch.js';
import { createForagingItem } from '../../src/systems/foraging/foragingInstall.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { gemListsFor, gemPlaceKey } from '../../src/systems/loot/gemAffixes.js';
import {
  AFFIX_IDS,
  AFFIX_KINDS,
  AFFIX_RANGES,
  affixLabel,
  applyRarity,
  drawWeight,
  honeAffix,
  honeableLines,
  kindGoesOn,
  legendariesFor,
  rarityOf,
  reforgeAffix,
  reforgeableLines,
  rollFinalFinds,
  rollLootRarity,
  uniqueFindChance,
  uniqueFinds,
  validAffix,
} from '../../src/systems/loot/lootRarity.js';
import { registerToolFind } from '../../src/systems/loot/toolFinds.js';
import {
  TOOL_KINDS,
  TOOL_LEGENDARIES,
  TOOL_NAMES,
  TOOL_RANGES,
  TOOL_WORTH,
} from '../../src/systems/loot/toolAffixes.js';
import { marketAffixLines } from '../../src/net/marketAffixLaw.js';
import { seededRng } from '../../src/systems/wind/wind.js';

const TOOLS = Object.entries(GATHERING_TOOL);
const open = (tools = true) => setNewAffixBook({ newAffixesOpen: () => true, toolAffixesOpen: () => tools });
afterEach(() => setNewAffixBook(null));
const kindsOf = (templateIndex) =>
  Object.keys(TOOL_KINDS).filter((id) => kindGoesOn(id, { group: 'UselessItems2', templateIndex }));
const places = (item) => item.affixes.map(gemPlaceKey);

test('twenty affixes, each on the tools it is for', () => {
  const lines = marketAffixLines().filter((line) => line.id in TOOL_KINDS);
  assert.equal(lines.length, 20);
  assert.equal(new Set(lines.map((line) => line.name)).size, 20, 'each has a name of its own');
  for (const [name, template] of TOOLS) {
    const every = ['toolGatherer', 'toolSpawns', 'steadyHand', 'quickWork', 'longWear'];
    for (const id of every) assert.ok(kindsOf(template).includes(id), `${name} has ${id}`);
    assert.equal(kindsOf(template).includes('keenEye'), name !== 'SkinningKnife');
    assert.equal(kindsOf(template).includes('toolYield'), name !== 'PickAxe');
    assert.equal(kindsOf(template).includes('toolFinds'), name !== 'PickAxe');
    assert.equal(kindsOf(template).includes('gemQuality'), name === 'PickAxe');
    assert.equal(kindsOf(template).includes('regrowth'), ['WoodAxe', 'Sickle', 'Basket'].includes(name));
    assert.equal(kindsOf(template).includes('shoal'), name === 'FishingNet');
    assert.equal(kindsOf(template).includes('butchersCut'), name === 'SkinningKnife');
  }
  assert.equal(kindsOf(GATHERING_TOOL.WoodAxe).length, 9);
  assert.equal(kindsOf(GATHERING_TOOL.PickAxe).length, 12, 'its four type finds are one kind');
  assert.equal(kindsOf(GATHERING_TOOL.SkinningKnife).length, 8);
  assert.equal(kindsOf(1606).length, 0, 'a Spade gathers nothing');
  for (const id of Object.keys(TOOL_KINDS)) {
    assert.ok(id in TOOL_RANGES && id in TOOL_WORTH && id in TOOL_NAMES, id);
    for (const group of ['Weapons', 'Armor', 'Jewellery', 'MensClothing'])
      assert.equal(AFFIX_KINDS[id].groups.includes(group), false);
  }
});

test('every affix reads as a sentence with its number', () => {
  for (const id of Object.keys(TOOL_KINDS)) {
    for (const param of TOOL_KINDS[id].params ?? [undefined]) {
      const affix = { id, ...(param ? { param } : {}), value: AFFIX_RANGES[id].legendary[1] };
      assert.ok(validAffix(affix), id);
      assert.ok(affixLabel(affix).includes(String(affix.value)), id);
    }
  }
});

test('a found tool has its rarity’s count of affixes, none twice, one type find at most, and the law finds nothing', () => {
  open();
  const rolls = seededRng(907);
  for (const [name, template] of TOOLS) {
    for (const [tier, least, most] of [
      ['magic', 1, 2],
      ['rare', 3, 4],
      ['legendary', 5, 5],
    ]) {
      for (let i = 0; i < 60; i += 1) {
        const tool = applyRarity(createForagingItem(template), tier, rolls);
        assert.equal(rarityOf(tool), tier);
        assert.ok(
          tool.affixes.length >= least && tool.affixes.length <= most,
          `${name} ${tier}: ${tool.affixes.length}`,
        );
        assert.equal(new Set(places(tool)).size, tool.affixes.length, JSON.stringify(tool.affixes));
        for (const affix of tool.affixes) {
          const [low, high] = AFFIX_RANGES[affix.id][tier];
          assert.ok(affix.value >= low && affix.value <= high && kindGoesOn(affix.id, tool), JSON.stringify(affix));
        }
        assert.equal(tool.enchantments?.length ?? 0, 0, 'a tool has no enchantment, so it is known at once');
        assert.equal(
          tier === 'legendary' ? tool.name : null,
          tier === 'legendary' ? legendariesFor(tool)[0].name : null,
        );
        assert.deepEqual(itemFindings(JSON.parse(JSON.stringify(tool))), []);
      }
    }
  }
});

test('the four affixes that ease the work roll half as often, and the four type finds together as often as one', () => {
  open();
  const pick = createForagingItem(GATHERING_TOOL.PickAxe);
  for (const id of ['steadyHand', 'quickWork', 'longWear', 'keenEye']) assert.equal(drawWeight(id, pick), 0.5);
  for (const id of ['oreYield', 'deepVeins', 'gemYield', 'gemTypeFind', 'toolSpawns'])
    assert.equal(drawWeight(id, pick), 1);
  assert.equal(drawWeight('gemTypeFind', pick, [{ id: 'gemTypeFind', param: 'weapon', value: 20 }]), 0);
});

test('each named tool is its record and two more, inside the Legendary ranges', () => {
  assert.equal(TOOL_LEGENDARIES.length, TOOLS.length);
  for (const [name, template] of TOOLS) {
    const [record, ...others] = legendariesFor({ group: 'UselessItems2', templateIndex: template });
    assert.ok(record && !others.length, name);
    assert.equal(record.affixes.length, 3);
    for (const affix of record.affixes) {
      const [low, high] = AFFIX_RANGES[affix.id].legendary;
      assert.ok(
        affix.value >= low &&
          affix.value <= high &&
          kindGoesOn(affix.id, { group: 'UselessItems2', templateIndex: template }),
      );
    }
  }
});

test('the law refuses a tool with what no roll gives it', () => {
  open();
  const rare = () => applyRarity(createForagingItem(GATHERING_TOOL.PickAxe), 'rare', seededRng(3));
  const broken = (change) => {
    const tool = rare();
    change(tool);
    return itemFindings(JSON.parse(JSON.stringify(tool)));
  };
  assert.deepEqual(
    broken(() => {}),
    [],
  );
  assert.deepEqual(
    broken((tool) => {
      tool.affixes = [...tool.affixes, tool.affixes[0], tool.affixes[1]];
    }),
    ['affixes'],
  );
  assert.deepEqual(
    broken((tool) => {
      tool.affixes[0] = { id: 'shoal', value: 40 };
    }),
    ['affixes'],
  );
  assert.deepEqual(
    broken((tool) => {
      tool.affixes = [
        { id: 'oreYield', value: 20 },
        { id: 'gemYield', value: 20 },
        { id: 'deepVeins', value: 20 },
      ];
    }),
    ['affixes'],
  );
  assert.deepEqual(
    broken((tool) => {
      tool.affixes = [
        { id: 'gemTypeFind', param: 'weapon', value: 30 },
        { id: 'gemTypeFind', param: 'armour', value: 30 },
        { id: 'gemYield', value: 20 },
      ];
    }),
    ['affixes'],
  );
  assert.deepEqual(
    broken((tool) => {
      tool.enchantments = [{ type: 0, param: 7 }];
    }).includes('enchantments'),
    true,
  );
  assert.deepEqual(
    broken((tool) => {
      tool.chaos = ['overcharged'];
    }),
    ['rarity'],
  );
  assert.deepEqual(
    broken((tool) => {
      tool.rarity = 'legendary';
      tool.legendary = 'wyrmbane';
    }),
    ['legendary'],
  );
  const spade = { ...createForagingItem(1606), rarity: 'magic', affixes: [{ id: 'quickWork', value: 8 }] };
  assert.deepEqual(itemFindings(spade), ['rarity']);
});

test('a reroll gives a found tool another affix of its own, and a hone raises one', () => {
  open();
  const rolls = seededRng(41);
  for (let i = 0; i < 80; i += 1) {
    const tool = applyRarity(createForagingItem(TOOLS[i % TOOLS.length][1]), 'rare', rolls);
    const at = reforgeableLines(tool)[0];
    const before = tool.affixes[at].id;
    assert.ok(reforgeAffix(tool, at, rolls));
    assert.notEqual(tool.affixes[at].id, before);
    const line = honeableLines(tool)[0];
    if (line !== undefined) assert.ok(honeAffix(tool, line, rolls));
    assert.deepEqual(itemFindings(JSON.parse(JSON.stringify(tool))), []);
  }
});

test('a door of loot adds a tool now and then, at least Magic, and none while the switch is off', () => {
  registerToolFind(createForagingItem);
  const find = uniqueFinds().find((row) => row.id === 'gatheringTool');
  const source = { kind: 'corpse', tier: 10, luck: 50, rollerLevel: 40 };
  assert.equal(uniqueFindChance(find, source), 0, 'with no word of the switch there is no chance');
  open(false);
  assert.equal(uniqueFindChance(find, source), 0);
  open();
  assert.ok(uniqueFindChance(find, source) > 0);
  assert.ok(uniqueFindChance(find, { ...source, tier: 21, boss: true }) <= 15);
  const rolls = seededRng(12);
  const found = Array.from({ length: 6000 }, () => rollFinalFinds(source, rolls))
    .flat()
    .filter((item) => item.group === 'UselessItems2' && item.rarity);
  assert.ok(found.length > 20 && found.length < 120, String(found.length));
  assert.equal(new Set(found.map((tool) => tool.templateIndex)).size, TOOLS.length);
  assert.ok(found.some((tool) => tool.rarity === 'rare'));
  for (const tool of found) assert.deepEqual(itemFindings(JSON.parse(JSON.stringify(tool))), []);
});

test('no other door promotes a tool, and other gear never rolls a tool’s affix', () => {
  open();
  const rolls = seededRng(5);
  const tool = createForagingItem(GATHERING_TOOL.Sickle);
  rollLootRarity([tool], { kind: 'pile', tier: 21, rollerLevel: 60 }, { rolls });
  assert.equal(tool.rarity, undefined);
  for (let i = 0; i < 200; i += 1) {
    const ring = applyRarity({ group: 'Jewellery', templateIndex: 135, name: 'Ring' }, 'rare', rolls);
    assert.equal(
      ring.affixes.some((affix) => affix.id in TOOL_KINDS),
      false,
    );
  }
  assert.ok(AFFIX_IDS.includes('regrowth'));
});

test('each gem gives a tool what the crafting screen says', () => {
  const ids = (template) =>
    Object.fromEntries(
      Object.entries(gemListsFor({ group: 'UselessItems2', templateIndex: template })).map(
        ([gem, { common, prized }]) => {
          assert.equal(prized.length, 0);
          return [gem, common.map((entry) => entry.id)];
        },
      ),
    );
  assert.deepEqual(ids(GATHERING_TOOL.WoodAxe), {
    ruby: ['quickWork'],
    sapphire: ['keenEye'],
    emerald: ['regrowth'],
    diamond: ['longWear'],
    jade: ['steadyHand'],
    turquoise: ['toolGatherer'],
    malachite: ['toolYield'],
    amber: ['toolFinds', 'toolSpawns'],
  });
  assert.deepEqual(ids(GATHERING_TOOL.SkinningKnife).sapphire, ['toolFinds']);
  assert.deepEqual(ids(GATHERING_TOOL.SkinningKnife).emerald, ['butchersCut']);
  assert.deepEqual(ids(GATHERING_TOOL.FishingNet).emerald, ['shoal']);
  const pick = ids(GATHERING_TOOL.PickAxe);
  assert.deepEqual(pick.emerald, ['gemYield']);
  assert.deepEqual(pick.diamond, ['longWear', 'gemQuality']);
  assert.deepEqual(pick.malachite, ['oreYield', 'deepVeins']);
  assert.deepEqual(new Set(pick.amber), new Set(['toolSpawns', 'unknownGemFind', 'gemTypeFind']));
  assert.equal(gemListsFor({ group: 'UselessItems2', templateIndex: 1606 }), null);
});
