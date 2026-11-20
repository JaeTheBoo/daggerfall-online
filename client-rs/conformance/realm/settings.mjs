// The settings store (systems/settings/settings.js), a mod's switches (systems/modSettings.js) and the online lane
// (systems/online/onlineLane.js) as the JS answers them. The page's storage is a fake localStorage and its URL a fake
// location, so "stored text" and "online" are inputs both sides are handed.
const mem = new Map();
globalThis.localStorage = {
  get length() { return mem.size; },
  key: (i) => [...mem.keys()][i] ?? null,
  getItem: (k) => (mem.has(k) ? mem.get(k) : null),
  setItem: (k, v) => mem.set(k, String(v)),
  removeItem: (k) => mem.delete(k),
};
globalThis.location = { search: '' };
const setOnline = (on) => { globalThis.location = { search: on ? '?online' : '' }; };

const ST = await import('../../../src/systems/settings/settings.js');
const { SETTINGS_DEFAULTS } = await import('../../../src/systems/settings/settingsDefaults.js');
const MS = await import('../../../src/systems/modSettings.js');
const OL = await import('../../../src/systems/online/onlineLane.js');
import { rng } from './common.mjs';

const declStrip = () => {
  const r = {};
  for (const [v, d] of Object.entries(MS.MOD_SETTINGS)) {
    const keys = {};
    for (const [k, def] of Object.entries(d.keys)) {
      const e = {};
      for (const p of Object.getOwnPropertyNames(def)) if (p !== 'description') e[p] = Array.isArray(def[p]) ? Array.from(def[p]) : def[p];
      keys[k] = e;
    }
    r[v] = { title: d.title, author: d.author, keys };
  }
  return r;
};

export default async function (rec) {
  rec.note('SETTINGS_DEFAULTS', [], SETTINGS_DEFAULTS);
  rec.note('MOD_SETTINGS', [], declStrip());
  rec.note('tables', [], {
    ALL_KEYS: ST.ALL_KEYS, LIVE: Object.entries(ST.LIVE), UNAVAILABLE: Object.entries(ST.UNAVAILABLE), PORT_DEFAULTS: ST.PORT_DEFAULTS,
    SHELL_AT_LAUNCH: Object.entries(ST.SHELL_AT_LAUNCH), BOOT_DOOR_KEYS: OL.BOOT_DOOR_KEYS, ONLINE_REFUSED_FLAGS: OL.ONLINE_REFUSED_FLAGS,
    ONLINE_PLAYERS_OWN_PREFS: OL.ONLINE_PLAYERS_OWN_PREFS, ONLINE_FORCED_SETTINGS: OL.ONLINE_FORCED_SETTINGS, ONLINE_ROOM_MOD_KEYS: OL.ONLINE_ROOM_MOD_KEYS,
    ONLINE_PLAYERS_OWN_MODS: OL.ONLINE_PLAYERS_OWN_MODS, ONLINE_WHOLE_MODS: Object.entries(OL.ONLINE_WHOLE_MODS), ONLINE_LAND_TRAVEL_REFUSAL: OL.ONLINE_LAND_TRAVEL_REFUSAL,
    KEY_MIGRATIONS: MS.KEY_MIGRATIONS, SWITCH_RESETS: MS.SWITCH_RESETS, RETIRED_KEYS: MS.RETIRED_KEYS,
  });
  for (const k of [...ST.ALL_KEYS, 'Video/VSync', 'Nope/Key']) {
    rec.call('tierOf', ST.tierOf, k);
  }
  globalThis.daggerShell = {};
  rec.call('tierOfShell', ST.tierOf, 'Video/VSync');
  rec.call('tierOfShell', ST.tierOf, 'Video/FieldOfView');
  delete globalThis.daggerShell;
  // DFU settings: [stored text, online] then reads, writes and the merged view
  const reads = [['Video', 'FieldOfView'], ['Controls', 'WeaponSwingMode'], ['Controls', 'AllowMagicRepairs'], ['Enhancements', 'PlayerTorchFromItems'],
    ['GUI', 'Crosshair'], ['Controls', 'MouseLookSensitivity'], ['Nope', 'Key'], ['Video', 'ResolutionWidth'], ['Controls', 'SoundVolume'], ['X', 'Bool'], ['X', 'Int'], ['X', 'F'], ['X', 'Hex'], ['X', 'Num'], ['X', 'Neg']];
  const stores = [null, '', '{bad', '5', 'null', JSON.stringify({ Video: { FieldOfView: '90' }, Controls: { AllowMagicRepairs: 'False', MouseLookSensitivity: ' 2.5 ' },
    X: { Bool: ' TRUE ', Int: '+42', F: '1e2', Hex: '0x10', Num: 7, Neg: '-0' }, GUI: { Crosshair: 'yes' } })];
  for (const raw of stores) for (const online of [false, true]) {
    mem.clear();
    if (raw != null) mem.set('dagger.settings.v1', raw);
    setOnline(online);
    ST._resetForTests();
    const out = {};
    for (const [s, k] of reads) {
      out[`${s}/${k}`] = [ST.getBool(s, k), ST.getInt(s, k), ST.getInt(s, k, 10, 50), ST.getFloat(s, k), ST.getFloat(s, k, -1, 1.5), ST.getString(s, k)];
    }
    const events = [];
    const off = ST.onSettingChange((s, k, v) => events.push([s, k, v]));
    ST.setValue('Video', 'FieldOfView', 65); ST.setValue('GUI', 'Crosshair', true); ST.setValue('X', 'New', 2.5); ST.setValue('Controls', 'WeaponSwingMode', '0');
    ST.setValue('Controls', 'AllowMagicRepairs', true);
    const after = ST.effectiveSettings();
    ST.saveSettings();
    const saved = mem.get('dagger.settings.v1');
    ST.resetToDefaults();
    off();
    rec.note('settingsRun', [raw, online], { out, events, after, saved });
  }
  setOnline(false);
  // mods: every declared key read under each store, online and off, and inside a room's roll
  const storesM = [null, JSON.stringify({ gone: { a: 1 }, 'handheld-torches': { 'Handling.ToggleLightInput': 'F' }, 'roleplay-realism': { fightersTeachHandToHand: true, equipDamage: true },
    'diverse-weapons': { WeaponWidgetPreset: true, 'WeaponWidgetPreset@DISC20': true }, pcaao: { equipmentDamageEnhanced: true }, 'horse-cart-and-cargo': { 'Hotkeys.SummonTransport': 'F9' } })];
  const r = rng(5);
  const wild = () => {
    const pick = Math.floor(r() * 12);
    return [true, false, 0, 1, -3.7, 1e9, '12', 'abc', null, [1, 2], '#C08A3E', [2.33333, '7']][pick];
  };
  const filled = {};
  for (const [v, d] of Object.entries(MS.MOD_SETTINGS)) { filled[v] = {}; for (const k of Object.keys(d.keys)) filled[v][k] = wild(); }
  storesM.push(JSON.stringify(filled));
  for (const raw of storesM) {
    for (const mode of ['off', 'on', 'roll']) {
      mem.clear();
      if (raw != null) mem.set('dfjs-mod-settings', raw);
      MS._resetModSettings();
      if (raw != null) mem.set('dfjs-mod-settings', raw);
      setOnline(mode === 'on');
      const out = {};
      const readAll = () => { for (const [v, d] of Object.entries(MS.MOD_SETTINGS)) { out[v] = {}; for (const k of Object.keys(d.keys)) out[v][k] = MS.modSetting(v, k); } };
      if (mode === 'roll') OL.asTheRoom(readAll); else readAll();
      rec.note('modRun', [raw, mode], { out, stored: mem.get('dfjs-mod-settings') ?? null });
    }
  }
  setOnline(false);
  // the store's write path: set a value of each kind, read the stored text back
  mem.clear(); MS._resetModSettings();
  const writes = [['diverse-weapons', 'WeaponWidgetPreset', 1], ['dynamic-skies', 'densitySetting', '7.9'], ['dynamic-skies', 'densitySetting', 99], ['shield-widget', 'Shield.WhenSheathed', 7],
    ['come-sail-away', 'WindDirectionWidget.Position', ['0.12345', 2]], ['handheld-torches', 'Handling.ToggleLightInput', '  Q '], ['handheld-torches', 'Handling.ToggleLightInput', ''], ['nope', 'x', 1], ['dynamic-skies', 'toString', 1]];
  for (const [v, k, x] of writes) rec.call('setModSetting', MS.setModSetting, v, k, x);
  rec.note('storedAfterWrites', [], mem.get('dfjs-mod-settings') ?? null);
  for (const [v, k] of [['diverse-weapons', 'WeaponWidgetPreset'], ['dynamic-skies', 'Enabled'], ['nope', 'x']]) {
    rec.call('storedModSetting', MS.storedModSetting, v, k);
    rec.call('modSettingIfDeclared', MS.modSettingIfDeclared, v, k);
  }
  rec.call('modSettingsOf', MS.modSettingsOf, 'dynamic-skies');
  rec.call('modSettingsOf', MS.modSettingsOf, 'nope');
  rec.call('modSetting', MS.modSetting, 'nope', 'x');
  for (const c of ['#c08a3e', 'C08A3E', '#abc', 'abcd', 'D77727FF', ' #12345678 ', '#12', 'xyz', [1, 300, -5, 2.9], [1, 2, 3], 5, null, '#gggggg'])
    rec.call('colorKeyHex', MS.colorKeyHex, c);
  const twPreset = { Values: { General: { WaterDepth: '120', SpawnUnderwaterEnemies: 'False', Nope: '1' }, Bad: 3 } };
  rec.call('flattenModPreset', MS.flattenModPreset, 'iliac-puddle-no-more', twPreset.Values);
  rec.call('flattenModPreset', MS.flattenModPreset, 'shield-widget', { Shield: { WhenSheathed: ' 2 ', WhenAttacking: 'TRUE' } });
  rec.call('flattenModPreset', MS.flattenModPreset, 'nope', {});
  // the lane's own reads
  for (const on of [false, true]) {
    setOnline(on);
    // the page's side rides as the last argument
    const c = (name, f, ...a) => rec.call(name, (...x) => f(...x.slice(0, -1)), ...a, on);
    c('onlineForcedSetting', OL.onlineForcedSetting, 'Controls', 'AllowMagicRepairs');
    c('onlineForcedSetting', OL.onlineForcedSetting, 'Controls', 'Other');
    for (const [v, k] of [['roads-hazelnut', 'SmoothRoads'], ['roads-hazelnut', 'toString'], ['pcaao', 'Enabled'], ['pcaao', 'other'], ['roleplay-realism', 'variantNpcs'], ['roleplay-realism', 'x'], ['oblivion-remaster-leveling', 'Enabled'], ['nope', 'x']]) {
      c('onlineForcedModSetting', OL.onlineForcedModSetting, v, k);
      c('onlineWholeModKey', OL.onlineWholeModKey, v, k);
      c('onlineModSetting', MS.onlineModSetting, v, k);
    }
  }
  setOnline(false);
  rec.call('onlineWholeModKeyOffline', (v, k) => OL.onlineWholeModKey(v, k, '', { offline: true }), 'pcaao', 'x');
  for (const p of ['online=&load=3', 'world=', 'a=b', '', 'x=&y=']) rec.call('publishBootParams', (p) => OL.publishBootParams(new URLSearchParams(p), { history: null }), p);
  for (const p of ['online&shot=1&fly&x=2&editor', 'shot=1&fly', '']) rec.call('refuseOnlinePowerFlags', (p) => OL.refuseOnlinePowerFlags(new URLSearchParams(p)), p);
  OL.declareOnlinePrefs({ waterOn: true, aiOn: false, gentleActs: true, hudLocked: 'player', newDial: 'player', weird: 3 });
  OL.declareOnlinePrefs({ waterOn: 'player' });
  rec.note('declaredPrefs', [], { forced: Object.entries(OL.ONLINE_FORCED_PREFS), own: OL.ONLINE_PLAYERS_OWN_PREFS });
}
