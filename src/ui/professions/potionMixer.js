// @ts-check
// The Potion Maker online: Morrowind's mix in the maker's window. The mixer puts two to four ingredients that the Stores,
// the bag and the pack hold in the cauldron, chooses the apparatus of each kind, and may name the potion. The window
// shows the potion's picture and each effect two of its ingredients share, "?" for one the mixer cannot read yet. Mix
// asks the service through the page provider (ui/professions/profPages.js). The law is net/mixLaw.js, the words
// systems/mixShown.js. Offline the maker is Daggerfall's own (ui/potionMakerWindow.js).
import {
  MIX_INGREDIENTS_LEAST,
  MIX_INGREDIENTS_MOST,
  MIX_NAME_MAX,
  MIX_TOOL_KINDS,
  MIX_TRIES_MOST,
  mixCounterOnly,
  mixDoublePct,
  mixGoodOf,
  mixKeepPct,
  mixKeysOf,
  mixNameOk,
  mixNameRefusal,
  mixPotion,
  mixTemplateOfKey,
  mixToolOf,
  mixToolsChosen,
  mixToolsOf,
  mixValue,
  mixXp,
} from '../../net/mixLaw.js';
import { MIX_INGREDIENTS } from '../../net/mixTables.js';
import { alchemyDiscoveryXp } from '../../net/alchemyRanks.js';
import { professionName } from '../../net/professionLaw.js';
import { lawTemplate } from '../../systems/item/itemLaw.js';
import { setItemFields } from '../../systems/item/itemTemplates.js';
import { mintMaterialItem } from '../../systems/professions/profItems.js';
import { apparatusOfKind, mixNoMortarText } from '../../systems/professions/mixApparatus.js';
import { mixedPotionOf } from '../../systems/alchemyItems.js';
import { ALCHEMY_GROUP } from '../../systems/alchemistStock.js';
import { ingredientEffectsSeen, mixEffectName, mixPotionName, mixedPotionLines } from '../../systems/mixShown.js';
import { getLocalizedItemName, t } from '../../systems/textManager.js';
import { capLine, paidXp } from '../craftXpWords.js';
import { itemIconUrl } from '../enhanced/enhancedArt.js';
import { showItemHover, hideItemHover } from '../enhanced/enhancedInventory.js';

/** Every Stores key a mix may name, with its ingredient's template: an herb once for each group it grows in. */
export const MIX_KEYS = Object.freeze(
  MIX_INGREDIENTS.flatMap((ing) =>
    mixKeysOf(ing.template).map((key) => Object.freeze({ key, template: ing.template })),
  ),
);

/** Why a mix makes nothing, as the window says it (net/mixLaw.js mixPotion's reasons). @param {string} error */
export const mixErrorLine = (error) =>
  error === 'none'
    ? t('prof.page.mix.none', 'These ingredients share no effect. Nothing is spent.')
    : error === 'weak'
      ? t('prof.page.mix.weak', 'Every effect these share is too weak to count at your skill. Nothing is spent.')
      : error === 'same'
        ? t('prof.page.mix.same', 'Each ingredient can go in only once.')
        : error === 'mortar'
          ? mixNoMortarText()
          : t('prof.page.mix.cannot', 'These cannot be mixed.');

/**
 * Whether an effect's name answers a search: each word typed begins a word of the name, in order, whatever its case.
 * "For" answers every Fortify effect, "Fortify At" Fortify Attack, and an empty search answers all.
 * @param {string} query @param {string} name
 */
export function effectMatches(query, name) {
  const words = String(query ?? '')
    .trim()
    .split(/\s+/u)
    .filter(Boolean);
  if (!words.length) return true;
  const escaped = words.map((w) => w.replace(/[.*+?^${}()|[\]\\]/gu, '\\$&'));
  return new RegExp(`(?:^|\\s)${escaped.join('\\S*\\s+')}`, 'iu').test(String(name ?? ''));
}

/**
 * Whether an ingredient answers a search by the effects its mixer can see at `rank`: an effect still "?" answers none.
 * @param {number} template @param {string} query @param {number} rank
 */
export const ingredientMatches = (template, query, rank) =>
  !String(query ?? '').trim() ||
  (ingredientEffectsSeen(template, rank) ?? []).some((id) => id != null && effectMatches(query, mixEffectName(id)));

/** One of each ingredient's worth in gold, as the service counts it. @param {number[]} templates */
const worthOf = (templates) => templates.reduce((sum, tp) => sum + (Number(lawTemplate(tp)?.basePrice) || 0), 0);

/** The apparatus kinds' names on their boxes, read in the player's language when drawn. */
const KIND_NAMES = Object.freeze({
  mortar: () => t('mix.tool.mortar', 'Mortar and Pestle'),
  alembic: () => t('mix.tool.alembic', 'Alembic'),
  retort: () => t('mix.tool.retort', 'Retort'),
  calcinator: () => t('mix.tool.calcinator', 'Calcinator'),
});
/** A tier's word on its box. */
const TIER_NAMES = Object.freeze({
  apprentice: () => t('mix.tier.apprentice', 'Apprentice'),
  journeyman: () => t('mix.tier.journeyman', 'Journeyman'),
  master: () => t('mix.tier.master', 'Master'),
  grandmaster: () => t('mix.tier.grandmaster', 'Grandmaster'),
});

/** What the press says. */
const mixWord = () => t('prof.page.mix.go', 'Mix');
/** The window's face on the page, under the finished-pieces window. */
const mixerPage = () => globalThis.document?.querySelector?.(`.port-${POTION_MIXER_PORT.kind}`) ?? null;

/** An apparatus as an item, for its picture and its card. @param {number} template */
const apparatusItem = (template) =>
  setItemFields({
    group: ALCHEMY_GROUP,
    templateIndex: template,
    material: 0,
    flags: 0,
    variant: 0,
    message: 0,
    stackCount: 1,
  });

/**
 * THE POTION MAKER'S MODEL. `p` the page provider: its book (the Alchemy track, what a station may work of a key, the
 * effects found), the station stood at (`alchemy`), the pack's apparatus, the mixer's stats, the purse, a key's name and
 * the mix. `pay` what Alchemy's XP pays here (its share and its limit), `entity` the player, for the cards. Closed by
 * Escape or Exit.
 */
export class PotionMixerWindow {
  /** @param {{ p: any, pay?: () => { pct?: number, limit?: any }, entity?: any, onClose?: () => void }} deps */
  constructor({ p, pay = () => ({}), entity = null, onClose = () => {} }) {
    this.p = p;
    this.pay = pay;
    this.entity = entity;
    this.onClose = onClose;
    this.done = false;
    this.isChoiceWindow = true;
    /** @type {string[]} the cauldron's Stores keys */
    this.slots = [];
    this.search = '';
    this.name = '';
    this.tries = 0;
    /** @type {Record<string, number>} each kind's apparatus chosen, 0 for none; a kind not chosen takes the best */
    this.chosen = {};
    /** @type {string | null} the kind whose choices are open */
    this.choosing = null;
    /** @type {string | null} what the last mix said */
    this.word = null;
    this.mixing = false;
    /** @type {Map<string, any>} an item of each key, for its picture and its card */
    this.items = new Map();
  }

  /** The mixer's Alchemy track: its rank and its choices. */
  track() {
    return this.p.book?.track?.('alchemy') ?? null;
  }
  rank() {
    return this.track()?.rank ?? 0;
  }
  /** The station stood at, or null away from one. */
  station() {
    return this.p.alchemy?.() ?? null;
  }
  /** The pack's apparatus. @returns {number[]} */
  apparatus() {
    return this.p.apparatus?.() ?? [];
  }
  /** What a mix may work of a key: the Stores', the bag's and the pack's. @param {string} key */
  held(key) {
    const book = this.p.book;
    const n = typeof book?.workable === 'function' ? book.workable(key) : (book?.held?.(key) ?? 0);
    return Math.max(0, Math.trunc(Number(n) || 0));
  }
  /** An item of `key`, kept for its picture. @param {string} key */
  itemOf(key) {
    if (!this.items.has(key)) this.items.set(key, mintMaterialItem(key));
    return this.items.get(key);
  }
  /** The ingredients held that answer the search, by name: each `{ key, template, have }`. */
  ingredients() {
    const rank = this.rank();
    return MIX_KEYS.map((x) => ({ ...x, have: this.held(x.key) }))
      .filter((x) => x.have > 0 && ingredientMatches(x.template, this.search, rank))
      .sort((a, b) => String(this.p.name?.(a.key) ?? a.key).localeCompare(String(this.p.name?.(b.key) ?? b.key)));
  }

  /** The apparatus of `kind` the mix uses: the one chosen while the pack holds it, else the best; 0 for none. @param {string} kind */
  toolOf(kind) {
    const held = apparatusOfKind(this.apparatus(), kind);
    const chosen = this.chosen[kind];
    if (chosen === 0) return 0;
    if (chosen != null && held.some((tool) => tool.template === chosen)) return chosen;
    return held[0]?.template ?? 0;
  }
  /** The apparatus a mix asks for, one of each kind at most. */
  use() {
    return MIX_TOOL_KINDS.map((kind) => this.toolOf(kind)).filter((template) => template > 0);
  }
  /** Opens or shuts `kind`'s choices. @param {string} kind */
  toggleChoosing(kind) {
    this.choosing = this.choosing === kind ? null : kind;
  }
  /** Uses `template` for `kind` (0: none). @param {string} kind @param {number} template */
  choose(kind, template) {
    this.chosen[kind] = template;
    this.choosing = null;
  }

  /** Puts `key` in the cauldron: two to four ingredients, each once. @param {string} key */
  add(key) {
    if (this.mixing || this.slots.length >= MIX_INGREDIENTS_MOST) return;
    if (this.slots.includes(key)) {
      this.word = mixErrorLine('same');
      return;
    }
    this.slots = [...this.slots, key];
    this.word = null;
  }
  /** Takes `key` out of the cauldron. @param {string} key */
  remove(key) {
    if (this.mixing) return;
    this.slots = this.slots.filter((k) => k !== key);
    this.word = null;
  }

  /** What the cauldron would make, or null with fewer than two ingredients: the law's potion or its refusal. */
  preview() {
    if (this.slots.length < MIX_INGREDIENTS_LEAST) return null;
    const templates = this.slots.map((k) => /** @type {number} */ (mixTemplateOfKey(k)));
    const station = !!this.station();
    const tools = mixToolsChosen(this.apparatus(), this.use(), station) ?? mixToolsOf(this.apparatus(), station);
    const specs = this.track()?.specs ?? {};
    const mixer = this.p.mixer?.() ?? {};
    const potion = mixPotion({
      templates,
      tools,
      rank: this.rank(),
      intelligence: mixer.intelligence,
      luck: mixer.luck,
      spec50: specs[50],
      spec100: specs[100],
    });
    return { templates, tools, potion };
  }

  /** The most potions the cauldron's ingredients can try. */
  most() {
    return Math.min(MIX_TRIES_MOST, ...this.slots.map((k) => this.held(k)));
  }
  /** The potions a mix tries: one until a count is set, never past what the ingredients allow. */
  triesNow() {
    const most = this.most();
    return Math.max(1, Math.min(most, this.tries || 1));
  }
  /** @param {number} n */
  setTries(n) {
    this.tries = Math.max(1, Math.min(MIX_TRIES_MOST, Math.floor(Number(n) || 1)));
  }

  /** The name typed, and the word the filter catches in it ('' none), or null for no name. */
  typedName() {
    const typed = this.name.trim();
    return { typed, caught: typed ? (mixNameOk(typed) ? mixNameRefusal(typed) : '') : null };
  }
  /** The station's fee the purse cannot meet, its words, or null. */
  short() {
    const station = this.station();
    if (!station || station.kind !== 'shop' || !(station.fee > 0) || typeof this.p.purse !== 'function') return null;
    const have = this.p.purse();
    return have >= station.fee
      ? null
      : t('prof.page.purse.alchemyMix', 'The alchemist asks {fee} gold a mix; you carry {have}.', {
          fee: station.fee,
          have,
        });
  }
  /** Whether Mix may be pressed. */
  canMix() {
    const seen = this.preview();
    return (
      !!seen &&
      !('error' in seen.potion) &&
      !this.mixing &&
      this.most() >= 1 &&
      !this.short() &&
      this.typedName().caught == null
    );
  }

  /** Mixes: the service's answer is the window's word, and the cauldron stays for the next. */
  async mix() {
    if (!this.canMix()) return;
    this.mixing = true;
    let answer = null;
    const { typed } = this.typedName();
    try {
      const res = await this.p.mix([...this.slots], this.triesNow(), typed || null, this.use());
      this.word = res?.text ?? null;
      answer = res;
    } finally {
      this.mixing = false;
    }
    if (!this.done) this.p.showMade?.({ answers: [answer], asked: 1, word: this.word, again: this.again(), page: mixerPage() });
  }
  /** The mix to make again: the same ingredients, apparatus, tries and name. */
  again() {
    return {
      words: () => mixWord(),
      canRun: () => this.canMix(),
      run: () => void this.mix(),
      button: () => null,
    };
  }

  close() {
    if (this.done) return;
    this.done = true;
    hideItemHover();
    this.onClose();
  }
  /** The keys the host hands the window: Escape closes it, Enter mixes. @param {string} code */
  input(code) {
    if (code === 'Escape') this.close();
    else if (code === 'Enter' || code === 'NumpadEnter') void this.mix();
  }
  /** The port's dismiss asks with (-1, -1); the window has no box, so a click is always its own. */
  click() {
    return true;
  }
  hover() {}
  release() {}
  tick() {}
  /** The port draws the window; its classic face is nothing. */
  draw() {}
}

/** The station's line under the title. @param {PotionMixerWindow} w */
function stationLine(w) {
  const station = w.station();
  if (!station)
    return w.toolOf('mortar') > 0
      ? t('prof.page.alchemy.own', 'Your own Mortar and Pestle. No fee.')
      : mixNoMortarText();
  return station.kind === 'shop'
    ? t('prof.page.alchemy.shopMix', "The alchemist's station - {fee} gold a mix.", { fee: station.fee })
    : t('prof.page.alchemy.home', 'Your alchemy station.');
}

/** A key's tile: its picture, its count, its card. @param {PotionMixerWindow} w @param {string} key @param {any} extra */
function keyTile(w, key, extra) {
  const item = w.itemOf(key);
  return {
    label: String(w.p.name?.(key) ?? key),
    icon: item ? itemIconUrl(item) : null,
    hover: item ? (/** @type {HTMLElement} */ node) => showItemHover(item, { entity: w.entity }, node, 'local') : null,
    ...extra,
  };
}

/** The four apparatus boxes, and the choices of the one open. @param {PotionMixerWindow} w */
function apparatusBlocks(w) {
  const station = !!w.station();
  const boxes = MIX_TOOL_KINDS.map((kind) => {
    const template = w.toolOf(kind);
    const tool = mixToolOf(template);
    const lent = kind === 'mortar' && !tool && station;
    return {
      label: KIND_NAMES[kind](),
      sub: tool ? TIER_NAMES[tool.tier]() : lent ? TIER_NAMES.apprentice() : t('mix.maker.none', 'None'),
      icon: tool ? itemIconUrl(apparatusItem(tool.template)) : null,
      hover: tool
        ? (/** @type {HTMLElement} */ node) =>
            showItemHover(apparatusItem(tool.template), { entity: w.entity }, node, 'local')
        : null,
      showLabel: true,
      on: w.choosing === kind,
      act: () => w.toggleChoosing(kind),
    };
  });
  /** @type {any[]} */
  const out = [
    { type: 'tiles', title: t('mix.maker.apparatus', 'Apparatus'), key: 'tools', cls: 'apparatus', items: boxes },
  ];
  if (!w.choosing) return out;
  const kind = w.choosing;
  const current = w.toolOf(kind);
  /** @type {any[]} */
  const choices = apparatusOfKind(w.apparatus(), kind).map((tool) => ({
    label: getLocalizedItemName(tool.template, tool.name),
    icon: itemIconUrl(apparatusItem(tool.template)),
    on: tool.template === current,
    act: () => w.choose(kind, tool.template),
  }));
  const none =
    kind === 'mortar'
      ? station
        ? t('prof.page.mix.lent', "the station's Apprentice Mortar and Pestle")
        : null
      : t('mix.maker.none', 'None');
  if (none != null) choices.push({ label: none, icon: null, on: current === 0, act: () => w.choose(kind, 0) });
  out.push({ type: 'tiles', key: 'choices', list: true, items: choices, empty: mixNoMortarText() });
  return out;
}

/** The potion's picture, its effects and what a mix of it gives. @param {PotionMixerWindow} w */
function potionBlocks(w) {
  const seen = w.preview();
  const { caught } = w.typedName();
  /** @type {any[]} */
  const notes = [];
  let placeholder = t('prof.page.mix.namePlaceholder', 'Name it, or leave it blank');
  let picture = null;
  /** @type {any[]} */
  let effects = [{ text: t('mix.maker.choose', 'Put two to four ingredients in the cauldron.'), cls: 'note' }];
  let boxed = false;
  const potion = seen?.potion ?? null;
  if (potion && 'error' in potion) effects = [{ text: mixErrorLine(potion.error), cls: 'harm' }];
  else if (seen && potion && !('error' in potion)) {
    const { templates, tools } = seen;
    const rank = w.rank();
    const counterOnly = mixCounterOnly(templates);
    const worth = mixValue(potion.factor, tools.mortar, worthOf(templates), counterOnly);
    placeholder = mixPotionName(potion.record, rank);
    const item = mixedPotionOf(mixGoodOf(potion.record, 1, worth));
    picture = item ? itemIconUrl(item) : null;
    boxed = true;
    effects = (mixedPotionLines({ mix: potion.record }, rank)?.lines ?? []).map((line) => ({
      text: line.text,
      cls: line.hidden ? 'hid' : line.harmful ? 'harm' : 'good',
    }));
    const specs = w.track()?.specs ?? {};
    const pay = w.pay();
    const profession = professionName('alchemy');
    const each = paidXp(mixXp({ effects: potion.effects.length, templates, rank }), { pct: pay.pct });
    const found = w.p.book?.state?.made?.effects ?? null;
    const fresh = counterOnly || !found ? 0 : potion.effects.filter((e) => !found.has(e.id)).length;
    const more = fresh * alchemyDiscoveryXp(rank);
    const twice = mixDoublePct(specs[50], counterOnly);
    const keep = mixKeepPct(specs[100], counterOnly);
    notes.push(
      t('prof.page.mix.chance', 'Each try comes out at {pct}%. Each potion is worth {worth} gold.', {
        pct: Math.floor(potion.successPct),
        worth,
      }),
      twice ? t('prof.page.mix.twice', 'Brewer: {pct}% that a potion comes out twice.', { pct: twice }) : '',
      keep ? t('prof.page.mix.keep', 'Frugal: {pct}% that each ingredient is kept.', { pct: keep }) : '',
      counterOnly
        ? t('prof.page.mix.counter', "Made only from the Apothecaries' goods, it earns a quarter of the experience.")
        : '',
      capLine(profession, pay, each + more) ||
        (more > 0
          ? t(
              'prof.page.mix.xpNew',
              '{xp} {profession} experience a potion that comes out, and {more, number} for its new effects.',
              { xp: each, profession, more },
            )
          : t('prof.page.mix.xp', '{xp} {profession} experience a potion that comes out.', { xp: each, profession })),
    );
  }
  if (caught) notes.push(t('prof.page.mix.nameCaught', 'The name filter blocks "{word}".', { word: caught }));
  const short = w.short();
  if (short) notes.push(short);
  if (seen && w.most() < 1) notes.push(t('prof.page.mix.short', 'You need one of each ingredient for each potion.'));
  return [
    {
      type: 'input',
      key: 'mix-name',
      value: w.name,
      placeholder,
      max: MIX_NAME_MAX,
      act: (/** @type {string} */ v) => {
        w.name = v;
      },
    },
    { type: 'picture', src: picture, alt: '', cls: 'mix-potion' },
    { type: 'text', rows: effects, cls: boxed ? 'boxes' : null },
    { type: 'text', rows: notes.filter(Boolean).map((text) => ({ text, cls: 'note' })) },
    {
      type: 'spinner',
      label: t('prof.page.mix.tries', 'Potions to try'),
      value: seen ? w.triesNow() : 1,
      disabled: !potion || 'error' in potion || w.most() < 1,
      down: () => w.setTries(w.triesNow() - 1),
      up: () => w.setTries(w.triesNow() + 1),
      set: (/** @type {number} */ v) => w.setTries(v),
      min: 1,
      max: MIX_TRIES_MOST,
    },
    ...(w.word ? [{ type: 'text', rows: [{ text: w.word, cls: 'word' }] }] : []),
    {
      type: 'actions',
      layout: 'row',
      items: [
        {
          label: w.mixing ? t('prof.page.mix.mixing', 'Mixing...') : mixWord(),
          key: 'M',
          primary: true,
          disabled: !w.canMix(),
          act: () => void w.mix(),
        },
      ],
    },
  ];
}

/** THE POTION MAKER'S FACE (ui/enhanced/enhancedPort.js): its view, and the card it takes down. */
export const POTION_MIXER_PORT = Object.freeze({
  kind: 'potionMixer',
  /** @param {PotionMixerWindow} w */
  view(w) {
    const ingredients = w.ingredients();
    const full = w.slots.length >= MIX_INGREDIENTS_MOST;
    return {
      title: t('mix.maker.title', 'Potion Maker'),
      sub: stationLine(w),
      size: 'wide',
      blocks: [
        {
          type: 'stats',
          items: [
            [t('menu.save.gold', 'Gold'), String(w.p.purse?.() ?? 0)],
            [t('mix.maker.inCauldron', 'In the cauldron'), `${w.slots.length} / ${MIX_INGREDIENTS_MOST}`],
          ],
        },
        {
          type: 'cols',
          template: 'minmax(0, 3fr) minmax(0, 2fr)',
          cols: [
            [
              {
                type: 'input',
                key: 'mix-search',
                value: w.search,
                placeholder: t('mix.maker.search', 'Search effects'),
                max: 40,
                act: (/** @type {string} */ v) => {
                  w.search = v;
                },
              },
              {
                type: 'tiles',
                title: t('mix.maker.ingredients', 'Your ingredients'),
                key: 'ingr',
                maxHeight: 300,
                empty: w.search.trim()
                  ? t('mix.maker.noMatch', 'No ingredient you hold shows that effect yet.')
                  : t(
                      'prof.page.mix.noneHeld',
                      'You hold no ingredient that matches. Gather herbs, hunt, or buy at the counter.',
                    ),
                items: ingredients.map((x) =>
                  keyTile(w, x.key, {
                    badge: x.have,
                    on: w.slots.includes(x.key),
                    disabled: full && !w.slots.includes(x.key),
                    act: () => w.add(x.key),
                  }),
                ),
              },
            ],
            [
              ...apparatusBlocks(w),
              {
                type: 'tiles',
                title: t('mix.maker.cauldron', 'Cauldron'),
                key: 'pot',
                empty: t('mix.maker.empty', 'The cauldron is empty.'),
                items: w.slots.map((key) =>
                  keyTile(w, key, {
                    sub: t('mix.maker.takeOut', 'Take out'),
                    badge: w.held(key),
                    act: () => w.remove(key),
                  }),
                ),
              },
              ...potionBlocks(w),
            ],
          ],
        },
      ],
      foot: [{ label: t('mix.maker.exit', 'Exit'), act: () => w.close() }],
    };
  },
  hoverOut: () => hideItemHover(),
});
