// The HUD's one-off events off the real JS: the speech bubbles (net/chat.js ChatLog lines through ui/nameLayer.js
// bubbleLineOk and bubbleSaid), the pickup cards (ui/pickupFeed.js pickupEntry, and showPickups' rule that a piece new
// in Rare or better takes a banner instead), a claim's silver cards (ui/haulCards.js claimHauls), the honour keys
// (sdClaims.js, serpentClaims.js) and the loot banners' arrivals (systems/acquireWatch.js observe through
// ui/lootBanner.js bannerEntry). crates/dfo-net/tests/net5_events.rs replays each.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

export default async function (dir) {
  const { ChatLog } = await import('../../../src/net/chat.js');
  const { bubbleLineOk, bubbleSaid } = await import('../../../src/ui/nameLayer.js');
  const { pickupEntry } = await import('../../../src/ui/pickupFeed.js');
  const { claimHauls } = await import('../../../src/ui/haulCards.js');
  const { bannerEntry } = await import('../../../src/ui/lootBanner.js');
  const aw = await import('../../../src/systems/acquireWatch.js');
  const { SD_HONOUR_KEYS } = await import('../../../src/net/superDungeon/sdClaims.js');
  const { SERPENT_HONOUR_KEYS } = await import('../../../src/net/serpent/serpentClaims.js');
  const { ILIAC_CARD_TEMPLATE } = await import('../../../src/net/card/cardWorthLaw.js');

  // ── BUBBLES: a relay chat line (the session's own record) into the log, then the bubble's law ──
  const long = 'A '.repeat(48) + '👨‍👩‍👧‍👦 and then some more words';
  const relayLines = [
    { id: 'p2', name: 'Ada', text: 'hail', mine: false },
    { id: 'p1', name: 'Me', text: 'my own', mine: true },
    { id: 'p2', name: 'Ada', text: 'waves', mine: false, me: true },
    { id: 'p2', name: 'Ada', text: '  ((brb))', mine: false },
    { id: 'p2', name: 'Ada', text: '*draws her blade*', mine: false },
    { id: '', name: 'Nobody', text: 'no id', mine: false },
    { id: 'p3', name: 'Bran', text: '   ', mine: false },
    { id: 'p3', name: 'Bran', text: long, mine: false },
    { id: 'p3', name: 'Bran', text: 'x'.repeat(99) + '😀 end', mine: false },
  ];
  const log = new ChatLog({ now: () => 1000 });
  const bubbles = relayLines.map((relay) => {
    const line = log.push('world', relay);
    const said = line && bubbleLineOk(line) ? bubbleSaid(line.text) : '';
    return { relay, said: said || null };
  });

  // ── PICKUPS ──
  const gold = { group: 'Currency', templateIndex: 276, stackCount: 40 };
  const sword = { group: 'Weapons', templateIndex: 116, material: 0, rarity: 'magic' };
  const rare = { group: 'Weapons', templateIndex: 116, material: 2, rarity: 'rare' };
  const rareKnown = { ...rare, acquired: true };
  const plain = { group: 'UselessItems2', templateIndex: 1, name: 'Old Boot' };
  const takes = [[gold, 40], [sword, 1], [rare, 1], [rareKnown, 2], [plain, 3], [plain, 0], [sword, 2.7]];
  const pickups = takes.map(([item, count]) => {
    const fresh = aw.announces(item) && !aw.isAcquired(item);
    const e = fresh ? null : pickupEntry(item, count);
    return { item, count, card: e ? { name: e.name, rarity: e.rarity, count: e.count, gold: e.gold } : null };
  });

  // ── A CLAIM'S SILVER ──
  const claims = [
    { marks: { struck: 12, balance: 400 }, deed: { struck: 5, guild: { name: 'Hawks' } }, contracts: [{ pay: 3, tax: 1, guild: { tag: 'HK' } }, { pay: 0 }] },
    { marks: { struck: 0, why: 'cap' } },
    { marks: { struck: '7' }, titleNew: true, auraNew: false },
    { titleNew: true, auraNew: true },
    null,
  ].map((data) => ({ data, cards: claimHauls(data, 'raid').map((c) => (c.haul === 'silver' ? { count: c.count } : null)).filter(Boolean) }));

  // ── LOOT BANNERS: frames of a pack the watcher reads (a load, a find, a card's stack rising) ──
  const card = (id, n = 1) => ({ group: 'UselessItems2', templateIndex: ILIAC_CARD_TEMPLATE, card: id, stackCount: n });
  const pack = [{ ...sword }, card('wereboar', 1)];
  const frames = [];
  const watch = aw.createAcquireWatch();
  const entity = { chargenDone: true, items: pack, wagonItems: [], bagItems: [] };
  const step = (what) => {
    // the frame's input: the lists as the watch finds them, the marks of the frames before on them
    const lists = JSON.parse(JSON.stringify([entity.items, entity.wagonItems, entity.bagItems]));
    const arrivals = watch.observe(entity).map((a) => bannerEntry(a)).filter(Boolean)
      .map((b) => ({ card: b.card, tier: b.tier, name: b.name, kicker: b.kicker, sub: b.sub, count: b.count }));
    frames.push({ what, lists, arrivals });
  };
  step('load');
  pack.push({ ...rare });
  step('a rare found');
  pack[1].stackCount = 3;
  step('the card rose by two');
  pack.push({ group: 'Weapons', templateIndex: 116, material: 4, rarity: 'legendary', exalted: true, stackCount: 2 });
  entity.wagonItems.push(card('dragonling', 1));
  step('a legendary and a new card in the wagon');
  step('nothing new');

  const out = { bubbles, pickups, claims, honour: { sd: SD_HONOUR_KEYS, serpent: SERPENT_HONOUR_KEYS }, frames };
  writeFileSync(join(dir, 'events.json'), JSON.stringify(out, null, 1));
}
