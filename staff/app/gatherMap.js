// @ts-check
// The Gathering tab's world map. A click on a region, or a pick from the list beside the map, lights the region and
// lists its rare ores and woods, each with its spawn chance and climates, and the common ones its climates stand where
// a node draws none of the rare ones; then its own herbs, each with its rarity, weight and climates, and the herbs a
// patch draws on each climate. The tables are the version in force (the newest saved, the code's own, or an older one
// asked of the version door), or the edit as it stands.
import { h, fill } from './dom.js';
import { createMap } from './mapView.js';
import { bayLandOnce } from './bayLand.js';
import { continentDrawing } from './continent.js';
import { worldRegionAt, bayRegionGrid, provinceRegionGrid, regionLightGrid, regionLightPicture, regionLabel } from './regionMap.js';
import { REGION_CHOICES, regionWords, climatesWords } from './gatherFields.js';
import { gemsOfTables } from './gatherGemModel.js';
import { resourceChoices, gatherRefusalWords, draftCommon, materialNameOf, rarityWords } from './gatherTablesModel.js';
import {
  draftGems, gemTableRows, inForceSource, inForceWords, savedResourcesIn, draftResourcesIn, regionTableRows, regionClimatesOf, commonTableRows, commonDrawsByClimate, regionHerbDraws,
} from './gatherMapModel.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';

/** A lit region's colour: the page's focus blue, half seen, so the land and its lines still show through. */
const LIGHT_RGBA = Object.freeze([127, 180, 255, 120]);

const quiet = (words) => h('p', { class: 'quiet', text: words });

/**
 * @param {{
 *   staff: ReturnType<typeof import('./staffDoor.js').createStaffDoor>,
 *   setStatus: (words: string, warn?: boolean) => void,
 *   draft: () => any,
 * }} deps `draft` answers the edit as it stands
 */
export function createGatherMap({ staff, setStatus, draft }) {
  /** The service's last read, the version in force's tables once known, and which tables the map shows. */
  let read = null;
  let forceTables = null;
  let forceFault = '';
  let shown = 'force';
  /** The region picked, -1 for none, and the light drawn last, so a late answer never lights a region left behind. */
  let region = -1;
  let lightAsked = 0;
  /** The provinces' grid, read once the map's trace is in. */
  let provinceGrid = null;
  /** Each Bay region's climates, once the Bay's files are read: null where they are not here. */
  let bayClimates = null;

  const map = createMap({ onPick: () => {}, onPlace: (x, y) => placeAt(x, y) });
  const regionSelect = h(
    'select',
    { 'aria-label': 'Region' },
    h('option', { value: '-1', text: 'Pick a region' }),
    ...REGION_CHOICES.map((choice) => h('option', { value: String(choice.id), text: choice.name })),
  );
  regionSelect.addEventListener('change', () => pick(Number(regionSelect.value)));
  const forceChoice = h('input', { type: 'radio', name: 'gathermapshown', value: 'force', checked: true });
  const editChoice = h('input', { type: 'radio', name: 'gathermapshown', value: 'edit' });
  const forceLabel = h('span', { text: inForceWords(null) });
  for (const choice of [forceChoice, editChoice]) {
    choice.addEventListener('change', () => {
      shown = /** @type {HTMLInputElement} */ (choice).value;
      drawTables();
    });
  }
  const tablesBody = h('div', { class: 'gathermaptables' });
  const side = h(
    'div',
    { class: 'gathermapside' },
    regionSelect,
    h('div', { class: 'chips', role: 'radiogroup', 'aria-label': 'Tables shown' }, h('label', null, forceChoice, ' ', forceLabel), h('label', null, editChoice, ' The edit')),
    tablesBody,
  );
  const el = h('div', { class: 'gathermapgrid' }, map.el, side);
  bayLandOnce().then((land) => {
    bayClimates = land.regionClimates ?? null;
    drawTables();
  });

  /** A click on the map: the region under it, or a line saying why there is none. */
  async function placeAt(x, y) {
    const land = await bayLandOnce();
    await continentDrawing();
    const found = worldRegionAt(x, y, bayRegionGrid(land));
    if (found >= 0) {
      pick(found);
      setStatus(`${regionWords(found)}: its tables are beside the map.`);
      return;
    }
    const noData = inBay(x, y) && !land.regions;
    setStatus(noData ? "Choose your ARENA2 folder to click the Bay's regions, or pick one from the list." : 'No region there: that is the sea.');
  }

  /** Picks a region: the list shows it, the map lights it and the tables list it. */
  function pick(next) {
    region = next;
    regionSelect.value = String(next);
    drawTables();
    light();
  }

  /** Lights the picked region on the map, once the grid that holds it is read. */
  async function light() {
    const asked = ++lightAsked;
    if (region < 0) {
      map.setOverlays([]);
      map.setLitNames([]);
      return;
    }
    const land = await bayLandOnce();
    await continentDrawing();
    provinceGrid ??= provinceRegionGrid();
    if (asked !== lightAsked) return;
    const where = regionLightGrid(region, bayRegionGrid(land), provinceGrid);
    const href = where ? regionLightPicture(where.grid, region, [...LIGHT_RGBA]) : null;
    map.setOverlays(href && where ? [{ href, ...where.box }] : []);
    map.setLitNames(href ? [regionLabel(region)] : []);
  }

  /** One kind's table: each resource's name (an ore's main source marked), its tier and spawn chance, or a herb's
   *  rarity and weight, and its climates. */
  function kindTable({ kind, name, rows }) {
    const herb = kind === 'herb';
    const head = herb
      ? h('tr', null, h('th', { text: name }), h('th', { text: 'Rarity' }), h('th', { text: 'Weight' }), h('th', { text: 'Climates' }))
      : h('tr', null, h('th', { text: name }), h('th', { text: 'Tier' }), h('th', { text: 'Spawn chance' }), h('th', { text: 'Climates' }));
    const body = rows.map((row) =>
      h(
        'tr',
        null,
        h('td', null, row.name, row.mainSource ? h('span', { class: 'tag', hint: "At its tier's full chance or more: a Motherlode of it rises here.", text: 'Main source' }) : null),
        herb ? h('td', { text: row.rarity }) : h('td', { class: 'num', text: String(row.tier ?? '') }),
        h('td', { text: herb ? row.weight : row.chance }),
        h('td', { class: 'wrap', text: row.climates }),
      ),
    );
    return [h('h4', { text: herb ? "The region's own herbs" : `${name}s` }), rows.length ? h('div', { class: 'tablewrap' }, h('table', { class: 'grid' }, h('thead', null, head), h('tbody', null, ...body))) : quiet('None here.')];
  }

  /** A common draw's name: its material's or its herb's, from the service's choices. */
  const drawName = (/** @type {{ material?: string, herb?: number }} */ draw) =>
    draw.herb === undefined ? materialNameOf(read.choices, String(draw.material)) : (read.choices.herbs.find((/** @type {any} */ choice) => choice.herb === draw.herb)?.name ?? `Plant ${draw.herb}`);

  /**
   * One kind's draws on the region's climates, from `common`, each with its tier and its share on each of them: an ore's
   * or wood's common ones, or every herb a patch draws, the region's own among them, each with its rarity.
   */
  function commonTable({ kind, name }, climates, common, resources) {
    const herb = kind === 'herb';
    const heading = h('h4', { text: herb ? 'Herbs a patch draws here' : `Common ${name.toLowerCase()}s` });
    if (!climates) return [heading, quiet(region < BAY_REGION_COUNT ? "Choose your ARENA2 folder to read the Bay's climates." : 'The service lists no climates for this region.')];
    const byClimate = herb ? regionHerbDraws(common, resources, drawName) : commonDrawsByClimate(kind, common, drawName);
    const rows = commonTableRows(byClimate, climates);
    if (!rows.length) return [heading, quiet('None on these climates.')];
    const head = h('tr', null, h('th', { text: name }), h('th', { text: herb ? 'Rarity' : 'Tier' }), h('th', { text: 'Share by climate' }));
    const tierCell = (/** @type {number} */ tier) => (herb ? h('td', { text: rarityWords(tier) }) : h('td', { class: 'num', text: String(tier) }));
    const body = rows.map((row) => h('tr', null, h('td', { text: row.name }), tierCell(row.tier), h('td', { class: 'wrap', text: row.shares })));
    return [heading, h('div', { class: 'tablewrap' }, h('table', { class: 'grid' }, h('thead', null, head), h('tbody', null, ...body)))];
  }

  /** The region's gems, from the gem table shown. @param {any} gems */
  function gemTable(gems) {
    const rows = gemTableRows(gems, region);
    const heading = h('h4', { text: 'Gems' });
    if (!rows.length) return [heading, quiet('No gem veins or Amber Trees of its own.')];
    const head = h('tr', null, h('th', { text: 'Gem' }), h('th', { text: 'How often' }), h('th', { text: 'Climates' }));
    const body = rows.map((row) => h('tr', null, h('td', { text: row.name }), h('td', { text: row.amount }), h('td', { class: 'wrap', text: row.climates })));
    return [heading, h('div', { class: 'tablewrap' }, h('table', { class: 'grid' }, h('thead', null, head), h('tbody', null, ...body)))];
  }

  /** The picked region's tables, from the tables shown. */
  function drawTables() {
    if (region < 0 || !read) {
      fill(tablesBody, quiet('Click a region on the map, or pick one from the list.'));
      return;
    }
    if (shown === 'force' && !forceTables) {
      fill(tablesBody, quiet(forceFault || 'Reading the version in force.'));
      return;
    }
    const resources = shown === 'edit' ? draftResourcesIn(draft(), region) : savedResourcesIn(forceTables, region);
    const common = shown === 'edit' ? draftCommon(draft()) : forceTables.common;
    const kinds = regionTableRows(resources, { choices: resourceChoices(read.choices), mainChances: read.mainChances });
    const climates = regionClimatesOf(region, { bayClimates, provinceClimates: read.provinceClimates });
    fill(
      tablesBody,
      h('h3', { text: regionWords(region) }),
      climates ? quiet(`Climates: ${climatesWords(climates)}.`) : null,
      ...kinds.flatMap((kindRows) => [...kindTable(kindRows), ...commonTable(kindRows, climates, common, resources)]),
      ...gemTable(shown === 'edit' ? draftGems(draft()) : gemsOfTables(forceTables)),
      quiet("An ore or tree node rolls the region's own first, each on its own roll. One that draws none takes a common one, at its climate's share."),
      quiet("A herb patch draws once over its climate's herbs and the region's own, by rarity and weight. A share counts every herb as in season."),
    );
  }

  /** The service's read: the version in force's tables, asked of the version door where the read does not hold them. */
  async function setRead(next) {
    read = next;
    forceTables = null;
    forceFault = '';
    forceLabel.textContent = inForceWords(read.inForce);
    const source = inForceSource(read);
    if (source.tables) forceTables = source.tables;
    drawTables();
    if (!source.version) return;
    const answer = await staff.call('/v1/staff/gather-tables/version', { v: source.version });
    if (read !== next) return;
    if (answer.ok && answer.data.accepted) forceTables = answer.data.tables;
    else {
      forceFault = answer.ok ? `Version ${source.version} holds tables the code no longer takes.` : gatherRefusalWords(answer.error);
      setStatus(forceFault, true);
    }
    drawTables();
  }

  return {
    el,
    setRead,
    /** The edit changed: the tables follow it where the map shows the edit. */
    editChanged() {
      if (shown === 'edit') drawTables();
    },
  };
}
