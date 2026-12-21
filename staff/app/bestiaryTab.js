// @ts-check
// The Bestiary tab: every enemy, its group and how hard it is, what its body drops and how good, the metals, how the
// place, Luck, level and Renown change them, and how strong it stands with its modifiers, with its sprite from the
// player's own ARENA2. The numbers are the build's (tools/bestiary/buildBestiary.mjs), read through the service's
// /v1/staff/bestiary; the developer's page (tools/bestiary/bestiaryPage.mjs) shows the same view from the build's file.
import { h, fill } from './dom.js';
import { signInLine } from './signInGate.js';
import { doorGate, GATE_WORDS } from './actionsModel.js';
import { keptFiles } from './bayLand.js';
import { STAFF_DB, STAFF_FILE_STORE, keepMapFiles } from './arena2Pick.js';
import {
  BESTIARY_GROUPS, GROUP_NAMES, WEAPON_METALS, ARMOUR_MATERIALS, formatPercent, formatNumber, formatTimes, difficultyOf, placeRates,
  mithrilOrBetter, lootAt, metalDropChance, metalDropMetals, renownStageOf, serverMetalsAt, statPlaces, statsAt, qualityAcross,
} from './bestiaryModel.js';
import { createSpriteSource, spriteFileNames, SPRITE_PALETTE } from './bestiarySprites.js';
import { createSpriteViewer } from './bestiaryViewer.js';

const quiet = (words) => h('p', { class: 'quiet', text: words });
const LEVEL_MOST = 45;
/** The level and Luck every change on the lookup is measured from, offline. */
const BASELINE = Object.freeze({ luck: 50, level: 15, online: false, renown: 25 });
const TOLERANCE_WORDS = Object.freeze({ Normal: 'Normal', Resistant: 'Resistant', Immune: 'Immune', LowTolerance: 'Weak', CriticalWeakness: 'Very weak' });
const MOVES = Object.freeze({ Flying: 'Flies', Aquatic: 'Swims', Spectral: 'Spectral', General: 'On foot' });
const HEALS_WHEN = Object.freeze(['', 'always', 'in darkness', 'in light', 'in water']);
/** What a monster's hit carries (systems/diseases.js runMonsterHitArm, and Enemy Expansion's arms 10 to 13). */
const HIT_RIDERS = Object.freeze({
  1: '5% of its hits give you a disease: the Plague, Stomach Rot or Brain Fever.',
  2: '2% of its hits give you a disease: the Plague, Stomach Rot or Brain Fever.',
  3: 'Its hits can paralyse you.',
  4: '0.6% of its hits give you lycanthropy (werewolf).',
  5: 'Each hit also drains your fatigue, twice its damage.',
  6: '0.6% of its hits give you lycanthropy (wereboar).',
  7: '2% of its hits give you a disease.',
  8: '5% of its hits give you a disease.',
  9: '0.6% of its hits give you vampirism, and about 1.4% the Plague.',
  10: 'Its hits ready Blood Leech.',
  11: 'Its hits ready Silence.',
  12: 'Its hits ready Daemon Touch.',
  13: 'Its hits ready Wrack.',
});
/** The element each boss proof answers (bossTraits.js ELEMENT_TRAITS). */
const PROOF_ELEMENT = Object.freeze({ flameproof: 'Fire', frostproof: 'Frost', venomproof: 'Poison', stormproof: 'Shock', spellproof: 'Magic' });
const titleCase = (word) => word.charAt(0).toUpperCase() + word.slice(1);
const percentWords = (share) => `${Math.round(share * 100)}%`;
/** The rows of a quality table: each tier's name, its field and its colour. */
const QUALITY_ROWS = Object.freeze([['Magic or better', 'magicOrBetter', 'magic'], ['Rare or better', 'rareOrBetter', 'rare'], ['Legendary', 'legendary', 'legendary']]);

/** A table of the three quality shares across levels or Lucks, the chosen column marked. */
function qualityTable(caption, heading, entries, keyOf, chosen) {
  const marked = (entry) => (keyOf(entry) === chosen ? ' current' : '');
  return h('div', { class: 'tablewrap' }, h('table', { class: 'grid' },
    h('caption', { text: caption }),
    h('thead', null, h('tr', null, h('th', { scope: 'col', text: heading }), ...entries.map((entry) => h('th', { scope: 'col', class: marked(entry).trim(), text: String(keyOf(entry)) })))),
    h('tbody', null, ...QUALITY_ROWS.map(([name, field, colour]) => h('tr', null, h('th', { scope: 'row' }, h('i', { class: `key ${colour}` }), name),
      ...entries.map((entry) => h('td', { class: `num${marked(entry)}`, text: formatPercent(entry[field]) })))))));
}

/** What each boss trait does, in the rules' own shares. */
function bossTraitWords(rules) {
  const traits = rules.bossTraits;
  const proof = (element) => `${element} spells land ${percentWords(traits.spellShare)} of themselves.`;
  return {
    warded: `A ward of ${percentWords(traits.wardShare)} of its health takes every blow first, and grows back ${traits.wardRegrowSeconds} seconds after the last.`,
    flameproof: proof('Fire'), frostproof: proof('Frost'), venomproof: proof('Poison'), stormproof: proof('Shock'), spellproof: proof('Magic'),
    bladeturning: `Blades and arrows land ${percentWords(traits.weaponShare)}. Bring a blunt weapon or your fists.`,
    stoneskin: `Blunt weapons and fists land ${percentWords(traits.weaponShare)}. Bring a blade.`,
    curbing: `No single blow takes more than ${percentWords(traits.curbShare)} of its health.`,
    wrathful: `${traits.wrathAfterSeconds} seconds after your first blow it hits ${traits.wrath} times as hard.`,
    thorned: `${percentWords(traits.thornShare)} of every weapon blow that lands on it comes back at you. All such foes together take at most ${percentWords(traits.thornHealthShare)} of your health a second, and never your last point.`,
  };
}

// ── small pieces ──
/** A thin meter, filled to a value's share of `maximum`, in an optional colour class. */
function meter(value, maximum = 100, colour = '') {
  const width = Math.max(0, Math.min(100, (value / maximum) * 100));
  return h('span', { class: 'meter' }, h('span', { class: colour, style: { width: `${width}%` } }));
}
/** A labelled meter with its value, and the change from the baseline where one is given. */
function barRow(name, value, { maximum = 100, colour = '', baseline = null } = {}) {
  const change = baseline == null ? null : value - baseline;
  return h('div', { class: 'barrow' },
    h('span', null, colour ? h('i', { class: `key ${colour}` }) : null, name),
    meter(value, maximum, colour),
    h('span', { class: 'num', text: formatPercent(value) }),
    change == null ? null : h('span', { class: 'num dim', title: 'Change from Luck 50 at level 15, offline', text: Math.abs(change) < 0.05 ? '±0' : `${change > 0 ? '+' : '−'}${Math.abs(change).toFixed(Math.abs(change) < 10 ? 1 : 0)}` }));
}
function pips(count) {
  return h('span', { class: 'pips', 'aria-hidden': 'true' }, ...[1, 2, 3, 4, 5].map((pip) => h('i', { class: pip <= count ? 'on' : '' })));
}
const list = (lines) => h('ul', { class: 'notes' }, ...lines.filter(Boolean).map((line) => h('li', null, line)));
const panel = (title, ...children) => h('section', { class: 'infopanel' }, h('h3', { text: title }), ...children);
/** A table of shades: each cell's colour its share of the table's largest value. */
function heatTable(caption, rowHeading, rows, columns, valueOf) {
  const largest = Math.max(1e-9, ...rows.flatMap((row) => columns.map((column) => valueOf(row, column) ?? 0)));
  return h('div', { class: 'tablewrap' }, h('table', { class: 'grid heat' },
    h('caption', { text: caption }),
    h('thead', null, h('tr', null, h('th', { scope: 'col', text: rowHeading }), ...columns.map((column) => h('th', { scope: 'col', text: column })))),
    h('tbody', null, ...rows.map((row) => h('tr', null, h('th', { scope: 'row', text: row.label }), ...columns.map((column) => {
      const value = valueOf(row, column) ?? 0;
      const strength = Math.round(Math.sqrt(value / largest) * 100);
      return h('td', { class: `num${strength > 55 ? ' strong' : ''}`, style: { background: `color-mix(in oklab, #3d7bd8 ${strength}%, transparent)` }, text: formatPercent(value) });
    }))))));
}

/**
 * The whole view, from the build's data. `readFile` reads a game file where the page keeps them (null when it does not);
 * `pickFiles(onKept)` answers the control that keeps the player's sprite files, or null where none is needed.
 * @param {{ data: any, readFile: (name: string) => Promise<ArrayBuffer | Uint8Array | null>, pickFiles?: ((onKept: () => void) => HTMLElement) | null, artBase?: string }} deps
 */
export function createBestiaryView({ data, readFile, pickFiles = null, artBase = '/' }) {
  const rules = data.rules;
  const statsById = new Map(data.stats.map((row) => [row.id, row]));
  const monsterById = new Map(data.monsters.map((monster) => [monster.id, monster]));
  const traitWords = bossTraitWords(rules);
  const state = {
    enemy: 31, luck: 50, level: 15, online: true, renown: 25, view: 'loot',
    place: 'outdoors', group: 'all', source: 'all', search: '', gearOnly: false, sort: { key: 'anyGear', direction: -1 },
    standing: { place: 'day', ring: 4, eliteDungeon: false, elite: false, champion: 'none', traits: new Set(), unquiet: false },
  };

  // the sprite box: the player's own files for the base game's pictures, the site's art for Enemy Expansion's
  let spriteSource = null;
  const loadImage = async (url) => {
    try {
      const response = await globalThis.fetch(url);
      if (!response.ok) return null;
      const bitmap = await createImageBitmap(await response.blob());
      const canvas = document.createElement('canvas');
      canvas.width = bitmap.width;
      canvas.height = bitmap.height;
      const context = canvas.getContext('2d');
      if (!context) return null;
      context.drawImage(bitmap, 0, 0);
      return { width: bitmap.width, height: bitmap.height, rgba: context.getImageData(0, 0, bitmap.width, bitmap.height).data };
    } catch {
      return null;
    }
  };
  let viewer = null;
  function makeViewer() {
    viewer?.stop();
    spriteSource = createSpriteSource({ readFile, loadImage, artBase });
    viewer = createSpriteViewer({
      source: spriteSource, elite: rules.elite,
      missingArt: pickFiles ? 'Choose your ARENA2 folder to see the sprites.' : 'The ARENA2 folder has no sprite files.',
      pickFiles: pickFiles ? pickFiles(() => {
        makeViewer();
        renderLookup();
      }) : null,
    });
    viewer.start();
  }
  makeViewer();

  // ── the lookup ──
  const enemySelect = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Enemy' }, ...BESTIARY_GROUPS.map((group) => h('optgroup', { label: group.name },
    ...data.monsters.filter((monster) => monster.group === group.key).sort((a, b) => a.name.localeCompare(b.name))
      .map((monster) => h('option', { value: String(monster.id), selected: monster.id === state.enemy,
        text: `${monster.name}${monster.source === 'expansion' ? ', Enemy Expansion' : ''} (${monster.level ? `level ${monster.level}` : 'your level'})` }))))));
  enemySelect.addEventListener('change', () => {
    state.enemy = Number(enemySelect.value);
    renderLookup();
  });
  /** A number box and a slider that move together. */
  function numberPair(label, key, least, most) {
    const box = /** @type {HTMLInputElement} */ (h('input', { type: 'number', min: String(least), max: String(most), step: '1', value: String(state[key]), 'aria-label': label, class: 'numberbox' }));
    const slider = /** @type {HTMLInputElement} */ (h('input', { type: 'range', min: String(least), max: String(most), step: '1', value: String(state[key]), 'aria-label': label }));
    const set = (value) => {
      const number = Number(value);
      if (!Number.isFinite(number)) return;
      state[key] = Math.max(least, Math.min(most, Math.round(number)));
      if (box.value !== String(state[key])) box.value = String(state[key]);
      slider.value = String(state[key]);
      renderLookup();
    };
    box.addEventListener('input', () => box.value !== '' && set(box.value));
    box.addEventListener('change', () => (box.value === '' ? (box.value = String(state[key])) : set(box.value)));
    slider.addEventListener('input', () => set(slider.value));
    return h('label', { class: 'field' }, h('span', { class: 'dim', text: label }), h('span', { class: 'pair' }, box, slider));
  }
  const luckField = numberPair('Luck', 'luck', 0, 100);
  const renownField = numberPair('Renown', 'renown', 1, 50);
  const onlineBox = /** @type {HTMLInputElement} */ (h('input', { type: 'checkbox', checked: state.online }));
  onlineBox.addEventListener('change', () => {
    state.online = onlineBox.checked;
    renderLookup();
  });
  const lootTab = h('button', { class: 'tab', type: 'button', role: 'tab', 'aria-selected': 'true', onclick: () => showView('loot') }, 'Loot');
  const statsTab = h('button', { class: 'tab', type: 'button', role: 'tab', 'aria-selected': 'false', onclick: () => showView('stats') }, 'Stats');
  const lookupHead = h('div', { class: 'lookuphead' });
  const lootBody = h('div', { class: 'panels' });
  const statsControls = h('div', { class: 'controls' });
  const statsBody = h('div', { class: 'panels' });
  const statsPanel = h('div', { hidden: true }, statsControls, statsBody);
  const lookupCard = h('section', { class: 'card enemylookup' },
    h('header', null, h('h2', { text: 'Look up an enemy' }), h('span', { class: 'dim', text: 'Outdoors and in towns. Changes are from Luck 50 at level 15, offline.' })),
    h('div', { class: 'body' },
      h('div', { class: 'controls' }, h('label', { class: 'field' }, h('span', { class: 'dim', text: 'Enemy' }), enemySelect), luckField, numberPair('Level', 'level', 1, LEVEL_MOST),
        h('label', { class: 'field check' }, onlineBox, h('span', { text: 'Online' })), renownField),
      lookupHead,
      h('div', { class: 'spriteslot' }),
      h('nav', { class: 'tabs subtabs', role: 'tablist', 'aria-label': 'Enemy details' }, lootTab, statsTab),
      lootBody, statsPanel));
  function showView(view) {
    state.view = view;
    lootTab.setAttribute('aria-selected', String(view === 'loot'));
    statsTab.setAttribute('aria-selected', String(view === 'stats'));
    lootBody.hidden = view !== 'loot';
    statsPanel.hidden = view !== 'stats';
    luckField.hidden = view === 'stats';
  }

  function renderLookup() {
    const monster = monsterById.get(state.enemy) ?? data.monsters[0];
    const row = statsById.get(monster.id);
    renownField.hidden = !state.online;
    const shownLevel = monster.level ?? state.level + (row.levelAbovePlayer?.[0] ?? 0);
    const difficulty = difficultyOf(shownLevel);
    fill(lookupHead, h('h3', { class: 'enemyname', text: monster.name }),
      h('span', { class: 'tag', text: GROUP_NAMES[monster.group] }), h('span', { class: 'tag', text: monster.source === 'base' ? 'Base game' : 'Enemy Expansion' }),
      h('span', { class: 'dim' }, pips(difficulty.pips), ` Level ${monster.level ?? `${state.level + row.levelAbovePlayer[0]}${row.levelAbovePlayer[1] !== row.levelAbovePlayer[0] ? `–${state.level + row.levelAbovePlayer[1]}` : ''} (follows yours)`}, ${difficulty.words}`),
      h('span', { class: 'tag', text: state.online ? `Online, Renown ${state.renown}` : 'Offline' }));
    const slot = lookupCard.querySelector('.spriteslot');
    if (slot && viewer) {
      fill(slot, viewer.el);
      viewer.show(row, { elite: statsAt(data, row, { ...state.standing, level: state.level, online: state.online, renown: state.renown }).elite });
    }
    renderLoot(monster, row);
    renderStats(monster, row);
  }

  function renderLoot(monster, row) {
    const choice = { luck: state.luck, level: state.level, online: state.online, renown: state.renown };
    const now = lootAt(data, monster, choice);
    const base = lootAt(data, monster, BASELINE);
    const luckTenth = Math.floor(state.luck / 10);
    const multiplier = rules.luckMultipliers.find(([luck]) => luck === luckTenth * 10)?.[1] ?? 1;
    const drop = rules.metalDrops[monster.id];
    const stage = rules.renownStages[renownStageOf(rules, state.renown)];
    const drops = now.anyGear >= 0.05;
    const kinds = [['Weapons', now.weapon], ['Armour', now.armour], ['Jewellery', now.jewellery], ['Clothing', now.clothing]];
    const dropsKinds = kinds.filter(([, share]) => share >= 0.05).map(([name]) => name);
    const neverKinds = kinds.filter(([, share]) => share < 0.05).map(([name]) => name);
    const whatPanel = panel('What it drops',
      h('div', { class: 'tags' }, ...(dropsKinds.length ? dropsKinds.map((name) => h('span', { class: 'tag', text: name })) : [h('span', { class: 'dim', text: 'No gear at all.' })])),
      neverKinds.length && dropsKinds.length ? h('p', { class: 'dim small', text: `Never or almost never: ${neverKinds.join(', ')}.` }) : null,
      h('div', { class: 'bars' }, barRow('Any gear', now.anyGear, { baseline: base.anyGear }), barRow('Weapon', now.weapon, { baseline: base.weapon }),
        barRow('Armour', now.armour, { baseline: base.armour }), barRow('Jewellery', now.jewellery, { baseline: base.jewellery }),
        barRow('Clothing', now.clothing, { baseline: base.clothing })),
      h('p', { class: 'dim small', text: `Share of bodies with at least one. Gear pieces a body: ${now.piecesPerBody.toFixed(2)}.` }),
      list([
        drop ? `Its own metal drop: one ${drop.weaponShare >= 99 ? 'weapon' : 'weapon or plate piece'}, ${formatPercent(metalDropChance(rules, monster.id, state.luck))} of bodies at Luck ${state.luck}.` : null,
        monster.humanoid ? 'Most of its gear is what it wears: each worn piece lands on the body 1 time in 4.' : null,
        monster.boss || (row.isClass && state.level + row.levelAbovePlayer[0] >= rules.bossLevel) ? 'Boss loot: no item limit, and what it carries rolls the full rarity table.' : 'At most 3 items on a body, gold included.',
      ]));
    const qualityMost = Math.max(5, Math.ceil(Math.max(now.magicOrBetter, base.magicOrBetter) / 5) * 5);
    const tierOrder = [['Common', 'common'], ['Magic', 'magic'], ['Rare', 'rare'], ['Legendary', 'legendary']];
    const qualityPanel = panel('Quality', ...(drops ? [
      h('p', { class: 'dim small', text: `Best piece on a body, share of bodies (scale 0–${qualityMost}%).` }),
      h('div', { class: 'bars' }, barRow('Magic or better', now.magicOrBetter, { maximum: qualityMost, colour: 'magic', baseline: base.magicOrBetter }),
        barRow('Rare or better', now.rareOrBetter, { maximum: qualityMost, colour: 'rare', baseline: base.rareOrBetter }),
        barRow('Legendary', now.legendary, { maximum: qualityMost, colour: 'legendary', baseline: base.legendary })),
      h('p', { class: 'dim small', text: 'Each gear piece it drops.' }),
      h('div', { class: 'split', role: 'img', 'aria-label': tierOrder.map(([name]) => `${name} ${formatPercent(now.tiers[name])}`).join(', ') },
        ...tierOrder.filter(([name]) => now.tiers[name] > 0.001).map(([name, colour]) => h('span', { class: colour, style: { flex: `${now.tiers[name]} 1 0` }, title: `${name}: ${formatPercent(now.tiers[name])}`, text: now.tiers[name] >= 14 ? formatPercent(now.tiers[name]) : '' }))),
      h('div', { class: 'legend' }, ...tierOrder.map(([name, colour]) => h('span', null, h('i', { class: `key ${colour}` }), `${name} `, h('b', { class: 'num', text: formatPercent(now.tiers[name]) })))),
      h('p', { class: 'notice small', text: 'Rare and Legendary gear is rarer early on and becomes more common as a character grows. These rates leave that out.' }),
    ] : [h('p', { class: 'dim small', text: 'It drops no gear, so there is nothing to grade.' })]));
    // a foe whose level follows the player's grades its gear by its own level; any other foe's level is its own
    const across = drops ? qualityAcross(data, monster, choice) : null;
    const acrossPanel = across ? h('section', { class: 'infopanel wide' }, h('h3', { text: 'Quality as your level and Luck change' }),
      h('p', { class: 'dim small', text: 'Share of bodies whose best piece is at least each tier.' }),
      qualityTable(`By Luck, at level ${state.level}`, 'Luck', across.byLuck, (entry) => entry.luck, state.luck),
      row.isClass
        ? qualityTable(`By your level, at Luck ${state.luck}`, 'Level', across.byLevel, (entry) => entry.level, state.level)
        : h('p', { class: 'dim small', text: `Its level is ${monster.level}, whatever yours is, so your level does not move these rates.` }),
      h('p', { class: 'notice small', text: 'Rare and Legendary gear is rarer early on and becomes more common as a character grows. These rates leave that out.' })) : null;
    const materialPanel = (title, materials, baseMaterials, names, own) => panel(title, ...(drops ? [
      own ? null : h('p', { class: 'notice small', text: 'Too few pieces to measure this enemy alone. This is the shared roll outdoors.' }),
      h('div', { class: 'bars' }, ...names.filter((name) => (materials[name] ?? 0) >= 0.05 || (baseMaterials[name] ?? 0) >= 0.05)
        .map((name) => barRow(name, materials[name] ?? 0, { baseline: baseMaterials[name] ?? 0 }))),
    ] : [h('p', { class: 'dim small', text: 'It drops no gear.' })]));
    const luckPanel = panel(`What Luck ${state.luck} does here`, list([
      `Rarity odds ${formatTimes(multiplier)} (Luck 50 is x1).`,
      `Metal roll +${luckTenth}, with a ${2 * luckTenth}% chance of a further +${4 * luckTenth}.`,
      `A top roll is a high metal ${3 * luckTenth}% of the time.`,
      drop ? `Its metal drop: ${formatPercent(metalDropChance(rules, monster.id, state.luck))} of bodies (${formatPercent(metalDropChance(rules, monster.id, 50))} at Luck 50).` : null,
      'Metal moves in steps of 10 Luck. Rarity moves with every point.',
      'In online dungeons the server ignores Luck for metal.',
    ]));
    const levelLines = [];
    if (row.isClass) {
      levelLines.push(`Its level is yours${row.levelAbovePlayer[1] ? ` plus ${row.levelAbovePlayer[0]} to ${row.levelAbovePlayer[1]}` : ''}, so its gear's rarity climbs as you level.`);
      levelLines.push(`From your level ${rules.bossLevel - row.levelAbovePlayer[0]} it is a boss: no item limit, and the full rarity table.`);
    }
    if (drop) {
      const metals = Object.entries(metalDropMetals(rules, drop.metal, state.level)).sort((a, b) => b[1] - a[1]).map(([name, share]) => `${name} ${formatPercent(share)}`).join(', ');
      levelLines.push(`At level ${state.level} its metal drop is ${metals}. From level ${rules.metalRamp.full} it is always ${drop.metal}.`);
    }
    if (!row.isClass && !drop) levelLines.push('Your level does not change what it drops.');
    levelLines.push(`Body gold is divided by your level, then multiplied by a random 1 to ${Math.max(1, luckTenth)}.`);
    const playPanel = panel(state.online ? 'Playing online' : 'Playing offline', list(state.online ? [
      `At Renown ${state.renown} (${stage.name}) a foe that is no elite or champion keeps ${stage.keep}% of what it carried. Offline it keeps ${rules.renownStages[rules.offlineStageIndex].keep}%.`,
      `A Magic-or-better weapon you win carries a sigil ${rules.sigilChance.solo}% of the time, plus ${rules.sigilChance.perFighter}% for each other fighter.`,
      'Wild zones and Elite Dungeons are online only.',
    ] : [
      `Offline, loot plays as Renown ${rules.renownStages[rules.offlineStageIndex].from}–${rules.renownStages[rules.offlineStageIndex].to}: a foe keeps ${rules.renownStages[rules.offlineStageIndex].keep}% of what it carried.`,
      'Your own game rolls every body, dungeons included.',
      'No sigils, wild zones or Elite Dungeons.',
    ]));
    let dungeonPanel = null;
    if (state.online) {
      const metals = serverMetalsAt(data, monster, state.level);
      const bars = (materials, names) => h('div', { class: 'bars' }, ...names.filter((name) => (materials[name] ?? 0) >= 0.05).map((name) => barRow(name, materials[name])));
      dungeonPanel = panel(`In an online dungeon at level ${state.level}`,
        h('p', { class: 'dim small', text: 'The game server rolls these at the room\'s level. Luck does not move the metal, and there is no Daedra or orc metal drop.' }),
        ...(drops ? [metals.ownWeapons ? null : h('p', { class: 'notice small', text: 'Too few weapons to measure alone. This is the shared roll.' }),
          h('p', { class: 'dim small', text: 'Weapon metal' }), bars(metals.weaponMetals, WEAPON_METALS), h('p', { class: 'dim small', text: 'Armour material' }), bars(metals.armourMaterials, ARMOUR_MATERIALS)] : []));
    }
    const everyPlace = panel('In every place', h('div', { class: 'tablewrap' }, h('table', { class: 'grid' },
      h('thead', null, h('tr', null, ...['Place', 'Gear', 'Weapon', 'Armour', 'Mithril+', 'Ebony'].map((heading) => h('th', { scope: 'col', text: heading })))),
      h('tbody', null, ...data.places.map((place) => {
        const rates = placeRates(data, monster, place.id);
        return h('tr', null, h('td', { text: place.label }), ...[rates.anyGear, rates.weapon, rates.armour, mithrilOrBetter(rates.weaponMetals), rates.weaponMetals.Ebony ?? 0]
          .map((value) => h('td', { class: 'num', text: formatPercent(value) })));
      })))));
    const favoured = monster.family ? rules.legendariesByFamily[monster.family] : null;
    fill(lootBody,
      h('p', { class: 'dim small wide', text: `Rarity odds ${formatTimes(multiplier)} · metal roll +${luckTenth}${drop ? ` · metal drop ${formatPercent(metalDropChance(rules, monster.id, state.luck))}` : ''} · ${state.online ? `online, ${stage.name}` : 'offline'}` }),
      whatPanel, qualityPanel, acrossPanel, materialPanel('Weapon metal', now.weaponMetals, base.weaponMetals, WEAPON_METALS, now.ownWeapons),
      materialPanel('Armour material', now.armourMaterials, base.armourMaterials, ARMOUR_MATERIALS, now.ownArmour),
      luckPanel, panel(`What level ${state.level} does here`, list(levelLines)), playPanel, dungeonPanel,
      favoured ? panel('Legendaries it favours', h('p', { class: 'small', text: `A Legendary from it is ${rules.signatureWeight} times as likely to be one of these, where one fits the piece: ${favoured.join(', ')}.` })) : null,
      everyPlace);
  }

  // ── the Stats view ──
  const placeSelect = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Where it stands' },
    h('optgroup', { label: 'Outdoors' }, ...statPlaces(data).filter((place) => !place.dungeon).map((place) => h('option', { value: place.id, selected: place.id === state.standing.place, text: place.name }))),
    h('optgroup', { label: 'Dungeons, by threat' }, ...statPlaces(data).filter((place) => place.dungeon).map((place) => h('option', { value: place.id, text: place.name })))));
  const ringSelect = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Wild zone ring' }, ...['Outer ring', 'Second ring', 'Third ring', 'Heart'].map((name, index) => h('option', { value: String(index + 1), selected: index === 3, text: name }))));
  const ringField = h('label', { class: 'field', hidden: true }, h('span', { class: 'dim', text: 'Ring' }), ringSelect);
  const checkbox = (key, words) => {
    const box = /** @type {HTMLInputElement} */ (h('input', { type: 'checkbox' }));
    box.addEventListener('change', () => {
      state.standing[key] = box.checked;
      renderLookup();
    });
    return { box, field: h('label', { class: 'field check' }, box, h('span', { text: words })) };
  };
  const eliteDungeonBox = checkbox('eliteDungeon', 'Elite Dungeon');
  const eliteBox = checkbox('elite', 'Elite foe');
  const unquietBox = checkbox('unquiet', 'Unquiet');
  const championSelect = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Champion trait' }, h('option', { value: 'none', text: 'None' }),
    ...rules.champion.traits.map((trait) => h('option', { value: trait.id, text: trait.name }))));
  const traitBoxes = rules.bossTraits.names.map((name) => {
    const box = /** @type {HTMLInputElement} */ (h('input', { type: 'checkbox', title: traitWords[name] }));
    box.addEventListener('change', () => {
      if (box.checked) state.standing.traits.add(name);
      else state.standing.traits.delete(name);
      renderLookup();
    });
    return { name, box, field: h('label', { class: 'trait', title: traitWords[name] }, box, h('span', { text: titleCase(name) })) };
  });
  placeSelect.addEventListener('change', () => {
    state.standing.place = placeSelect.value;
    renderLookup();
  });
  ringSelect.addEventListener('change', () => {
    state.standing.ring = Number(ringSelect.value);
    renderLookup();
  });
  championSelect.addEventListener('change', () => {
    state.standing.champion = championSelect.value;
    renderLookup();
  });
  fill(statsControls,
    h('label', { class: 'field' }, h('span', { class: 'dim', text: 'Where it stands' }), placeSelect), ringField, eliteDungeonBox.field, eliteBox.field,
    h('label', { class: 'field' }, h('span', { class: 'dim', text: 'Champion trait' }), championSelect), unquietBox.field,
    h('fieldset', { class: 'traits' }, h('legend', { text: 'Boss traits (elite foes and raid leaders)' }), ...traitBoxes.map((trait) => trait.field)));

  function renderStats(monster, row) {
    const standing = state.standing;
    const choice = { ...standing, level: state.level, online: state.online, renown: state.renown };
    const strength = statsAt(data, row, choice);
    const place = strength.place;
    ringField.hidden = standing.place !== 'wild';
    eliteDungeonBox.box.disabled = !place.dungeon;
    championSelect.disabled = standing.elite;
    unquietBox.box.disabled = !(standing.elite || standing.champion !== 'none');
    for (const trait of traitBoxes) {
      trait.box.disabled = !standing.elite;
      trait.field.classList.toggle('off', !standing.elite);
    }
    const traits = strength.elite ? rules.bossTraits.names.filter((name) => standing.traits.has(name)) : [];
    const has = (name) => traits.includes(name);
    const unquiet = standing.unquiet && (strength.elite || !!strength.champion);
    const kind = strength.elite ? `Elite ${monster.name}` : strength.champion ? `${strength.champion.name} ${monster.name}` : monster.name;
    const title = `${unquiet ? 'Unquiet ' : ''}${traits[0] ? `${titleCase(traits[0])} ` : ''}${kind}`;
    const warnings = [];
    if ((standing.elite || standing.champion !== 'none') && !strength.elite && !strength.champion) {
      warnings.push(!row.canBeElite && !row.canBeChampion ? `A ${monster.name} is never an elite or a champion.` : `A foe under level ${rules.elite.minimumLevel} is never an elite or a champion. This one is level ${strength.lowLevel}.`);
    }
    if (standing.traits.size && !standing.elite) warnings.push('Boss traits stand on elite foes and raid leaders only. Tick Elite foe to see them.');
    if (strength.elite && traits.length > rules.bossTraits.most.elite) warnings.push(`An elite foe carries ${rules.bossTraits.most.elite} boss trait. A raid's leader carries ${rules.bossTraits.most.leader}, a colossus ${rules.bossTraits.most.colossus}.`);
    if (has('bladeturning') && has('stoneskin')) warnings.push('Bladeturning and Stoneskin never stand together.');

    const healthPanel = panel('Health', h('div', { class: 'big num', text: formatNumber(strength.health.average) }),
      h('p', { class: 'dim small', text: `Average. Range ${formatNumber(strength.health.least)}–${formatNumber(strength.health.most)}.` }),
      h('dl', { class: 'facts' },
        ...(row.isClass ? [h('dt', { text: 'Health a level' }), h('dd', { class: 'num', text: `1–${row.healthPerLevel}` })] : []),
        ...(has('warded') ? [h('dt', { text: 'Ward' }), h('dd', { class: 'num', text: formatNumber(strength.health.average * rules.bossTraits.wardShare) })] : []),
        ...(has('curbing') ? [h('dt', { text: 'Most one blow takes' }), h('dd', { class: 'num', text: formatNumber(strength.health.most * rules.bossTraits.curbShare) })] : []),
        ...(row.regeneration ? [h('dt', { text: 'Regenerates' }), h('dd', { text: HEALS_WHEN[row.regeneration] ?? 'yes' })] : []),
        ...(row.rapidHealing ? [h('dt', { text: 'Heals fast' }), h('dd', { text: HEALS_WHEN[row.rapidHealing] ?? 'yes' })] : [])));
    const attackFacts = [];
    if (strength.weapon) attackFacts.push(h('dt', { text: 'Weapon damage a hit' }), h('dd', { class: 'num', text: `${formatNumber(strength.weapon.least)}–${formatNumber(strength.weapon.most)}` }));
    strength.attacks.forEach((attack, index) => attackFacts.push(
      h('dt', { text: index === 0 ? 'Attack' : `Attack ${index + 1}${attack.chance != null ? ` (${attack.chance}% of swings)` : ''}` }),
      h('dd', { class: 'num', text: `${formatNumber(attack.least)}–${formatNumber(attack.most)}` })));
    const attackLines = [];
    if (strength.weapon) attackLines.push(`It carries ${strength.weapon.weapons.map(([name, share]) => `${name} ${Math.round(share)}%`).join(', ')}. Damage includes its Strength bonus (${row.strengthBonus >= 0 ? '+' : ''}${row.strengthBonus}).`);
    if (row.ranged) attackLines.push(row.isClass ? 'It can shoot a bow.' : 'It has a ranged attack.');
    if (strength.spells.length) attackLines.push('It casts spells.');
    if (row.changesForm) attackLines.push('It changes form mid-fight.');
    if (row.hitRider && HIT_RIDERS[row.hitRider]) attackLines.push(HIT_RIDERS[row.hitRider]);
    if (has('wrathful') && strength.averageHit) attackLines.push(`After ${rules.bossTraits.wrathAfterSeconds} seconds of fighting: about ${formatNumber(strength.averageHit * rules.bossTraits.wrath)} a hit.`);
    const attackPanel = panel('Attack', attackFacts.length ? h('dl', { class: 'facts' }, ...attackFacts) : h('p', { class: 'dim small', text: 'No damaging attack of its own.' }),
      list(attackLines), h('p', { class: 'dim small', text: `Damage multiplier ${formatTimes(strength.damageTimes)}, on blows and spells.` }));
    const defencePanel = panel('Defence', h('dl', { class: 'facts' },
      h('dt', { text: 'Armour value' }), h('dd', { class: 'num', text: formatNumber(strength.armour) }),
      h('dt', { text: 'Speed' }), h('dd', { class: 'num', text: String(strength.speed) }),
      h('dt', { text: 'Skill (every skill)' }), h('dd', { class: 'num', text: String(strength.skill) }),
      ...(row.metalToHit >= 1 ? [h('dt', { text: 'Weapons that hurt it' }), h('dd', { text: `${WEAPON_METALS[row.metalToHit] ?? 'Special'} or better` })] : []),
      h('dt', { text: 'Moves' }), h('dd', { text: MOVES[row.behaviour] ?? row.behaviour }),
      ...(row.seesInvisible ? [h('dt', { text: 'Sees invisible' }), h('dd', { text: 'Yes' })] : []),
      ...(row.opensDoors ? [h('dt', { text: 'Opens doors' }), h('dd', { text: 'Yes' })] : [])),
      h('p', { class: 'dim small', text: `Armour value: lower is harder to hit; 100 is none.${row.isClass ? ' Its armour is what it wears.' : ''}` }));
    const resistPanel = panel('Resistances', row.tolerances ? h('table', { class: 'grid' }, h('tbody', null,
      ...Object.entries(row.tolerances).map(([element, tolerance]) => {
        const words = TOLERANCE_WORDS[tolerance] ?? tolerance;
        const proof = Object.entries(PROOF_ELEMENT).find(([, proofElement]) => proofElement === element)?.[0];
        return h('tr', null, h('td', { text: element }), h('td', null, h('span', { class: `tolerance ${words === 'Immune' || words === 'Resistant' ? 'good' : words.includes('eak') ? 'bad' : ''}`, text: words })),
          h('td', { class: 'dim', text: proof && has(proof) ? `and its spells land ${percentWords(rules.bossTraits.spellShare)}` : '' }));
      }))) : quiet('Not known.'),
      has('bladeturning') ? h('p', { class: 'small', text: traitWords.bladeturning }) : null,
      has('stoneskin') ? h('p', { class: 'small', text: traitWords.stoneskin }) : null,
      h('p', { class: 'dim small', text: 'Weak and Very weak take more from that element. Immune takes none.' }));
    const spellPanel = strength.spells.length ? panel('Spells', h('div', { class: 'tags' }, ...strength.spells.map((spell) => h('span', { class: 'tag', text: spell }))),
      h('dl', { class: 'facts' }, h('dt', { text: 'Magicka' }), h('dd', { class: 'num', text: formatNumber(strength.magicka) }), h('dt', { text: 'Magic skills' }), h('dd', { class: 'num', text: String(rules.magicSkill) })),
      row.isClass ? h('p', { class: 'dim small', text: 'Its spell list grows every 3 levels, to level 18.' }) : null) : null;
    const attributeNames = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
    const attributeMost = Math.max(150, ...attributeNames.map((name) => row.attributes?.[name] ?? 0));
    const attributePanel = row.attributes ? panel('Attributes', h('div', { class: 'bars' }, ...attributeNames.map((name) => {
      const value = name === 'speed' ? strength.speed : row.attributes[name];
      return h('div', { class: 'barrow' }, h('span', { text: titleCase(name) }), meter(value, attributeMost), h('span', { class: 'num', text: String(value) }));
    }))) : null;
    const rulesLines = [];
    if (strength.champion) rulesLines.push(`${strength.champion.name}: ${strength.champion.text}.`);
    for (const name of traits) rulesLines.push(`${titleCase(name)}: ${traitWords[name]}`);
    if (unquiet) rulesLines.push('Unquiet: it carries the mark that lets it rise as a revenant. Its stats do not change.');
    if (strength.skillGain > 0) rulesLines.push(`The place also adds ${Math.round(strength.skillGain * 10) / 10} to its skills.`);
    const modifierPanel = panel('Modifiers', strength.multipliers.length ? h('table', { class: 'grid' },
      h('thead', null, h('tr', null, ...['Source', 'Health', 'Damage'].map((heading) => h('th', { scope: 'col', text: heading })))),
      h('tbody', null, ...strength.multipliers.map((entry) => h('tr', null, h('td', { text: entry.label }), h('td', { class: 'num', text: formatTimes(entry.health) }), h('td', { class: 'num', text: formatTimes(entry.damage) }))),
        h('tr', { class: 'total' }, h('td', { text: 'All together' }), h('td', { class: 'num', text: formatTimes(strength.healthTimes) }), h('td', { class: 'num', text: formatTimes(strength.damageTimes) })))) :
      h('p', { class: 'dim small', text: 'None. It stands as its kind does.' }),
      list(rulesLines), ...warnings.map((warning) => h('p', { class: 'notice small', text: warning })));
    const levels = [...new Set([1, 5, 10, 15, 20, 25, 30, 35, 40, 45, state.level])].sort((a, b) => a - b);
    const byLevel = levels.map((level) => statsAt(data, row, { ...choice, level }));
    const current = (level) => (level === state.level ? 'current' : '');
    const levelPanel = h('section', { class: 'infopanel wide' }, h('h3', { text: 'As your level changes' }), h('div', { class: 'tablewrap' }, h('table', { class: 'grid' },
      h('thead', null, h('tr', null, h('th', { scope: 'col', text: 'Your level' }), ...levels.map((level) => h('th', { scope: 'col', class: current(level), text: String(level) })))),
      h('tbody', null,
        h('tr', null, h('td', { text: 'Health' }), ...byLevel.map((entry, index) => h('td', { class: `num ${current(levels[index])}`, text: formatNumber(entry.health.average) }))),
        h('tr', null, h('td', { text: 'Damage a hit' }), ...byLevel.map((entry, index) => h('td', { class: `num ${current(levels[index])}`, text: formatNumber(entry.averageHit) }))),
        h('tr', null, h('td', { text: 'Skill' }), ...byLevel.map((entry, index) => h('td', { class: `num ${current(levels[index])}`, text: String(entry.skill) })))))),
      list([
        row.isClass ? `Its level is yours${row.levelAbovePlayer[1] ? ` plus ${row.levelAbovePlayer[0]} to ${row.levelAbovePlayer[1]}` : ''}: its health and skills${strength.spells.length ? ', spells and magicka' : ''} climb with you.` : `Its own level is fixed at ${row.level}.`,
        place.id === 'town' ? 'In a town or a building no foe grows with your level. Pick a dungeon or the wilderness.'
          : `In dungeons and the wilds, each level from ${rules.heroThreat.level.from} to ${rules.heroThreat.level.to} counts. A foe hits ${Math.round((rules.heroThreat.level.damage - 1) * 100)}% harder and stands ${Math.round((rules.heroThreat.level.health - 1) * 100)}% tougher for each.`,
        'With Master Skills on, foes can grow further from your best skills.',
      ]));
    fill(statsBody, h('h3', { class: 'enemyname wide', text: title }), healthPanel, attackPanel, defencePanel, resistPanel, spellPanel, attributePanel, modifierPanel, levelPanel);
  }

  // ── the bestiary and the table ──
  const placeFilter = /** @type {HTMLSelectElement} */ (h('select', { 'aria-label': 'Place' }, ...data.places.map((place) => h('option', { value: place.id, text: place.label }))));
  const searchBox = /** @type {HTMLInputElement} */ (h('input', { type: 'text', placeholder: 'Find an enemy', 'aria-label': 'Find an enemy' }));
  const gearBox = /** @type {HTMLInputElement} */ (h('input', { type: 'checkbox' }));
  const groupButtons = h('span', { class: 'chips' });
  const sourceButtons = h('span', { class: 'chips' });
  const groupsBody = h('div', { class: 'groups' });
  const tableBody = h('div', { class: 'tablewrap' });
  const placeNote = h('p', { class: 'dim small' });
  placeFilter.addEventListener('change', () => {
    state.place = placeFilter.value;
    renderLists();
  });
  searchBox.addEventListener('input', () => {
    state.search = searchBox.value;
    renderLists();
  });
  gearBox.addEventListener('change', () => {
    state.gearOnly = gearBox.checked;
    renderLists();
  });
  const PLACE_NOTES = {
    page: 'Your own game rolls these bodies. Metals ignore your level. Greater Daedra and orcs can add their own metal drop.',
    variant: 'Wild zone foes give more item chance, rarity odds and gold, and may carry more items. Your own game rolls them.',
    dungeon: 'Single-player dungeons: your own game rolls these, and the dungeon kind lifts the metal.',
    server: 'Online dungeons: the game server rolls these at the room\'s level, with no Daedra or orc metal drop. Quality is the outdoors\'.',
    elite: 'Elite Dungeon foes carry up to 5 items and roll the full rarity table. Their metals are an online dungeon\'s at level 15.',
  };
  function visibleMonsters() {
    const search = state.search.trim().toLowerCase();
    return data.monsters.filter((monster) => (state.group === 'all' || monster.group === state.group) && (state.source === 'all' || monster.source === state.source)
      && (!search || monster.name.toLowerCase().includes(search)) && (!state.gearOnly || monster.places[state.place].anyGear >= 0.5));
  }
  function choose(id) {
    state.enemy = id;
    enemySelect.value = String(id);
    renderLookup();
    lookupCard.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }
  const COLUMNS = [
    ['name', 'Enemy', (monster) => monster.name],
    ['group', 'Group', (monster) => GROUP_NAMES[monster.group]],
    ['level', 'Level', (monster) => monster.level || 99],
    ['anyGear', 'Any gear', (monster, rates) => rates.anyGear],
    ['weapon', 'Weapon', (monster, rates) => rates.weapon],
    ['armour', 'Armour', (monster, rates) => rates.armour],
    ['jewellery', 'Jewellery', (monster, rates) => rates.jewellery],
    ['clothing', 'Clothing', (monster, rates) => rates.clothing],
    ['magicOrBetter', 'Magic+', (monster, rates) => rates.magicOrBetter],
    ['rareOrBetter', 'Rare+', (monster, rates) => rates.rareOrBetter],
    ['legendary', 'Legendary', (monster, rates) => rates.legendary],
    ['high', 'Mithril+', (monster, rates) => (rates.ownWeapons ? mithrilOrBetter(rates.weaponMetals) : -1)],
  ];
  function renderLists() {
    const place = data.places.find((entry) => entry.id === state.place) ?? data.places[0];
    placeNote.textContent = PLACE_NOTES[place.kind] ?? '';
    fill(groupButtons, ...[{ key: 'all', name: 'All' }, ...BESTIARY_GROUPS].map((group) => h('button', { class: 'btn', type: 'button', 'aria-pressed': String(state.group === group.key), onclick: () => {
      state.group = group.key;
      renderLists();
    } }, group.name)));
    fill(sourceButtons, ...[['all', 'All'], ['base', 'Base game'], ['expansion', 'Enemy Expansion']].map(([key, name]) => h('button', { class: 'btn', type: 'button', 'aria-pressed': String(state.source === key), onclick: () => {
      state.source = key;
      renderLists();
    } }, name)));
    const shown = visibleMonsters();
    const shownIds = new Set(shown.map((monster) => monster.id));
    fill(groupsBody, ...BESTIARY_GROUPS.filter((group) => state.group === 'all' || state.group === group.key).map((group) => {
      const members = data.monsters.filter((monster) => monster.group === group.key && shownIds.has(monster.id)).sort((a, b) => (a.level ?? 99) - (b.level ?? 99) || a.name.localeCompare(b.name));
      if (!members.length) return null;
      return h('div', { class: 'group' }, h('div', { class: 'grouphead' }, h('b', { text: group.name }), h('span', { class: 'dim num', text: String(members.length) })),
        h('p', { class: 'dim small', text: group.about }),
        ...members.map((monster) => {
          const rates = placeRates(data, monster, state.place);
          const difficulty = difficultyOf(monster.level);
          return h('button', { class: 'enemy', type: 'button', 'aria-pressed': String(state.enemy === monster.id), onclick: () => choose(monster.id) },
            h('span', { class: 'enemyline' }, h('span', null, monster.name, monster.source === 'expansion' ? h('span', { class: 'dim', text: ' EE' }) : null), h('span', { class: 'dim' }, difficulty.pips ? pips(difficulty.pips) : null, monster.level ? ` ${monster.level}` : ' ~')),
            h('span', { class: 'enemybar' }, meter(rates.anyGear), h('span', { class: 'num dim', text: formatPercent(rates.anyGear) })));
        }));
    }));
    const column = COLUMNS.find(([key]) => key === state.sort.key) ?? COLUMNS[3];
    const rows = shown.map((monster) => ({ monster, rates: placeRates(data, monster, state.place) })).sort((a, b) => {
      const first = column[2](a.monster, a.rates), second = column[2](b.monster, b.rates);
      const order = typeof first === 'string' ? first.localeCompare(second) : first - second;
      return order * state.sort.direction || a.monster.name.localeCompare(b.monster.name);
    });
    fill(tableBody, h('table', { class: 'grid sortable' },
      h('caption', { text: `${rows.length} enemies · ${place.label}` }),
      h('thead', null, h('tr', null, ...COLUMNS.map(([key, heading]) => h('th', { scope: 'col', 'aria-sort': state.sort.key === key ? (state.sort.direction > 0 ? 'ascending' : 'descending') : null },
        h('button', { class: 'linkish', type: 'button', onclick: () => {
          state.sort = state.sort.key === key ? { key, direction: -state.sort.direction } : { key, direction: key === 'name' || key === 'group' ? 1 : -1 };
          renderLists();
        } }, `${heading}${state.sort.key === key ? (state.sort.direction > 0 ? ' ▲' : ' ▼') : ''}`))))),
      h('tbody', null, ...rows.map(({ monster, rates }) => h('tr', { class: state.enemy === monster.id ? 'current' : '', onclick: () => choose(monster.id) },
        h('td', null, h('b', { text: monster.name }), monster.source === 'expansion' ? h('span', { class: 'dim', text: ' · EE' }) : null),
        h('td', { text: GROUP_NAMES[monster.group] }),
        h('td', { class: 'num', text: monster.level ? String(monster.level) : 'yours' }),
        ...['anyGear', 'weapon', 'armour', 'jewellery', 'clothing'].map((key) => h('td', { class: 'num', text: formatPercent(rates[key]) })),
        ...[['magicOrBetter', 'magic'], ['rareOrBetter', 'rare'], ['legendary', 'legendary']].map(([key, colour]) => h('td', { class: 'num' }, rates[key] > 0 ? h('i', { class: `key ${colour}` }) : null, formatPercent(rates[key]))),
        h('td', { class: 'num', text: rates.ownWeapons ? formatPercent(mithrilOrBetter(rates.weaponMetals)) : '–' }))))));
  }
  const listsCard = h('section', { class: 'card' },
    h('header', null, h('h2', { text: 'Bestiary' }), h('label', { class: 'field' }, h('span', { class: 'dim', text: 'Place' }), placeFilter), searchBox,
      h('label', { class: 'field check' }, gearBox, h('span', { text: 'Drops gear' }))),
    h('div', { class: 'body' }, h('div', { class: 'controls' }, groupButtons, sourceButtons), placeNote,
      h('p', { class: 'dim small', text: 'The bar is the share of bodies that leave gear here. Pick an enemy to look it up.' }), groupsBody, tableBody));

  // ── how the place and Luck change the drop ──
  const dungeonRows = [...rules.dungeons].sort((a, b) => b.pileTier - a.pileTier || a.name.localeCompare(b.name)).map((dungeon) => h('tr', null,
    h('td', { text: dungeon.name }),
    h('td', { text: dungeon.family ? GROUP_NAMES[dungeon.family] : 'None' }),
    h('td', { class: 'num', text: String(dungeon.pileTier) }),
    h('td', { class: 'num', text: formatPercent(dungeon.pileChances.magicOrBetter) }),
    h('td', { class: 'num', text: formatPercent(dungeon.pileChances.rareOrBetter) }),
    h('td', { class: 'num', text: formatPercent(dungeon.pileChances.legendary) }),
    h('td', { class: 'num', text: dungeon.metalQuality == null ? 'your level, to 15' : String(dungeon.metalQuality) })));
  const dungeonTable = h('div', { class: 'tablewrap' }, h('table', { class: 'grid' },
    h('caption', { text: 'Treasure piles by dungeon kind: chance a piece is at least that tier, at Luck 50.' }),
    h('thead', null, h('tr', null, ...['Dungeon kind', 'Family', 'Pile tier', 'Magic+', 'Rare+', 'Legendary', 'Metal quality'].map((heading) => h('th', { scope: 'col', text: heading })))),
    h('tbody', null, ...dungeonRows)));
  const renownRows = rules.renownStages.map((stage) => h('tr', null,
    h('td', { text: stage.name }), h('td', { class: 'num', text: `${stage.from}–${stage.to}` }), h('td', { class: 'num', text: `${stage.keep}%` })));
  const renownTable = h('div', { class: 'tablewrap' }, h('table', { class: 'grid' },
    h('caption', { text: 'Online, Renown sets how much a foe keeps. Offline plays as the Bright stage.' }),
    h('thead', null, h('tr', null, ...['Renown stage', 'Renown', 'Items kept'].map((heading) => h('th', { scope: 'col', text: heading })))),
    h('tbody', null, ...renownRows)));
  const placeMetals = heatTable('Weapon metal by place, for every enemy without its own metal drop (share of weapons)', 'Place',
    data.places.filter((place) => place.kind !== 'elite' && place.kind !== 'variant').map((place) => ({ label: place.label, id: place.id })), WEAPON_METALS,
    (row, metal) => data.pooled[row.id].weaponMetals[metal] ?? 0);
  const placeLines = list([
    'Outdoors and in towns your own game rolls the body: about 46% Iron, 44% Steel and 7% Silver weapons, whatever your level.',
    'Single-player dungeons lift the metal by their kind: Covens and Volcanic Caves the most.',
    "Online dungeons are rolled by the game server at the room's level, with Luck left out.",
    `Elite Dungeons: ${rules.eliteDungeon.health}x health and damage, ${formatTimes(rules.eliteDungeon.itemChance)} item chance and ${formatTimes(rules.eliteDungeon.rarityOdds)} rarity odds.`,
    `The wild zone: ${rules.wild.health}x health and blows. Item chance, rarity odds and gold are ${formatTimes(rules.wild.rings[0])} at the outer ring to ${formatTimes(rules.wild.rings[rules.wild.rings.length - 1])} at the heart.`,
    'No monster drops Daedric: a random roll that lands on Daedric gives Ebony.',
  ]);
  const placesCard = h('section', { class: 'card' }, h('header', null, h('h2', { text: 'How the place changes the drop' })),
    h('div', { class: 'body' }, placeLines, placeMetals, dungeonTable, renownTable));
  const luckCard = h('section', { class: 'card' }, h('header', null, h('h2', { text: 'How Luck changes the drop' })), h('div', { class: 'body' },
    list([
      `Every rarity chance is multiplied by 1 + (Luck − 50) / 100, before the caps.`,
      `That is ${formatTimes(rules.luckMultipliers[0][1])} at Luck 0 and ${formatTimes(rules.luckMultipliers[rules.luckMultipliers.length - 1][1])} at Luck 100.`,
      'Your own game\'s metal roll adds Luck / 10, and lifts top rolls more often as Luck rises.',
      'A Daedra\'s or orc\'s metal drop gains about 1% for each 10 Luck over 50.',
      'The game server\'s roll in online dungeons ignores Luck.',
    ]),
    h('div', { class: 'tablewrap' }, h('table', { class: 'grid' }, h('caption', { text: 'Metal drop chance by Luck (bodies your own game rolls)' }),
      h('thead', null, h('tr', null, h('th', { scope: 'col', text: 'Enemy' }), ...rules.luckSteps.filter((luck) => luck % 20 === 10 || luck === 50).map((luck) => h('th', { scope: 'col', text: `Luck ${luck}` })))),
      h('tbody', null, ...Object.entries(rules.metalDrops).map(([id, drop]) => h('tr', null, h('td', { text: `${monsterById.get(Number(id))?.name ?? id} (${drop.metal})` }),
        ...rules.luckSteps.filter((luck) => luck % 20 === 10 || luck === 50).map((luck) => h('td', { class: 'num', text: formatPercent(metalDropChance(rules, Number(id), luck)) }))))))),
    heatTable('Weapon metal by Luck, outdoors, for every enemy without its own metal drop (share of weapons)', 'Luck',
      rules.luckSteps.map((luck) => ({ label: `Luck ${luck}`, luck })), WEAPON_METALS, (row, metal) => data.pooledByLuck[row.luck].weaponMetals[metal] ?? 0)));

  const generated = data.generated ?? {};
  const el = h('div', { class: 'page bestiary' },
    lookupCard, listsCard, placesCard, luckCard,
    h('p', { class: 'dim small', text: `Measured ${generated.at ?? ''}${generated.commit ? ` from ${generated.commit}` : ''}: ${generated.bodies?.outdoors ?? ''} bodies of each enemy outdoors at Luck 50, fewer for the other places and steps. All are ordinary foes, rates for a grown character. Values under 1% can move a little between builds.` }));
  showView('loot');
  renderLookup();
  renderLists();
  return { el, start: () => viewer?.start(), stop: () => viewer?.stop() };
}

/** A button that keeps the player's sprite files from their ARENA2 folder in this site's store, then calls `onKept`. */
function spriteFilesPicker({ names, idb, say }) {
  return (onKept) => {
    const input = /** @type {HTMLInputElement} */ (h('input', { type: 'file', webkitdirectory: true, multiple: true, hidden: true }));
    input.addEventListener('change', async () => {
      const wanted = new Set(names);
      const files = [...(input.files ?? [])].filter((file) => wanted.has(file.name.toUpperCase()));
      input.value = '';
      if (!files.some((file) => file.name.toUpperCase() === SPRITE_PALETTE)) {
        say(`That folder has no ${SPRITE_PALETTE}. Choose the ARENA2 folder itself.`);
        return;
      }
      const bytes = new Map();
      for (const file of files) bytes.set(file.name.toUpperCase(), await file.arrayBuffer());
      if (!idb || !(await keepMapFiles(idb, bytes))) {
        say('This browser kept nothing. Try another browser, or leave private browsing.');
        return;
      }
      onKept();
    });
    return h('span', null, h('button', { class: 'btn', type: 'button', title: 'The sprite files stay in this browser.', onclick: () => input.click() }, 'Choose ARENA2 folder'), input);
  };
}

/**
 * The staff site's Bestiary tab: the data through the tab's staff session, the sprites from the files this site keeps.
 * @param {{ staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>, setStatus: (words: string, warn?: boolean) => void, idb?: IDBFactory }} deps
 */
export function createBestiaryTab({ staff, setStatus, idb = globalThis.indexedDB }) {
  const el = h('div', { class: 'page bestiary' }, quiet('Opening your staff session.'));
  /** @type {ReturnType<typeof createBestiaryView> | null} */
  let view = null;
  function shut(gate) {
    fill(el, gate === 'signin' ? signInLine(staff) : h('p', { class: 'gate-line', role: 'status', text: GATE_WORDS[gate] ?? GATE_WORDS.error }));
  }
  async function start() {
    if (view) {
      view.start();
      return;
    }
    const gate = doorGate(await staff.open());
    if (gate !== 'open') {
      shut(gate);
      return;
    }
    fill(el, quiet('Loading the bestiary.'));
    const answer = await staff.call('/v1/staff/bestiary');
    if (!answer.ok) {
      if (answer.error === 'auth') {
        shut('signin');
        return;
      }
      const words = answer.status === 404 ? 'This service has no bestiary yet. On your own machine, run npm run bestiary.' : 'The bestiary did not load. Try again in a moment.';
      fill(el, quiet(words));
      setStatus(words, true);
      return;
    }
    const names = spriteFileNames(answer.data.stats);
    view = createBestiaryView({
      data: answer.data,
      readFile: async (name) => (idb ? (await keptFiles(idb, [name], { db: STAFF_DB, store: STAFF_FILE_STORE })).get(name) ?? null : null),
      pickFiles: spriteFilesPicker({ names, idb, say: (words) => setStatus(words, true) }),
      artBase: '/',
    });
    fill(el, view.el);
    view.start();
  }
  return { el, start, refresh: () => start(), stop: () => view?.stop() };
}
