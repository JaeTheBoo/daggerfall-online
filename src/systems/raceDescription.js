// @ts-check
// A race's description, as the race screen's Yes/No box shows it: Daggerfall's own TEXT.RSC record for its eight races,
// and the game's own words for the Orc, laid out in the records' shape (centred rows, the question last).

import { t } from './textManager.js';
import { wrapTutorialText } from './tutorials.js';

/** Characters a row holds: Daggerfall's race records wrap near this, so the Orc's box is as wide as theirs. */
const DESCRIPTION_ROW_CHARACTERS = 50;

/** The Orc's description in the records' shape. @returns {Array<{ text: string, center: boolean }>} */
function orcDescriptionRows() {
  const story = [
    t('chargen.race.orc.home', 'Orcs hail from Orsinium, in the Wrothgarian Mountains of High Rock.'),
    t('chargen.race.orc.people', 'You are part of a strong, green-skinned people, famed as fearless warriors and the finest smiths in Tamriel.'),
    t('chargen.race.orc.gifts', 'Orcs strike hard with axes and maces, shrug off poison and disease, and bear the mountain cold.'),
  ].join(' ');
  return [
    ...wrapTutorialText(story, DESCRIPTION_ROW_CHARACTERS).map((text) => ({ text, center: true })),
    { text: t('chargen.race.orc.ask', 'Is your character to be an Orc?'), center: true },
  ];
}

/** The races whose description is the game's own, by races.js key. */
const OWN_DESCRIPTIONS = Object.freeze({ Orc: orcDescriptionRows });

/**
 * A race's description rows: its TEXT.RSC record, or the game's own words for a race Daggerfall lacks.
 * @param {{ key: string, descriptionId: number | null } | null | undefined} race
 * @param {{ linesById: (id: number) => Array<{ text: string, center: boolean }> } | null} textRsc
 * @returns {Array<{ text: string, center: boolean }>}
 */
export function raceDescriptionRows(race, textRsc) {
  if (!race) return [];
  const own = OWN_DESCRIPTIONS[/** @type {keyof typeof OWN_DESCRIPTIONS} */ (race.key)];
  if (own) return own();
  return textRsc && race.descriptionId != null ? textRsc.linesById(race.descriptionId) : [];
}
