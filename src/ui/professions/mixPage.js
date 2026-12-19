// @ts-check
// The Mix page: an alchemy station's mix on the Crafting page. The mixer picks two to four ingredients the Stores keep,
// from the list or by an effect they show, and the page says what the potion would be: each effect two of them share,
// as strong as the mixer's rank, Intelligence, Luck and choices make it, its chance to come out, its worth and its XP.
// An effect the mixer cannot see on two of the ingredients yet shows as "?". Mix asks the service through the station's
// door (net/profBook.js mix), with the tries and the maker's name, which the word filter reads first. The law is
// net/mixLaw.js, the words systems/mixShown.js; this file only draws them.
import {
  MIX_INGREDIENTS_LEAST,
  MIX_INGREDIENTS_MOST,
  MIX_NAME_MAX,
  MIX_TRIES_MOST,
  mixCounterOnly,
  mixDoublePct,
  mixKeepPct,
  mixKeysOf,
  mixNameOk,
  mixNameRefusal,
  mixPotion,
  mixTemplateOfKey,
  mixToolsOf,
  mixValue,
  mixXp,
  mixEffectById,
} from '../../net/mixLaw.js';
import { MIX_INGREDIENTS } from '../../net/mixTables.js';
import { alchemyDiscoveryXp } from '../../net/alchemyRanks.js';
import { lawTemplate } from '../../systems/item/itemLaw.js';
import { professionName } from '../../net/professionLaw.js';
import { ingredientEffectsSeen, mixEffectLine, mixEffectName } from '../../systems/mixShown.js';
import { mixToolsLine } from '../../systems/professions/mixApparatus.js';
import { capLine, paidXp } from '../craftXpWords.js';
import { t } from '../../systems/textManager.js';

/** Every Stores key a mix may name, with its ingredient's template: an herb once for each group it grows in. */
export const MIX_KEYS = Object.freeze(
  MIX_INGREDIENTS.flatMap((ing) =>
    mixKeysOf(ing.template).map((key) => Object.freeze({ key, template: ing.template })),
  ),
);

/** The page's state: the keys chosen, the effect filtered by, whether unheld ones show, the name, the tries, its word. */
const _mix = {
  slots: /** @type {string[]} */ ([]),
  effect: '',
  all: false,
  name: '',
  tries: 0,
  word: /** @type {string|null} */ (null),
  mixing: false,
};
/** Tests: the page's state. */
export const _mixForTests = () => _mix;
/** A fresh visit starts plain. */
export function resetMixPage() {
  Object.assign(_mix, { slots: [], effect: '', all: false, name: '', tries: 0, word: null, mixing: false });
}

/** Why a mix makes nothing, as the page says it (net/mixLaw.js mixPotion's reasons). @param {string} error */
export const mixErrorLine = (error) =>
  error === 'none'
    ? t('prof.page.mix.none', 'These ingredients share no effect. Nothing is spent.')
    : error === 'weak'
      ? t('prof.page.mix.weak', 'Every effect these share is too weak to count at your skill. Nothing is spent.')
      : error === 'same'
        ? t('prof.page.mix.same', 'Each ingredient can go in only once.')
        : t('prof.page.mix.cannot', 'These cannot be mixed.');

/**
 * The effects of a mix the mixer can name: each shown at `rank` on two or more of its ingredients. @param {number[]} templates
 * @param {number} rank
 */
export function mixEffectsSeen(templates, rank) {
  /** @type {Map<string, number>} */
  const seen = new Map();
  for (const template of templates)
    for (const id of ingredientEffectsSeen(template, rank) ?? []) if (id) seen.set(id, (seen.get(id) ?? 0) + 1);
  return new Set([...seen].filter(([, n]) => n >= 2).map(([id]) => id));
}

/** One of each ingredient's worth in gold, as the service counts it. @param {number[]} templates */
const worthOf = (templates) => templates.reduce((sum, tp) => sum + (Number(lawTemplate(tp)?.basePrice) || 0), 0);

/**
 * The Mix page, under the station's head. `ctx` its reads: the provider (`name`, `mix`, `mixer`), the Alchemy rank and
 * choices, what may be worked of a key, the purse's word, the XP paid, the effects found (null unknown), the pack's
 * apparatus, whether a station lends its Mortar, and the Apothecaries' counter. @param {HTMLElement} detail
 * @param {() => void} rerender @param {{ el: Function }} kit @param {{ p: any, rank: number, specs: Record<string, string|null|undefined>,
 *   held: (key: string) => number, short: string|null, pay: { pct?: number, limit?: any }, found: Set<string>|null,
 *   apparatus?: readonly number[], station?: boolean, counter: (line: HTMLElement, key: string, need: number) => void }} ctx
 */
export function drawMixPage(detail, rerender, kit, ctx) {
  const { el } = kit;
  const { p, rank, held, counter, apparatus = [], station = true } = ctx;
  detail.append(
    el(
      'p',
      'px-note',
      t(
        'prof.page.mix.choose',
        'Choose two to four ingredients. Each effect two of them share goes into the potion. The best apparatus of each kind in your pack is used.',
      ),
    ),
  );
  detail.append(el('p', 'px-note', mixToolsLine(apparatus, station)));
  _mix.slots = _mix.slots.filter((k) => MIX_KEYS.some((x) => x.key === k));
  const templates = _mix.slots.map((k) => /** @type {number} */ (mixTemplateOfKey(k)));
  const box = el('div', 'prof-craft');
  box.append(el('b', null, t('prof.page.mix.mortar', 'In the mortar')));
  if (!_mix.slots.length)
    box.append(el('p', 'px-note', t('prof.page.mix.empty', 'Nothing yet. Choose ingredients below.')));
  for (const key of _mix.slots) {
    const have = held(key);
    const line = el('div', `prof-input${have >= 1 ? '' : ' prof-short'}`);
    const out = el('button', 'act', t('prof.page.mix.out', 'Take out'));
    out.type = 'button';
    out.onclick = () => {
      _mix.slots = _mix.slots.filter((k) => k !== key);
      rerender();
    };
    line.append(
      el('span', null, t('prof.page.mix.held', '{name} ({held} held)', { name: p.name(key), held: have })),
      out,
    );
    if (have < 1) counter(line, key, 1);
    box.append(line);
  }
  if (_mix.slots.length >= MIX_INGREDIENTS_LEAST) drawPotion(box, rerender, el, ctx, templates);
  detail.append(box);
  drawIngredients(detail, rerender, el, p, rank, held);
  if (_mix.word) detail.append(el('p', 'prof-word', _mix.word));
}

/** @typedef {Parameters<typeof drawMixPage>[3]} MixPageCtx */
/** What the chosen ingredients make, its name and tries, and Mix. */
function drawPotion(
  /** @type {HTMLElement} */ box,
  /** @type {() => void} */ rerender,
  /** @type {Function} */ el,
  /** @type {MixPageCtx} */ ctx,
  /** @type {number[]} */ templates,
) {
  const { p, rank, specs, held, short, pay, found, apparatus = [], station = true } = ctx;
  const mixer = p.mixer?.() ?? {};
  const tools = mixToolsOf(apparatus, station);
  const potion = mixPotion({
    templates,
    tools,
    rank,
    intelligence: mixer.intelligence,
    luck: mixer.luck,
    spec50: specs[50],
    spec100: specs[100],
  });
  if ('error' in potion) {
    box.append(el('p', 'px-note prof-short', mixErrorLine(potion.error)));
    return;
  }
  const seen = mixEffectsSeen(templates, rank);
  for (const effect of potion.effects) {
    const harmful = mixEffectById(effect.id)?.harmful === true;
    box.append(
      seen.has(effect.id)
        ? el(
            'p',
            harmful ? 'px-note prof-short' : 'px-note',
            mixEffectLine([effect.id, effect.magnitude, effect.rounds]),
          )
        : el('p', 'px-note', t('prof.page.mix.unseen', '? An effect you cannot see yet')),
    );
  }
  const counterOnly = mixCounterOnly(templates);
  const worth = mixValue(potion.factor, tools.mortar, worthOf(templates), counterOnly);
  const profession = professionName('alchemy');
  const each = paidXp(mixXp({ effects: potion.effects.length, templates, rank }), { pct: pay.pct });
  const fresh = counterOnly || !found ? 0 : potion.effects.filter((e) => !found.has(e.id)).length;
  const more = fresh * alchemyDiscoveryXp(rank);
  const twice = mixDoublePct(specs[50], counterOnly),
    keep = mixKeepPct(specs[100], counterOnly);
  box.append(
    el(
      'p',
      'px-note',
      [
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
      ]
        .filter(Boolean)
        .join(' '),
    ),
  );
  const most = Math.min(MIX_TRIES_MOST, ..._mix.slots.map((k) => Math.max(0, Math.trunc(held(k)))));
  const tries = Math.max(1, Math.min(most, _mix.tries || most));
  const row = el('div', 'prof-input');
  const qty = el('input', 'prof-qty');
  qty.type = 'number';
  qty.min = '1';
  qty.max = String(Math.max(1, most));
  qty.value = String(tries);
  qty.oninput = () => {
    _mix.tries = Math.max(1, Math.min(MIX_TRIES_MOST, Math.floor(Number(qty.value) || 1)));
  };
  const name = el('input', 'prof-search');
  name.type = 'text';
  name.maxLength = MIX_NAME_MAX;
  name.placeholder = t('prof.page.mix.namePlaceholder', 'Name it, or leave it blank');
  name.value = _mix.name;
  name.setAttribute?.('data-focus', 'mix-name');
  name.oninput = () => {
    _mix.name = name.value;
    rerender();
  };
  row.append(el('span', null, t('prof.page.mix.tries', 'Potions to try')), qty, name);
  box.append(row);
  const typed = _mix.name.trim();
  const caught = typed ? (mixNameOk(typed) ? mixNameRefusal(typed) : '') : null;
  if (caught)
    box.append(
      el(
        'p',
        'px-note prof-short',
        t('prof.page.mix.nameCaught', 'The name filter blocks "{word}".', { word: caught }),
      ),
    );
  if (most < 1)
    box.append(
      el('p', 'px-note prof-short', t('prof.page.mix.short', 'You need one of each ingredient for each potion.')),
    );
  const go = el(
    'button',
    'act primary',
    _mix.mixing ? t('prof.page.mix.mixing', 'Mixing...') : t('prof.page.mix.go', 'Mix'),
  );
  go.type = 'button';
  go.disabled = _mix.mixing || most < 1 || !!short || caught !== null;
  go.onclick = async () => {
    if (go.disabled || _mix.mixing) return;
    _mix.mixing = true;
    rerender();
    const res = await p.mix([..._mix.slots], Math.max(1, Math.min(_mix.tries || most, most)), typed || null);
    _mix.mixing = false;
    _mix.word = res?.text ?? null;
    rerender();
  };
  box.append(go);
}

/** The ingredients to choose from: the held ones (or every one the Stores keep), each its seen effects, filtered by one. */
function drawIngredients(
  /** @type {HTMLElement} */ detail,
  /** @type {() => void} */ rerender,
  /** @type {Function} */ el,
  /** @type {any} */ p,
  /** @type {number} */ rank,
  /** @type {(k: string) => number} */ held,
) {
  const rows = MIX_KEYS.map((x) => ({
    ...x,
    have: Math.max(0, Math.trunc(held(x.key))),
    seen: ingredientEffectsSeen(x.template, rank) ?? [],
  }));
  const head = el('div', 'prof-storehead');
  const pick = el('select', 'prof-sort');
  const shown = new Set(rows.flatMap((r) => r.seen.filter(Boolean)));
  const options = [
    ['', t('prof.page.mix.anyEffect', 'Any effect')],
    ...[...shown].map((id) => [id, mixEffectName(id)]).sort((a, b) => a[1].localeCompare(b[1])),
  ];
  if (!shown.has(_mix.effect)) _mix.effect = '';
  for (const [v, w] of options) {
    const o = el('option', null, w);
    o.value = v;
    if (v === _mix.effect) o.selected = true;
    pick.append(o);
  }
  pick.onchange = () => {
    _mix.effect = pick.value;
    rerender();
  };
  const all = el(
    'button',
    `prof-family${_mix.all ? ' on' : ''}`,
    t('prof.page.mix.all', 'Show ingredients you do not hold'),
  );
  all.type = 'button';
  all.onclick = () => {
    _mix.all = !_mix.all;
    rerender();
  };
  head.append(pick, all);
  detail.append(head);
  const list = rows
    .filter((r) => (_mix.all || r.have > 0) && (!_mix.effect || r.seen.includes(_mix.effect)))
    .sort((a, b) => String(p.name(a.key)).localeCompare(String(p.name(b.key))));
  if (!list.length)
    detail.append(
      el(
        'p',
        'px-note',
        t('prof.page.mix.noneHeld', 'You hold no ingredient that matches. Gather herbs, hunt, or buy at the counter.'),
      ),
    );
  for (const r of list) {
    const on = _mix.slots.includes(r.key);
    const row = el('button', `prof-recipe${on ? ' on' : ''}${r.have > 0 ? '' : ' prof-locked'}`);
    row.type = 'button';
    const words = r.seen.map((id) => (id ? mixEffectName(id) : '?')).join(', ');
    row.append(
      el('b', null, p.name(r.key)),
      el('span', 'prof-split', t('prof.page.mix.row', '{held} held - {effects}', { held: r.have, effects: words })),
    );
    row.onclick = () => {
      if (on) _mix.slots = _mix.slots.filter((k) => k !== r.key);
      else if (_mix.slots.length < MIX_INGREDIENTS_MOST) _mix.slots = [..._mix.slots, r.key];
      rerender();
    };
    detail.append(row);
  }
}
