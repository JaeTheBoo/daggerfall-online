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
        sets: choices.filter((choice) => choice.kind === 'set').map((choice) => ({ id: choice.id, record: aethericRecordOf(piece, choice.id)?.name ?? null })),
        techniques: techniquesFor(piece),
        legendaries: choices.filter((choice) => choice.kind === 'legendary').map((choice) => choice.id),
        gilded: choices.filter((choice) => choice.kind === 'gilded').map((choice) => choice.id),
        imprints: legends.filter((record) => recordFitsGroup(record, piece) && powerFits(piece, powerOf(record.id))).map((record) => record.id),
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
          params: kind.params ? kind.params.map((/** @type {any} */ param) => ({ param, label: paramLabel(id, param) })) : null,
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
      ['Weapons', 'Armor', 'Jewellery'].map((group) => [group, rareFlavoursFor(group).map((flavour, i) => ({ index: i, label: rowName(flavour) }))]),
    ),
    kinds,
    pieces,
    legendaries: legends.map((record) => ({
      id: record.id,
      name: record.name,
      group: record.group,
      affixes: record.affixes.map((/** @type {any} */ a) => ({ id: a.id, ...(a.param !== undefined ? { param: a.param } : {}), value: a.value })),
      enchantment: record.enchantment ? rowName(record.enchantment) : null,
      power: powerOf(record.id) ? { name: powerOf(record.id)?.name ?? null, text: powerOf(record.id)?.text ?? null } : null,
    })),
    gilded: GILDED_RECORDS.map((record) => ({ id: record.id, name: record.name, group: record.group, template: record.templateIndex, power: { name: record.power.name, text: record.power.text } })),
    sets: SIGIL_SET_IDS.map((id) => ({ id, name: /** @type {any} */ (SIGIL_SETS)[id]?.name ?? id })),
    stages: SIGIL_STAGES.map((stage, i) => ({ param: i, label: stage.name, xp: stage.xp })),
    sigil: { partyMax: PARTY_MAX, xpMax: SIGIL_XP_MAX, bands: SIGIL_BANDS },
    curses: CURSE_DRAWBACKS.map((row) => {
      const key = Object.keys(ENCHANTMENT_TYPES).find((k) => /** @type {any} */ (ENCHANTMENT_TYPES)[k] === row.type) ?? '';
      const label = (/** @type {number} */ param) => enchantmentParamName(key, param);
      return {
        type: row.type,
        name: enchantmentName(key),
        groups: /** @type {any} */ (row).groups ?? null,
        params: row.params.map((param) => ({ param, label: label(param) })),
        metal: /** @type {any} */ (row).metal ? /** @type {any} */ (row).metal.map((/** @type {number} */ param) => ({ param, label: label(param) })) : null,
      };
    }),
    damned: { type: DAMNED_DRAWBACK.type, param: DAMNED_DRAWBACK.param, label: curseWords(DAMNED_DRAWBACK.type, DAMNED_DRAWBACK.param) },
    gems: ALL_GEM_IDS.map((id) => ({ id, name: GEM_NAMES[id], kind: gemKind(id), grade: gemGrade(id) })),
    socketValues: SOCKET_VALUES,
    techniques: Object.fromEntries(
      [...new Set(Object.values(pieces).flatMap((entry) => entry.techniques))].map((id) => [id, techniqueById(id)?.name ?? id]),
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
