// `node client-rs/crates/dfo-app/tools/settings-law.mjs`: writes src/settings_law.json, the settings screen's law
// for each item of settingsMap.js's CATEGORIES, read from the JS that owns it (settingsLaw.js widgetFor,
// blockedReason and the enum and number laws; settingsCopy.js labelOf and helpOf; settings.js DEFAULTS; features.js
// resolveControl). The JSON is the game's own words and ranges, never ARENA2's. Run it again when those files change.
import { readFileSync, writeFileSync } from 'node:fs';

const src = (p) => new URL(`../../../../src/${p}`, import.meta.url);
const { CATEGORIES } = await import(src('ui/settings/settingsMap.js'));
const law = await import(src('ui/settings/settingsLaw.js'));
const copy = await import(src('ui/settings/settingsCopy.js'));
const { DEFAULTS } = await import(src('systems/settings/settings.js'));
const { FEATURES, resolveControl } = await import(src('systems/features.js'));
// The land view row's lane registers its tiers when its module loads (registerFeatureLane).
await import(src('world/landView.js'));

// One DFU setting: its widget, its stored default and the law that words and steps it.
function setting(key, label, help) {
  const [sec, k] = key.split('/');
  const kind = law.widgetFor(key);
  const row = { key, label, help, kind, default: String(DEFAULTS[sec]?.[k] ?? '') };
  if (kind === 'enum') {
    const e = law.ENUM_LAW[key];
    Object.assign(row, { values: e.values, encode: e.encode, words: law.enumWords(key) });
  }
  if (kind === 'number') {
    const n = law.NUMBER_LAW[key];
    row.number = { min: n.min, max: n.max, step: n.step, coarse: n.coarse, format: n.format ?? '' };
    if (n.stops) row.number.stops = n.stops;
    if (n.offBelow !== undefined) row.number.off_below = n.offBelow;
  }
  if (kind === 'blocked') Object.assign(row, { blocked: law.blockedReason(key), readout: law.formatValue(key, row.default) });
  return row;
}

// A port row's words are enhancedMenu.js's own copy (`prefRow('id', t(key, 'Label'), t(key, 'Note'))`, choiceRow
// alike); a row written any other way is its id in words.
const menu = readFileSync(src('ui/enhanced/enhancedMenu.js'), 'utf8');
const quoted = String.raw`t\('[^']*',\s*'((?:[^'\\]|\\.)*)'\)`;
const portCopy = new Map(
  [...menu.matchAll(new RegExp(String.raw`(?:prefRow|choiceRow)\('(\w+)',\s*${quoted}(?:,\s*${quoted})?`, 'g'))].map(
    (m) => [m[1], { label: m[2].replace(/\\(.)/g, '$1'), help: (m[3] ?? '').replace(/\\(.)/g, '$1') }],
  ),
);
const title = (id) =>
  portCopy.get(id)?.label ??
  id
    .replace(/([a-z])([A-Z])/g, '$1 $2')
    .replace(/[-_]/g, ' ')
    .toLowerCase()
    .replace(/^./, (c) => c.toUpperCase());
const items = [];
for (const tab of CATEGORIES) {
  for (const section of tab.sections) {
    for (const item of section.items) {
      if (!/^[a-z-]+:/.test(item) && item.includes('/')) {
        items.push({ item, ...setting(item, copy.labelOf(item), copy.helpOf(item)) });
        continue;
      }
      const [kind, id] = item.split(/:(.*)/s);
      const f = kind === 'feat' ? FEATURES.find((x) => x.id === id) : null;
      if (!f) {
        items.push({ item, key: item, label: title(id ?? item), help: portCopy.get(id)?.help ?? '', kind: 'open', default: '' });
        continue;
      }
      const c = resolveControl(f);
      if (c.store === 'settings') {
        items.push({ item, ...setting(c.key, f.title, f.note ?? '') });
      } else if (c.store === 'prefs') {
        const key = `pref:${c.key}`;
        const row = { item, key, label: f.title, help: f.note ?? '', kind: 'switch', default: String(c.initial ?? false) };
        if (c.tiers) Object.assign(row, { kind: 'enum', encode: 'token', values: c.tiers.map(([v]) => String(v)), words: c.tiers.map(([, w]) => w) });
        // A slider or choice pref has no law here: blocked, so a switch never overwrites its value.
        else if (typeof (c.initial ?? false) !== 'boolean') Object.assign(row, { kind: 'blocked', blocked: 'This setting is not in this client yet.' });
        items.push(row);
      } else {
        items.push({ item, key: item, label: f.title, help: f.note ?? '', kind: 'blocked', default: '', blocked: 'Mod settings are not in this client yet.' });
      }
    }
  }
}
const out = new URL('../src/settings_law.json', import.meta.url);
writeFileSync(out, JSON.stringify(items, null, 1) + '\n');
console.log(`wrote ${items.length} items to ${out.pathname}`);
