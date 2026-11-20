// Vanilla Enhanced (src/systems/vanillaEnhanced/): which mods are its family, whether it or Classic is worn, what the
// wears switch, the shipped packs and their URLs. The door's state is set through its own seams (the shipped mods'
// switches, Replace Game Artwork, a loose pack's names, the kept add-ons pref) and each case carries it as arguments.
// crates/dfo-realm/tests/vanilla.rs replays every case.
import { rng } from './common.mjs';
import * as VE from '../../../src/systems/vanillaEnhanced/vanillaEnhanced.js';
import * as P from '../../../src/systems/vanillaEnhanced/vanillaEnhancedPack.js';
import { isIilMod } from '../../../src/systems/improvedInteriorLighting.js';
import { attachedDfmods, setDfmodEnabled, _resetDfmodForTests } from '../../../src/systems/dfmodTextures.js';
import { setTextureReplacements, clearTextureReplacements, textureReplacementEnabled, textureReplacementCount } from '../../../src/systems/textureReplacement.js';
import { setValue, _resetForTests as resetSettings } from '../../../src/systems/settings/settings.js';
import { getPref, setPref, _resetForTests as resetPrefs } from '../../../src/systems/uiPrefs.js';
import { optionPath } from '../../../src/ui/settings/settingsMap.js';
import { APP_ROOT } from '../../../src/systems/appRoot.js';

const pick = (r, list) => list[Math.floor(r() * list.length)];
const mods = () => attachedDfmods().map((m) => ({ key: m.key, fileName: m.fileName, title: m.title, guid: m.guid, deps: m.deps, enabled: m.enabled }));

export default async (rec) => {
  const r = rng(5);
  // ---- the family, on any mod's fields
  const names = [VE.VE_BASE, 'vanilla enhanced - masked roads', 'other', '', 'Vanilla Enhanced - Base'];
  const guids = [null, VE.VE_BASE_GUID, '55d7c31a-c571-45ea-bb72-fb5aa359e106', 'x'];
  const titles = ['Improved Interior Lighting', '  improved interior lighting ', 'Improved Interior Lightings', 'Snowfall', ''];
  for (let i = 0; i < 200; i++) {
    const m = { key: `dfmod/${i}.dfmod`, fileName: pick(r, names), title: pick(r, titles), guid: pick(r, guids), deps: [VE.VE_BASE, 'a', 'b'].filter(() => r() < 0.4), enabled: r() < 0.5 };
    rec.call('family', (x) => [VE.isVeBase(x), VE.isVeFamily(x), isIilMod(x)], m);
  }

  // ---- the shipped packs
  _resetDfmodForTests();
  resetPrefs();
  P.installVanillaEnhancedPack();
  // the door orders them by its load order; the list is compared by key
  rec.note('shipped', [], attachedDfmods().map((m) => [m.key, m.enabled]).sort((x, y) => (x[0] < y[0] ? -1 : 1)));
  rec.note('packTables', [], { source: P.VE_PACK_SOURCE, mods: P.VE_PACK_MODS.map((m) => [m.key, m.dir]), env: P.ENVIRONMENT_PACK_MODS.map((m) => [m.key, m.dir, m.root]), on: [...P.ON_BY_DEFAULT] });
  const roots = ['http://localhost/', 'https://dfo.example/game/index.html?x=1#y', 'https://dfo.example/game/', 'file:///a/b/c'];
  for (const path of ['base/302_0-0.png', 'a b/c#d?.png', 'snowless-swamps-and-jungles/TEXTURE.302 [Index=0].png', 'é/ü.png', "x/(1)!*'~.png"])
    for (const root of roots) for (const pr of ['art/vanilla-enhanced', 'art/snowfall']) rec.call('packUrl', P.vePackUrl, path, root, pr);
  const asked = [];
  P._setVePackIoForTests({ fetch: async (url) => { asked.push(url); throw new Error('no fetch'); } });
  for (const m of [...P.VE_PACK_MODS, ...P.ENVIRONMENT_PACK_MODS]) {
    for (const [name] of m.index.textures.slice(0, 3)) {
      asked.length = 0;
      await P.vePackClient(m).rgba(name).catch(() => null);
      rec.note('packFile', [m.dir, name, m.root ?? 'art/vanilla-enhanced', APP_ROOT ?? 'http://localhost/'], asked[0]);
    }
  }
  P._setVePackIoForTests();

  // ---- the door's state: worn, classic, the notes; then each wear
  const keys = attachedDfmods().map((m) => m.key);
  const packs = optionPath('card:packs');
  const state = () => {
    _resetDfmodForTests();
    resetPrefs();
    resetSettings();
    clearTextureReplacements();
    P.installVanillaEnhancedPack();
    for (const k of keys) setDfmodEnabled(k, r() < 0.5);
    setValue('Enhancements', 'AssetInjection', r() < 0.7 ? 'True' : 'False');
    if (r() < 0.3) setTextureReplacements(['302_0-0.png', '303_1-0.png'].slice(0, 1 + Math.floor(r() * 2)), async () => null);
    const pref = pick(r, [undefined, [], keys.slice(1, 2), keys.slice(1, 3), ['nope', 7], 'x']);
    if (pref !== undefined) setPref(VE.VE_ADDONS_PREF, pref);
    return [mods(), textureReplacementEnabled(), textureReplacementCount(), getPref(VE.VE_ADDONS_PREF) ?? null, packs];
  };
  const after = () => ({ replacement: textureReplacementEnabled(), enabled: attachedDfmods().map((m) => m.enabled), pref: getPref(VE.VE_ADDONS_PREF) ?? null });
  for (let i = 0; i < 80; i++) {
    const s = state();
    rec.note('door', s, {
      worn: VE.veWorn(),
      classic: VE.classicTexturesWorn(),
      loose: VE.looseTexturesWorn(),
      blocked: VE.classicBlocked(),
      note: VE.customTextureNote(),
      base: VE.veBase()?.key ?? null,
      addons: VE.veAddons().map((m) => m.key),
      textureMods: VE.textureMods().map((m) => m.key),
    });
    VE.wearVanillaEnhanced();
    rec.note('wearVe', s, after());
    const s2 = state();
    VE.wearClassicTextures();
    rec.note('wearClassic', s2, after());
    const s3 = state();
    const key = pick(r, keys);
    const on = r() < 0.5;
    VE.setVeAddon(key, on);
    rec.note('setAddon', [...s3, key, on], after());
  }
  _resetDfmodForTests();
  resetPrefs();
  resetSettings();
  clearTextureReplacements();
};
