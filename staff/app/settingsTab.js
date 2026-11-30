// The Settings tab: every setting the servers take while they run, grouped by where it is kept, each with an input, a
// hover card saying what it controls, and Save. It reads and saves through the tab's staff session (staffDoor.js); the
// service lets an Aedra alone save, checks each value by its setting's own law, and writes each change in the audit log.
import { h, fill } from './dom.js';
import { doorGate, refusalWords, GATE_WORDS } from './actionsModel.js';
import { INPUT_OF_KIND, groupStateWords, heldWords, valueWords, draftOf, draftChanged, valueFromDraft, saveable, savedWords, tipLines } from './settingsModel.js';
import { createSettingsMock } from './settingsMock.js';

/**
 * @param {{ data?: any, staff: any, setStatus: (words: string, warn?: boolean) => void }} deps
 */
export function createSettingsTab({ data, staff, setStatus }) {
  const el = h('div', { class: 'page settings' }, h('p', { class: 'quiet', text: 'Opening your staff session.' }));
  const tip = h('div', { class: 'tip settingtip', hidden: true });
  const mock = data?.mock?.() ? createSettingsMock() : null;
  const call = (path, body = {}) => (mock ? Promise.resolve(mock.answer(path, body)) : staff.call(path, body));
  let opened = false;
  const groupsEl = h('div', { class: 'settinggroups' });

  function showTip(event, setting) {
    tip.replaceChildren(h('b', { text: setting.key }), ...tipLines(setting).map((line) => h('div', { text: line })));
    tip.hidden = false;
    const box = el.getBoundingClientRect();
    const width = tip.offsetWidth || 280;
    tip.style.left = `${Math.max(4, Math.min(event.clientX - box.left + 14, box.width - width - 4))}px`;
    tip.style.top = `${event.clientY - box.top + 14}px`;
  }
  const hideTip = () => {
    tip.hidden = true;
  };

  /** The input a setting draws, and how to read its draft back. @param {any} setting */
  function inputOf(setting) {
    const kind = INPUT_OF_KIND[setting.kind] ?? 'text';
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

  async function save(setting, value, button) {
    button.disabled = true;
    const answer = await call('/v1/staff/config/set', { system: setting.system, key: setting.key, value });
    const said = savedWords(setting, answer);
    if (said) setStatus(said.words, said.warn);
    else setStatus(refusalWords(answer.error), true);
    if (answer.ok && answer.data?.ok !== false) await load();
    else button.disabled = false;
  }

  /** One setting's row: its name and where its value comes from, its input, Save, and its hover card. */
  function settingRow(setting) {
    const input = inputOf(setting);
    const why = h('span', { class: 'fault' });
    const saveButton = h('button', { class: 'btn', type: 'button', disabled: true }, 'Save');
    const check = () => {
      const draft = input.read();
      const ready = saveable(setting, draft);
      saveButton.disabled = !ready;
      const reading = valueFromDraft(setting, draft);
      why.textContent = setting.editable && draftChanged(setting, draft) && !reading.ok ? reading.why : '';
    };
    input.el.addEventListener('input', check);
    input.el.addEventListener('change', check);
    saveButton.addEventListener('click', () => {
      const reading = valueFromDraft(setting, input.read());
      if (reading.ok) save(setting, reading.value, saveButton);
    });
    // a setting the relay holds may be handed back to its var, as `/relay <setting> -` does
    const backToVar = setting.system === 'relay' && setting.held && setting.editable
      ? h('button', { class: 'btn', type: 'button', onclick: (event) => save(setting, null, event.currentTarget) }, 'Back to its var')
      : null;
    const row = h(
      'div',
      { class: `setting${setting.editable ? '' : ' readonly'}` },
      h('div', { class: 'settingname' }, h('b', { class: 'mono', text: setting.key }), h('span', { class: 'dim', text: setting.editable ? heldWords(setting) : `${heldWords(setting)} · needs a restart` })),
      h('div', { class: 'settinginput' }, input.el, why),
      h('div', { class: 'acts' }, setting.editable ? saveButton : null, backToVar),
    );
    row.addEventListener('pointermove', (event) => showTip(event, setting));
    row.addEventListener('pointerleave', hideTip);
    return row;
  }

  function groupCard(group) {
    const stateWords = groupStateWords(group);
    return h(
      'section',
      { class: 'card' },
      h('header', null, h('h2', { text: group.title }), h('span', { class: 'dim', text: `${group.settings.length} ${group.settings.length === 1 ? 'setting' : 'settings'}` })),
      h('div', { class: 'body' }, stateWords ? h('p', { class: 'notice', text: stateWords }) : null, ...group.settings.map((setting) => settingRow(setting))),
    );
  }

  async function load() {
    const answer = await call('/v1/staff/config', {});
    if (!answer.ok) {
      fill(groupsEl, h('p', { class: 'quiet', text: refusalWords(answer.error) }));
      return;
    }
    fill(groupsEl, ...(answer.data.groups ?? []).map(groupCard));
  }

  async function start() {
    if (opened) return;
    const door = mock ? { ok: true, data: { handle: 'Mock Aedra' } } : await staff.open();
    const gate = doorGate(door);
    if (gate !== 'open') {
      fill(el, gate === 'signin'
        ? h('p', { class: 'gate-line', role: 'status' }, 'Sign in to the game in this browser first. ', h('a', { href: '../enter/' }, 'Sign in'))
        : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error }));
      return;
    }
    opened = true;
    fill(
      el,
      h('div', { class: 'notice' }, `Staff: ${door.data.handle}. Settings change the servers while they run. Only an Aedra may save, and each change is written in the staff audit log.`),
      groupsEl,
      tip,
    );
    await load();
  }

  return { el, start, refresh: () => (opened ? load() : start()), stop() {} };
}
