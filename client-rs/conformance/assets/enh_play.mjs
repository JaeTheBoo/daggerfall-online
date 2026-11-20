// The Enhanced play group (HUD, hotbar, notices, HUD text, timers, the journey bar, the helm, the saddle, the overlay
// stack), run through the JS that owns it: src/ui/enhanced's pure helpers over sample inputs, their constants and
// their words. The crate dfo-ui-enhanced's tests/play.rs matches these. No game data bytes.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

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

const E = '../../../src/ui/enhanced/';

export default async function () {
  const hud = await import(`${E}enhancedHud.js`);
  const status = await import('../../../src/ui/hud/hudStatus.js');
  const hb = await import(`${E}enhancedHotbar.js`);
  const qs = await import('../../../src/systems/quickslots.js');
  const notice = await import(`${E}enhancedNotice.js`);
  const text = await import(`${E}enhancedHudText.js`);
  const timers = await import(`${E}enhancedTimers.js`);
  const layer = await import(`${E}enhancedTextLayer.js`);
  const stranded = await import(`${E}strandedNotice.js`);
  const over = await import(`${E}enhancedOverlays.js`);
  const travel = await import(`${E}enhancedTravelControl.js`);
  const helm = await import(`${E}enhancedHelm.js`);
  const saddle = await import(`${E}enhancedSaddle.js`);
  const { heraldCss } = await import('../../../src/net/herald/heraldCard.js');
  const marks = {
    serpent: (await import('../../../src/ui/serpentMapMark.js')).SERPENT_RING_MAP_CSS,
    super: (await import('../../../src/ui/superDungeon/sdMapMark.js')).SD_RING_MAP_CSS,
    star: (await import('../../../src/ui/starfall/starMapMark.js')).STAR_VIOLET_CSS,
    elite: (await import('../../../src/ui/eliteGates/egArchMapMark.js')).EG_ARCH_RING_CSS,
  };

  // the HUD
  const headings = [0, 0.02, 0.1, 0.124, 0.125, 0.126, 0.5, 0.875, 0.98, -0.3, 1.7];
  const compass = headings.map((h) => hud.COMPASS_POINTS.map(([, at]) => hud.compassPlace(at, h)));
  const ghostSteps = [100, 80, 80, 80, 80, 60, 60, 60, 60, 60, 60, 60, 90, 90, 10, 10, 10];
  let g = null;
  const ghosts = ghostSteps.map((pct) => (g = hud.stepGhost(g, pct, 0.1)));
  const statCases = [
    { room: 200, count: 4 },
    { room: 30, sideRoom: 160, count: 6 },
    { room: 0, sideRoom: 0, count: 3 },
    { room: 100, count: 9, aboveWidth: 120 },
    { room: 400, count: 12, aboveWidth: 300 },
    { room: 60, count: 1 },
    { room: 80, count: 5, metrics: status.STAT_METRICS.short },
  ];
  const statOverflow = [
    [3, 2, 2],
    [7, 2, 2],
    [10, 3, 3],
  ].map(([n, rows, columns]) =>
    status.statOverflow(
      Array.from({ length: n }, (_, i) => ({ key: `t${i}`, name: `T${i}` })),
      { rows, columns },
    ).map((t) => [t.key, t.name, t.foot ?? null]),
  );

  // the hotbar
  const spellNames = ["Balyna's Balm", "Fenrik's Door Jam", 'Fireball', 'Wildfire', 'Lightning-bolt of Doom', '', 'a', 'X 9', "Mara's Gift of Light", '  ', 'Shalidor’s Mirror'];

  // the overlay stack, as a model: register three, close the top, unregister the middle, close all
  const said = [];
  const offA = over.registerOverlay(() => said.push('a'));
  const offB = over.registerOverlay(() => said.push('b'));
  over.registerOverlay(() => said.push('c'));
  const overlays = [];
  overlays.push(['open', over.overlayOpen()]);
  overlays.push(['close', over.closeTopOverlay(), [...said]]);
  offB();
  overlays.push(['close', over.closeTopOverlay(), [...said]]);
  offA();
  overlays.push(['open', over.overlayOpen()]);
  overlays.push(['close', over.closeTopOverlay(), [...said]]);
  over.clearOverlays();

  // the helm
  const helmStates = [
    { hasSails: true, sailsUp: false, light: false, timeDial: true, timeScale: 1, timeScaleIndex: 0, timeScaleMax: 3, way: 0 },
    { hasSails: true, sailsUp: true, squareToggle: true, squareUp: true, hasSquare: true, manualTrim: true, light: true, timeDial: true, timeScale: 4, timeScaleIndex: 2, timeScaleMax: 2, orders: true, cargo: true, shot: 'Round shot', way: 3.2 },
    { hasSails: false, light: false, timeDial: false, way: 1 },
    { hasSails: true, manualTrim: true, hasSquare: true, squareOnly: true, timeDial: false, inIrons: true },
    { hasSails: true, heavy: true, timeDial: true, timeScaleIndex: 1, timeScaleMax: 3, timeScale: 2 },
  ];
  const keyOf = (a) => ({ MoveForwards: 'W', MoveBackwards: 'S', MoveLeft: 'A', MoveRight: 'D', BoatSailUp: 'Up', BoatSailDown: 'Down', TurnLeft: 'Left', TurnRight: 'Right', Run: 'Shift', HorseMount: 'H', TogglePerspective: 'F5', SaddlePanel: 'F2' })[a] ?? '';
  const hintStates = [{}, { touch: true }, { mouseFree: true, keyOf }, { keyOf, freeKey: 'Q' }];
  const gestures = [];
  for (const h of helmStates)
    for (const dir of ['up', 'down', 'left', 'right'])
      for (const kind of ['tap', 'hold', 'release']) {
        const out = [];
        const r = helm.helmPadGesture(dir, kind, h, { press: (a, w) => out.push(['press', a, w ?? null]), hold: (a, on) => out.push(['hold', a, on]) });
        gestures.push({ dir, kind, r, out });
      }

  // the saddle
  const saddles = [
    { mode: 'Horse', name: 'Shadowmere', speed: 5, galloping: false, walks: false, near: true, oats: 3, apples: 0, view: true, hcc: true,
      horse: { breath: 0.8, winded: false, hungerKey: 'fed', hunger: 'Fed', fedHours: 5.5, team: 1, bond: 30, tierAt: 20, tier: 'Friendly', next: { at: 60, name: 'Loyal' } } },
    { mode: 'Horse', name: '', speed: 9, galloping: true, near: true, oats: 0, apples: 2,
      horse: { breath: 0.1, winded: true, hungerKey: 'starving', hunger: 'Starving', fedHours: 0, team: 1, bond: 100, tier: 'Bonded', next: null } },
    { mode: 'Cart', wagonName: 'Hay Wagon', speed: 0.1, near: false, oats: 2, kits: 0, wagonNear: true, cargo: false,
      horse: { hungerKey: 'hungry', hunger: 'Hungry', fedHours: 0, team: 2, bond: 5, tierAt: 0, tier: 'Wary', next: { at: 10, name: 'Friendly' }, hungerCosts: false },
      wagon: { name: 'Wagon', state: 'Failing', stateKey: 'failing', share: 0.12, kitWorks: true },
      load: { kg: 900, limit: 800 } },
    { mode: 'Cart', speed: 2, near: true, oats: 1, kits: 2, wagonNear: false, cargo: true,
      wagon: { name: 'Cart', state: 'Rickety', stateKey: 'rickety', share: 0.4, kitWorks: true, wearSlows: false },
      load: { kg: 700, limit: 800 } },
    { mode: 'Horse', speed: null, near: true, oats: 1, horse: { breath: 0.2, hungerKey: 'fed', hunger: 'Fed', fedHours: 1.2, team: 1, bond: 0, tier: 'Wary', next: { at: 0, name: 'X' } } },
  ];
  const shown = [];
  for (const s of saddles)
    for (const mode of ['auto', 'always', 'off'])
      for (const st of [{}, { open: true }, { open: false }, { touch: true }, { since: 1000 }, { since: 9000 }]) shown.push(saddle.saddleShown(s, st, mode));

  return {
    hud: {
      compassPoints: hud.COMPASS_POINTS,
      compassSpan: hud.COMPASS_SPAN,
      headings,
      compass,
      blade: [-10, 0, 25, 50, 99.5, 100, 140].map(hud.bladeInset),
      lowHealthPct: hud.LOW_HEALTH_PCT,
      chunkMinLoss: hud.CHUNK_MIN_LOSS,
      foeChunkMinLoss: hud.FOE_CHUNK_MIN_LOSS,
      ghostHold: hud.GHOST_HOLD,
      ghostRate: hud.GHOST_RATE,
      ghostSteps,
      ghosts,
      chunkFrames: [0, 1, 2, 3, 4, 5].map(hud.chunkFrame),
      quickWornPct: hud.QUICK_WORN_PCT,
      vitalsRestS: hud.VITALS_REST_S,
      scaleMin: hud.HUD_SCALE_MIN,
      scaleMax: hud.HUD_SCALE_MAX,
      endSpellHint: hud.END_SPELL_HINT,
      statMetrics: status.STAT_METRICS,
      statCases,
      statPlace: statCases.map((c) => status.statPlace(c)),
      statOverflow,
    },
    hotbar: {
      diamondSize: hb.DIAMOND_SIZE,
      diamondPos: hb.DIAMOND_POS,
      size: qs.HOTBAR_SIZE,
      capacity: qs.HOTBAR_CAPACITY,
      spellNames,
      sigils: spellNames.map(hb.spellSigil),
      initials: spellNames.map(hb.spellInitials),
      arrange: {
        choose: hb.PAD_ARRANGE_TEXT.choose('Fireball'),
        picked: hb.PAD_ARRANGE_TEXT.picked('Fireball'),
        hint: hb.PAD_ARRANGE_TEXT.hint,
        hintHand: hb.PAD_ARRANGE_TEXT.hintHand,
        hintHandRow: hb.PAD_ARRANGE_TEXT.hintHandRow,
      },
      text: { emptySlot: qs.HOTBAR_TEXT.emptySlot, added: qs.HOTBAR_TEXT.added('Fireball', 3), full: qs.HOTBAR_TEXT.full },
      captionFade: hb.CAPTION_FADE,
    },
    notice: {
      hint: notice.NOTICE_HINT,
      slideMs: notice.NOTICE_SLIDE_MS,
      watchdogMs: notice.NOTICE_WATCHDOG_MS,
      toastFadeMs: notice.TOAST_FADE_MS,
    },
    hudText: {
      midTop: [
        [{ width: 960, height: 600, clientWidth: 960 }, 150],
        [{ width: 1920, height: 1200, clientWidth: 960 }, 150],
        [{ width: 1280, height: 720, clientWidth: 1280 }, 40.5],
        [{ width: 640, height: 480, clientWidth: 640 }, 0],
        [{ width: 0, height: 480, clientWidth: 0 }, 10],
      ].map(([c, y]) => [c, y, text.midTextTopPx(c, y)]),
    },
    timers: {
      kinds: timers.TIMER_KINDS,
      doorText: timers.TIMER_DOOR_TEXT,
      kindColours: { gate: heraldCss('gate'), ketch: heraldCss('ketch'), ...marks },
      titles: ['world', 'spire', 'raids', 'seats', 'resets', 'nope'].map((id) => [id, timers.timerGroupTitle(id)]),
      chips: ['all', 'world', 'spire', 'raids', 'seats', 'resets', 'nope'].map((id) => [id, timers.timerGroupChip(id)]),
    },
    textLayer: { fit: layer.TEXT_LAYER_FIT },
    stranded: {
      note: stranded.strandedNoteText(),
      recover: stranded.strandedRecoverLabel(),
      askTitle: stranded.strandedAskTitle('Aldric'),
      askBody: stranded.strandedAskBody('Aldric'),
    },
    overlays: { tapClickMs: over.TAP_CLICK_MS, steps: overlays },
    travel: {
      eta: [-1, 0, 0.5, 1, 59.9, 60, 61, 125, 600.4, Number.NaN].map((m) => [m, travel.etaText(m)]),
      distance: [
        [{ x: 0, y: 0 }, { x: 0, y: 0 }],
        [{ x: 10, y: 10 }, { x: 11, y: 10 }],
        [{ x: 100, y: 50 }, { x: 130, y: 90 }],
        [null, { x: 1, y: 1 }],
        [{ x: 0, y: 0 }, { x: 0.3, y: 0.2 }],
      ].map(([a, b]) => travel.distanceText(a, b)),
      ground: travel.TRAVEL_GROUND_TEXT,
      held: [[5, 100, 'load'], [1, 40, 'ground'], [5, 100, 'foes'], [10, 20, 'town'], [2, 3, 'what']].map(([n, of, why]) => travel.TRAVEL_HELD_TEXT(n, of, why)),
      tips: travel.TRAVEL_TIPS,
    },
    helm: {
      actions: helm.HELM_ACTIONS,
      knots: helm.KNOTS_PER_MPS,
      speed: [0, 1, 2.57, -3, Number.NaN, 10].map(helm.helmSpeedText),
      heavy: helm.helmHeavyText(),
      states: helmStates,
      buttons: helmStates.map(helm.helmButtons),
      passenger: [null, {}, { dial: helmStates[0] }, { dial: { timeDial: false } }].map(helm.passengerButtons),
      prompts: helmStates.map((h) => helm.helmPadPrompts(h)),
      glassPrompts: helmStates.map((h) => helm.helmPadPrompts(h, { glass: [{ dir: 'up', kind: 'hold' }, { dir: 'left', kind: 'tap' }] })),
      passengerPrompts: helmStates.map((h) => helm.helmPadPrompts(h, { passenger: true })),
      hints: helmStates.map((h) => hintStates.map((st) => helm.helmHint(h, st))),
      gestures,
    },
    saddle: {
      actions: saddle.SADDLE_ACTIONS,
      standing: saddle.STANDING_MPS,
      breathLow: saddle.SADDLE_BREATH_LOW,
      helloMs: saddle.SADDLE_HELLO_MS,
      gaits: [['Horse', 0.1], ['Horse', 5], ['Horse', 5, true], ['Horse', 5, false, true], ['Cart', 5], ['Cart', null]].map(([m, s, g2, w]) => saddle.saddleGait(m, s, g2, w)),
      speeds: [0, 1, 5.5, -2, null, Number.NaN].map(saddle.saddleSpeedText),
      fed: [0, 0.001, 0.5, 1.99, 2, 7.8].map(saddle.fedText),
      states: saddles,
      titles: saddles.map(saddle.saddleTitle),
      meters: saddles.map(saddle.saddleMeters),
      buttons: saddles.map(saddle.saddleButtons),
      hints: saddles.map((s) => hintStates.map((st) => saddle.saddleHint(s, st))),
      alerts: saddles.map(saddle.saddleAlert),
      notes: saddles.map(saddle.saddleNote),
      shown,
      hello: [saddle.saddleHello({}, 'F2'), saddle.saddleHello({}, '')],
    },
  };
}
