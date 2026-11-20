// The client's item boot, once per process (scenes/shared.js): every template home, the four the law reads from leaves
// too, and Roleplay & Realism: Items installed with its switches on (the client's default). The item fixtures share it,
// and each puts the mod back on (rriOn) after a run with it off.
const src = '../../../src/';
const tt = await import(`${src}systems/item/itemTemplates.js`);
const rri = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { installRoleplayRealismItems } = await import(`${src}systems/roleplayRealismItems/rriInstall.js`);
const { setModSetting, modSetting } = await import(`${src}systems/modSettings.js`);
await import(`${src}systems/item/itemLaw.js`);
for (const m of ['rest/restItems.js', 'deepWater/deepWatersFishItems.js', 'eliteGates/weirKey.js', 'festival/soulCake.js', 'starfall/starglass.js', 'lockpick/lockpickItem.js', 'foraging/foragingInstall.js']) await import(`${src}systems/${m}`);
installRoleplayRealismItems({ fetchBytes: async () => new Uint8Array() });

export const RRI_KEYS = ['Enabled', 'bandaging', 'weaponBalance', 'newWeapons', 'newArmor'];
export const switches = () => Object.fromEntries(RRI_KEYS.map((k) => [k, modSetting(rri.RRI_VENDOR, k) === true]));
/** The mod off: every switch, and its patches to the classic rows. */
export function rriOff() {
  for (const k of RRI_KEYS) setModSetting(rri.RRI_VENDOR, k, false);
  tt.registerTemplateOverrides([]);
}
/** The mod back on, as the client boots it. */
export function rriOn() {
  for (const k of RRI_KEYS) setModSetting(rri.RRI_VENDOR, k, true);
  tt.registerTemplateOverrides(rri.RRI_TEMPLATE_PATCHES);
}
