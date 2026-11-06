// @ts-check
// The eight note keys while an instrument is up (systems/instruments/instrumentPlay.js). They are the quick keys the
// player has bound (the quickslots' four and the hotbar's 5 to 8), so this listener takes them first, on the window's
// capture, and stops them there: no slot is used and no host sees the press. The attack button plays the last note
// again. Nothing is taken while a window is up, while text is typed, or with no instrument up.
import { eventActions, isTextEntryTarget, hostPaused, isSwingButton } from './input.js';
import { instrumentHoldsKeys, noteOfAction, playNote, replayNote } from '../systems/instruments/instrumentPlay.js';

/** The note a key event plays, 1 to 8, or 0. */
export function noteOfEvent(e) {
  for (const action of eventActions(e)) {
    const note = noteOfAction(action);
    if (note) return note;
  }
  return 0;
}

const free = (e) => instrumentHoldsKeys() && hostPaused() !== true && !isTextEntryTarget(e?.target);

let _installed = null;
/** Listen once on `win`. Answers whether the listeners stand. */
export function installInstrumentKeys(win = globalThis.window) {
  if (_installed || !win?.addEventListener) return !!_installed;
  const onKey = (e) => {
    if (!free(e) || e.metaKey || e.ctrlKey || e.altKey) return;
    const note = noteOfEvent(e);
    if (!note) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (!e.repeat) playNote(note);
  };
  const onMouse = (e) => {
    if (!free(e) || !globalThis.document?.pointerLockElement || !isSwingButton(e.button)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    replayNote();
  };
  win.addEventListener('keydown', onKey, true);
  win.addEventListener('mousedown', onMouse, true);
  _installed = { win, onKey, onMouse };
  return true;
}
