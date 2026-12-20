// @ts-check
// The two scrolls bought with Aurum: the Profession Scroll (green), which takes one craft above rank 50 back to 50, and
// the Mastery Scroll (red), which undoes one mastered skill. This leaf names each scroll's template, its shop ware, its
// item law row and the record the account service posts. The account service reads it as well as the page, so it
// imports nothing.

/** The Profession Scroll's template: free past the Witches' Festival's 2000 and 2001. */
export const PROFESSION_SCROLL_TEMPLATE = 2100;
/** The Mastery Scroll's template. */
export const MASTERY_SCROLL_TEMPLATE = 2101;

/** Where a template outside Daggerfall's own groups is minted: the custom items' group. */
export const SCROLL_ITEM_GROUP = 'UselessItems2';

/**
 * Each scroll: its kind, its template, the shop ware that sells it and its English name.
 * @type {Readonly<Record<'profession' | 'mastery', Readonly<{ kind: 'profession' | 'mastery', template: number, ware: string, name: string }>>>}
 */
export const SCROLLS = Object.freeze({
  profession: Object.freeze({
    kind: 'profession',
    template: PROFESSION_SCROLL_TEMPLATE,
    ware: 'scroll:profession',
    name: 'Profession Scroll',
  }),
  mastery: Object.freeze({
    kind: 'mastery',
    template: MASTERY_SCROLL_TEMPLATE,
    ware: 'scroll:mastery',
    name: 'Mastery Scroll',
  }),
});

/** Every scroll kind, in the shop's order. */
export const SCROLL_KINDS = Object.freeze(/** @type {Array<'profession' | 'mastery'>} */ (['profession', 'mastery']));

/**
 * The item law's rows, without names or pictures (systems/scrolls/scrolls.js lays those on). A scroll is bound: never
 * sold, traded, dropped or lost to a death. It stays in the pack, so it weighs nothing, as the festival's cakes do. It is
 * never shelved or looted (rarity 20), sells for nothing and stacks with its own kind.
 */
export const SCROLL_LAW_ROWS = Object.freeze(
  SCROLL_KINDS.map((kind) =>
    Object.freeze({
      index: SCROLLS[kind].template,
      baseWeight: 0,
      hitPoints: 1,
      basePrice: 0,
      rarity: 20,
      bound: true,
      stackable: true,
      packOnly: true,
    }),
  ),
);

/**
 * A scroll kind's law row.
 * @param {'profession' | 'mastery'} kind
 */
export const scrollLawRowOf = (kind) => SCROLL_LAW_ROWS.find((row) => row.index === SCROLLS[kind].template);

/**
 * The scroll a shop ware sells, or null for any other ware.
 * @param {unknown} wareId - a ware's id (`kind:key`)
 */
export const scrollOfWare = (wareId) => SCROLL_KINDS.map((kind) => SCROLLS[kind]).find((scroll) => scroll.ware === wareId) ?? null;

/**
 * The scroll an item is, or null for any other item. The template and the group together, the one test every reader uses.
 * @param {any} item - an item record
 */
export const scrollOfItem = (item) =>
  item?.group === SCROLL_ITEM_GROUP
    ? (SCROLL_KINDS.map((kind) => SCROLLS[kind]).find((scroll) => scroll.template === item.templateIndex) ?? null)
    : null;

/**
 * How many scrolls of a kind a list of items holds, its stacks summed.
 * @param {unknown} items - the pack's items
 * @param {'profession' | 'mastery'} kind
 * @returns {number}
 */
export function scrollsHeld(items, kind) {
  if (!Array.isArray(items)) return 0;
  return items
    .filter((item) => scrollOfItem(item)?.kind === kind)
    .reduce((count, item) => count + Math.max(1, Math.trunc(Number(item.stackCount) || 1)), 0);
}

/** How many hex digits a scroll buy's id has. */
export const SCROLL_BUY_ID_LENGTH = 16;
/** A scroll buy's id, made by the page. A buy asked again under its id is answered, never charged twice. */
export const SCROLL_BUY_ID_RE = new RegExp(`^[0-9a-f]{${SCROLL_BUY_ID_LENGTH}}$`);
/** The Aurum ledger's kind for a scroll buy. Its ref is the ware and the buy's id, so each buy has a line of its own. */
export const SCROLL_LEDGER_KIND = 'scroll';
/**
 * A scroll buy's ledger ref.
 * @param {string} wareId @param {string} buyId
 */
export const scrollLedgerRef = (wareId, buyId) => `${wareId}:${buyId}`;
/**
 * A scroll buy's mailbox batch: one letter a buy.
 * @param {'profession' | 'mastery'} kind @param {string} buyId
 */
export const scrollPostBatch = (kind, buyId) => `scroll-${kind}-${buyId}`;

/**
 * One scroll as an item record: what the account service posts to a buyer's mailbox, and what a claim puts in the pack.
 * Its fields are the ones a pack item minted on its template carries.
 * @param {'profession' | 'mastery'} kind
 */
export function scrollRecord(kind) {
  const scroll = SCROLLS[kind];
  const row = scrollLawRowOf(kind);
  return {
    group: SCROLL_ITEM_GROUP,
    templateIndex: scroll.template,
    name: scroll.name,
    value: row?.basePrice ?? 0,
    maxCondition: row?.hitPoints ?? 1,
    currentCondition: row?.hitPoints ?? 1,
    stackCount: 1,
  };
}
