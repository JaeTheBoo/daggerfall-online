// UI3 (2026-09-27, the Plus UI pass - bible/10-UI/Slots-Hotbar-Status.md; Mac: "move buffs/debuffs/etc to their own
// widget space somewhere on the side of the screen, where it doesn't interact with other UI elements, and use square
// icons with glyphs for each effect (climates and calories included)") - THE STATUS WIDGET, DRAWN WITH THE REAL
// ARENA2 AND MEASURED.
//
// The REAL HUD (ui/enhanced/enhancedHud.js over the real sheets, the enhanced skin) under a character carrying everything the
// widget can show at once - ten buffs (spells of mine, one an item's, two about to end, a set power), and ten debuffs (a
// spell of another's and ending, a poison, a disease, and every need Climates & Calories raises: hungry, parched, drowsy,
// soaked, freezing, stiff, drunk) - with the chat's own sheet and five peek lines at its corner, at a desktop, two laptops, a phone both ways up and a desktop
// at HUD scale 1.5; then the chat opened, and an escort's face at the corner. For each it reads:
//   - SQUARE TILES: every tile the sheet's 36px at the HUD's scale, its picture drawn - a spell's from ICON00I0, fitted
//     and never resampled (UI1's law), a glyph's and a rune's loaded;
//   - NOTHING MET: the widget meets none of the caption it stands on, the diamond, the chat's box, the escort face's
//     band, the vitals, the Renown row - and stays on the screen;
//   - TWO LISTS: every buff counted in the Buffs box, only those about to end beside it, soonest first, and the debuffs
//     in a list of their own to its right;
//   - THE BOX OPENS under the freed mouse with every buff named, on the screen, and a right-click there ends one; a
//     finger opens and shuts it with a tap;
//   - A LONG LIST WRAPS into a next column rather than running up into the chat;
//   - the names beside the tiles on a desktop, none on a phone or in a tight band; the ending spell blinking;
//   - the Renown bar's XP inside it; a phone's vitals their numbers alone, centred.
// Each view is photographed (the widget close up, and the whole screen).
//
// IT RUNS ON VITE'S OWN DEV SERVER, whose /arena2/ mount serves the local game data (never the repo's).
//
//     node tools/uiStatusProbe.mjs                    -> shots (tools/shots/, or SHOT_DIR) and a report
//     PROBE_PORT=<n> node tools/uiStatusProbe.mjs     -> reuse a dev server already listening there
//     PROBE_VIEWS=desktop,phone node tools/uiStatusProbe.mjs   -> those screens alone
import { mkdirSync } from 'node:fs';
import { writeFile, unlink } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { dirname, join, normalize } from 'node:path';
import { chromium } from 'playwright';
import { createServer } from 'vite';
// read here, not on the page: the chat's module brings most of the game with it
import { CHAT_CSS } from '../src/ui/chatPanel.js';

const ROOT = normalize(join(dirname(fileURLToPath(import.meta.url)), '..'));
const PAGE_NAME = 'uistatus.tmp.html';
const OUT = process.env.SHOT_DIR ?? join(ROOT, 'tools/shots');

const PAGE = `<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>UI3 probe</title>
<style>html,body{margin:0;height:100%;overflow:hidden;background:repeating-linear-gradient(45deg,#3b4a3a 0 14px,#324031 14px 28px)}</style></head><body>
<script type="module">
import { setPref } from '/src/systems/uiPrefs.js';
import { drawEnhancedHud, setHudSetChips } from '/src/ui/enhanced/enhancedHud.js';
import { setHudRenown } from '/src/ui/hud/hudRenown.js';
import { renownXpFor } from '/src/net/renown.js';
import { POISONS } from '/src/systems/poisons.js';
import { DISEASES } from '/src/systems/diseases.js';
import { survivalOf } from '/src/systems/survival/needs.js';
import { worldMinutes } from '/src/systems/worldTick.js';

setPref('survival', 'casual');
const spell = (id, name, icon, self, rounds, type = 'Spell') => ({ kind: 'shield', bundleId: id, bundleName: name, bundleIcon: icon, bundleSelfCast: self, bundleType: type, roundsRemaining: rounds });
const e = { isPlayer: true, name: 'Aelwyn', career: { name: 'Spellsword' }, level: 12,
  stats: { strength: 50, endurance: 48, willpower: 50, intelligence: 50, agility: 50, speed: 50, personality: 50, luck: 50 },
  health: 70, maxHealth: 100, fatigue: 150, maxFatigue: 200, magicka: 14, maxMagicka: 20, items: [], spells: [],
  activeEffects: [
    spell(1, 'Shield', 5, true, 24), spell(2, 'Paralysis', 20, false, 1), spell(3, 'Ring of Warmth', 12, true, 1, 'HeldMagicItem'),
    spell(4, 'Levitate', 8, true, 8), spell(5, 'Fortify Strength', 14, true, 90), spell(6, 'Regenerate', 22, true, 200), spell(7, 'Light', 30, true, 410),
    spell(8, 'Water Walking', 33, true, 55), spell(9, 'Free Action', 41, true, 75), spell(10, 'Resist Fire', 47, true, 2),
    { kind: 'poison', poison: POISONS.Arsenic, state: 'active', statMods: {} },
    { kind: 'disease', disease: DISEASES.WitchesPox, incubationOver: true, statMods: {} },
  ] };
const now = Math.floor(worldMinutes());
const s = survivalOf(e, now);
Object.assign(s, { lastAte: now - 800, thirst: 85, sleepDebt: 9, wet: 120, felt: -40, stiffUntil: now + 600, drunk: 30 });
setHudSetChips(() => [{ key: 'wrath', set: 'ruhn', name: 'Wrath', text: '45s', state: 'active' }]);
setHudRenown(() => ({ level: 20, xp: renownXpFor(20) + 5420, pending: 800 }));

// the chat's own sheet and its corner: five peek lines and the hint, as a closed chat stands over the world
const css = document.createElement('style'); css.textContent = ${JSON.stringify(CHAT_CSS)}; document.head.append(css);
const chat = document.createElement('div');
chat.className = 'dfchat' + (matchMedia('(pointer: coarse) and (hover: none)').matches ? ' touch' : '');
const peek = document.createElement('div'); peek.className = 'dfchat-peek';
for (const [n, t] of [['Bran', 'anyone up for the Daggerfall dungeons?'], ['Ann', 'sure, after I sell this loot'], ['Mara', 'the gate is open near Wayrest again'],
  ['Bran', 'bring cure disease potions'], ['Ann', 'on my way']]) {
  const l = document.createElement('div'); l.className = 'dfchat-line';
  l.innerHTML = '<span class="dfchat-name">' + n + '</span>: <span class="dfchat-text">' + t + '</span>';
  peek.append(l);
}
const hint = document.createElement('div'); hint.className = 'dfchat-hint'; hint.textContent = 'Enter to chat';
const box = document.createElement('div'); box.className = 'dfchat-box'; box.style.height = '340px';
chat.append(peek, hint, box);
// AUDIT UI C1: an OFFLINE view has no chat at all - the compass and a foe's bar are what stand above the widget there
if (!new URLSearchParams(location.search).has('offline')) document.body.append(chat);
import { setCursorActive } from '/src/player/pointerLock.js';
globalThis.__freeMouse = (on) => setCursorActive(on);
let held = null;
globalThis.__holdEffects = () => { held = [...e.activeEffects]; };
globalThis.__restoreEffects = () => { e.activeEffects = held; };
globalThis.__chatOpen = (on) => { chat.dataset.state = on ? 'open' : ''; };
// a touch screen's top-left presses (ui/touch/touch.js: the dial and the menu, 48 square at 16 and 72 down 16) - stand-ins
if (matchMedia('(pointer: coarse) and (hover: none)').matches) for (const x of [16, 72]) {
  const b = document.createElement('div'); b.className = 'probe-touchbtn';
  b.style.cssText = 'position:fixed;left:' + x + 'px;top:16px;width:48px;height:48px;z-index:5;background:rgba(40,40,40,.6);border:1px solid rgba(255,255,255,.22);border-radius:14px';
  document.body.append(b);
}

let escortBottom = 0;
globalThis.__escort = (px) => { escortBottom = px; };
function frame() { drawEnhancedHud(e, 0.25, 1 / 60, { escortBottom }); requestAnimationFrame(frame); }
frame();
const rect = (n) => { if (!n || !n.getClientRects().length || getComputedStyle(n).display === 'none') return null; const r = n.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height, r: r.right, b: r.bottom }; };
globalThis.__measure = () => {
  const stat = document.querySelector('.hud-stat');
  const cells = [...(stat?.querySelectorAll('.hst-cell:not(.hst-box)') ?? [])].filter((c) => !c.closest('.hst-panel'));
  const lists = [...(stat?.querySelectorAll('.hst-list') ?? [])];
  const box = document.querySelector('.hst-box');
  const panel = box?.querySelector('.hst-panel');
  const d = devicePixelRatio;
  return {
    vw: innerWidth, vh: innerHeight,
    stat: rect(stat), tight: !!stat?.classList.contains('stat-tight'), side: !!stat?.classList.contains('stat-side'), none: !!stat?.classList.contains('stat-noroom'),
    short: matchMedia('(max-height: 500px)').matches,
    touch: [...document.querySelectorAll('.probe-touchbtn')].map(rect),
    box: box && { tile: rect(box.querySelector('.hst-tile')), foot: box.querySelector('.hst-foot').textContent, name: rect(box.querySelector('.hst-name')),
      minis: [...box.querySelectorAll('.hst-mini')].map((n) => n.complete && n.naturalWidth > 0), panel: rect(panel),
      scrolls: panel ? panel.scrollHeight > panel.clientHeight + 1 : false,
      inside: [...(panel?.querySelectorAll('.hst-cell') ?? [])].map((c) => ({ name: c.querySelector('.hst-name').textContent, named: !!rect(c.querySelector('.hst-name')), at: rect(c.querySelector('.hst-tile')), end: c.classList.contains('can-end'), blink: getComputedStyle(c.querySelector('.hst-pic')).animationName })) },
    lists: lists.map((l) => ({ at: rect(l), rows: l.style.gridTemplateRows })),
    beside: cells.filter((c) => c.closest('.hst-beside')).map((c) => c.querySelector('.hst-name').textContent),
    tip: rect(document.querySelector('.hud-tip')), tipTitle: document.querySelector('.hud-tip h3')?.textContent ?? null,
    tiles: cells.map((c) => {
      if (c.classList.contains('more')) return { cls: c.className, name: c.querySelector('.hst-name')?.textContent ?? '', foot: c.querySelector('.hst-foot')?.textContent ?? null, tile: rect(c.querySelector('.hst-tile')), named: !!rect(c.querySelector('.hst-name')), pic: { blink: 'none' } };
      const pic = c.querySelector('.hst-pic');
      const pr = pic.getBoundingClientRect();
      const name = c.querySelector('.hst-name');
      return { cls: c.className, buff: !!c.closest('.hst-beside'), glyph: c.dataset.glyph ?? null, set: c.dataset.set ?? null, tile: rect(c.querySelector('.hst-tile')),
        name: name?.textContent ?? '', named: !!rect(name), foot: c.querySelector('.hst-foot')?.textContent ?? null,
        pic: { src: !!pic.getAttribute('src'), loaded: pic.complete && pic.naturalWidth > 0, nat: [pic.naturalWidth, pic.naturalHeight], shown: [pr.width, pr.height],
          resampled: Math.abs(pic.naturalWidth - pr.width * d) > 0.75 || Math.abs(pic.naturalHeight - pr.height * d) > 0.75,
          blink: getComputedStyle(pic).animationName } };
    }),
    cap: rect(document.querySelector('.hud-qcap')), diamond: rect(document.querySelector('.hud-qdiamond')),
    chat: chat.isConnected ? rect(chat) : null, top: rect(document.querySelector('.hud-top')),
    bars: rect(document.querySelector('.hud-bars')), renown: rect(document.querySelector('.hud-renown')),
    xp: document.querySelector('.hud-renownnum')?.textContent ?? '', xpBox: rect(document.querySelector('.hud-renownnum')), xpTrack: rect(document.querySelector('.hud-renowntrack')),
    vitals: [...document.querySelectorAll('.hud-vital')].map((v) => ({ label: rect(v.querySelector('.hud-vlabel')), num: rect(v.querySelector('.hud-num')), track: rect(v.querySelector('.hud-track')), text: v.textContent })),
  };
};
</script></body></html>`;

/** What the page's character carries: its debuffs, its buffs, and the buffs about to end, soonest first. */
const DEBUFFS = 10;
const BUFFS = 10;
const ENDING = ['Resist Fire', 'Levitate', 'Wrath'];

const VIEWS = [
  { name: 'desktop', viewport: { width: 1440, height: 900 }, dpr: 1 },
  { name: 'laptop-1366', viewport: { width: 1366, height: 768 }, dpr: 1 },
  { name: 'laptop-1280', viewport: { width: 1280, height: 800 }, dpr: 2 },
  { name: 'desktop-hud1.5', viewport: { width: 1440, height: 900 }, dpr: 1, scale: 1.5 },
  { name: 'laptop-offline', viewport: { width: 1024, height: 768 }, dpr: 1, offline: true }, // AUDIT UI C1: no chat - the compass bounds it
  { name: 'desktop-hud2-offline', viewport: { width: 1440, height: 900 }, dpr: 1, scale: 2, offline: true },
  { name: 'phone', viewport: { width: 390, height: 844 }, dpr: 3, isMobile: true, hasTouch: true, phone: true },
  { name: 'phone-land', viewport: { width: 844, height: 390 }, dpr: 3, isMobile: true, hasTouch: true, phone: true },
];

/** The screens asked for by name, or null for every one. */
const ONLY = process.env.PROBE_VIEWS?.split(',') ?? null;

const meets = (a, b, slack = 0) =>
  !!a && !!b && a.x < b.r - slack && b.x < a.r - slack && a.y < b.b - slack && b.y < a.b - slack;

mkdirSync(OUT, { recursive: true });
const vite = process.env.PROBE_PORT
  ? null
  : await createServer({ root: ROOT, server: { port: 0, host: '127.0.0.1', watch: null }, logLevel: 'error' });
if (vite) await vite.listen();
const port = vite ? vite.httpServer.address().port : Number(process.env.PROBE_PORT);
const browser = await chromium.launch(process.env.CHROMIUM ? { executablePath: process.env.CHROMIUM } : {});
const fails = [];
let checks = 0;
const check = (ok, what) => {
  checks++;
  if (!ok) fails.push(what);
};
const settle = (page) =>
  page.evaluate(
    () =>
      new Promise((res) => {
        let n = 0;
        const f = () => (++n > 40 ? res() : requestAnimationFrame(f));
        f();
      }),
  );
/** Opens the Buffs box the way a player does, reads what it shows, ends a spell in it, and shuts it. */
async function openBox(page, v, tag) {
  const measure = () => page.evaluate(() => globalThis.__measure());
  const closed = await measure();
  const middle = (r) => [r.x + r.w / 2, r.y + r.h / 2];
  const away = [v.viewport.width - 4, 4]; // the corner no list reaches
  if (v.hasTouch) await page.touchscreen.tap(...middle(closed.box.tile));
  else {
    await page.mouse.move(...middle(closed.box.tile));
    await settle(page);
    check(!(await measure()).box.panel, `${tag}: the box opens while the mouse still turns the view`);
    await page.mouse.move(v.viewport.width / 2, v.viewport.height / 2);
    await page.evaluate(() => globalThis.__freeMouse(true));
    await settle(page);
    await page.mouse.move(...middle(closed.box.tile));
  }
  await settle(page);
  const open = await measure();
  const panel = open.box.panel;
  check(!!panel, `${tag}: the box did not open`);
  if (!panel) return;
  console.log(
    `${''.padEnd(24)} open: ${open.box.inside.length} buffs at ${panel.x.toFixed(0)},${panel.y.toFixed(0)} ${panel.w.toFixed(0)}x${panel.h.toFixed(0)}${open.box.scrolls ? ', scrolled' : ''}`,
  );
  check(
    open.box.inside.length === Number(open.box.foot),
    `${tag}: ${open.box.inside.length} buffs in a box of ${open.box.foot}`,
  );
  check(
    open.box.inside.every((b) => b.named),
    `${tag}: a buff in the box has no name`,
  );
  check(open.box.inside.find((b) => b.name === 'Ring of Warmth')?.blink === 'none', `${tag}: an item's ending blinks`);
  check(
    panel.x >= 0 && panel.y >= 0 && panel.r <= open.vw && panel.b <= open.vh,
    `${tag}: the open box runs off the screen`,
  );
  check(!meets(panel, open.box.tile), `${tag}: the open box covers its own tile`);
  if (tag.endsWith('/closed')) await page.screenshot({ path: join(OUT, `uistatus-${v.name}-box.png`) });
  if (v.hasTouch) {
    await page.touchscreen.tap(...away);
    await settle(page);
    check(!(await measure()).box.panel, `${tag}: a tap outside leaves the box open`);
    return;
  }
  // from the box up into the list, over its edge, and onto a spell
  const target = open.box.inside.findLast((b) => b.end && b.at.y >= panel.y && b.at.b <= panel.b);
  await page.mouse.move(...middle(target.at), { steps: 12 });
  await settle(page);
  const over = await measure();
  check(!!over.box.panel, `${tag}: the box shuts on the way to ${target.name}`);
  check(over.tipTitle === target.name, `${tag}: ${target.name}'s card says ${over.tipTitle}`);
  if (tag.endsWith('/closed')) {
    await page.screenshot({ path: join(OUT, `uistatus-${v.name}-card.png`) });
    await page.evaluate(() => globalThis.__holdEffects());
    await page.mouse.click(...middle(target.at), { button: 'right' });
    await settle(page);
    const ended = await measure();
    check(!ended.box.inside.some((b) => b.name === target.name), `${tag}: ${target.name} did not end`);
    check(!!ended.box.panel, `${tag}: ending a spell shut the box`);
    await page.evaluate(() => globalThis.__restoreEffects());
  }
  await page.mouse.move(...away);
  await settle(page);
  check(!(await measure()).box.panel, `${tag}: the box stays open with the pointer gone`);
  await page.evaluate(() => globalThis.__freeMouse(false));
}
/** Turns the Buffs box off, reads the one list every effect then stands in, and turns it on again. */
async function turnBoxOff(page, v) {
  const setBox = (on) =>
    page.evaluate(async (value) => {
      (await import('/src/ui/enhanced/buffsBoxSetting.js')).setBuffsBoxOn(value);
    }, on);
  await setBox(false);
  await settle(page);
  const off = await page.evaluate(() => globalThis.__measure());
  await page.screenshot({ path: join(OUT, `uistatus-${v.name}-nobox.png`) });
  const folded = Number(/^\+(\d+)$/.exec(off.tiles.find((t) => t.cls.includes('more'))?.foot ?? '')?.[1] ?? 0);
  const shown = off.tiles.filter((t) => !t.cls.includes('more')).length;
  console.log(`${''.padEnd(24)} box off: ${shown} tiles${folded ? `, +${folded}` : ''}`);
  check(!off.box, `${v.name}: the box stands with its switch off`);
  check(shown + folded === BUFFS + DEBUFFS, `${v.name}: box off, ${shown} tiles and ${folded} folded`);
  check(
    off.tiles.every((t) => t.tile.x >= 0 && t.tile.y >= 0 && t.tile.r <= off.vw && !meets(t.tile, off.cap)),
    `${v.name}: box off, a tile leaves the screen or covers the caption`,
  );
  await setBox(true);
  await settle(page);
  check(!!(await page.evaluate(() => globalThis.__measure())).box, `${v.name}: the box did not come back`);
}
/** Every state of one screen, in a browser context of its own. */
async function probeView(v) {
  const ctx = await browser.newContext({
    viewport: v.viewport,
    isMobile: !!v.isMobile,
    hasTouch: !!v.hasTouch,
    deviceScaleFactor: v.dpr,
  });
  const page = await ctx.newPage();
  page.on('pageerror', (err) => fails.push(`${v.name}: page error ${err.message}`));
  await page.route('**/tools/arena2/**', (route) =>
    route.continue({ url: route.request().url().replace('/tools/arena2/', '/arena2/') }),
  );
  await page.goto(`http://127.0.0.1:${port}/tools/${PAGE_NAME}?skin=enhanced&rates=off${v.offline ? '&offline' : ''}`, {
    waitUntil: 'domcontentloaded',
    timeout: 60000,
  });
  await page.waitForFunction(
    () => typeof globalThis.__measure === 'function' && document.querySelectorAll('.hst-cell').length > 0,
    null,
    { timeout: 60000 },
  );
  if (v.scale)
    await page.evaluate(async (sc) => {
      (await import('/src/systems/uiPrefs.js')).setPref('hudScale', sc);
    }, v.scale);
  // the spell icons land from ICON00I0 async: wait for every picture
  await page
    .waitForFunction(
      () => [...document.querySelectorAll('.hst-pic')].every((p) => p.complete && p.naturalWidth > 0),
      null,
      { timeout: 30000 },
    )
    .catch(() => {});
  await settle(page);
  // an escort's portrait (FACES.CIF, 64 tall at native 36) at the classic's own floored scale on this canvas (hud.js
  // hudScale - the canvas is the window's pixels at the device's ratio), in the window's pixels
  const escort = Math.round(
    ((36 + 64) *
      Math.max(1, Math.floor(Math.min((v.viewport.width * v.dpr) / 320, (v.viewport.height * v.dpr) / 200)))) /
      v.dpr,
  );
  for (const state of ['closed', 'open', 'escort']) {
    await page.evaluate(
      ([st, px]) => {
        globalThis.__chatOpen(st === 'open');
        globalThis.__escort(st === 'escort' ? px : 0);
      },
      [state, escort],
    );
    await settle(page);
    const m = await page.evaluate(() => globalThis.__measure());
    const tag = `${v.name}/${state}`;
    const sc = v.scale ?? 1;
    const harms = m.tiles.filter((t) => !t.buff);
    const columnsOf = (tiles) => new Set(tiles.map((t) => Math.round(t.tile?.x ?? -1))).size;
    const rowsOf = (list) => Number(/repeat\((\d+)/.exec(list.rows)?.[1] ?? 0);
    const tile = (m.short ? 28 : 36) * sc;
    if (m.none) {
      // NOWHERE: only where no band holds a tile - above the caption, or beside the diamond under what stands above
      const band0 = Math.max(
        m.chat?.b ?? 0,
        state === 'escort' ? escort : 0,
        m.top && m.top.x < m.vw / 2 ? m.top.b : 0,
        ...m.touch.map((t) => t.b),
      );
      console.log(
        `${tag.padEnd(24)} steps aside: caption at ${m.cap?.y.toFixed(0)}, diamond to ${m.diamond?.b.toFixed(0)}, what stands above to ${band0}`,
      );
      check(
        m.cap.y - band0 < tile + 16 * sc && (!m.diamond || m.diamond.b - Math.max(m.cap.y, band0 + 8) < tile),
        `${tag}: stepped aside with a band to stand in`,
      );
      continue;
    }
    console.log(
      `${tag.padEnd(24)} box of ${m.box?.foot}, beside it ${m.beside.join(', ') || 'none'}; ${harms.length} debuffs in ${columnsOf(harms)} column(s), rows ${m.lists.map(rowsOf).join(' and ')}${m.tight ? ' (tight)' : ''}${m.side ? ' BESIDE the diamond' : ''}; widget ${m.stat ? `${m.stat.x.toFixed(0)},${m.stat.y.toFixed(0)} ${m.stat.w.toFixed(0)}x${m.stat.h.toFixed(0)}` : 'none'}; caption at ${m.cap?.y.toFixed(0)}, chat to ${m.chat?.b.toFixed(0)}`,
    );
    // every debuff, or the ones that fit left of the middle and one more saying how many it stands for
    const more = m.tiles.find((t) => /\bmore\b/.test(t.cls));
    check(
      more
        ? harms.length - 1 + Number(more.foot?.slice(1)) === DEBUFFS && harms.at(-1) === more
        : harms.length === DEBUFFS,
      `${tag}: ${harms.length} debuffs${more ? ` and ${more.foot}` : ''}, not ${DEBUFFS}`,
    );
    check(m.box?.foot === String(BUFFS), `${tag}: the box counts ${m.box?.foot}, not ${BUFFS}`);
    check(m.box?.minis.length === 4 && m.box.minis.every(Boolean), `${tag}: the box's four pictures did not load`);
    check(
      ENDING.slice(0, m.beside.length).join() === m.beside.join() &&
        (rowsOf(m.lists[0]) < 4 || m.beside.length === ENDING.length),
      `${tag}: beside the box stand ${m.beside.join(', ')}, not ${ENDING.join(', ')}`,
    );
    check(m.lists[0].at.r < m.lists[1].at.x, `${tag}: the debuffs do not stand right of the buffs`);
    check(
      m.side
        ? Math.abs(m.box.tile.y - m.stat.y) <= 0.5
        : Math.abs(m.box.tile.b - m.stat.b) <= 0.5 && Math.abs(m.box.tile.x - m.stat.x) <= 0.5,
      `${tag}: the box left its corner`,
    );
    for (const t of m.tiles) {
      if (t === more) continue;
      check(
        t.tile && Math.abs(t.tile.w - tile) <= 0.5 && Math.abs(t.tile.h - tile) <= 0.5,
        `${tag}: ${t.name}'s tile is ${t.tile?.w}x${t.tile?.h}, not square at ${tile}`,
      );
      check(t.pic.src && t.pic.loaded, `${tag}: ${t.name}'s picture did not load`);
      if (!t.glyph && !t.set)
        check(
          !t.pic.resampled,
          `${tag}: ${t.name}'s spell icon resampled (${t.pic.nat} shown ${t.pic.shown.map((n) => n.toFixed(1))})`,
        );
      check(t.named === (!v.phone && !m.tight), `${tag}: ${t.name}'s name ${t.named ? 'shown' : 'hidden'}`);
      check(!m.tight || !t.named, `${tag}: a tight widget names ${t.name}`);
    }
    const para = m.tiles.find((t) => t.name === 'Paralysis');
    check(para?.pic.blink === 'hst-blink', `${tag}: the ending spell does not blink (${para?.pic.blink})`);
    check(
      m.stat && m.stat.x >= 0 && m.stat.r <= m.vw && m.stat.y >= 0 && m.stat.b <= m.vh,
      `${tag}: the widget runs off the screen`,
    );
    // at rest it keeps to the screen's left half; crowded (the chat opened, an escort's face down to the middle) it may
    // run further as a block of icons - on a phone the keyboard stands over this half of the screen while the chat is open
    if (state === 'closed')
      check(
        m.stat && m.stat.r <= m.vw / 2,
        `${tag}: the widget reaches ${m.stat?.r.toFixed(0)}, past the screen's middle`,
      );
    for (const [what, r] of [
      ['the caption', m.cap],
      ['the diamond', m.diamond],
      ['the vitals', m.bars],
      ['the Renown row', m.renown],
      ['the compass and the foe bar', m.top],
      ...m.touch.map((t) => ['a touch press', t]),
    ]) {
      check(!meets(m.stat, r), `${tag}: the widget meets ${what}`);
    }
    const topOver = m.top && m.top.x < m.vw / 2 && m.top.r > m.cap.x ? m.top.b : 0; // the top block, where it spans the widget's half
    const band = Math.max(m.chat?.b ?? 0, state === 'escort' ? escort : 0, topOver, ...m.touch.map((t) => t.b));
    if (!m.side) {
      // ABOVE: between what stands above and the caption it stands on
      check(
        m.stat.y >= band - 0.5,
        `${tag}: the widget reaches up to ${m.stat.y.toFixed(0)}, over what stands above at ${band}`,
      );
      check(m.stat.b <= m.cap.y + 0.5, `${tag}: the widget runs down into the caption`);
      check(!meets(m.stat, m.chat), `${tag}: the widget meets the chat`);
    } else {
      // BESIDE: only where the band above holds one row at the most; right of the diamond, within its height, and
      // under what stands above (a phone on its side: the chat's peek lines cross the diamond there, not the widget)
      check(
        m.cap.y - band < ((2 * tile) / sc + (m.short ? 6 : 8) + 16) * sc,
        `${tag}: beside the diamond with two rows' band above (${(m.cap.y - band).toFixed(0)}px)`,
      );
      check(
        m.stat.x >= m.diamond.r && m.stat.y >= Math.max(m.cap.y, band) - 0.5 && m.stat.b <= m.diamond.b + 0.5,
        `${tag}: beside the diamond, yet not right of it, within its height and under what stands above`,
      );
      check(!meets(m.stat, m.chat), `${tag}: the widget meets the chat`);
    }
    check(
      columnsOf(harms) === Math.ceil(harms.length / rowsOf(m.lists[1])),
      `${tag}: ${columnsOf(harms)} columns for ${m.lists[1].rows}`,
    );
    for (const list of m.lists)
      check(list.rows.endsWith(`, ${m.short ? 28 : 36}px)`), `${tag}: rows of ${list.rows}, not the screen's tile`);
    if (state === 'closed') {
      check(/^5,420 \/ 13,800 XP$/.test(m.xp), `${tag}: the bar says "${m.xp}"`);
      check(
        m.xpBox &&
          m.xpTrack &&
          m.xpBox.x >= m.xpTrack.x - 0.5 &&
          m.xpBox.r <= m.xpTrack.r + 0.5 &&
          m.xpBox.y >= m.xpTrack.y - 0.5 &&
          m.xpBox.b <= m.xpTrack.b + 0.5,
        `${tag}: the XP runs out of its bar`,
      );
      for (const vt of m.vitals) {
        if (v.viewport.width <= 640) {
          check(!vt.label, `${tag}: a phone's vital still says its word ("${vt.text}")`);
          check(
            vt.num && Math.abs(vt.num.x + vt.num.w / 2 - (vt.track.x + vt.track.w / 2)) <= 1,
            `${tag}: a phone's number is off its bar's middle`,
          );
        } else
          check(vt.label && vt.num && vt.label.r <= vt.num.x, `${tag}: the word runs into the number ("${vt.text}")`);
      }
      await page.screenshot({ path: join(OUT, `uistatus-${v.name}.png`) });
    }
    await openBox(page, v, tag);
    if (state === 'closed') await turnBoxOff(page, v);
    if (m.stat) {
      const pad = 12;
      const clip = { x: Math.max(0, m.stat.x - pad), y: Math.max(0, m.stat.y - pad) };
      clip.width = Math.min(m.vw - clip.x, m.stat.w + 2 * pad);
      clip.height = Math.min(m.vh - clip.y, (m.diamond?.b ?? m.cap.b) - clip.y + pad);
      await page.screenshot({ path: join(OUT, `uistatus-${v.name}-${state}-widget.png`), clip });
    }
  }
  await ctx.close();
}
try {
  await writeFile(join(ROOT, `tools/${PAGE_NAME}`), PAGE);
  for (const view of VIEWS) if (!ONLY || ONLY.includes(view.name)) await probeView(view);
} finally {
  await browser.close();
  await vite?.close();
  await unlink(join(ROOT, `tools/${PAGE_NAME}`)).catch(() => {});
}
console.log(`\n${checks - fails.length}/${checks} checks${fails.length ? ':' : ''}`);
for (const f of fails) console.log(`  FAIL ${f}`);
console.log(`shots in ${OUT}`);
process.exitCode = fails.length ? 1 : 0;
