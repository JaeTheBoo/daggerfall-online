// The Gathering tab: the tables that say where rare ores, woods and herbs grow and how often, and what each climate
// stands where a node draws none of them. It shows the version in force; a world map that lists a clicked region's
// resources (gatherMap.js); an edit, one section a region, with a panel that changes one resource in every region at once;
// the edit's common tables, one section a climate (gatherCommonEdit.js); its gem table (gatherGemEdit.js); what the edit
// changes; and the change log. An edit starts from the newest saved tables, the code's own or any version in the log. A
// save is a new version with its note; the service puts it in force at the first half hour five minutes away.
import { signInLine } from './signInGate.js';
import { h, fill } from './dom.js';
import { doorGate, GATE_WORDS, whenWords } from './actionsModel.js';
import { createGatherMap } from './gatherMap.js';
import { createCommonEdit } from './gatherCommonEdit.js';
import { createGemEdit } from './gatherGemEdit.js';
import { CLIMATE_CHOICES, regionWords, chanceWords } from './gatherFields.js';
import {
  RESOURCE_KINDS, RARITY_CHOICES, resourceKey, resourceChoices, acrossChoices, choiceWords, draftOf, newResource, draftChance, tablesOfDraft,
  regionCountWords, isMainSource, regionsWords, resourceAcross, acrossWords, acrossHolders, acrossChance, acrossWeight, acrossScale, acrossClimates,
  acrossAdd, acrossTakeOut, acrossDoneWords, tablesChanges, logRows, forceWords, savedWords, gatherRefusalWords, materialNameOf, nameShown,
  regionsShown, shownWords,
} from './gatherTablesModel.js';
import { COMMON_WEIGHT_MOST } from '../../src/net/commonDraws.js';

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
  /** The regions whose sections are open, kept while the edit is drawn again. */
  const openRegions = new Set();
  /** Each region's section as drawn, so a change to one draws only that one again. */
  const regionSections = new Map();
  /** The resource the Every region panel changes, kept while the edit is drawn again. */
  let acrossKey = '';
  /** The Every region panel as drawn, and what says again how the regions hold each resource after an edit. */
  let acrossShown = null;
  let showAcross = () => {};
  /** The words the region sections are filtered by: a section shows only the resources whose names hold them. */
  let filterWords = '';
  /** The world map's card, made when the tab first opens. */
  let gatherMap = null;
  /** The edit's common tables, one section a climate, and the panel that changes one entry in every climate. */
  const commonEdit = createCommonEdit({
    draft: () => draft,
    setDraft: (next) => {
      draft = next;
    },
    choices: () => read.choices,
    nameOf: (entry) => (entry.kind === 'herb' ? names.herb(entry.herb) : names.material(entry.material)),
    changed: () => checkEdit(),
    setStatus,
  });
  /** The edit's gem table: gem veins by climate, a dungeon's own, and each region's gems and Amber Trees. */
  const gemEdit = createGemEdit({ draft: () => draft, changed: () => checkEdit() });

  const forceLine = h('p');
  const editBody = h('div', { class: 'body' });
  const changesList = h('ul', { class: 'gatherchanges' });
  const faultLine = h('p', { class: 'fault', role: 'status' });
  const noteBox = h('input', { type: 'text', placeholder: 'Why this change', 'aria-label': 'Note' });
  const saveButton = h('button', { class: 'btn', type: 'button', disabled: true, hint: 'Saves the edit as a new version. It comes in force at the time shown.' }, 'Save as a new version');
  const saveFromLine = h('p', { class: 'dim' });
  const logBody = h('div', { class: 'body' });
  const filterBox = h('input', { type: 'search', placeholder: 'A name or part of one', 'aria-label': 'Show only' });
  const filterLine = h('span', { class: 'dim', role: 'status' });

  const card = (title, besideTitle, body) => h('section', { class: 'card' }, h('header', null, h('h2', { text: title }), ...besideTitle), body);
  const when = (seconds) => whenWords(seconds);
  const names = {
    material: (key) => materialNameOf(read.choices, key),
    herb: (herb) => read.choices.herbs.find((choice) => choice.herb === herb)?.name ?? `Plant ${herb}`,
  };
  /** A region's resource by name: a herb's plant, an ore's or wood's material. */
  const resourceName = (resource) => (resource.kind === 'herb' ? names.herb(resource.herb) : names.material(resource.material));
  /** The tables the edit is measured against: the newest saved, else the code's own. */
  const baseline = () => read.latest?.tables ?? read.defaults;

  // ═══ THE EDIT'S PARTS ═══

  /** A resource's spawn chance: its field, the chance in words, and whether it makes its region a main source. */
  function chanceField(resource) {
    const field = h('input', { type: 'text', inputmode: 'decimal', value: resource.chance, 'aria-label': 'Spawn chance', class: 'short' });
    const said = h('span', { class: 'dim' });
    const mainSource = h('span', { class: 'tag', hint: 'At its tier\'s full chance or more: a Motherlode of it rises here.' });
    const choice = choices().find((option) => option.key === resourceKey(resource));
    const show = () => {
      const chance = draftChance(resource);
      said.textContent = chance === null ? '' : chanceWords(chance);
      mainSource.textContent = isMainSource({ kind: resource.kind, tier: choice?.tier }, chance, read.mainChances) ? 'Main source' : '';
    };
    field.addEventListener('input', () => {
      resource.chance = field.value;
      show();
      checkEdit();
    });
    show();
    return h('label', null, 'Spawn chance ', field, '% ', said, ' ', mainSource);
  }

  /** A herb's weight in its region: its field, the text kept in the edit as it is typed. */
  function herbWeightField(resource) {
    const field = h('input', { type: 'text', inputmode: 'decimal', value: resource.weight, 'aria-label': 'Weight', class: 'short' });
    field.addEventListener('input', () => {
      resource.weight = field.value;
      checkEdit();
    });
    return h('label', { hint: `Scales its rarity's weight, from above 0 up to ${COMMON_WEIGHT_MOST}.` }, 'Weight x', field);
  }

  /** A herb's rarity in its region: a change draws the region again, as the rarity is part of what names it. */
  function raritySelect(home, resource) {
    const select = h('select', { 'aria-label': 'Rarity' }, ...RARITY_CHOICES.map((rarity) =>
      h('option', { value: String(rarity.tier), selected: rarity.tier === resource.tier, text: rarity.name })));
    select.addEventListener('change', () => {
      resource.tier = Number(select.value);
      drawRegion(home);
    });
    return select;
  }

  /** The climates in `list`, one box each: ticking one changes the list. */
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

  /** Every resource a region may hold, with its name and tier. */
  const choices = () => resourceChoices(read.choices);

  /** One resource of a region: its name, an ore's or wood's tier and chance or a herb's rarity and weight, and its
   *  remove button, then its climates. */
  function resourceRow(home, resource) {
    const herb = resource.kind === 'herb';
    const choice = choices().find((option) => option.key === resourceKey(resource));
    const name = resourceName(resource);
    const about = herb ? raritySelect(home, resource) : h('span', { class: 'dim', text: choice?.tier ? `tier ${choice.tier}` : '' });
    return h('div', { class: 'gatherrow' },
      h('div', { class: 'gatherhead' }, h('b', { text: name }), about, herb ? herbWeightField(resource) : chanceField(resource),
        h('button', { class: 'btn', type: 'button', hint: 'Takes this out of the region.', onclick: () => {
          home.resources.splice(home.resources.indexOf(resource), 1);
          drawRegion(home);
        } }, 'Take out')),
      climateBoxes(resource.climates));
  }

  /** A select of what the region does not hold yet, and Add. */
  function regionAdder(home) {
    const held = new Set(home.resources.map(resourceKey));
    const free = choices().filter((choice) => !held.has(choice.key));
    if (!free.length) return null;
    const select = h('select', { 'aria-label': `Add to ${regionWords(home.region)}` }, ...RESOURCE_KINDS.map(({ kind, name }) =>
      h('optgroup', { label: name }, ...free.filter((choice) => choice.kind === kind).map((choice) =>
        h('option', { value: choice.key, text: choiceWords(choice) })))));
    const add = () => {
      const choice = free.find((option) => option.key === select.value);
      if (!choice) return;
      home.resources.push(newResource(choice));
      drawRegion(home);
    };
    return h('div', { class: 'actform' }, select, h('button', { class: 'btn', type: 'button', hint: 'Adds it on no climate: an ore or wood at no chance, a herb at weight 1.', onclick: add }, 'Add'));
  }

  /** A region's section: its name and what it holds, then its resources by kind, and what may be added. While the
   *  filter holds words, it shows only the resources they name, opens if it holds one and is hidden if not. */
  function regionSection(home) {
    const filtering = !!filterWords.trim();
    const shown = (resource) => nameShown(resourceName(resource), filterWords);
    const matched = home.resources.some(shown);
    const groups = RESOURCE_KINDS.map(({ kind, name }) => {
      const rows = home.resources.filter((resource) => resource.kind === kind && shown(resource)).map((resource) => resourceRow(home, resource));
      return rows.length ? [h('h4', { text: name }), ...rows] : [];
    }).flat();
    const open = openRegions.has(home.region) || (filtering && matched);
    const section = h('details', { class: 'gatherregion', open, hidden: filtering && !matched },
      h('summary', null, h('b', { text: regionWords(home.region) }), ' ', h('span', { class: 'dim', text: regionCountWords(home.resources) })),
      ...groups,
      regionAdder(home));
    section.addEventListener('toggle', () => {
      if (filtering) return; // a section the filter opened stays closed once the filter is cleared
      if (section.open) openRegions.add(home.region);
      else openRegions.delete(home.region);
    });
    regionSections.set(home.region, section);
    return section;
  }

  /** Draws every region's section again for the filter's words, and says how many regions hold a match. */
  function drawRegions() {
    for (const home of draft.regions) regionSections.get(home.region)?.replaceWith(regionSection(home));
    filterLine.textContent = shownWords(regionsShown(draft, filterWords, resourceName).length, filterWords);
  }
  filterBox.addEventListener('input', () => {
    filterWords = filterBox.value;
    if (draft) drawRegions();
  });

  /** Draws one region's section again, in its place, after a resource is added or taken out. */
  function drawRegion(home) {
    regionSections.get(home.region)?.replaceWith(regionSection(home));
    checkEdit();
  }

  /** A resource in the Every region panel's select: its name and how many regions hold it. */
  const heldWords = (choice) => `${choiceWords(choice)}: ${regionsWords(resourceAcross(draft, choice.key).regions)}`;

  /** Every resource the Every region panel offers: each herb at every rarity a region holds it at too. */
  const acrossOptions = () => acrossChoices(read.choices, draft);

  /** A select of every resource by kind, on `acrossKey`: picking one draws the panel again for it. */
  function acrossSelect() {
    const select = h('select', { 'aria-label': 'Resource' }, ...RESOURCE_KINDS.map(({ kind, name }) =>
      h('optgroup', { label: name }, ...acrossOptions().filter((choice) => choice.kind === kind).map((choice) =>
        h('option', { value: choice.key, selected: choice.key === acrossKey, text: heldWords(choice) })))));
    select.addEventListener('change', () => {
      acrossKey = select.value;
      drawAcross();
    });
    return select;
  }

  /** Takes an edit across every region: the new edit drawn and what it did said, or its fault. */
  function takeAcross(made, done, none) {
    if (made.fault) {
      setStatus(made.fault, true);
      return;
    }
    draft = made.draft;
    drawEdit();
    setStatus(acrossDoneWords(done, made.count, none));
  }

  /**
   * The Every region panel: one resource, how the regions hold it and each region that does as the edit stands, and
   * what changes it in each of them: an ore's or wood's chance, a herb's weight. Those and its climates start as the
   * regions' own where they all agree.
   */
  function acrossPanel() {
    const options = acrossOptions();
    if (!options.some((choice) => choice.key === acrossKey)) {
      acrossKey = (options.find((choice) => resourceAcross(draft, choice.key).regions > 0) ?? options[0])?.key ?? '';
    }
    const choice = options.find((option) => option.key === acrossKey);
    if (!choice) return h('div', { class: 'gatheracross' }, quiet('The service offers no resource to edit.'));
    const herb = choice.kind === 'herb';
    const across = resourceAcross(draft, acrossKey);
    const amountName = herb ? 'Weight' : 'Spawn chance';
    const chanceBox = h('input', { type: 'text', inputmode: 'decimal', value: across.amounts.length === 1 ? across.amounts[0].amount : '', 'aria-label': `${amountName} in every region`, class: 'short' });
    const factorBox = h('input', { type: 'text', inputmode: 'decimal', value: '', 'aria-label': `Scale every ${amountName.toLowerCase()} by`, class: 'short' });
    const climates = [...across.climates];
    const select = acrossSelect();
    const summary = h('span', { class: 'dim' });
    const holders = h('div', { class: 'gatherholders' });
    showAcross = () => {
      summary.textContent = acrossWords(resourceAcross(draft, acrossKey));
      fill(holders, ...acrossHolders(draft, acrossKey).map((holder) => h('span', { class: 'tag', tabindex: '0', hint: holder.hint, text: holder.name })));
      for (const option of select.querySelectorAll('option')) {
        const listed = options.find((each) => each.key === option.value);
        if (listed) option.textContent = heldWords(listed);
      }
    };
    showAcross();
    const button = (words, hint, onclick) => h('button', { class: 'btn', type: 'button', hint, onclick }, words);
    const none = 'No region holds it.';
    const amountText = () => chanceBox.value.trim();
    const amountLabel = herb ? h('label', null, 'Weight x', chanceBox) : h('label', null, 'Spawn chance ', chanceBox, '%');
    const setAmount = () =>
      herb
        ? takeAcross(acrossWeight(draft, acrossKey, chanceBox.value), `Weight set to x${amountText()} in`, none)
        : takeAcross(acrossChance(draft, acrossKey, chanceBox.value), `Set to ${amountText()}% in`, none);
    return h('div', { class: 'gatheracross' },
      h('h4', { text: 'Every region' }),
      h('div', { class: 'actform' }, select, summary),
      holders,
      h('div', { class: 'actform' },
        amountLabel,
        button('Set where held', `Sets this ${amountName.toLowerCase()} in every region that holds it.`, setAmount),
        h('label', null, 'Scale by x', factorBox),
        button('Scale', `Multiplies its ${amountName.toLowerCase()} in every region that holds it, so each keeps its share of the others.`, () =>
          takeAcross(acrossScale(draft, acrossKey, factorBox.value), `Scaled by x${factorBox.value.trim()} in`, none))),
      climateBoxes(climates),
      h('div', { class: 'actform' },
        button('Set climates where held', 'Sets the climates ticked above in every region that holds it.', () =>
          takeAcross(acrossClimates(draft, acrossKey, climates), 'Climates set in', none)),
        button('Add where missing', `Adds it at the ${amountName.toLowerCase()} and climates above to every region without it.`, () =>
          takeAcross(acrossAdd(draft, choice, chanceBox.value, climates), 'Added to', 'Every region holds it already.')),
        button('Take out everywhere', 'Takes it out of every region. Nothing is saved until you save the edit.', () =>
          takeAcross(acrossTakeOut(draft, acrossKey), 'Taken out of', none))));
  }

  /** Draws the Every region panel again in its place, for the resource just picked. */
  function drawAcross() {
    const panel = acrossPanel();
    acrossShown?.replaceWith(panel);
    acrossShown = panel;
  }

  function drawEdit() {
    const surveyorField = h('input', { type: 'text', inputmode: 'decimal', value: draft.surveyor, 'aria-label': "Ore Surveyor's raise", class: 'short' });
    surveyorField.addEventListener('input', () => {
      draft.surveyor = surveyorField.value;
      checkEdit();
    });
    regionSections.clear();
    fill(
      editBody,
      h('p', { class: 'dim', text: startWords }),
      h('div', { class: 'actform' }, h('label', { hint: "An Ore Surveyor's veins on the land find every rare ore this many times as often." }, "Ore Surveyor's raise x", surveyorField)),
      h('p', { class: 'dim', text: 'An ore or tree node rolls its region\'s own first, highest tier first, each at its chance on the climates ticked.' }),
      h('p', { class: 'dim', text: 'A herb patch draws the region\'s herbs with its climate\'s, by rarity and weight, on the climates ticked.' }),
      (acrossShown = acrossPanel()),
      h('div', { class: 'actform' }, h('label', { hint: 'Shows only the resources whose names hold these words, in the regions that hold one.' }, 'Show only ', filterBox), ' ', filterLine),
      ...draft.regions.map(regionSection),
    );
    filterLine.textContent = shownWords(regionsShown(draft, filterWords, resourceName).length, filterWords);
    commonEdit.draw();
    gemEdit.draw();
    checkEdit();
  }

  /** The edit read again: its faults, what it changes, and whether Save may send it. */
  function checkEdit() {
    const made = tablesOfDraft(draft, read.surveyorMost);
    const changes = made.tables ? tablesChanges(baseline(), made.tables, names) : [];
    faultLine.textContent = made.faults ? made.faults.join(' ') : '';
    showAcross();
    gatherMap?.editChanged();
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
    gatherMap?.setRead(read);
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
    gatherMap = createGatherMap({ staff, setStatus, draft: () => draft });
    const codeButton = h('button', { class: 'btn', type: 'button', hint: "Puts the code's own tables in the edit.", onclick: () => startFrom(read.defaults, "This edit starts from the code's own tables.") }, 'Reset from Code');
    fill(
      el,
      h('div', { class: 'notice' }, `Staff: ${door.data.handle}. A region lists its rare ores and woods by chance, and its own herbs by rarity and weight. A climate lists its common ones by weight. A save comes in force at a half hour.`),
      card('In force', [], h('div', { class: 'body' }, forceLine)),
      card('World map', [], h('div', { class: 'body' }, gatherMap.el)),
      card('Edit', [codeButton], editBody),
      card('Common tables', [], commonEdit.el),
      card('Gem veins and Amber Trees', [], gemEdit.el),
      card('What the edit changes', [], h('div', { class: 'body' }, changesList, faultLine, h('div', { class: 'actform' }, noteBox, saveButton), saveFromLine)),
      card('Change log', [], logBody),
    );
    await load();
  }

  return { el, start, refresh: () => (opened ? load() : start()), stop() {} };
}
