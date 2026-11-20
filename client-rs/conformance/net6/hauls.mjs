// The pickup feed's silver cards, off the real JS (ui/haulCards.js claimHauls, findHaul and haulWords): each claim's
// and find's answer as the cards it makes - key, count, tone, hold and the words the feed draws (the source, the balance,
// the day's bar). Writes hauls/hauls.json, read by crates/dfo-net/tests/net6_social.rs.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

export default async function hauls(dir) {
  const { claimHauls, findHaul, haulWords } = await import('../../../src/ui/haulCards.js');
  const claims = [
    ['raid', { marks: { struck: 30, balance: 1380, combat: { earned: 90, max: 150 } } }],
    ['gate', { marks: { struck: 50, balance: 12, combat: { earned: 150 } } }],
    ['serpent', { marks: { struck: 0, why: 'cap', balance: 400 } }],
    ['eg', { marks: { struck: 0, why: 'other' } }],
    ['star', { marks: { struck: '7', balance: 2_500_000 } }],
    ['gate', { marks: { struck: 12.9, combat: { earned: 30, max: 0 } }, deed: { struck: 25, guild: { name: 'Iron Order' } }, contracts: [{ pay: 40, tax: 1200, guild: { tag: 'ORD', name: 'Iron Order' }, contract: 'k-1' }, { pay: 5, guild: { name: 'Kin' } }, { pay: 0 }, { pay: 3, tax: 0 }, null] }],
    ['raid', { deed: { struck: 25 }, contracts: [{ pay: 9, guild: { tag: '', name: 7 }, contract: 42 }] }],
    ['nope', { marks: { struck: 3 } }],
    ['gate', null],
  ];
  const finds = [
    ['corpse', { struck: 3, balance: 103, today: { found: 9, max: 20 } }],
    ['pile', { struck: 1, today: { found: 1 } }],
    ['search', { struck: 4, balance: 1000, today: { found: 2.5 } }],
    ['gather', { struck: 5, balance: 77, today: { found: 30, max: 30 } }],
    ['gather', { struck: 0, balance: 77 }],
    ['other', { struck: 2 }],
  ];
  const card = (l) => ({ key: l.key, count: l.count, tone: l.tone ?? l.haul, hold: l.hold, words: haulWords(l) });
  const out = {
    claims: claims.map(([kind, data]) => ({ kind, data, cards: claimHauls(data, kind).map(card) })),
    finds: finds.map(([kind, found]) => ({ kind, found, cards: [findHaul(found, kind)].filter(Boolean).map(card) })),
  };
  writeFileSync(join(dir, 'hauls.json'), JSON.stringify(out, null, 1));
}
