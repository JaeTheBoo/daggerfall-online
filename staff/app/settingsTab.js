// The Settings tab: every setting the servers take, grouped by where it is kept, each with an input, Save, and the
// lines under it that say what it controls and what each value does. It reads and saves through the tab's staff session
// (staffDoor.js); the service lets an Admin alone read or save, checks each value by its setting's own law, and writes
// each change in the audit log. A setting read at start asks first, since saving it restarts the servers that read it.
// A shown setting draws its value as words, with no input and no button: nothing on the page can change it.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { doorGate, refusalWords, GATE_WORDS } from './actionsModel.js';
import {
  INPUT_OF_KIND, groupStateWords, groupStateBad, heldWords, valueWords, draftOf, draftChanged, valueFromDraft, saveable, savedWords, valueLines, valuesLine, restartWarning, backToVarWarning, restartedWords, restartsRunning, RESTART_WAIT,
} from './settingsModel.js';
import { createSettingsMock } from './settingsMock.js';

/**
 * @param {{ data?: any, staff: any, setStatus: (words: string, warn?: boolean) => void, wait?: (ms: number) => Promise<void> }} deps
 */
export function createSettingsTab({ data, staff, setStatus, wait = (ms) => new Promise((done) => setTimeout(done, ms)) }) {
  const el = h('div', { class: 'page settings' }, h('p', { class: 'quiet', text: 'Opening your staff session.' }));
  const mock = data?.mock?.() ? createSettingsMock() : null;
  const call = (path, body = {}) => (mock ? Promise.resolve(mock.answer(path, body)) : staff.call(path, body));
  let opened = false;
  const groupsEl = h('div', { class: 'settinggroups' });

  /** The input a setting draws, and how to read its draft back. @param {any} setting */
  function inputOf(setting) {
    // a setting that cannot change here shows its value as words, never an input that would look editable
    const kind = setting.editable ? (INPUT_OF_KIND[setting.kind] ?? 'text') : 'none';
    const start = draftOf(setting);
    if (kind === 'select') {
      const choices = setting.choices ?? [];
      const select = h('select', { 'aria-label': setting.key }, ...(choices.includes(start) ? [] : [h('option', { value: '', text: start ? `${start} (not a choice)` : 'unset' })]), ...choices.map((choice) => h('option', { value: choice, selected: choice === start, text: choice })));
      return { el: select, read: () => select.value };
    }
    if (kind === 'json') {
      const area = h('textarea', { rows: String(Math.min(10, Math.max(3, start.split('\n').length))), spellcheck: 'false', 'aria-label': setting.key });
      area.value = start;
      return { el: area, read: () => area.value };
    }
    if (kind === 'limit') {
      const amber = h('input', { type: 'number', min: '0', step: 'any', placeholder: 'none', 'aria-label': `${setting.key} amber` });
      const red = h('input', { type: 'number', min: '0', step: 'any', placeholder: 'none', 'aria-label': `${setting.key} red` });
      amber.value = start.amber;
      red.value = start.red;
      return { el: h('span', { class: 'limitpair' }, h('label', null, 'Amber ', amber), h('label', null, 'Red ', red)), read: () => ({ amber: amber.value, red: red.value }) };
    }
    if (kind === 'none') return { el: h('span', { class: 'mono dim', text: valueWords(setting) }), read: () => null };
    const field = h('input', { type: 'text', maxlength: '512', 'aria-label': setting.key });
    field.value = start;
    return { el: field, read: () => field.value };
  }

  /**
   * Asks the settings again until the service answers and the box's door says its restarts are done: a restart of the
   * account service leaves it silent a while, and it may answer once more before the door reaches it.
   */
  async function loadAfterRestart() {
    for (let tries = 0; tries < RESTART_WAIT.tries; tries++) {
      await wait(RESTART_WAIT.everyMs);
      const groups = await load();
      if (groups && !restartsRunning(groups)) return true;
    }
    setStatus('The servers did not answer after the restart. Reload the page in a moment.', true);
    return false;
  }

  async function save(setting, value, button) {
    button.disabled = true;
    const answer = await call('/v1/staff/config/set', { system: setting.system, key: setting.key, value, ...(setting.restart ? { restart: true } : {}) });
    const said = savedWords(setting, answer);
    if (said) setStatus(said.words, said.warn);
    else setStatus(refusalWords(answer.error), true);
    if (!answer.ok || answer.data?.ok === false) {
      button.disabled = false;
      return;
    }
    if (!setting.restart) {
      await load();
      return;
    }
    if (await loadAfterRestart()) setStatus(restartedWords(setting), false);
  }

  /** What controls the setting and what each of its values does, shown under its row. @param {any} setting */
  function explainOf(setting) {
    const lines = valueLines(setting);
    return h(
      'div',
      { class: 'settingexplain' },
      setting.words ? h('p', { class: 'settingwords', text: setting.words }) : null,
      lines.length
        ? h('ul', { class: 'settingvalues' }, ...lines.map((line) => h('li', { class: line.current ? 'current' : '' }, h('b', { class: 'mono', text: line.value }), ` ${line.words}`)))
        : null,
      valuesLine(setting) ? h('p', { class: 'dim', text: valuesLine(setting) }) : null,
      !setting.editable && setting.locked ? h('p', { class: 'notice', text: setting.locked }) : null,
    );
  }

  /** One setting's row: its name and where its value comes from, its input, Save, and what it does. */
  function settingRow(setting) {
    const input = inputOf(setting);
    const why = h('span', { class: 'fault' });
    const confirmSlot = h('div', { class: 'settingconfirm' });
    const saveButton = h('button', { class: 'btn', type: 'button', disabled: true, hint: 'Saves the value. A setting read at start asks before it restarts servers.' }, 'Save');
    const check = () => {
      const draft = input.read();
      saveButton.disabled = !saveable(setting, draft);
      const reading = valueFromDraft(setting, draft);
      why.textContent = setting.editable && draftChanged(setting, draft) && !reading.ok ? reading.why : '';
      fill(confirmSlot);
    };
    input.el.addEventListener('input', check);
    input.el.addEventListener('change', check);
    /** Sends a value, or for a setting read at start, first says which servers it restarts and waits for the yes. */
    const send = (value, button) => {
      const handingBack = setting.system === 'relay' && value === null;
      if (!setting.restart && !handingBack) {
        save(setting, value, button);
        return;
      }
      const yesButton = h('button', { class: 'btn danger', type: 'button', hint: setting.restart ? 'Saves and restarts the servers that read it.' : 'Hands the setting back to its var.' }, setting.restart ? 'Save and restart' : 'Back to its var');
      yesButton.addEventListener('click', () => {
        fill(confirmSlot);
        save(setting, value, button);
      });
      const words = setting.restart ? restartWarning(setting) : backToVarWarning(setting);
      fill(confirmSlot, h('div', { class: 'actform', role: 'alert' }, h('span', { text: words }), yesButton, h('button', { class: 'btn', type: 'button', hint: 'Nothing is saved.', onclick: () => fill(confirmSlot) }, 'Cancel')));
    };
    saveButton.addEventListener('click', () => {
      const reading = valueFromDraft(setting, input.read());
      if (reading.ok) send(reading.value, saveButton);
    });
    // a setting the relay holds may be handed back to its var, as `/relay <setting> -` does, and one the box's file
    // holds back to the deploy's word
    const backWords = setting.system === 'relay' ? 'Back to its var' : setting.system === 'restart' ? "Back to the deploy's word" : null;
    const backToVar = backWords && setting.held && setting.editable
      ? h('button', { class: 'btn', type: 'button', hint: 'Stops this page holding the value, so the deploy sets it again.', onclick: (event) => send(null, event.currentTarget) }, backWords)
      : null;
    return h(
      'div',
      { class: `setting${setting.editable ? '' : ' readonly'}` },
      h('div', { class: 'settingname' }, h('b', { class: 'mono', text: setting.key }), h('span', { class: 'dim', text: heldWords(setting) })),
      h('div', { class: 'settinginput' }, input.el, why),
      h('div', { class: 'acts' }, setting.editable ? saveButton : null, backToVar),
      explainOf(setting),
      confirmSlot,
    );
  }

  function groupCard(group) {
    const stateWords = groupStateWords(group);
    return h(
      'section',
      { class: 'card' },
      h('header', null, h('h2', { text: group.title }), h('span', { class: 'dim', text: `${group.settings.length} ${group.settings.length === 1 ? 'setting' : 'settings'}` })),
      h(
        'div',
        { class: 'body' },
        group.note ? h('p', { class: 'dim', text: group.note }) : null,
        stateWords ? h('p', { class: groupStateBad(group) ? 'notice bad' : 'notice', text: stateWords }) : null,
        ...group.settings.map((setting) => settingRow(setting)),
      ),
    );
  }

  /** Draws every group, or the refusal: the groups the service answered, or null. */
  async function load() {
    const answer = await call('/v1/staff/config', {});
    if (!answer.ok) {
      fill(groupsEl, h('p', { class: 'quiet', text: refusalWords(answer.error) }));
      return null;
    }
    const groups = answer.data.groups ?? [];
    fill(groupsEl, ...groups.map(groupCard));
    return groups;
  }

  async function start() {
    if (opened) return;
    const door = mock ? { ok: true, data: { handle: 'Mock Admin', role: 'admin' } } : await staff.open();
    // the service refuses every settings door to anyone but an Admin; the page asks nothing of it for anyone else
    const gate = door?.ok && door.data?.role !== 'admin' ? 'not-admin' : doorGate(door);
    if (gate !== 'open') {
      fill(el, gate === 'signin'
        ? signInLine(staff)
        : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error }));
      return;
    }
    opened = true;
    fill(
      el,
      h('div', { class: 'notice' }, `Staff: ${door.data.handle}. Settings change the servers. Only an Admin may read or save them, and each change is written in the staff audit log.`),
      groupsEl,
    );
    await load();
  }

  return { el, start, refresh: () => (opened ? load() : start()), stop() {} };
}
