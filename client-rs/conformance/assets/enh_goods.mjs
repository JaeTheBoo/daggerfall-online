// The goods screens' pure words and tables, run through the JS that owns them: src/ui/enhanced/enhancedInventory.js,
// enhancedCharSheet.js, enhancedTrade.js, enhancedShop.js, enhancedMerchantPanel.js and enhancedArt.js. The crate dfo-ui-enhanced's
// tests/goods.rs matches these. Inputs are fixed cases; no ARENA2 is read.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

export default async function () {
  const inv = await import('../../../src/ui/enhanced/enhancedInventory.js');
  const sheet = await import('../../../src/ui/enhanced/enhancedCharSheet.js');
  const trade = await import('../../../src/ui/enhanced/enhancedTrade.js');
  const shop = await import('../../../src/ui/enhanced/enhancedShop.js');
  const merchant = await import('../../../src/ui/enhanced/enhancedMerchantPanel.js');
  const art = await import('../../../src/ui/enhanced/enhancedArt.js');
  const icons = await import('../../../src/ui/spell/spellIcons.js');
  const names = ['Ruby Ring', 'Iron Dagger'];
  const counts = [0, 1, 2, 7, 1000];
  const flow = (o) => ({ stage: 'in', account: { handle: 'aldric' }, shop: { on: true, wares: [] }, ...o });
  const row = { id: 'w', sale: true, price: 750, deal: true };
  const ware = { id: 'w', kind: 'aura', key: 'x', price: 1000, cents: 0 };
  const flows = {
    afford: flow({ shop: { on: true, wares: [row] }, aurum: { open: true, balance: 900 } }),
    short: flow({ shop: { on: true, wares: [row] }, aurum: { open: true, balance: 600 } }),
    held: flow({ shop: { on: true, wares: [{ ...row, held: true }] } }),
    gone: flow({ shop: { on: true, wares: [{ ...row, sale: false }] }, aurum: { open: true, balance: 0 } }),
    shut: flow({ shop: { on: true, wares: [row] }, aurum: { open: false, balance: 0 } }),
    noCard: flow({ shop: null }),
    guest: flow({ account: {} }),
    out: { stage: 'out' },
    loading: { stage: 'loading' },
  };
  const now = Date.UTC(2026, 10, 13, 12, 0, 0);
  return {
    lightSlot: inv.LIGHT_SLOT,
    slotMap: Object.entries(inv.SLOT_MAP).map(([k, s]) => [Number(k), s.x, s.y, s.label, !!s.off, !!s.hidden]),
    remoteTitle: inv.REMOTE_TITLE,
    stowLabel: inv.STOW_LABEL,
    shiftStowHint: inv.SHIFT_STOW_HINT,
    lootOneColumn: inv.LOOT_ONE_COLUMN,
    wearWornPct: inv.WEAR_WORN_PCT,
    linked: [inv.LINKED_TEXT, inv.NOT_LINKED_TEXT],
    plural: counts.map((n) => [n, inv.plural(n, 'item')]),
    statSuffix: [
      [{ damage: '3 - 18', hands: 'Two-handed' }, null],
      [{ armour: '+5' }, null],
      [{}, null],
    ].map(([l]) => [l.damage ?? null, l.armour ?? null, l.hands ?? null, inv.itemStatSuffix(l)]),
    salvage: names.flatMap((n) =>
      [1, 5].map((k) => ({
        name: n,
        n: k,
        ask: inv.SALVAGE_ASK(n, k),
        line: inv.SALVAGED_LINE(n, k),
        gems: inv.SALVAGE_GEMS(n),
        classic: inv.SALVAGE_CLASSIC(n),
      })),
    ),
    batch: {
      label: inv.BATCH_LABEL,
      hint: inv.BATCH_HINT,
      shown: inv.BATCH_NAMES_SHOWN,
      sweeps: inv.BATCH_SWEEPS.map(([w]) => w()),
      cases: [
        [1, 1, 0],
        [3, 12, 0],
        [4, 9, 1],
        [5, 10, 2],
      ].map(([n, s, kept]) => ({ n, s, kept, count: inv.BATCH_COUNT(n, s), ask: inv.BATCH_ASK(n, s), done: inv.BATCH_DONE(n, s, kept) })),
      refusals: ['locked', 'gems', 'classic', 'worn', 'bound', 'quest', 'gilded', 'artifact', 'other'].map((why) => [
        why,
        inv.batchRefusal('Ruby Ring', why),
      ]),
    },
    skillGroups: sheet.SKILL_GROUPS,
    trade: {
      ownHead: trade.TRADE_OWN_HEAD,
      goldWord: trade.TRADE_GOLD_WORD,
      viewWords: [trade.TRADE_VIEW_WORDS.list, trade.TRADE_VIEW_WORDS.grid],
      gold: [0, 1, 1234.4, 1234567, -5].map((n) => [n, trade.tradeGoldText(n)]),
      count: counts.map((n) => [n, trade.tradeCountText(n)]),
      titles: ['Buy', 'Sell', 'SellMagic', 'Repair', 'Identify'].map((m) => [m, trade.TRADE_TITLE[m]]),
    },
    shop: {
      categories: Object.entries(shop.SHOP_CATEGORY_TEXT).map(([id, f]) => [id, f()]),
      tiers: Object.entries(shop.SHOP_TIER_TEXT).map(([id, f]) => [id, f()]),
      carouselTurnMs: shop.CAROUSEL_TURN_MS,
      turns: [60_000, 59 * 60_000, 2 * 3_600_000 + 5 * 60_000, 30_000].map((d) => [d, shop.aurumTurnsText(now + d, now)]),
      until: [
        [now + 3 * 86_400_000, true],
        [now + 3 * 86_400_000, false],
        [now + 3_600_000, false],
      ].map(([u, limited]) => [u, limited, now, shop.shopUntilText(u, limited, now)]),
      who: Object.entries(flows).map(([k, f]) => [k, shop.shopWhoText(f)]).concat([['none', shop.shopWhoText(null)]]),
      states: Object.entries(flows).map(([k, f]) => {
        const s = shop.shopWareState(f, ware);
        return [k, s.state, s.price, s.list, s.deal, s.need ?? 0];
      }),
      carousel: [
        [{ n: 2, paused: false, reduced: false, hovered: false, focusedIn: false, since: 0 }, 8000],
        [{ n: 2, paused: false, reduced: false, hovered: false, focusedIn: false, since: 1 }, 8000],
        [{ n: 1, paused: false, reduced: false, hovered: false, focusedIn: false, since: 0 }, 9000],
        [{ n: 3, paused: true, reduced: false, hovered: false, focusedIn: false, since: 0 }, 9000],
        [{ n: 3, paused: false, reduced: false, hovered: false, focusedIn: false, since: 0, hidden: true }, 9000],
      ].map(([c, t]) => [c, t, shop.carouselTurns(c, t)]),
    },
    merchantIcons: Object.entries(merchant.MERCHANT_ICONS),
    art: {
      iconCount: icons.SPELL_ICON_COUNT,
      rowCount: icons.SPELL_ICON_ROW_COUNT,
      names: [null, {}].map((it) => art.itemName(it)),
    },
  };
}
