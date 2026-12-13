// The Gathering tab: the regional tables that say where rare ores, woods and herbs grow and how often. It shows the
// version in force, an edit that starts from the newest saved tables, the code's own or any version in the change log,
// the lines that say what the edit changes, and the change log. A save is a new version with its note; the service
// checks it, puts it in force at the first half hour five minutes away, and writes it in the audit log.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { doorGate, GATE_WORDS, whenWords } from './actionsModel.js';
import {
  GATHER_TIERS, CLIMATE_CHOICES, REGION_CHOICES, regionWords, chanceWords, chanceOfPercent, draftOf, tablesOfDraft,
  tablesChanges, logRows, forceWords, savedWords, gatherRefusalWords,
} from './gatherTablesModel.js';

const quiet = (words) => h('p', { class: 'quiet', text: words });

/**
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void }} deps
 */
export function createGatherTablesTab({ staff, setStatus }) {
  const el = h('div', { class: 'page gathertables' }, quiet('Opening your staff session.'));
  let opened = false;
  /** The service's last read, and the edit the page holds. */
  let read = null;
  let draft = null;
  /** Where the edit started, in words. */
  let startWords = '';

  const forceLine = h('p');
  const editBody = h('div', { class: 'body' });
  const changesList = h('ul', { class: 'gatherchanges' });
  const faultLine = h('p', { class: 'fault', role: 'status' });
  const noteBox = h('input', { type: 'text', placeholder: 'Why this change', 'aria-label': 'Note' });
  const saveButton = h('button', { class: 'btn', type: 'button', disabled: true, hint: 'Saves the edit as a new version. It comes in force at the time shown.' }, 'Save as a new version');
  const saveFromLine = h('p', { class: 'dim' });
  const logBody = h('div', { class: 'body' });

  const card = (title, besideTitle, body) => h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), body);
  const when = (seconds) => whenWords(seconds);
  const names = {
    material: (key) => read.choices.materials.find((choice) => choice.material === key)?.name ?? key,
    herb: (herb) => read.choices.herbs.find((choice) => choice.herb === herb)?.name ?? `Plant ${herb}`,
  };
  /** The tables the edit is measured against: the newest saved, else the code's own. */
  const baseline = () => read.latest?.tables ?? read.defaults;

  // ═══ THE EDIT'S PARTS ═══

  /** A percent field bound to the edit; `put` keeps its text. */
  function percentField(label, value, put) {
    const field = h('input', { type: 'text', inputmode: 'decimal', value, 'aria-label': label, class: 'short' });
    const said = h('span', { class: 'dim' });
    const show = () => {
      const chance = chanceOfPercent(field.value);
      said.textContent = chance === null ? '' : chanceWords(chance);
    };
    field.addEventListener('input', () => {
      put(field.value);
      show();
      checkEdit();
    });
    show();
    return h('label', null, `${label} `, field, '% ', said);
  }

  /** A region list's chips, each with its remove button, and a select that adds one. */
  function regionList(label, list, otherList) {
    const chips = list.map((region) =>
      h('span', { class: 'chip' }, regionWords(region), h('button', { type: 'button', 'aria-label': `Take out ${regionWords(region)}`, onclick: () => {
        list.splice(list.indexOf(region), 1);
        drawEdit();
      } }, 'x')),
    );
    const adder = h('select', { 'aria-label': `Add to ${label}` }, h('option', { value: '', text: 'Add a region' }),
      ...REGION_CHOICES.filter((choice) => !list.includes(choice.id)).map((choice) => h('option', { value: String(choice.id), text: choice.name })));
    adder.addEventListener('change', () => {
      const region = Number(adder.value);
      if (!adder.value) return;
      list.push(region);
      // a region is one material's main source or a lesser one, never both
      if (otherList?.includes(region)) otherList.splice(otherList.indexOf(region), 1);
      drawEdit();
    });
    return h('div', { class: 'gatherlist' }, h('span', { class: 'dim', text: `${label}: ` }), h('span', { class: 'chips' }, ...chips, adder));
  }

  /** The climates a row stands in, one box each. */
  function climateBoxes(list) {
    return h('div', { class: 'chips' }, h('span', { class: 'dim', text: 'Climates: ' }), ...CLIMATE_CHOICES.map((choice) => {
      const box = h('input', { type: 'checkbox', checked: list.includes(choice.id) });
      box.addEventListener('change', () => {
        if (box.checked && !list.includes(choice.id)) list.push(choice.id);
        if (!box.checked && list.includes(choice.id)) list.splice(list.indexOf(choice.id), 1);
        checkEdit();
      });
      return h('label', null, box, ` ${choice.name}`);
    }));
  }

  /** A row's head: its name, what it is, and its remove button. */
  const rowHead = (name, about, remove) =>
    h('div', { class: 'gatherhead' }, h('b', { text: name }), h('span', { class: 'dim', text: about }),
      h('button', { class: 'btn', type: 'button', hint: 'Takes this out of the edit.', onclick: remove }, 'Take out'));

  /** A select of what is not in the edit yet, and Add. */
  function adderOf(label, options, add) {
    if (!options.length) return null;
    const select = h('select', { 'aria-label': label }, ...options.map((option) => h('option', { value: option.value, text: option.text })));
    return h('div', { class: 'actform' }, select, h('button', { class: 'btn', type: 'button', onclick: () => add(select.value) }, label));
  }

  function drawEdit() {
    const materialRows = draft.materials.map((entry, index) => {
      const choice = read.choices.materials.find((option) => option.material === entry.material);
      return h('div', { class: 'gatherrow' },
        rowHead(names.material(entry.material), `${entry.kind}, tier ${choice?.tier ?? '?'}`, () => {
          draft.materials.splice(index, 1);
          drawEdit();
        }),
        climateBoxes(entry.climates),
        regionList('Main sources', entry.full, entry.half),
        regionList('Lesser sources (half the chance)', entry.half, entry.full));
    });
    const herbRows = draft.herbs.map((home, index) =>
      h('div', { class: 'gatherrow' },
        rowHead(names.herb(home.herb), 'tier 3 in its homes', () => {
          draft.herbs.splice(index, 1);
          drawEdit();
        }),
        climateBoxes(home.climates),
        regionList('Homes', home.homes, null)));
    const freeMaterials = read.choices.materials.filter((choice) => !draft.materials.some((entry) => entry.material === choice.material));
    const freeHerbs = read.choices.herbs.filter((choice) => !draft.herbs.some((home) => home.herb === choice.herb));
    fill(
      editBody,
      h('p', { class: 'dim', text: startWords }),
      h('h3', { text: 'Chances at a main source' }),
      h('div', { class: 'actform' },
        ...GATHER_TIERS.map((tier) => percentField(`Tier ${tier}`, draft.chances[tier], (text) => { draft.chances[tier] = text; })),
        h('label', null, "Surveyor's raise x", (() => {
          const field = h('input', { type: 'text', inputmode: 'decimal', value: draft.surveyor, 'aria-label': "Surveyor's raise", class: 'short' });
          field.addEventListener('input', () => {
            draft.surveyor = field.value;
            checkEdit();
          });
          return field;
        })()),
        percentField('Home herb', draft.herbChance, (text) => { draft.herbChance = text; })),
      h('h3', { text: 'Rare ores and woods' }),
      ...materialRows,
      adderOf('Add the material', freeMaterials.map((choice) => ({ value: choice.material, text: `${choice.name} (${choice.kind}, tier ${choice.tier})` })), (key) => {
        const choice = read.choices.materials.find((option) => option.material === key);
        if (choice) draft.materials.push({ material: choice.material, kind: choice.kind, climates: [], full: [], half: [] });
        drawEdit();
      }),
      h('h3', { text: 'Home herbs: a patch in a home grows its herb at tier 3' }),
      ...herbRows,
      adderOf('Add the herb', freeHerbs.map((choice) => ({ value: String(choice.herb), text: choice.name })), (herb) => {
        draft.herbs.push({ herb: Number(herb), climates: [], homes: [] });
        drawEdit();
      }),
    );
    checkEdit();
  }

  /** The edit read again: its faults, what it changes, and whether Save may send it. */
  function checkEdit() {
    const made = tablesOfDraft(draft, read.surveyorMost);
    const changes = made.tables ? tablesChanges(baseline(), made.tables, names) : [];
    faultLine.textContent = made.faults ? made.faults.join(' ') : '';
    fill(changesList, ...(changes.length ? changes.map((line) => h('li', { text: line })) : [h('li', { class: 'dim', text: 'No change from the newest version yet.' })]));
    const note = noteBox.value.trim();
    saveButton.disabled = !made.tables || !changes.length || !note || note.length > read.noteMost;
  }
  noteBox.addEventListener('input', checkEdit);

  /** Starts the edit from these tables. */
  function startFrom(tables, words) {
    draft = draftOf(tables);
    startWords = words;
    drawEdit();
  }

  async function loadVersion(v) {
    const answer = await staff.call('/v1/staff/gather-tables/version', { v });
    if (!answer.ok) {
      setStatus(gatherRefusalWords(answer.error), true);
      return;
    }
    if (!answer.data.accepted) {
      setStatus(`Version ${v} holds tables the code no longer takes, so it cannot start an edit.`, true);
      return;
    }
    startFrom(answer.data.tables, `This edit starts from version ${v}.`);
    setStatus(`Version ${v} is in the edit. Save it to make it the newest version.`);
  }

  saveButton.addEventListener('click', async () => {
    const made = tablesOfDraft(draft, read.surveyorMost);
    if (!made.tables) return;
    saveButton.disabled = true;
    const answer = await staff.call('/v1/staff/gather-tables/save', { tables: made.tables, note: noteBox.value.trim() });
    if (!answer.ok) {
      setStatus(gatherRefusalWords(answer.error), true);
      checkEdit();
      return;
    }
    setStatus(savedWords(answer.data, when));
    noteBox.value = '';
    await load();
  });

  function drawLog() {
    const rows = logRows(read.log, read.nowMs, read.inForce, when);
    fill(
      logBody,
      ...(rows.length
        ? rows.map((row) => h('div', { class: `gatherlog ${row.state}` },
          h('div', { class: 'gatherhead' }, h('b', { text: row.title }), h('span', { class: 'dim', text: row.stateWords }),
            h('button', { class: 'btn', type: 'button', hint: 'Puts this version in the edit, so it can be saved again as the newest.', onclick: () => loadVersion(row.v) }, 'Edit from this')),
          h('p', { class: 'dim', text: row.saved }),
          h('p', { text: row.note })))
        : [quiet("No version is saved yet. The code's own tables are in force.")]),
    );
  }

  /** Reads the tables and the change log, and starts the edit from the newest saved tables. */
  async function load() {
    const answer = await staff.call('/v1/staff/gather-tables', {});
    if (!answer.ok) {
      fill(el, quiet(gatherRefusalWords(answer.error)));
      return;
    }
    read = answer.data;
    forceLine.textContent = forceWords(read, when);
    saveFromLine.textContent = `A save now comes in force ${when(read.saveFrom / 1000)}.`;
    startFrom(baseline(), read.latest ? `This edit starts from version ${read.latest.v}, the newest.` : "This edit starts from the code's own tables.");
    drawLog();
  }

  async function start() {
    if (opened) return;
    const door = await staff.open();
    const gate = doorGate(door);
    if (gate !== 'open') {
      fill(el, gate === 'signin' ? signInLine(staff) : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error }));
      return;
    }
    opened = true;
    const codeButton = h('button', { class: 'btn', type: 'button', hint: "Puts the code's own tables in the edit.", onclick: () => startFrom(read.defaults, "This edit starts from the code's own tables.") }, "Edit from the code's own");
    fill(
      el,
      h('div', { class: 'notice' }, `Staff: ${door.data.handle}. These tables set where rare ores, woods and herbs grow, and how often. A save comes in force at a half hour, and each pixel takes it at its next roll.`),
      card('In force', [], h('div', { class: 'body' }, forceLine)),
      card('Edit', [codeButton], editBody),
      card('What the edit changes', [], h('div', { class: 'body' }, changesList, faultLine, h('div', { class: 'actform' }, noteBox, saveButton), saveFromLine)),
      card('Change log', [], logBody),
    );
    await load();
  }

  return { el, start, refresh: () => (opened ? load() : start()), stop() {} };
}
