// @ts-check
// The Profession Scroll's press on the Professions page, under the crafter's limit it frees. It shows for a craft above
// rank 50 while the pack holds a scroll, and for the craft a kept read waits on. The first press arms it and says what
// a read does; the second reads. A kept read is finished with one press, as it was chosen already.
import { JOURNEYMAN_RANK, PROFESSIONS, professionName } from '../../net/professionLaw.js';
import { t } from '../../systems/textManager.js';

/**
 * The page provider's scroll presses (scenes/profScrollHost.js createProfScrolls).
 * @typedef {{ scrollsHeld?: () => number, scrollKept?: () => string | null, readScroll?: (profession: string) => Promise<{ ok: boolean, text: string }> }} ScrollPresses
 */

/** The craft the press is armed for, or null. */
let armedFor = /** @type {string | null} */ (null);
/** Whether a read is being asked now. */
let reading = false;
/** The last read's words, and the craft whose page said them. */
let said = /** @type {{ profession: string, text: string } | null} */ (null);

/** Whether `profession` is one of the five crafts, the tracks the crafter's limit holds. @param {string} profession */
const isCraft = (profession) => PROFESSIONS.some((p) => p.id === profession && p.kind === 'crafting');

/** The press's words before it is pressed, armed, or while it reads. @param {string} profession @param {number} held @param {boolean} kept */
function pressWords(profession, held, kept) {
  if (reading) return t('scrolls.press.reading', 'Reading the scroll...');
  if (kept) return t('scrolls.press.finish', 'Finish reading the Profession Scroll for {profession}', { profession: professionName(profession) });
  if (armedFor === profession) return t('scrolls.press.armed', 'Press again to read it. This cannot be undone.');
  return t('scrolls.press.read', 'Read a Profession Scroll ({n, number} held)', { n: held });
}

/** The lines that say what a read does, before it is chosen. @param {string} profession */
const readNotes = (profession) => [
  t('scrolls.press.note', 'A Profession Scroll takes {profession} back to rank 50, so another craft can pass rank 50. Its choice at rank 100 is cleared.', {
    profession: professionName(profession),
  }),
  t('scrolls.press.firmament', 'If your stars then need more Craft points than you have, all your stars and your birthsign are removed at no cost.'),
];

/**
 * The press for craft `profession`, whose track is `track`, appended to `pane`, with the last read's words below it.
 * @param {HTMLElement} pane @param {(tag: string, className?: string | null, text?: string) => HTMLElement} el
 * @param {string} profession @param {{ rank: number }} track @param {() => void} rerender @param {ScrollPresses | null} scrolls
 */
export function drawScrollPress(pane, el, profession, track, rerender, scrolls) {
  if (!scrolls?.readScroll || !isCraft(profession)) return;
  const keptFor = scrolls.scrollKept?.() ?? null;
  const held = scrolls.scrollsHeld?.() ?? 0;
  const kept = keptFor === profession;
  const shown = keptFor ? kept : held > 0 && track.rank > JOURNEYMAN_RANK;
  if (armedFor !== profession) armedFor = null;
  if (shown) {
    if (!kept) for (const note of readNotes(profession)) pane.append(el('p', 'px-note', note));
    const press = /** @type {HTMLButtonElement} */ (el('button', 'act prof-scroll', pressWords(profession, held, kept)));
    press.type = 'button';
    press.disabled = reading;
    press.onclick = async () => {
      if (!kept && armedFor !== profession) {
        armedFor = profession;
        said = null;
        rerender();
        return;
      }
      armedFor = null;
      reading = true;
      rerender();
      try {
        const answer = await scrolls.readScroll?.(profession);
        said = answer?.text ? { profession, text: answer.text } : null;
      } finally {
        reading = false;
        rerender();
      }
    };
    pane.append(press);
  }
  if (said?.profession === profession) pane.append(el('p', 'prof-word', said.text));
}
