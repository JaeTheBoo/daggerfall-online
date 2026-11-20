// What a craft pays, said where it is earned (crates/dfo-scenerules src/ui/top/craft_xp_words.rs). Each recipe's
// facts are recipeLaw.js's own, passed beside it.
import { capLine, limitRuleLine, craftXpLine, craftXpText, paidXp } from '../../../src/ui/craftXpWords.js';
import { RECIPES, counterMade, firstCraftXp, firstCraftPays } from '../../../src/net/recipeLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const facts = (r) => ({ tier: r.tier, counter_made: counterMade(r), first_xp: firstCraftXp(r, true), first_pays: firstCraftPays(r) });
const plain = RECIPES.filter((r) => !counterMade(r));
const cloth = RECIPES.filter(counterMade);
const picks = [plain[0], plain[7], plain[plain.length - 1], plain[Math.floor(plain.length / 2)], cloth[0], cloth[cloth.length - 1]];
const pays = [
  {}, { pct: 12 }, { pct: -10 }, { limit: { cap: 1, room: 0, by: ['building', 'provisioning'], rank: 50 } },
  { limit: { cap: 1, room: 9, by: ['smithing', 'outfitting', 'building'], rank: 50 }, pct: 5 }, { limit: { cap: 1, room: 0, by: [], rank: 100 } },
  { limit: { cap: 1, room: 5000, by: ['building'], rank: 50 } }, { limit: { cap: 1, room: 3, by: [], rank: 100 } },
];
for (const r of picks)
  for (const rank of [1, 30, 75])
    for (const pay of pays)
      for (const [silver, owed] of [[0, null], [0, true], [0, false], [4, null], [2, true]])
        c.add('craftXpLine', [facts(r), rank, 'Smithing', pay, silver, owed], craftXpLine(r, rank, 'Smithing', pay, silver, owed));
for (const pay of pays) for (const most of [0, 5, 100]) c.add('capLine', ['Building', pay, most], capLine('Building', pay, most));
for (const past of [[], ['smithing'], ['smithing', 'building'], ['smithing', 'building', 'outfitting']]) c.add('limitRuleLine', [past], limitRuleLine(past));
for (const pay of pays) for (const xp of [0, 40, 1000]) c.add('paidXp', [xp, pay], paidXp(xp, pay));
const datas = [null, { master: true }, { xp: 40 }, { xp: '12' }, { xp: 40, first: true }, { xp: 40, first: true, firstPaid: false }, { xp: 40, first: true, firstPaid: true }];
for (const r of [null, picks[0], picks[4]])
  for (const d of datas)
    for (const limit of [null, { room: 0, by: ['building'], rank: 50 }, { room: 0, by: [], rank: 100 }, { room: 5, by: [] }])
      c.add('craftXpText', [r && facts(r), d, limit], craftXpText(r, d, 'Outfitting', limit));
console.log(`scenerules ui_top_craft: ${c.write('ui_top_craft.json')} cases`);
