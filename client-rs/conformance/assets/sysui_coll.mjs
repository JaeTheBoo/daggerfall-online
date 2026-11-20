// The collections lane of dfo-ui-systems, run through the JS that owns each word and law: the wardrobe catalogue's
// tags and sentences (src/ui/collections/wardrobeCatalogue.js), the parts' filters, the wardrobe window's words and
// refusals (src/ui/wardrobe/wardrobeWindow.js), the reforge window's words and labels (src/ui/reforgeWindow.js) and the
// decorator's words (src/ui/decorPanel.js). The crate's tests/coll.rs matches each. Repo words only, no game data.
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
  const cat = await import('../../../src/ui/collections/wardrobeCatalogue.js');
  const part = await import('../../../src/ui/collections/wardrobePart.js');
  const looks = await import('../../../src/ui/collections/appearancesPart.js');
  const gathered = await import('../../../src/ui/collections/gatheredPart.js');
  const wd = await import('../../../src/ui/wardrobe/wardrobeWindow.js');
  const rf = await import('../../../src/ui/reforgeWindow.js');
  const dc = await import('../../../src/ui/decorPanel.js');
  const pairs = (list) => list.map(([id, f]) => [id, f()]);
  const avail = Object.keys(cat.AVAIL_TAG);
  const filterCases = [];
  for (const a of ['open', 'retired', 'chance']) {
    for (const scope of [undefined, 'character']) {
      for (const held of [false, true]) {
        const e = { kind: 'title', key: 'x', avail: a, scope };
        const wardrobe = held ? { titles: ['x'] } : { titles: [] };
        for (const [f] of part.WARDROBE_FILTERS) {
          filterCases.push({ avail: a, known: scope !== 'character', held: cat.wardrobeHeld('title', 'x', wardrobe), filter: f, pass: part.wardrobeFilterPasses(f, e, wardrobe, 0, null) });
        }
      }
    }
  }
  const have = { shards: 3, gold: 100 };
  const price = { shards: 5, gold: 160 };
  const whys = [null, 'shards', 'gold', 'unknown', 'worn', 'imprinted', 'none', 'nowhere', 'damned', 'top'];
  return {
    sources: pairs(cat.WARDROBE_SOURCES),
    availNow: [...cat.AVAIL_NOW],
    availTag: avail.map((a) => [a, cat.AVAIL_TAG[a]()]),
    availLine: avail.map((a) => [a, a === 'seasonal' ? cat.AVAIL_LINE.seasonal('31 October') : cat.AVAIL_LINE[a]()]),
    wardrobeFilters: pairs(part.WARDROBE_FILTERS),
    lookFilters: pairs(looks.LOOK_FILTERS),
    kindWord: Object.entries(part.WARDROBE_KIND_WORD).map(([k, f]) => [k, f()]),
    gatheredParts: pairs(gathered.GATHERED_PARTS),
    filterCases,
    wardrobe: {
      title: wd.WARDROBE_WORDS.title(),
      sub: wd.WARDROBE_WORDS.sub(),
      none: wd.WARDROBE_WORDS.none(),
      noLooks: wd.WARDROBE_WORDS.noLooks(),
      purse: wd.WARDROBE_WORDS.purse(12345),
      need: wd.WARDROBE_WORDS.need(1500),
      kindCount: wd.WARDROBE_WORDS.kindCount('Helms', 3, 1200),
      done: wd.WARDROBE_WORDS.done('Iron Helm', 'Steel Helm'),
      cleared: wd.WARDROBE_WORDS.cleared('Iron Helm'),
      refusals: ['gold', 'worn', 'same', 'uncollected', 'other'].map((w) => [w, wd.wardrobeRefusal(w)]),
    },
    reforge: {
      pages: Object.entries(rf.REFORGE_PAGES),
      icons: Object.entries(rf.REFORGE_PAGE_ICONS),
      guildPages: [...rf.REFORGE_GUILD_PAGES],
      consts: [rf.REFORGE_TITLE, rf.REFORGE_SUB, rf.SOCKETS_NONE, rf.GEMS_NONE, rf.SOCKETS_NOTE, rf.SCRY_FOR_KIN, rf.LIFT_TITLE, rf.LIFT_SUB, rf.LIFT_NONE, rf.CODEX_TITLE, rf.CODEX_SUB, rf.IMPRINT_NONE, rf.IMPRINT_ONCE, rf.IMBUE_SUB(), rf.IMBUE_NONE()],
      refusals: Object.keys(rf.REFORGE_REFUSALS).map((k) => [k, rf.REFORGE_REFUSALS[k]]),
      liftRefusals: Object.entries(rf.LIFT_REFUSALS),
      labels: whys.map((w) => [w, rf.reforgeLabel(w, price, have, 'Imprint')]),
      purse: rf.reforgePurseText(1, 2500.7),
      price: rf.reforgePriceText(price),
      note: rf.REFORGE_NOTE(price),
      hone: rf.HONE_NOTE(price),
      salvaged: rf.SALVAGED('Ring', 1),
      salvagedEvery: rf.SALVAGED_EVERY(1, 3),
      breakAsk: rf.BREAK_ASK('Ring', 2),
      everyAsk: rf.EVERY_MAGIC_ASK(4, 6),
      imbueAsk: rf.IMBUE_ASK('Ring', 'Rare'),
      reforged: rf.REFORGED('Ring', '+5 Luck'),
    },
    decor: {
      sorts: Object.entries(dc.DECOR_SORTS),
      price: [dc.decorPriceText(null), dc.decorPriceText(40)],
      filters: [dc.decorFiltersText({ kinds: new Set(), size: null, storage: null, light: null }), dc.decorFiltersText({ kinds: new Set([1, 2]), size: 'small', storage: null, light: true })],
      whyNot: [
        dc.decorWhyNot({ price: null, ready: false, gold: 0, count: 0, cap: 1 }),
        dc.decorWhyNot({ price: null, ready: true, gold: 0, count: 0, cap: 1 }),
        dc.decorWhyNot({ price: 1, ready: true, gold: 0, count: 50, cap: 50, yard: true, hall: true }),
        dc.decorWhyNot({ price: 1, ready: true, gold: 0, count: 50, cap: 50, yard: true }),
        dc.decorWhyNot({ price: 1, ready: true, gold: 0, count: 50, cap: 50 }),
        dc.decorWhyNot({ price: 40, ready: true, gold: 10, count: 0, cap: 50 }),
        dc.decorWhyNot({ price: 4, ready: true, gold: 10, count: 0, cap: 50 }),
      ],
      baseSub: [dc.decorBaseSub({ hidden: true, dist: 3.6 }), dc.decorBaseSub({ hidden: false, dist: NaN })],
      door: [dc.decorDoorLine(null), dc.decorDoorLine(0), dc.decorDoorLine(3)],
      rent: [dc.decorRentDueText(0), dc.decorRentDueText(12)],
      consts: [dc.DECOR_HOLDS_LINE, dc.DECOR_BASE_EMPTY, dc.DECOR_OWN_LINE, dc.DECOR_MOUNT_LINE, dc.DECOR_LOOK_BUTTON, dc.DECOR_LOOK_LINE, dc.DECOR_RENT_ONE_ROOM, dc.DECOR_RENT_FINDING],
      keys: [dc.decorBarKeys(false, true), dc.decorBarKeys(false, false), dc.decorBarKeys(true)],
    },
  };
}
