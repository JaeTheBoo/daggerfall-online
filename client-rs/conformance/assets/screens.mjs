// The classic screens' layout, run through the JS that draws them: src/ui/startWindow.js and src/ui/titleScreen.js
// (the main menu), src/ui/pauseWindow.js (the pause/options panel, drawn whole and with its quit box),
// src/ui/messageBox.js (layoutMessageBox, fitBoxRows, drawMessageBox), src/ui/talkWindow.js (TalkWindow and
// ChoiceWindow), src/ui/charsheet.js (the sheet's rects), src/ui/native/nativeInventory.js and src/ui/item/itemScroller.js
// (the inventory's rects, the list scroller's hit and scroll rules, the stack label, the thumb) and
// src/ui/targetIconPanel.js. A stub renderer records every quad; textures are named by the art they stand for. Only
// names and geometry are kept, never the game's pixels. The crate dfo-ui's tests/screens.rs matches it.
import { register } from 'node:module';
import { existsSync } from 'node:fs';
import { FntFile } from '../../../src/formats/fntFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { nativeMetrics } from '../../../src/ui/native/nativePanel.js';
import { readArena2 } from './_util.mjs';

// charsheet.js reaches src/firstVisitPins.js, which `npm install` generates; a worktree without node_modules has none.
// Stand an empty one in for that import alone (src/ is never written).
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

export const CANVASES = [[960, 600], [1000, 640], [640, 400]];

/** A renderer that records each quad: [tex, x, y, w, h, u0, v0, u1, v1, r, g, b, a]; uploads answer their name. */
function recorder() {
  const quads = [];
  return {
    quads,
    screenOffset: [0, 0],
    uploadTexture: (_kind, name) => name,
    drawScreenQuad(tex, d, s, c) {
      quads.push([tex, d.x, d.y, d.w, d.h, s?.u0 ?? 0, s?.v0 ?? 0, s?.u1 ?? 1, s?.v1 ?? 1, ...(c ?? [1, 1, 1, 1])]);
    },
    setScreenScissor() {},
    clearScreenScissor() {},
  };
}

const BOX_CASES = [
  { rows: ['Are you sure you want to quit?'], buttons: [3, 4] },
  { rows: ['You cannot save now.'], buttons: [] },
  { rows: ['One button'], buttons: [5] },
  { rows: ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'], buttons: [0, 1, 2] },
  { rows: [{ text: 'Left row', center: false }, { text: 'Highlighted', highlight: true }, ''], buttons: [3, 4] },
  { rows: [], buttons: [] },
];
const FIT_ROWS = [
  'short',
  'This is a much longer row of text that runs well past the width a message box allows for one line of it',
];

export default async function (arena2) {
  const start = await import('../../../src/ui/startWindow.js');
  const title = await import('../../../src/ui/titleScreen.js');
  const pause = await import('../../../src/ui/pauseWindow.js');
  const mb = await import('../../../src/ui/messageBox.js');
  const talk = await import('../../../src/ui/talkWindow.js');
  const sheet = await import('../../../src/ui/charsheet.js');
  const inv = await import('../../../src/ui/native/nativeInventory.js');
  const scr = await import('../../../src/ui/item/itemScroller.js');
  const vsb = await import('../../../src/ui/verticalScrollBar.js');
  const doll = await import('../../../src/ui/paperDoll.js');
  const tip = await import('../../../src/ui/targetIconPanel.js');

  const fonts = {};
  for (const n of [0, 1, 2, 3, 4]) {
    const name = `FONT000${n}.FNT`;
    fonts[name] = { fnt: new FntFile().load(readArena2(arena2, name)), tex: 'atlas' };
  }
  const font = fonts['FONT0003.FNT'];
  const font4 = { fnt: fonts['FONT0004.FNT'].fnt, tex: 'atlas4' };

  // the message box's art: SPOP slices and BUTTONS records by name
  const art = recorder();
  mb._setMessageBoxArtForTests({
    slices: [...Array(9).keys()].map((i) => `spop:${i}`),
    btnCif: { getDFBitmap: () => ({ width: 32, height: 16, data: new Uint8Array(32 * 16) }) },
    palette: new DFPalette(),
    renderer: art,
    buttons: new Map(),
  });

  const boxes = Object.fromEntries(
    Object.entries(fonts).map(([name, f]) => [
      name,
      {
        layouts: BOX_CASES.map((c) => {
          const b = mb.layoutMessageBox(f, c.rows, c.buttons);
          return { x: b.x, y: b.y, w: b.w, h: b.h, textY: b.textY, textW: b.textW, buttons: b.buttons.map((x) => [x.button, ...x.rect]) };
        }),
        fit: mb.fitBoxRows(f, FIT_ROWS),
      },
    ]),
  );
  const boxDraws = CANVASES.map(([width, height]) =>
    BOX_CASES.map((c) => {
      const r = recorder();
      mb.drawMessageBox(r, nativeMetrics({ width, height }), font, mb.layoutMessageBox(font, c.rows, c.buttons));
      return r.quads;
    }),
  );

  // the talk windows, flat panel, at host text scale 3 and 2
  const TALK = 'Greetings, traveller. The roads past Daggerfall are dangerous at night, and the guards say a band of brigands waits by the old bridge.';
  const talkDraws = [];
  for (const [width, height] of CANVASES) {
    for (const s of [2, 3]) {
      const t = recorder();
      new talk.TalkWindow({ text: TALK }).draw(t, { width, height }, font, s);
      const c = recorder();
      const win = new talk.ChoiceWindow({ lines: [TALK, '', 'Will you help?'], options: [{ code: 'KeyY', label: 'Y - yes' }, { code: 'KeyN', label: 'N - no' }, { code: 'Escape' }] });
      win.draw(c, { width, height }, font, s);
      const m = nativeMetrics({ width, height });
      const clicks = [];
      for (let vy = 0; vy < 200; vy += 3) clicks.push([160, vy, win._hitRows.find((row) => { const py = vy * m.s + m.oy; return py >= row.y0 && py < row.y1; })?.code ?? null]);
      const n = recorder();
      new talk.ChoiceWindow({ lines: ['The shop is closed.', 'Come back in the morning.'] }).draw(n, { width, height }, font, s);
      talkDraws.push({ width, height, s, talk: t.quads, choice: c.quads, clicks, notice: n.quads });
    }
  }

  // the main menu and the title
  const startHits = [];
  for (let vx = 60; vx < 240; vx += 7) for (let vy = 30; vy < 170; vy += 5) startHits.push([vx, vy, new start.StartWindow().hitNative(vx, vy)]);
  const menuDraws = CANVASES.map(([width, height]) => {
    const a = recorder();
    new start.StartWindow({ tex: start.START_IMG, w: 320, h: 200 }).draw(a, { width, height });
    const b = recorder();
    new title.TitleScreen({ kind: 'native', art: { tex: title.TITLE_IMG, w: 320, h: 200 } }).draw(b, { width, height });
    return { start: a.quads, title: b.quads };
  });

  // the pause window, drawn whole: its art loaded through the stub, the settings as the defaults read
  const panel = await pause.preloadPauseArt({ renderer: recorder(), fetchBytes: async (n) => readArena2(arena2, n), palette: new DFPalette() });
  const { getFloat, effectiveSettings } = await import('../../../src/systems/settings/settings.js');
  const eff = effectiveSettings();
  const state = {
    sound: getFloat('Controls', 'SoundVolume', 0, 1),
    music: getFloat('Controls', 'MusicVolume', 0, 1),
    quality: Number(eff.Video?.QualityLevel ?? 0),
    largeHud: eff.GUI?.LargeHUD === 'True',
    headBobbing: eff.Controls?.HeadBobbing === 'True',
  };
  const pauseDraws = CANVASES.map(([width, height]) => {
    const w = new pause.PauseOptionsWindow({});
    const plain = recorder();
    w.draw(plain, { width, height }, font);
    const panelX = Math.round((320 - panel.w) / 2);
    w.click(panelX + pause.PAUSE_RECTS.exit[0] + 2, pause.PAUSE_PANEL_Y + pause.PAUSE_RECTS.exit[1] + 2);
    const asked = recorder();
    w.draw(asked, { width, height }, font);
    return { width, height, plain: plain.quads, asked: asked.quads, top: w.top };
  });
  // the version label is the build's; the Rust test draws the same string
  const { BUILD_TAG, UPDATE } = await import('../../../src/buildTag.js');
  const version = UPDATE ? `DFO Online ${UPDATE} (${BUILD_TAG})` : `DFO Online ${BUILD_TAG}`;

  // the inventory's scroller and labels
  const lens = [0, 3, 4, 5, 9, 40];
  const rail = [];
  for (const len of lens) {
    for (const scroll of [0, 1, Math.max(0, len - 4)]) {
      const hits = [];
      for (let vy = 40; vy < 205; vy += 4) for (const vx of [160, 165, 171, 180]) hits.push([vx, vy, scr.scrollerHit(inv.INV_RECTS.localList, vx, vy, scroll, len)]);
      rail.push({ len, scroll, span: scr.scrollThumbSpan(scroll, len), arrows: scr.arrowStates(scroll, len), hits, applied: ['up', 'down', 'page-up', 'page-down', 'thumb'].map((k) => scr.applyScroll(scroll, k, len)) });
    }
  }
  const invDraws = CANVASES.map(([width, height]) => {
    const m = nativeMetrics({ width, height });
    const r = recorder();
    for (const [slot, n] of [[0, 1], [1, 2], [2, 37], [3, 1234]]) scr.drawStackLabel(r, font4, m, { stackCount: n }, inv.INV_RECTS.remoteList, slot);
    for (const [scroll, len] of [[0, 9], [5, 9], [0, 40], [36, 40], [3, 3]]) vsb.drawScrollThumb(r, m, [inv.INV_RECTS.localList[0] + 1, inv.INV_RECTS.localList[1] + scr.SCROLLBAR_Y, scr.SCROLLBAR_W, scr.SCROLLBAR_H], scr.scrollThumbSpan(scroll, len));
    tip.drawTargetIconPanel(r, m, font, inv.INV_RECTS.localTargetIcon, null, '12/158', { tex: 'INVE16I0.CIF:9', w: 37, h: 24 });
    tip.drawTargetIconPanel(r, m, font, inv.INV_RECTS.remoteTargetIcon, null, '', { tex: 'INVE16I0.CIF:2', w: 70, h: 20 });
    return r.quads;
  });

  return {
    rects: {
      start: start.START_BUTTONS,
      pause: { ...pause.PAUSE_RECTS, tick: pause.TICK_RECT, barMax: pause.BAR_MAX, panelY: pause.PAUSE_PANEL_Y, qualityCount: pause.QUALITY_COUNT, panelW: panel.w, panelH: panel.h },
      sheet: { ...sheet.CHARSHEET_RECTS, select: sheet.STATS_ROLLOUT_SELECT, spinner: sheet.STATS_ROLLOUT_SPINNER, doll: doll.PAPERDOLL_ORIGIN },
      inventory: { ...inv.INV_RECTS, accessories: inv.ACCESSORY_RECTS, armorLabels: doll.ARMOR_LABEL_POS, infoLabel: inv.INFO_LABEL },
      scroller: { slots: scr.LIST_SLOTS, cellX: scr.CELL_X, cellW: scr.CELL_W, slotH: scr.SLOT_H, arrowH: scr.ARROW_H, downArrowY: scr.DOWN_ARROW_Y, barY: scr.SCROLLBAR_Y, barW: scr.SCROLLBAR_W, barH: scr.SCROLLBAR_H },
    },
    bars: [-3, 0, 0.5, 1, 1.2, 30, 54.55, 60, 108, 108.1, 109.1, 120].map((x) => [x, pause.barClickValue(x), pause.detailClickValue(x, pause.BAR_MAX)]),
    detailWidths: [0, 1, 2, 3, 4, 5].map((v) => pause.detailBarWidth(v)),
    boxCases: BOX_CASES,
    fitRows: FIT_ROWS,
    boxes,
    boxDraws,
    talkText: TALK,
    talkDraws,
    startHits,
    menuDraws,
    pauseState: state,
    pauseVersion: version,
    pauseDraws,
    rail,
    invDraws,
  };
}
