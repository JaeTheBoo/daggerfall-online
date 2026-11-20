// ayleidStones.js against crates/dfo-rulesd systems::ayleid_stones: the two stones used, stacks spent, worn pieces mended.
import { useWelkyndStone, useVarlaStone, WELKYND_STONE_TEMPLATE, VARLA_STONE_TEMPLATE } from '../../../src/systems/ayleidStones.js';
import { rulesdCases } from './cases.mjs';

const c = rulesdCases();
const ench = [{ type: 1, param: 2 }];
const wornSets = [
  [],
  [{ enchantments: ench, maxCondition: 100, currentCondition: 40 }, { maxCondition: 100, currentCondition: 10 }],
  [{ customEnchantments: [{ e: 1 }], maxCondition: 50 }, null, { enchantments: ench, maxCondition: 50, currentCondition: 50 }],
  [{ enchantments: ench, maxCondition: '80', currentCondition: 3 }, { enchantments: ench, maxCondition: 80, currentCondition: null }, { enchantments: ench, maxCondition: 80, currentCondition: '7' }, { enchantments: [], maxCondition: 9, currentCondition: 1 }, { enchantments: ench, maxCondition: Infinity, currentCondition: 1 }],
];
const lists = (t) => [
  [{ templateIndex: t, stackCount: 3 }, { templateIndex: 9 }],
  [{ templateIndex: 9 }, { templateIndex: t }],
  [{ templateIndex: t, stackCount: '2' }],
];
for (const [li, mk] of [[0, lists(WELKYND_STONE_TEMPLATE)], [1, lists(VARLA_STONE_TEMPLATE)]].map(([i, l]) => [i, l]))
  for (let k = 0; k < mk.length; k++)
    for (const atIn of [true, false]) {
      if (li === 0)
        for (const ent of [null, { magicka: 10, maxMagicka: 50 }, { magicka: 50, maxMagicka: 50 }, { magicka: NaN, maxMagicka: '30' }, { maxMagicka: 0 }]) {
          const list = structuredClone(mk[k]);
          const at = list.findIndex((x) => x.templateIndex === WELKYND_STONE_TEMPLATE);
          const stone = atIn ? list[at] : structuredClone(list[at]);
          const e = ent && { ...ent };
          const r = useWelkyndStone(stone, list, e);
          c.add('welkynd', [mk[k], atIn ? at : null, ent], { text: r.text, list, stone, magicka: e?.magicka ?? null });
        }
      else
        for (let w = 0; w <= wornSets.length; w++) {
          const list = structuredClone(mk[k]);
          const at = list.findIndex((x) => x.templateIndex === VARLA_STONE_TEMPLATE);
          const stone = atIn ? list[at] : structuredClone(list[at]);
          const worn = w === wornSets.length ? null : structuredClone(wornSets[w]);
          const r = useVarlaStone(stone, list, worn && { equip: { slots: worn } });
          c.add('varla', [mk[k], atIn ? at : null, w === wornSets.length ? null : wornSets[w]], { text: r.text, list, stone, worn });
        }
    }
console.log(`sys_ayleid_stones: ${c.write('sys_ayleid_stones.json')} cases`);
