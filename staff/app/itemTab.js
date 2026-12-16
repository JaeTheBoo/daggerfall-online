// The Create Item tab: make any item the game makes, enchanted with the item maker's powers and negative effects, and
// give it to a character found by name. Preview asks the service to mint the piece and the item law to judge it; Give
// sends the same form with a reason and a note. The service checks the Admin, refuses a piece the law finds and writes
// the gift in the staff audit log.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { doorGate, GATE_WORDS } from './actionsModel.js';
import {
  GIVE_REASON_WORDS, SUGGESTIONS_MAX, CHARACTER_SEARCH_WAIT_MS, GIVE_NOTE_MAX, GIVE_NUMBER_MAX, itemRefusalWords, itemMatches,
  itemLine, characterSuggestion, distinctGroups, fieldsFor, enchantChoices, enchantOf, hasSettings, settingWords,
  enchantRowsLeft, chosenCost, giveBody, bodyPrint, previewView, giveFault, giveDoneWords,
} from './itemModel.js';

const quiet = (words) => h('p', { class: 'quiet', text: words });

/**
 * A text box with suggestions under it: typing asks `find`, which answers the rows through `show`; Up and Down move
 * through them, Enter or a click picks one. A row `view` marks disabled is shown and never picked.
 * @param {{ label: string, placeholder: string, maxLength: number, find: (typed: string, show: (rows: any[]) => void) => void,
 *   view: (row: any) => { title: string, facts?: string, mark?: string, disabled?: boolean }, onPick: (row: any) => void, onType?: () => void }} options
 */
function createPicker({ label, placeholder, maxLength, find, view, onPick, onType }) {
  const input = h('input', { type: 'text', placeholder, maxlength: String(maxLength), autocomplete: 'off', role: 'combobox', 'aria-autocomplete': 'list', 'aria-expanded': 'false', 'aria-label': label });
  const list = h('div', { class: 'suggestions', role: 'listbox', 'aria-label': `${label} suggestions` });
  let rows = [];
  let active = -1;
  const pickable = (index) => index >= 0 && index < rows.length && !view(rows[index]).disabled;

  function draw() {
    fill(
      list,
      ...rows.map((row, index) => {
        const shown = view(row);
        const button = h(
          'button',
          {
            type: 'button', class: `suggestion${index === active ? ' active' : ''}`, role: 'option', 'aria-selected': String(index === active), disabled: shown.disabled === true,
            // a press keeps the box focused, so its blur does not take the list away before the click lands
            onmousedown: (event) => event.preventDefault(),
            onclick: () => pick(row),
          },
          h('b', { text: shown.title }),
          shown.facts ? h('span', { class: 'dim', text: ` ${shown.facts}` }) : null,
          shown.mark ? h('span', { class: 'mark', text: ` ${shown.mark}` }) : null,
        );
        return button;
      }),
    );
    input.setAttribute('aria-expanded', String(rows.length > 0));
  }
  function show(found) {
    rows = Array.isArray(found) ? found : [];
    active = rows.findIndex((_, index) => pickable(index));
    draw();
  }
  function pick(row) {
    if (view(row).disabled) return;
    input.value = view(row).title;
    show([]);
    onPick(row);
  }
  function move(step) {
    for (let tries = 0, index = active; tries < rows.length; tries++) {
      index = (index + step + rows.length) % rows.length;
      if (pickable(index)) {
        active = index;
        draw();
        return;
      }
    }
  }
  input.addEventListener('input', () => {
    onType?.();
    find(input.value, show);
  });
  input.addEventListener('keydown', (event) => {
    if ((event.key === 'ArrowDown' || event.key === 'ArrowUp') && rows.length) {
      event.preventDefault();
      move(event.key === 'ArrowDown' ? 1 : -1);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      if (pickable(active)) pick(rows[active]);
    } else if (event.key === 'Escape') show([]);
  });
  input.addEventListener('blur', () => show([]));
  return { input, list, clear: () => { input.value = ''; show([]); } };
}

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void,
 *   toast?: (words: string, options?: { warn?: boolean }) => unknown, searchWaitMs?: number }} deps
 */
export function createItemTab({ staff, setStatus, toast = () => null, searchWaitMs = CHARACTER_SEARCH_WAIT_MS }) {
  const el = h('div', { class: 'page createitem' }, quiet('Opening your staff session.'));
  let opened = false;
  /** The item list the service answered, read once while the tab lives. */
  let catalogue = null;
  /** What the form holds. Each enchantment row is a power or a negative effect, its key and its setting. */
  const form = { character: null, template: null, group: null, material: null, count: 1, gold: null, enchants: [] };
  let preview = null;
  let previewPrint = '';

  const detailsSlot = h('div', { class: 'giveform' });
  const powersSlot = h('div', { class: 'enchantrows' });
  const negativesSlot = h('div', { class: 'enchantrows' });
  const addPower = h('button', { class: 'btn', type: 'button', hint: 'Adds a row for an enchantment power.', onclick: () => addEnchant(false) }, 'Add power');
  const addNegative = h('button', { class: 'btn', type: 'button', hint: 'Adds a row for a negative effect, which lowers the cost.', onclick: () => addEnchant(true) }, 'Add negative effect');
  const costLine = h('p', { class: 'dim' });
  const faultLine = h('p', { class: 'fault', role: 'status' });
  const previewButton = h('button', { class: 'btn start', type: 'button', hint: 'Shows the item as the game makes it. Nothing is given yet.', onclick: () => askPreview() }, 'Preview');
  const previewSlot = h('div');
  const pickedCharacter = h('p', { class: 'picked' });
  const pickedItem = h('p', { class: 'picked' });

  // ═══ THE CHARACTER: a name typed, the service's search asked once the typing rests ═══

  let searchTimer = 0;
  let searchTurn = 0;
  const characterPicker = createPicker({
    label: 'Character',
    placeholder: 'A character or account name',
    maxLength: 32,
    find(typed, show) {
      clearTimeout(searchTimer);
      const word = typed.trim();
      searchTurn += 1;
      if (!word) {
        show([]);
        return;
      }
      const turn = searchTurn;
      searchTimer = setTimeout(async () => {
        const answer = await staff.call('/v1/staff/characters', { q: word });
        // a later key asked again: this answer is for words no longer in the box
        if (turn !== searchTurn) return;
        if (!answer.ok) {
          setStatus(itemRefusalWords(answer.error), true);
          show([]);
          return;
        }
        show((answer.data?.characters ?? []).slice(0, SUGGESTIONS_MAX).map(characterSuggestion));
      }, searchWaitMs);
    },
    view: (row) => ({ title: row.title, facts: row.facts, mark: row.dead ? 'dead: cannot receive items' : '', disabled: row.dead }),
    onPick(row) {
      form.character = { id: row.id, name: row.name, dead: row.dead };
      pickedCharacter.textContent = `Giving to ${row.name}.`;
      changed();
    },
    onType() {
      if (!form.character) return;
      form.character = null;
      pickedCharacter.textContent = '';
      changed();
    },
  });

  // ═══ THE ITEM: a name from the game's own list ═══

  const itemPicker = createPicker({
    label: 'Item',
    placeholder: 'An item name',
    maxLength: 48,
    find: (typed, show) => show(itemMatches(catalogue?.items ?? [], typed)),
    view: (item) => itemLine(item),
    onPick(item) {
      form.template = item.i;
      form.group = distinctGroups(item)[0] ?? null;
      form.material = fieldsFor(catalogue, form).materials?.[0]?.[0] ?? null;
      form.count = 1;
      form.gold = null;
      pickedItem.textContent = `${item.name}, ${distinctGroups(item).join(', ')}.`;
      renderDetails();
      renderEnchants();
      changed();
    },
    onType() {
      if (form.template == null) return;
      form.template = null;
      pickedItem.textContent = '';
      renderDetails();
      renderEnchants();
      changed();
    },
  });

  const field = (label, input, wide = false) => h('label', { class: `field${wide ? ' wide' : ''}` }, h('span', { text: label }), input);
  const numberInput = (value, onValue) => {
    const input = h('input', { type: 'number', min: '1', max: String(GIVE_NUMBER_MAX), step: '1', inputmode: 'numeric', value: value == null ? '' : String(value) });
    input.addEventListener('input', () => {
      onValue(Number.isFinite(input.valueAsNumber) ? Math.trunc(input.valueAsNumber) : NaN);
      changed();
    });
    return input;
  };
  const choice = (choices, picked, onValue) => {
    const select = h('select', null, ...choices.map(([value, words]) => h('option', { value: String(value), selected: value === picked, text: words })));
    select.addEventListener('change', () => onValue(select.value));
    return select;
  };

  /** The fields the picked item takes, drawn again when the item or its group changes. */
  function renderDetails() {
    const fields = fieldsFor(catalogue, form);
    const parts = [];
    if (fields.groups) {
      parts.push(field('Group', choice(fields.groups.map((group) => [group, group]), fields.group, (value) => {
        form.group = value;
        form.material = fieldsFor(catalogue, form).materials?.[0]?.[0] ?? null;
        renderDetails();
        renderEnchants();
        changed();
      })));
    }
    if (fields.materials) {
      parts.push(field('Material', choice(fields.materials, form.material, (value) => {
        form.material = Number(value);
        changed();
      })));
    }
    if (fields.count) parts.push(field('Count', numberInput(form.count, (value) => { form.count = value; })));
    if (fields.gold) parts.push(field('Gold value', numberInput(form.gold, (value) => { form.gold = value; })));
    fill(detailsSlot, ...parts);
  }

  // ═══ ENCHANTMENTS: the item maker's powers and negative effects ═══

  function addEnchant(side) {
    if (!enchantRowsLeft(catalogue, form)) return;
    form.enchants.push({ side, key: null, param: null });
    renderEnchants();
    changed();
  }

  function enchantRow(row) {
    const group = fieldsFor(catalogue, form).group;
    const choices = enchantChoices(catalogue, { side: row.side, group });
    const keySelect = h(
      'select',
      { 'aria-label': row.side ? 'Negative effect' : 'Power' },
      h('option', { value: '', text: row.side ? 'Pick a negative effect' : 'Pick a power' }),
      ...choices.map((enchant) => h('option', { value: enchant.key, selected: enchant.key === row.key, text: enchant.name })),
    );
    keySelect.addEventListener('change', () => {
      const known = enchantOf(catalogue, keySelect.value);
      row.key = known ? known.key : null;
      row.param = known ? known.params[0][0] : null;
      renderEnchants();
      changed();
    });
    const known = enchantOf(catalogue, row.key);
    let setting = null;
    if (known && hasSettings(known)) {
      setting = choice(known.params.map((param) => [param[0], settingWords(param)]), row.param, (value) => {
        row.param = Number(value);
        changed();
      });
      setting.setAttribute('aria-label', `${known.name} setting`);
    } else if (known) setting = h('span', { class: 'dim', text: settingWords(known.params[0]) });
    const remove = h('button', {
      class: 'btn', type: 'button', 'aria-label': 'Take this row away', hint: 'Takes this row away.',
      onclick: () => {
        form.enchants = form.enchants.filter((other) => other !== row);
        renderEnchants();
        changed();
      },
    }, 'Remove');
    return h('div', { class: 'enchantrow' }, keySelect, setting, remove);
  }

  function renderEnchants() {
    fill(powersSlot, ...form.enchants.filter((row) => !row.side).map(enchantRow));
    fill(negativesSlot, ...form.enchants.filter((row) => row.side).map(enchantRow));
    const roomLeft = enchantRowsLeft(catalogue, form) > 0;
    addPower.disabled = !roomLeft;
    addNegative.disabled = !roomLeft;
    costLine.textContent = form.enchants.length
      ? `The chosen settings cost ${chosenCost(catalogue, form.enchants)}. The preview also counts what a power brings with it.`
      : '';
  }

  // ═══ PREVIEW AND GIVE ═══

  /** The form changed: Preview's fault said, and a preview that no longer fits is shut. */
  function changed() {
    const made = catalogue ? giveBody(catalogue, form) : { fault: 'The item list is not read yet.' };
    faultLine.textContent = 'fault' in made ? made.fault : '';
    previewButton.disabled = 'fault' in made;
    renderGive();
  }

  async function askPreview() {
    const made = giveBody(catalogue, form);
    if ('fault' in made) {
      faultLine.textContent = made.fault;
      return;
    }
    previewButton.disabled = true;
    fill(previewSlot, quiet('Making the piece on the service.'));
    const answer = await staff.call('/v1/staff/item/give', made.body);
    previewButton.disabled = false;
    if (!answer.ok) {
      preview = null;
      fill(previewSlot, quiet(itemRefusalWords(answer.error)));
      setStatus(itemRefusalWords(answer.error), true);
      return;
    }
    preview = answer.data;
    previewPrint = bodyPrint(made.body);
    drawPreview();
  }

  const reasonSelect = h('select', { 'aria-label': 'Reason' });
  const noteInput = h('input', { type: 'text', maxlength: String(GIVE_NOTE_MAX), placeholder: 'Why they get it', 'aria-label': 'Note' });
  const giveButton = h('button', { class: 'btn danger', type: 'button', hint: 'Gives the item to the character. It is written in the audit log.', onclick: () => give() }, 'Give');
  const giveFaultLine = h('p', { class: 'fault', role: 'status' });
  reasonSelect.addEventListener('change', () => renderGive());
  noteInput.addEventListener('input', () => renderGive());

  function drawPreview() {
    if (!preview) {
      fill(previewSlot);
      return;
    }
    const view = previewView(preview);
    const reasons = Array.isArray(catalogue?.reasons) ? catalogue.reasons : Object.keys(GIVE_REASON_WORDS);
    fill(reasonSelect, h('option', { value: '', text: 'Pick a reason' }), ...reasons.map((reason) => h('option', { value: reason, text: GIVE_REASON_WORDS[reason] ?? reason })));
    fill(
      previewSlot,
      h(
        'section',
        { class: 'card' },
        h('header', null, h('h2', { text: 'Preview' })),
        h(
          'div',
          { class: 'body' },
          h('p', null, h('b', { text: view.name }), h('span', { class: 'dim', text: form.character ? ` for ${form.character.name}` : '' })),
          ...view.lines.map((line) => h('p', { class: 'dim', text: line })),
          view.lawful
            ? null
            : h('div', null, h('p', { class: 'warning', text: 'The item law finds this piece. It cannot be given.' }), h('ul', { class: 'findings' }, ...view.findings.map((words) => h('li', { text: words })))),
          view.lawful
            ? h('div', { class: 'actform' }, h('label', null, 'Reason', ' ', reasonSelect), h('label', null, 'Note', ' ', noteInput), giveButton)
            : null,
          giveFaultLine,
        ),
      ),
    );
    renderGive();
  }

  /** Give opens only for the preview of the form as it stands now, a lawful piece, a reason and a note. */
  function renderGive() {
    if (!preview) return;
    const made = catalogue ? giveBody(catalogue, form) : { fault: 'not read' };
    const fault = giveFault({
      preview,
      previewPrint,
      formPrint: 'body' in made ? bodyPrint(made.body) : '',
      reason: reasonSelect.value,
      note: noteInput.value,
      reasons: catalogue?.reasons,
    });
    giveButton.disabled = !!fault;
    giveFaultLine.textContent = fault ?? '';
  }

  async function give() {
    const made = giveBody(catalogue, form);
    if (!('body' in made) || !preview) return;
    giveButton.disabled = true;
    const characterName = form.character?.name ?? 'the character';
    const answer = await staff.call('/v1/staff/item/give', { ...made.body, confirm: true, reason: reasonSelect.value, note: noteInput.value.trim(), seq: preview.seq });
    if (!answer.ok) {
      const words = itemRefusalWords(answer.error);
      setStatus(words, true);
      giveFaultLine.textContent = words;
      // a moved character needs a fresh preview, and its seq with it
      if (answer.error === 'seq') {
        preview = null;
        drawPreview();
      } else renderGive();
      return;
    }
    const words = giveDoneWords(answer.data, characterName);
    setStatus(words);
    toast(words);
    preview = null;
    noteInput.value = '';
    drawPreview();
  }

  // ═══ THE TAB ═══

  function drawForm() {
    fill(
      el,
      h(
        'section',
        { class: 'card' },
        h('header', null, h('h2', { text: 'Create Item' }), h('span', { class: 'dim', text: 'The item law checks every gift, and the audit log keeps it.' })),
        h(
          'div',
          { class: 'body' },
          h('div', { class: 'giveform' },
            h('div', { class: 'field wide' }, h('span', { text: 'Character' }), characterPicker.input, characterPicker.list, pickedCharacter),
            h('div', { class: 'field wide' }, h('span', { text: 'Item' }), itemPicker.input, itemPicker.list, pickedItem)),
          detailsSlot,
          h('h3', { text: 'Powers' }),
          powersSlot,
          addPower,
          h('h3', { text: 'Negative effects' }),
          negativesSlot,
          addNegative,
          costLine,
          faultLine,
          previewButton,
        ),
      ),
      previewSlot,
    );
    renderDetails();
    renderEnchants();
    changed();
  }

  function shut(gate) {
    fill(el, gate === 'signin' ? signInLine(staff) : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error }));
  }

  async function loadCatalogue() {
    const answer = await staff.call('/v1/staff/item/catalogue', {});
    if (!answer.ok) {
      fill(el, quiet(itemRefusalWords(answer.error)));
      return false;
    }
    catalogue = answer.data;
    drawForm();
    return true;
  }

  async function start() {
    if (opened) return;
    const gate = doorGate(await staff.open());
    if (gate !== 'open') {
      shut(gate);
      return;
    }
    opened = true;
    await loadCatalogue();
  }

  return {
    el,
    start,
    refresh: () => (!opened ? start() : catalogue ? undefined : loadCatalogue()),
    stop() {
      clearTimeout(searchTimer);
    },
  };
}
