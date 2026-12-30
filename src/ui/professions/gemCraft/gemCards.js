// @ts-check
// What goes into a gem craft's piece: its enchantment points, and a card for each gem with the odds of its five results and
// the affixes it can give at the one the player looks at.
import { AFFIXES_A_PIECE, listChances, gemIdOfKey, gemOddsOn, GEM_RESULTS } from '../../../net/gemCraftLaw.js';
import { JEWEL_HAND_GOLDSMITH, jewelHand, pieceShapeOf, TOOL_PLACE_RANKS } from '../../../net/recipeLaw.js';
import { techniquesFor } from '../../../combat/technique/techniqueRoster.js';
import { t } from '../../../systems/textManager.js';
import { affixRangeWords, chaosDoes, chaosWord, gemThemeWord, percentWords, strengthWord } from './gemCraftWords.js';
import { CHAOS_IDS, gemPicksOf, gemsSet, kindOfKey } from './gemPicks.js';
import { shownPoints } from './shownPiece.js';

/** @typedef {import('./gemSockets.js').GemCraft} GemCraft */

/** Why no gem set rolls chaos. @param {any} recipe */
const noChaosWords = (recipe) =>
  recipe.kind === 'tool'
    ? t('prof.gem.chaos.tool', 'A tool never rolls chaos. Those results are Strong instead.')
    : t('prof.gem.chaos.none', 'Only Flawless and Perfect gems roll chaos.');

/** The points the piece will have, and where they come from. @param {GemCraft} craft */
function pointsRow({ el, recipe, spec50 }) {
  const { total, base, percent } = shownPoints(recipe, spec50);
  const row = el('p', 'gem-points');
  const isAsGold = jewelHand(recipe, spec50) === JEWEL_HAND_GOLDSMITH;
  const from = {
    base,
    piece: recipe.pattern,
    percent: `${percent < 0 ? '−' : '+'}${Math.abs(percent)}%`,
    material: recipe.madeOf,
  };
  const words = isAsGold
    ? t(
        'prof.gem.points.goldsmith',
        'enchantment points: {base, number} from the {piece}, {percent} from Silver, which a Goldsmith counts as Gold',
        from,
      )
    : percent
      ? t(
          'prof.gem.points.both',
          'enchantment points: {base, number} from the {piece}, {percent} from {material}',
          from,
        )
      : t('prof.gem.points.piece', 'enchantment points from the {piece}', from);
  row.append(el('strong', null, t('prof.gem.points.total', '{total, number}', { total })), el('span', null, words));
  return row;
}

/** The affixes a gem can give at a strength, each with its values and its chance; or the nine results of chaos.
 *  @param {GemCraft} craft @param {string} gem a gem's id @param {string} kind @param {string} shown */
function affixTable({ el, recipe, provider }, gem, kind, shown) {
  const shape = pieceShapeOf(recipe);
  const odds = gemOddsOn(gem, shape);
  const list = el('ul', 'gem-affixes');
  /** @param {string} words @param {string} [chance] */
  const row = (words, chance) => {
    const line = el('li');
    line.append(el('span', null, words), ...(chance ? [el('span', 'gem-share', chance)] : []));
    list.append(line);
  };
  if (shown === 'chaos') {
    if (!odds.chaos) return el('p', 'px-note', noChaosWords(recipe));
    for (const id of CHAOS_IDS)
      row(t('prof.gem.chaos.row', '{name}: {does}', { name: chaosWord(id), does: chaosDoes(id) }));
    return list;
  }
  if (shown === 'prized') {
    const prized = listChances(kind, shape, 'prized');
    if (!prized.length)
      return el(
        'p',
        'px-note',
        recipe.kind === 'tool'
          ? t('prof.gem.prized.tool', '{gem} has no Prized affix for a tool. Those results are Strong instead.', {
              gem: provider.name(`gem:${kind}`),
            })
          : t('prof.gem.prized.none', '{gem} has no Prized affix for this piece. Those results are Strong instead.', {
              gem: provider.name(`gem:${kind}`),
            }),
      );
    for (const affix of prized) row(affixRangeWords(affix, 'prized'), percentWords((odds.prized * affix.chance) / 100));
    return list;
  }
  const strength = /** @type {'minor' | 'good' | 'strong'} */ (shown);
  for (const affix of listChances(kind, shape, 'common'))
    row(affixRangeWords(affix, strength), percentWords((odds[strength] * affix.chance) / 100));
  return list;
}

/** One gem's card. @param {GemCraft} craft @param {string} key */
function gemCard(craft, key) {
  const { el, recipe, state, provider, rerender } = craft;
  const picks = gemPicksOf(state);
  const gem = String(gemIdOfKey(key));
  const kind = kindOfKey(key);
  const odds = gemOddsOn(gem, pieceShapeOf(recipe));
  const card = el('div', 'gem-card');
  const head = el('div', 'gem-card-head');
  head.append(el('b', null, provider.name(key)), el('span', null, gemThemeWord(kind, recipe)));
  const strengths = el('div', 'gem-strengths');
  for (const result of GEM_RESULTS) {
    const button = el('button', `gem-strength gem-tone-${result}`);
    button.type = 'button';
    button.setAttribute('aria-pressed', String(picks.shown === result));
    const bar = el('span', 'gem-bar');
    const fill = el('i');
    fill.style.width = `${odds[result]}%`;
    bar.append(fill);
    button.append(el('span', null, strengthWord(result)), bar, el('span', 'gem-share', `${odds[result]}%`));
    button.onclick = () => {
      picks.shown = result;
      rerender();
    };
    strengths.append(button);
  }
  card.append(head, strengths, affixTable(craft, gem, kind, picks.shown));
  return card;
}

/** Draws the points and the gems' cards. @param {HTMLElement} box @param {GemCraft} craft */
export function drawGemCards(box, craft) {
  const { el, recipe, state, isOpen, rank } = craft;
  const gems = gemsSet(state, recipe, isOpen, rank);
  box.append(el('b', 'gem-head', t('prof.gem.inside', 'What goes into it')));
  if (recipe.kind !== 'tool') box.append(pointsRow(craft));
  if (!gems.length) {
    box.append(
      el(
        'p',
        'px-note',
        isOpen
          ? t(
              'prof.gem.inside.empty',
              'Every piece has three affixes. Without a gem, they are Minor and random. Set a gem to decide the kind of one affix. Its grade decides how strong the affix can be.',
            )
          : t(
              'prof.gem.inside.closed',
              'Every piece has three affixes, and they are Minor and random. Gems cannot be set right now.',
            ),
      ),
    );
    return;
  }
  const cards = el('div', 'gem-cards');
  cards.append(...gems.map((key) => gemCard(craft, key)));
  box.append(cards);
}

/** The chance that at least one of the gems gives a result, in percent. @param {readonly string[]} gems @param {any} shape @param {'prized' | 'chaos'} result */
const chanceOfAny = (gems, shape, result) =>
  100 * (1 - gems.reduce((none, key) => none * (1 - gemOddsOn(String(gemIdOfKey(key)), shape)[result] / 100), 1));

/** What only a tool's craft has to say: what opens its places, and what two gems of a kind do. @param {readonly string[]} gems */
function toolFacts(gems) {
  const [, second, third] = TOOL_PLACE_RANKS;
  const places = t(
    'prof.gem.fact.toolPlaces',
    'Your rank opens a tool’s places for gems: the second at rank {second} and the third at rank {third}.',
    { second, third },
  );
  if (new Set(gems.map(kindOfKey)).size === gems.length) return [places];
  const twice = t(
    'prof.gem.fact.sameGem',
    'A piece holds each affix once. When a gem has none left to give, its affix comes from another gem’s list.',
  );
  return [places, twice];
}

/** What a craft's gems and its quality do to the piece's affixes, a sentence each. @param {GemCraft} craft @returns {string[]} */
export function gemFacts({ recipe, state, isOpen, rank }) {
  const gems = gemsSet(state, recipe, isOpen, rank);
  const shape = pieceShapeOf(recipe);
  const facts = [t('prof.gem.fact.masterwork', 'A Masterwork raises the weakest affix by one strength.')];
  if (recipe.kind === 'tool') facts.push(...toolFacts(gems));
  const random = AFFIXES_A_PIECE - gems.length;
  if (gems.length && random > 0)
    facts.push(
      t(
        'prof.gem.fact.random',
        '{n, plural, one {The third affix is Minor and random, because no gem decides it.} other {The other two affixes are Minor and random, because no gem decides them.}}',
        { n: random },
      ),
    );
  if (gems.length) {
    const chaos = chanceOfAny(gems, shape, 'chaos');
    const prized = chanceOfAny(gems, shape, 'prized');
    if (recipe.kind !== 'tool')
      facts.push(t('prof.gem.fact.prized', 'At least one Prized affix: {chance}.', { chance: percentWords(prized) }));
    facts.push(
      chaos > 0
        ? t('prof.gem.fact.chaos', 'A chaos roll: {chance}.', { chance: percentWords(chaos) })
        : noChaosWords(recipe),
    );
  }
  if (techniquesFor(shape).length)
    facts.push(
      t('prof.gem.fact.technique', 'It can also come with Technique power, which does not count as an affix.'),
    );
  return facts;
}
