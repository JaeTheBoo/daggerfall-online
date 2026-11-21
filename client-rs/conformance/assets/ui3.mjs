// UI round 3, run through the JS that owns each rule: src/ui/paperDoll.js's paperdollItemImage over every wearable
// template, material, variant and slot, and the rects and laws of the screens the crate dfo-ui's tests/ui3.rs
// matches. Numbers and geometry only; game text is never recorded.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

// paperDoll.js reaches src/firstVisitPins.js, which `npm install` generates (the screens part's hook).
if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const GROUPS = ['MensClothing', 'WomensClothing', 'Armor', 'Weapons', 'Jewellery'];
const ARMOR_MATERIALS = [0, 0x100, 0x103, 0x200, 0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207, 0x208, 0x209];

async function dollCases() {
  const doll = await import('../../../src/ui/paperDoll.js');
  const tpl = await import('../../../src/systems/item/itemTemplates.js');
  const equip = await import('../../../src/systems/equip.js');
  const cases = [];
  for (const group of GROUPS) {
    for (const templateIndex of tpl.GROUP_TEMPLATE_INDICES[group]) {
      const t = tpl.templateByIndex(templateIndex);
      const materials = group === 'Armor' ? ARMOR_MATERIALS : group === 'Weapons' ? [0, 3, 9] : [0];
      const slots = group === 'Weapons' ? [19, 21] : group === 'Jewellery' ? [5, 12] : [17];
      for (const material of materials) {
        for (const variant of [0, 1, 2, 4, 7]) {
          for (const equipSlot of slots) {
            for (const artifact of group === 'Armor' || group === 'Weapons' ? [false, true] : [false]) {
              for (const dye of group.endsWith('Clothing') ? [undefined, 2] : [undefined]) {
                for (const female of [false, true]) {
                  const item = { group, templateIndex, material, variant, equipSlot, dye };
                  if (artifact) Object.assign(item, { artifact: true, playerTextureRecord: 3 });
                  const race = female ? 'Khajiit' : 'Breton';
                  const res = doll.paperdollItemImage(item, { gender: female ? 'female' : 'male', race });
                  cases.push({
                    group,
                    templateIndex,
                    archive: t.playerTextureArchive,
                    record: t.playerTextureRecord,
                    variants: t.variants ?? 0,
                    drawOrder: t.drawOrderOrEffect,
                    material,
                    variant,
                    dye: dye ?? null,
                    equipSlot,
                    either: group === 'Weapons' && equip.getItemHands(item) === equip.ITEM_HANDS.Either,
                    artifact,
                    female,
                    morphology: female ? 3 : 2,
                    res: res ? [res.archive, res.record, res.dye, res.target] : null,
                  });
                }
              }
            }
          }
        }
      }
    }
  }
  return cases;
}

async function spellIcons() {
  const si = await import('../../../src/ui/spell/spellIcons.js');
  si._setSpellIconsForTests({ icons: { w: 320, h: 64 }, mask: { w: 40, h: 80 } });
  const idx = [-1, 0, 1, 19, 20, 45, 68, 69, 70];
  const tt = [-1, 0, 2, 4, 5, 9];
  return {
    spell: idx.map((i) => [i, si.spellIconRect(i)]),
    target: tt.map((i) => [i, si.targetIconRect(i)]),
    element: tt.map((i) => [i, si.elementIconRect(i)]),
  };
}

async function exteriorCam() {
  const cam = await import('../../../src/ui/automap/automapCamera.js');
  const ext = await import('../../../src/ui/exteriorAutomapWindow.js');
  const zooms = [0, 1, 4, 8, 31, 40].map((z) => [z, cam.computeExteriorZoom(z)]);
  let c = cam.createExteriorCamera(4, [10, 0, -6]);
  const steps = [];
  for (const [verb, a, b] of [
    ['zoom', -7, 0], ['zoom', 900, 0], ['zoom', -900, 0], ['zoom', 13, 0],
    ['turn', 150, 0.1], ['around', 150, 0.2], ['drag', 12, -5], ['around', -150, 0.05], ['drag', -3, 40],
  ]) {
    if (verb === 'zoom') c = cam.exteriorZoom(c, a);
    if (verb === 'turn') c = cam.exteriorRotate(c, a, b);
    if (verb === 'around') c = cam.exteriorRotateAroundPlayerPos(c, a, b, [30, 0, -12]);
    if (verb === 'drag') c = cam.exteriorDragPan(c, a, b);
    steps.push([verb, a, b, c.center[0], c.center[2], c.yawDeg, c.orthoSize]);
  }
  const marker = [[409.6, 0], [-409.6, 100], [1000, -2000], [0, 819.2]].map(([x, z]) => [
    x, z, ...ext.playerMarkerLayoutPos([x, 0, z], false),
  ]);
  const screen = [[0, 0], [30, -12], [-100, 55]].map(([x, z]) => [
    x, z, ...ext.toPanelScreen({ center: [5, 0, -3], yawDeg: 33, orthoSize: 40 }, { x: 10, y: 20, w: 300, h: 200 }, x, z),
  ]);
  return { zooms, steps, marker, screen };
}

async function controls() {
  const cw = await import('../../../src/ui/controlsWindow.js');
  const { HIDDEN_ACTIONS } = await import('../../../src/systems/inputActions.js');
  return {
    buttons: cw.gridButtons().filter((b) => !HIDDEN_ACTIONS.includes(b.action)).map((b) => [b.action, b.x, b.y]),
    btn: cw.KEY_BTN,
    tabs: cw.TAB_RECTS,
    mlook: cw.MLOOK_ALT_RECT,
  };
}

async function shops() {
  const ms = await import('../../../src/ui/merchant/merchantServiceWindow.js');
  const mr = await import('../../../src/ui/merchant/merchantRepairWindow.js');
  const gs = await import('../../../src/ui/guildServiceWindow.js');
  const tr = await import('../../../src/ui/native/nativeTrade.js');
  const modes = await import('../../../src/systems/tradeModes.js');
  return {
    merchant: { x: ms.MERCHANT_PANEL_X, y: ms.MERCHANT_PANEL_Y, w: ms.MERCHANT_PANEL_W, h: ms.MERCHANT_PANEL_H, rects: ms.MERCHANT_RECTS },
    repair: { x: mr.REPAIR_PANEL_X, y: mr.REPAIR_PANEL_Y, w: mr.REPAIR_PANEL_W, h: mr.REPAIR_PANEL_H, rects: mr.REPAIR_RECTS },
    guild: { x: gs.PANEL_X, y: gs.PANEL_Y, w: gs.PANEL_W, h: gs.PANEL_H, rects: gs.GUILD_RECTS, reforge: gs.REFORGE_RECT, rowBg: gs.REFORGE_ROW_BG },
    shopRows: [42, 51].flatMap((h) => [0, 1, 2].map((i) => [h, i, ms.shopRowRect(h, i)])),
    trade: { rects: tr.TRADE_RECTS, art: modes.MODE_ACTION_ART, tabs: ['Buy', 'Sell', 'Repair', 'Identify'].map(tr.initialTradeTab) },
  };
}

async function settingsMap() {
  const sm = await import('../../../src/ui/settings/settingsMap.js');
  return sm.CATEGORIES.map((t) => [t.id, t.title, t.sections.map((s) => [s.id, s.title, s.items])]);
}

async function questWords() {
  const rail = await import('../../../src/ui/quest/questRail.js');
  const secs = [0, 30, 59, 60, 61, 3599, 3600, 3660, 7200, 7320, 86399, 86400, 90000, 172800, 176400, 1e6];
  return secs.map((s) => [s, rail.remainWords(s), rail.timeLeftWords(s)]);
}

export default async function () {
  return {
    doll: await dollCases(),
    spellIcons: await spellIcons(),
    exteriorCam: await exteriorCam(),
    controls: await controls(),
    shops: await shops(),
    settingsMap: await settingsMap(),
    questWords: await questWords(),
  };
}
