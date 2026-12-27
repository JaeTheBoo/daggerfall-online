// @ts-check
// The Specialize press on the Professions page. A craft rises past rank 50 only once its player specializes in it, and
// only three crafts can. The press shows on a craft at rank 50 while a place is free. The first press arms it and says
// what it does; the second asks the account service. With every place taken it is gone.
import { CRAFTS_ABOVE_JOURNEYMAN, JOURNEYMAN_RANK, professionName, specializeRefusalOf } from '../../net/professionLaw.js';
import { accountRefusalText } from '../../net/accountClient.js';
import { t } from '../../systems/textManager.js';

/** The craft the press is armed for, or null. */
let armedFor = /** @type {string | null} */ (null);
/** Whether the service is being asked now. */
let asking = false;
/** The last refusal's words, and the craft whose page said them. */
let said = /** @type {{ profession: string, text: string } | null} */ (null);

/** Forgets the armed press and the last refusal, as the pages do when they close. */
export function resetSpecializePress() {
  armedFor = null;
  said = null;
}

/** The press's words: before it is pressed, armed, or while the service answers. @param {string} profession */
function pressWords(profession) {
  if (asking) return t('prof.specialize.asking', 'Specializing...');
  if (armedFor === profession)
    return t('prof.specialize.armed', 'Press again to specialize in {profession}.', { profession: professionName(profession) });
  return t('prof.specialize.press', 'Specialize in {profession}', { profession: professionName(profession) });
}

/**
 * The press for craft `profession`, appended to `pane` where its player can specialize in it now, with the last
 * refusal's words below it.
 * @param {HTMLElement} pane @param {(tag: string, className?: string | null, text?: string) => HTMLElement} el
 * @param {string} profession @param {any} book the page's profession book (net/profBook.js) @param {() => void} rerender
 */
export function drawSpecializePress(pane, el, profession, book, rerender) {
  if (armedFor !== profession) armedFor = null;
  const shown = typeof book?.specialize === 'function' && specializeRefusalOf(book.state?.tracks?.values?.() ?? [], profession) === null;
  if (shown) {
    pane.append(
      el(
        'p',
        'px-note',
        t('prof.specialize.note', '{profession} stops at rank {rank} until you specialize in it. You can specialize in {max, number} crafts.', {
          profession: professionName(profession),
          rank: JOURNEYMAN_RANK,
          max: CRAFTS_ABOVE_JOURNEYMAN,
        }),
      ),
    );
    const press = /** @type {HTMLButtonElement} */ (el('button', 'act primary prof-specialize', pressWords(profession)));
    press.type = 'button';
    press.disabled = asking;
    press.onclick = async () => {
      if (armedFor !== profession) {
        armedFor = profession;
        said = null;
        rerender();
        return;
      }
      armedFor = null;
      asking = true;
      rerender();
      try {
        const answer = await book.specialize(profession);
        said = answer?.ok ? null : { profession, text: accountRefusalText(answer?.error) };
      } finally {
        asking = false;
        rerender();
      }
    };
    pane.append(press);
  }
  if (said?.profession === profession) pane.append(el('p', 'prof-word', said.text));
}
