// The first-person weapon view against the JS: src/characters/weaponStates.js (the swing machine, its clocks and
// its schedules, traced op by op), src/combat/fpsWeapon.js (the animation tables, the item's animation set, the
// placement, the metal dye over real WEAPON*.CIF frames), src/combat/weapon/weaponWidgetMotion.js (the sheathe
// offset, the bob, the inertia and the rect) and the pure tables of src/combat/fpArm.js. Read by
// crates/dfo-fpview/tests/fpview.rs. Frames are hashed (_util.mjs fnv), never stored.
import { fnv, readArena2 } from './_util.mjs';
import { palette } from './_image.mjs';

const SPEEDS = [-20, 0, 1, 30, 50, 63, 77, 100, 114, 130];

// The machine first, before any module that registers a swing reader or a pace modifier (combat/swingLaw.js is
// reached through fpArm.js and weaponRig.js): the traces read the law with nothing registered.
const ws = await import('../../../src/characters/weaponStates.js');
// A part that ran before this one in the same process may have registered a reader or an override: clear both, and
// refuse to trace over a pace modifier (they are named, and cannot be listed to remove).
ws.registerSwingReader(null);
ws.registerMeleeWeaponAnimTime(null);
if (ws.swingPacePct({ entity: true }) !== 0) throw new Error('fpview: a swing pace modifier is registered');
const machines = traceMachines(ws);
const lawRows = laws();
const ctxRows = lawsWithCtx();

const fw = await import('../../../src/combat/fpsWeapon.js');
const motion = await import('../../../src/combat/weapon/weaponWidgetMotion.js');
const widget = await import('../../../src/combat/weapon/weaponWidget.js');
const arm = await import('../../../src/combat/fpArm.js');
const mw = await import('../../../src/formats/morrowind/mwFirstPerson.js');
const { CifRciFile } = await import('../../../src/formats/cifRciFile.js');
const { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } = await import('../../../src/characters/weapons.js');
const { applyDyeToIndex, DYE_TARGETS } = await import('../../../src/characters/dyes.js');


function snap(m) {
  const { state, frame, ticks, acc, cooldownUntil, now, animIndex, damageDone, hold, bowIdleDrawn } = m;
  return { state, frame, ticks, acc, cooldownUntil, now, animIndex, damageDone, hold, bowIdleDrawn };
}

function traceMachines(ws) {
  const out = [];
  const melee = ['StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp'];
  const dts = [1 / 60, 1 / 30, 0.05, 0.1, 0.25, 0.0167, 0.33];
  const ctxs = [null, { entity: true, weaponType: 0 }, { entity: true, weaponType: 4 }, { entity: true, weaponType: 15 }];
  const run = (init, speed, ctx, ops) => {
    const m = ws.createWeaponMachine(init.isBow, init.isUnarmed);
    Object.assign(m, init.set ?? {});
    let dt = 0;
    const trace = [];
    for (const op of ops) {
      let result = null;
      if (op.op === 'attack') result = ws.machineAttack(m, op.state);
      else if (op.op === 'step') {
        dt = op.dt;
        result = ws.machineStep(m, op.dt, speed, ctx);
      } else if (op.op === 'cut') result = ws.machineCut(m) != null;
      else if (op.op === 'cancel') result = ws.machineCancelBowDraw(m, speed);
      else if (op.op === 'set') m[op.field] = op.value;
      trace.push({
        result,
        m: snap(m),
        blow: ws.blowSchedule(m, speed, ctx, dt),
        shot: ws.shotSchedule(m, dt),
        ticksLeft: m.state === 'Idle' ? null : ws.strikeTicks(m),
        busy: ws.machineGunBusy(m),
      });
    }
    out.push({ init, speed, ctx, ops, trace });
  };
  const steps = (dt, n) => Array.from({ length: n }, () => ({ op: 'step', dt }));
  let k = 0;
  for (const speed of SPEEDS)
    for (const ctx of ctxs) {
      const dt = dts[k++ % dts.length];
      // armed melee: every strike, then a refused one mid-swing, then a cut
      for (const s of melee)
        run({ isBow: false, isUnarmed: false }, speed, ctx, [
          { op: 'attack', state: s },
          ...steps(dt, 3),
          { op: 'attack', state: 'StrikeDown' },
          ...steps(dt, 40),
        ]);
      // bare hands: the eight-tick strike to the left
      run({ isBow: false, isUnarmed: true }, speed, ctx, [
        { op: 'attack', state: 'StrikeLeft' },
        ...steps(dt, 30),
        { op: 'attack', state: 'StrikeRight' },
        ...steps(dt, 2),
        { op: 'cut' },
        ...steps(dt, 3),
      ]);
      // an off-hand blow's held ticks
      run({ isBow: false, isUnarmed: false }, speed, ctx, [
        { op: 'attack', state: 'StrikeRight' },
        { op: 'set', field: 'hold', value: 3 },
        ...steps(dt, 40),
      ]);
    }
  for (const speed of [0, 50, 100])
    for (const drawn of [false, true])
      for (const dt of [1 / 60, 0.05, 0.2]) {
        // the bow: draw, hold, loose, cool down, draw again and cancel, and the 10 s hold cap
        run({ isBow: true, isUnarmed: false, set: { bowIdleDrawn: drawn } }, speed, null, [
          ...steps(dt, 4),
          { op: 'attack', state: 'StrikeUp' },
          ...steps(dt, 8),
          { op: 'attack', state: 'StrikeDown' },
          ...steps(dt, 20),
          { op: 'attack', state: 'StrikeUp' },
          ...steps(dt, 60),
          { op: 'attack', state: 'StrikeUp' },
          ...steps(dt, 3),
          { op: 'cancel' },
          ...steps(dt, 40),
          { op: 'attack', state: 'StrikeUp' },
          ...steps(0.5, 30),
        ]);
        run({ isBow: true, isUnarmed: false, set: { bowIdleDrawn: drawn } }, speed, { entity: true, weaponType: 14 }, [
          { op: 'attack', state: 'StrikeDown' },
          ...steps(dt, 10),
          { op: 'cut' },
          ...steps(dt, 10),
        ]);
      }
  // the port's gun: its own frames, clock, hit frame and reload
  for (const dt of [1 / 60, 0.05])
    run(
      {
        isBow: false,
        isUnarmed: false,
        set: { ranged: true, frames: ws.THUNDERLOCK_NUM_FRAMES, tick: 1 / 14, cooldown: 1.2, hitFrame: 1 },
      },
      50,
      null,
      [
        { op: 'attack', state: 'StrikeDown' },
        ...steps(dt, 12),
        { op: 'cut' },
        ...steps(dt, 30),
        { op: 'attack', state: 'StrikeLeft' },
        ...steps(dt, 120),
        { op: 'attack', state: 'StrikeLeft' },
      ],
    );
  return out;
}

function laws() {
  const ctxs = [null, { entity: true, weaponType: 0 }, { entity: true, weaponType: 2 }, { entity: true, weaponType: 14 }];
  return {
    meleeTime: SPEEDS.flatMap((s) => ctxs.map((c) => [s, c, ws.getMeleeWeaponAnimTime(s, c)])),
    bowCooldown: SPEEDS.map((s) => [s, ws.getBowCooldownTime(s)]),
    bowReload: SPEEDS.flatMap((s) => ctxs.map((c) => [s, c, ws.bowReloadSeconds(s, c)])),
    tempo: [-10, 0, 25, 50, 75, 100, 140, NaN].map((s) => [s, ws.swingTempo(s)]),
    heft: [0, 2, 2.5, 4, 7.5, 12, 30].flatMap((w) => [0, 30, 50, 90, 100].map((st) => [w, st, ws.swingHeft(w, st)])),
    handling: [-1, 0, 2, 4, 6, 8, 10, 12, 14, 15, 16, 17].flatMap((t) =>
      [
        [false, false],
        [true, false],
        [false, true],
        [true, true],
      ].map(([two, short]) => [t, two, short, ws.swingHandling(t, two, short)]),
    ),
    frameSeconds: SPEEDS.flatMap((s) =>
      [
        [1, 1],
        [1.2, 0.9],
        [1.35, 1.06],
      ].map(([heft, handling]) => [s, heft, handling, ws.swingFrameSeconds(s, { heft, handling })]),
    ),
    gesture: Array.from({ length: 241 }, (_, i) => -720 + i * 7.5)
      .concat([0.1, 14.99, 15, 15.01, 344.9, 345, 359.99, -0.01])
      .map((a) => [a, ws.gestureDirection(a)]),
    canChange: ws.WEAPON_STATES.flatMap((a) =>
      ws.WEAPON_STATES.flatMap((b) => [false, true].map((bow) => [bow, a, b, ws.canChangeState(bow, a, b)])),
    ),
    consts: {
      EQUIP_DELAY_TIMES: ws.EQUIP_DELAY_TIMES,
      LEFT_UNARMED_ANIMS: ws.LEFT_UNARMED_ANIMS,
      CLICK_ATTACK_DIRECTIONS: ws.CLICK_ATTACK_DIRECTIONS,
      SWING_BASE_FRAME: ws.SWING_BASE_FRAME,
      SWING_FLOOR_S: ws.SWING_FLOOR_S,
      MELEE_HIT_SHARE: ws.MELEE_HIT_SHARE,
      MAX_GESTURE_SECONDS: ws.MAX_GESTURE_SECONDS,
      ATTACK_THRESHOLD: ws.ATTACK_THRESHOLD,
    },
  };
}

/** The law's inputs from outside: the swing reader's weapon, a pace modifier and a mod's override, each read off
 *  the row's ctx (`w`, `pace`, `o`), then unregistered again. */
function lawsWithCtx() {
  ws.registerSwingReader((ctx) => ctx.w ?? null);
  ws.registerSwingPaceMod('fpview', (ctx) => ctx.pace ?? 0);
  ws.registerMeleeWeaponAnimTime((speed, ctx) => ctx?.o ?? null);
  const ctxs = [];
  for (const weaponType of [0, 4, 10, 14, 15])
    for (const w of [
      null,
      { weight: 7.5, strength: 40, twoHanded: true, shortBlade: false },
      { weight: 1.2, strength: 90, twoHanded: false, shortBlade: true },
      { weight: 30, strength: 0, twoHanded: false, shortBlade: false },
    ])
      for (const pace of [0, -10, 20, 80])
        for (const o of [null, 0.13, 0.05, -1]) ctxs.push({ entity: true, weaponType, w, pace, o });
  const rows = { melee: [], bowReload: [] };
  for (const s of [0, 50, 100])
    for (const c of ctxs) {
      rows.melee.push([s, c, ws.getMeleeWeaponAnimTime(s, c)]);
      rows.bowReload.push([s, c, ws.bowReloadSeconds(s, c)]);
    }
  ws.registerSwingReader(null);
  ws.registerSwingPaceMod('fpview', null);
  ws.registerMeleeWeaponAnimTime(null);
  return rows;
}

function tables() {
  const types = Object.entries(fw.WEAPON_TYPES).filter(([, v]) => v >= 0);
  const anims = types.map(([name, v]) => [v, name, fw.getWeaponAnims(v), fw.WEAPON_FILE[v] ?? null, fw.plainWeaponType(v)]);
  const items = [null, { werecreatureClaws: true }, { templateIndex: 563 }, { templateIndex: 999 }];
  for (const t of [...Object.values(WEAPONS), 560, 562])
    for (const ench of [false, true]) items.push({ templateIndex: t, ...(ench ? { enchantments: [{}] } : {}) });
  const itemTypes = items.map((it) => [it, fw.weaponTypeForItem(it)]);
  // placement: every animation set, state and frame, on two canvases, both hands, two HUD offsets
  const quads = [];
  for (const [, v] of types) {
    const anims = fw.getWeaponAnims(v);
    const records = Array.from({ length: 7 }, (_, r) => ({
      width: 60 + r * 13,
      height: 50 + r * 9,
      frames: Array.from({ length: r === 0 ? 1 : 5 }, (_, f) => `${r}:${f}`),
    }));
    const art = { weaponType: v, anims, records };
    for (const canvas of [
      { width: 1280, height: 800 },
      { width: 1366, height: 768 },
    ])
      for (const state of Object.keys(fw.STATE_INDEX))
        for (const frame of [0, 2, 6])
          for (const flipHorizontal of [false, true])
            for (const offsetHeight of [0, 37.5]) {
              const q = fw.fpsWeaponQuad(canvas, art, state, frame, { flipHorizontal, offsetHeight });
              quads.push([v, [canvas.width, canvas.height], state, frame, flipHorizontal, offsetHeight, q && { tex: q.tex, rect: q.rect, mirrored: !!q.uv }]);
            }
  }
  return { anims, itemTypes, quads, flipStates: fw.FLIP_STATES };
}

function dyes(arena2) {
  const mats = Object.entries(WEAPON_MATERIALS);
  const materialDyes = mats.map(([name, v]) => [v, name, weaponDyeColor(v)]);
  const dyeIndex = [];
  for (const [, v] of mats) {
    const d = weaponDyeColor(v);
    dyeIndex.push([d, Array.from({ length: 256 }, (_, i) => applyDyeToIndex(i, d, DYE_TARGETS.WeaponsAndArmor))]);
  }
  // real frames: every WEAPON*.CIF's mid-swing frame (record 1 frame 2; the bow's record 0 frame 3), three metals
  const pal = palette(arena2, 'ART_PAL.COL');
  const frames = [];
  const files = [...new Set(Object.values(fw.WEAPON_FILE))].sort();
  for (const file of files) {
    let bytes;
    try {
      bytes = readArena2(arena2, file);
    } catch {
      continue;
    }
    const c = new CifRciFile();
    c.load(bytes, file, pal);
    const [r, f] = file === 'WEAPON09.CIF' ? [0, 3] : [1, 2];
    if (r >= c.recordCount || f >= c.getFrameCount(r)) continue;
    for (const m of [WEAPON_MATERIALS.Iron, WEAPON_MATERIALS.Steel, WEAPON_MATERIALS.Silver, WEAPON_MATERIALS.Daedric]) {
      const dye = m === WEAPON_MATERIALS.Steel ? null : weaponDyeColor(m);
      const c32 = fw.frameToColor32(c.getDFBitmap(r, f), pal, dye);
      frames.push({ file, record: r, frame: f, material: m, width: c32.width, height: c32.height, hash: fnv(c32.colors) });
    }
  }
  return { materialDyes, dyeIndex, frames };
}

function widgetMotion() {
  const s = {
    bobShape: 0.5,
    moveSmoothSpeed: 4,
    bobWhileIdle: true,
    bobLength: 1,
    bobSizeXMod: 2,
    bobSizeYMod: 2,
    bobOffset: 0.3,
    bobSmoothSpeed: 500,
    inertiaScale: 500,
    inertiaSpeed: 500,
    inertiaForwardScale: 0.2,
    inertiaForwardSpeed: 0.2,
  };
  const screenRect = { width: 1280, height: 800 };
  // the sheathe and the draw: hidden for half a second, shown again, an equip countdown
  const offset = [];
  let o = { offsetCurrent: [0, 0], offsetTarget: [0, 0] };
  const plan = [
    ...Array.from({ length: 20 }, () => ({ shown: false })),
    ...Array.from({ length: 20 }, () => ({ shown: true })),
    { shown: true, equipCountdown: 0.3 },
    ...Array.from({ length: 10 }, () => ({ shown: true })),
    ...Array.from({ length: 10 }, () => ({ shown: false, hiddenTarget: [0, 3] })),
    { shown: true, animating: true },
  ];
  for (const [i, p] of plan.entries()) {
    const dt = i % 3 === 0 ? 1 / 60 : 1 / 30;
    const sp = 2 + (i % 5);
    const next = motion.offsetStep({ ...o, ...p }, dt, sp);
    offset.push([p, dt, sp, next]);
    o = { offsetCurrent: next.offsetCurrent, offsetTarget: next.offsetTarget };
  }
  const bob = [];
  let b = { moveSmooth: 0, bobSmooth: [0, 0] };
  for (let i = 0; i < 60; i++) {
    const m = {
      grounded: i % 17 !== 5,
      crouching: i % 11 === 3,
      riding: i % 13 === 7,
      standing: i >= 50,
      speedRatio: i === 20 ? NaN : 0.5 + (i % 7) / 7,
      baseSpeed: i % 9 === 0 ? undefined : 1 + (i % 4) * 0.25,
    };
    const st = { ...b, time: i / 30, screenRect, doubleScaleIdle: i % 10 === 4 };
    const next = motion.bobStep(st, s, m, 1 / 30);
    bob.push([st, m, next]);
    b = { moveSmooth: next.moveSmooth, bobSmooth: next.bobSmooth };
  }
  const inertia = [];
  let n = { inertiaCurrent: [0, 0], inertiaTarget: [0, 0], inertiaForwardCurrent: [0, 0], inertiaForwardTarget: [0, 0] };
  for (let i = 0; i < 60; i++) {
    const st = {
      ...n,
      screenRect,
      flip: i % 8 === 2,
      look: [Math.sin(i * 0.3) * 0.8, Math.cos(i * 0.21) * 0.5],
      cursorActive: i % 12 === 9,
      swingHeld: i % 6 === 1,
    };
    const m = { grounded: i % 10 !== 4, localVel: i % 15 === 0 ? undefined : [Math.sin(i) * 14, (i % 5) - 2, Math.cos(i * 0.5) * 9] };
    const sv = i === 40 ? { ...s, inertiaScale: 0 } : s;
    const next = motion.inertiaStep(st, sv, m, 1 / 60);
    inertia.push([st, m, sv.inertiaScale, next]);
    n = {
      inertiaCurrent: next.inertiaCurrent,
      inertiaTarget: next.inertiaTarget,
      inertiaForwardCurrent: next.inertiaForwardCurrent,
      inertiaForwardTarget: next.inertiaForwardTarget,
    };
  }
  const rects = [];
  for (const flip of [false, true])
    for (const scaleIt of [false, true])
      for (const withOffset of [false, true])
        for (const stepInterval of [0, 5])
          for (const offset of [
            [0, 0],
            [0.3, 1.2],
            [-1, -1],
          ]) {
            const opts = {
              position: [13.7, -40.25],
              scale: [1.1, 0.9],
              offset,
              flip,
              scaleIt,
              withOffset,
              stepInterval,
              screenHeight: 800,
              weaponOffsetHeight: 12,
            };
            const base = { x: 900.5, y: 520.25, w: 380, h: 280 };
            rects.push([base, opts, motion.widgetTransformRect(base, opts)]);
          }
  const prims = {
    roundHalfEven: [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5, 2.4999, 2.5001, 3, -3.7].map((v) => [v, motion.roundHalfEven(v)]),
    snap: [
      [17, 5],
      [12.5, 5],
      [7.5, 5],
      [3, 0],
      [-12.5, 5],
      [100.1, 2.5],
    ].map(([v, i]) => [v, i, motion.snap(v, i)]),
    moveTowards: [
      [0, 1, 0.3],
      [0, 1, 2],
      [5, -1, 0.5],
      [2, 2, 0.1],
    ].map(([a, b, d]) => [a, b, d, motion.moveTowards(a, b, d)]),
    moveTowards2: [
      [[0, 0], [3, 4], 1],
      [[0, 0], [3, 4], 6],
      [[1, 1], [1, 1], 0.5],
      [[2, -2], [-1, 2], 0],
    ].map(([a, b, d]) => [a, b, d, motion.moveTowards2(a, b, d)]),
  };
  const tick = [];
  for (const t of [0, 4, 14, 15])
    for (const sp of SPEEDS) for (const swing of [false, true]) tick.push([t, sp, swing, widget.widgetAnimTickTime(t, sp, swing)]);
  return { offset, bob, inertia, rects, prims, tick, SHEATHE_CLIP: widget.SHEATHE_CLIP };
}

function armTables() {
  const T = mw.MW_WEAPON_TYPE;
  const animType = [];
  for (const t of Object.values(T))
    for (const sh of [false, true]) for (const sp of [false, true]) animType.push([t, sh, sp, arm.animWeaponType(t, sh, sp)]);
  const blowRate = [];
  for (const span of [-1, 0, 0.2, 0.5, 1.3, 4])
    for (const left of [-1, 0, 0.001, 0.0167, 0.1, 0.5, 2, 100, NaN]) blowRate.push([span, left, arm.blowRate(span, left)]);
  const idle = [];
  for (const sneaking of [false, true])
    for (const inJump of [false, true])
      for (const has of [false, true]) idle.push([sneaking, inJump, has, arm.idleBaseFor({ sneaking, inJump, hasGroup: () => has })]);
  const spell = [-1, 0, 1, 2, 3, 4].map((r) => [r, arm.spellAttackType(r)]);
  const states = [
    { startTime: 0, stopTime: 2, time: 0.5, playing: true },
    { startTime: 1, stopTime: 3, time: 3.5, playing: true },
    { startTime: 1, stopTime: 1, time: 1, playing: true },
    { startTime: 1, stopTime: 1, time: 1, playing: false },
    { startTime: 2, stopTime: 1, time: 0, playing: false },
  ];
  const completion = [null, ...states].map((s) => [s, arm.clipCompletion(s)]);
  const keys = [
    { text: 'walkforward: loop start', time: 0.4 },
    { text: 'walkforward: loop stop', time: 1.4 },
    { text: 'walkforward: loop start', time: 9 },
    { text: 'runforward: loop stop', time: 1.1 },
  ];
  const stride = [];
  for (const st of [
    { group: 'walkforward', startTime: 0, stopTime: 2, time: 0.3 },
    { group: 'walkforward', startTime: 0, stopTime: 2, time: 1.9 },
    { group: 'runforward', startTime: 0.2, stopTime: 1.2, time: 0.25 },
    { group: 'idle', startTime: 1, stopTime: 1, time: 1 },
  ])
    for (const k of [null, keys]) for (const t of [undefined, -3.3, 0.7, NaN]) {
        const tt = t ?? st.time;
        stride.push([st, tt, k, arm.strideOppositeTime(st, tt, k)]);
      }
  stride.push([null, 1, null, arm.strideOppositeTime(null, 1, null)]);
  const windows = [];
  for (const rect of [
    { x: 0, y: 0, w: 1280, h: 800 },
    { x: -200.5, y: -100.25, w: 1700, h: 1100 },
    { x: 100, y: 300, w: 900, h: 600 },
    { x: -5000, y: -5000, w: 20000, h: 20000 },
  ])
    for (const [pw, ph] of [
      [320, 200],
      [256, 256],
      [33, 17],
    ])
      for (const cap of [1024, 64]) windows.push([rect, 1280, 800, pw, ph, cap, arm.fpFrameWindow(rect, 1280, 800, pw, ph, cap)]);
  return {
    mwTypes: T,
    animType,
    blowRate,
    blowConsts: [arm.BLOW_RATE_MAX, arm.BLOW_RATE_MIN, arm.BLOW_LEFT_MIN],
    idle,
    spell,
    completion,
    stride,
    windows,
  };
}

export default function (arena2) {
  return { machines, laws: lawRows,
    lawsCtx: ctxRows, tables: tables(), dyes: dyes(arena2), widget: widgetMotion(), arm: armTables() };
}
