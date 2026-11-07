// @ts-check
// THE ITEM MAKER'S CATALOGUE, PURE: everything a page needs to lay the maker's form, read off the game's own tables
// (the wearable templates, the materials, the ladder's lines and bands, the records, the sets, the drawbacks, the gems
// and the sigil's bounds). The account service serves it to the staff panel; buildToyboxItem is the one minter.
import { toyboxCatalogue, materialsOf, TOYBOX_NAME_MAX, TOYBOX_WEIGHT_MAX, TOYBOX_ROWS_MAX } from './toyboxItem.js';
import { specialChoices, aethericRecordOf, rareFlavoursFor, rowName, SPECIAL_MAX, SPECIAL_TIERS } from './toyboxSpecial.js';
import {
  AFFIX_COUNTS,
  AFFIX_IDS,
  AFFIX_KINDS,
  AFFIX_RANGES,
  CURSE_DRAWBACKS,
  DAMNED_DRAWBACK,
  SOCKET_VALUES,
  allLegendaries,
  kindParams,
  powerFits,
  powerOf,
  recordFitsGroup,
  socketMax,
} from '../loot/lootRarity.js';
import { GILDED_RECORDS } from '../gilded.js';
import { ALL_GEM_IDS, GEM_NAMES, gemGrade, gemKind } from '../loot/gemGrades.js';
import { SIGIL_BANDS, SIGIL_SET_IDS, SIGIL_STAGES, SIGIL_XP_MAX } from '../sigil/sigil.js';
import { SIGIL_SETS, setPieceKind } from '../sigil/sigilSets.js';
import { techniquesFor, techniqueById } from '../../combat/technique/techniqueRoster.js';
import { ENCHANTMENT_TYPES } from '../../formats/magicDef.js';
import { enchantmentName, enchantmentParamName } from '../enchantmentCatalogue.js';
import { SKILL_NAMES } from '../skills.js';
import { PARTY_MAX } from '../../net/wire.js';
import { GOLD_INT_MAX } from '../item/itemLaw.js';

const cap = (/** @type {string} */ word) => word.charAt(0).toUpperCase() + word.slice(1);
/** A line's setting as a card names it. @param {string} id @param {any} param */
const paramLabel = (id, param) => (id === 'skill' ? (SKILL_NAMES[param] ?? String(param)) : cap(String(param)));
/** A drawback's setting, worded as the card words it. @param {number} type @param {number} param */
const curseWords = (type, param) => rowName({ type, param });

let _catalogue = /** @type {any} */ (null);
/**
 * THE CATALOGUE, cached (the tables are fixed while the Worker lives): `{ sections, materials, tiers, flavours, kinds,
 * pieces, legendaries, gilded, sets, stages, sigil, curses, damned, gems, socketValues, techniques, bounds }`.
 */
export function toyboxMakerCatalogue() {
  if (_catalogue) return _catalogue;
  const legends = allLegendaries();
  const pieces = /** @type {Record<string, any>} */ ({});
  for (const section of toyboxCatalogue()) {
    for (const entry of section.items) {
      const piece = { group: entry.group, templateIndex: entry.template };
      const choices = specialChoices(piece, []);
      const statParams = kindParams('stat', piece);
      pieces[`${entry.group}:${entry.template}`] = {
        name: entry.name,
        section: section.id,
        setKind: setPieceKind(piece) ?? null,
        socketMax: socketMax(piece),
        sets: choices.filter((c) => c.kind === 'set').map((c) => ({ id: c.id, record: aethericRecordOf(piece, c.id)?.name ?? null })),
        techniques: techniquesFor(piece),
        legendaries: choices.filter((c) => c.kind === 'legendary').map((c) => c.id),
        gilded: choices.filter((c) => c.kind === 'gilded').map((c) => c.id),
        imprints: legends.filter((r) => recordFitsGroup(r, piece) && powerFits(piece, powerOf(r.id))).map((r) => r.id),
        stats: statParams,
      };
    }
  }
  const kinds = Object.fromEntries(
    AFFIX_IDS.map((id) => {
      const kind = /** @type {any} */ (AFFIX_KINDS)[id];
      return [
        id,
        {
          groups: kind.groups,
          proc: !!kind.proc,
          params: kind.params ? kind.params.map((/** @type {any} */ p) => ({ param: p, label: paramLabel(id, p) })) : null,
          ranges: /** @type {any} */ (AFFIX_RANGES)[id],
          example: kind.label({ id, param: kind.params?.[0], value: '#' }),
        },
      ];
    }),
  );
  kinds.technique = { groups: ['Weapons'], proc: false, params: null, ranges: AFFIX_RANGES.technique, example: '' };
  _catalogue = Object.freeze({
    sections: toyboxCatalogue(),
    materials: { Weapons: materialsOf('Weapons'), Armor: materialsOf('Armor') },
    tiers: ['common', ...SPECIAL_TIERS, 'legendary', 'aetheric', 'gilded'],
    counts: AFFIX_COUNTS,
    flavours: Object.fromEntries(
      ['Weapons', 'Armor', 'Jewellery'].map((group) => [group, rareFlavoursFor(group).map((f, i) => ({ index: i, label: rowName(f) }))]),
    ),
    kinds,
    pieces,
    legendaries: legends.map((r) => ({
      id: r.id,
      name: r.name,
      group: r.group,
      affixes: r.affixes.map((/** @type {any} */ a) => ({ id: a.id, ...(a.param !== undefined ? { param: a.param } : {}), value: a.value })),
      enchantment: r.enchantment ? rowName(r.enchantment) : null,
      power: powerOf(r.id) ? { name: powerOf(r.id)?.name ?? null, text: powerOf(r.id)?.text ?? null } : null,
    })),
    gilded: GILDED_RECORDS.map((r) => ({ id: r.id, name: r.name, group: r.group, template: r.templateIndex, power: { name: r.power.name, text: r.power.text } })),
    sets: SIGIL_SET_IDS.map((id) => ({ id, name: /** @type {any} */ (SIGIL_SETS)[id]?.name ?? id })),
    stages: SIGIL_STAGES.map((s, i) => ({ param: i, label: s.name, xp: s.xp })),
    sigil: { partyMax: PARTY_MAX, xpMax: SIGIL_XP_MAX, bands: SIGIL_BANDS },
    curses: CURSE_DRAWBACKS.map((row) => {
      const key = Object.keys(ENCHANTMENT_TYPES).find((k) => /** @type {any} */ (ENCHANTMENT_TYPES)[k] === row.type) ?? '';
      const label = (/** @type {number} */ p) => enchantmentParamName(key, p);
      return {
        type: row.type,
        name: enchantmentName(key),
        groups: /** @type {any} */ (row).groups ?? null,
        params: row.params.map((p) => ({ param: p, label: label(p) })),
        metal: /** @type {any} */ (row).metal ? /** @type {any} */ (row).metal.map((/** @type {number} */ p) => ({ param: p, label: label(p) })) : null,
      };
    }),
    damned: { type: DAMNED_DRAWBACK.type, param: DAMNED_DRAWBACK.param, label: curseWords(DAMNED_DRAWBACK.type, DAMNED_DRAWBACK.param) },
    gems: ALL_GEM_IDS.map((id) => ({ id, name: GEM_NAMES[id], kind: gemKind(id), grade: gemGrade(id) })),
    socketValues: SOCKET_VALUES,
    techniques: Object.fromEntries(
      [...new Set(Object.values(pieces).flatMap((p) => p.techniques))].map((id) => [id, techniqueById(id)?.name ?? id]),
    ),
    bounds: {
      nameMax: TOYBOX_NAME_MAX,
      weightMax: TOYBOX_WEIGHT_MAX,
      numberMax: GOLD_INT_MAX,
      rowsMax: TOYBOX_ROWS_MAX,
      specialMax: SPECIAL_MAX,
      socketsMax: 3,
    },
  });
  return _catalogue;
}
