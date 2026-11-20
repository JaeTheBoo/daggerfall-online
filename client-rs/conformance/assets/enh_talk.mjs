// The talk group's screens' pure law, run through the JS that owns it: the dialog's labels, the talk panel's buttons,
// the level-up words and star figure, the leveling choice's words, the death keys, chargen's rail and helpers, the
// book's cut, the chronicle's folds, the port's helpers, the ported windows' kinds, and the Plus pad's tables and
// bindings law. The crate dfo-ui-enhanced's tests/talk.rs matches these.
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
  const dialog = await import(`${E}enhancedDialog.js`);
  const talk = await import(`${E}enhancedTalk.js`);
  const lvl = await import(`${E}enhancedLevelUp.js`);
  const view = await import('../../../src/ui/levelUp/levelUpView.js');
  const stats = await import('../../../src/systems/statMods.js');
  const leveling = await import(`${E}enhancedLevelingChoice.js`);
  const death = await import(`${E}enhancedDeath.js`);
  const chargen = await import(`${E}enhancedChargen.js`);
  const book = await import(`${E}enhancedBook.js`);
  const chron = await import(`${E}enhancedChronicle.js`);
  const port = await import(`${E}enhancedPort.js`);
  const ports = await import(`${E}enhancedPorts.js`);
  const pad = await import('../../../src/ui/plus/plusPad.js');
  const binds = await import('../../../src/ui/plus/plusPadBinds.js');
  const cursor = await import('../../../src/ui/plus/plusCursor.js');
  const custom = await import('../../../src/systems/customClass.js');

  const choiceCases = ['Y - yes', '  a1 - take the road', 'abcdef - too long a key', 'no key here', '', '3 -  three'];
  const boxes = [
    [{ buttons: [{ button: 3 }, { button: 4 }] }, {}],
    [{ buttons: [] }, {}],
    [{ buttons: [{ button: 5 }], image: true }, {}],
    [{ buttons: [{ button: 22 }] }, {}],
  ];
  const crowns = [
    { lane: 'oghma', from: 3, to: 4 },
    { lane: 'classic', from: 5, to: 5 },
    { lane: 'classic', from: 5, to: 6 },
    { lane: 'classic', from: 5, to: 6, health: 12 },
  ];
  const labelOf = Object.fromEntries(stats.STAT_KEYS_ORDER.map((k, i) => [view.attributeLabel(k), i]));
  const careers = [
    [50, 40, 40, 60, 30, 30, 60, 40],
    [10, 10, 10, 10, 10, 10, 10, 10],
    [0, 0, 0, 0, 0, 0, 0, 90],
  ];
  const plates = [
    [{ x: 50, y: 50, w: 40, h: 10, inert: false }, { x: 52, y: 52, w: 40, h: 10, inert: false }],
    [{ x: 50, y: 50, w: 40, h: 10, inert: true }, { x: 52, y: 50, w: 40, h: 10, inert: false }, { x: 5, y: 1, w: 30, h: 10, inert: false }],
  ];
  const lab = (rows, rowH, center = false) => ({ rows, rowH, center, face: 4 });
  const pageCases = [
    [[lab(['', 'a', 'b', 'c'], 10), lab(['', 'd'], 10)], 25],
    [[lab(['one', 'two', 'three'], 12.7, true), lab(['four'], 30)], 40],
    [[], 100],
  ];
  const tok = (formatting, text) => ({ formatting, text });
  const entries = [
    [tok('highlight', '3rd of Morning Star'), tok('text', 'A line'), tok('newline', ''), tok('center', 'skip'), tok('answer', 'Yes')],
    [tok('text', 'headless'), tok('highlight', 'late head')],
    [],
  ];
  const store = new Set();
  chron.toggleFold(store, 'notes', 1);
  const afterToggle = [...store];
  chron.setSectionFold(store, 'notes', 3, true);
  const allShut = chron.allFolded(store, 'notes', 3);
  chron.setSectionFold(store, 'notes', 3, false);

  const bindStore = { rev: 0 };
  return {
    dialog: {
      labels: dialog.BUTTON_LABELS,
      keys: dialog.BUTTON_KEYS,
      primary: [...dialog.PRIMARY_BUTTONS],
      watchdogMs: dialog.DIALOG_WATCHDOG_MS,
      choice: choiceCases.map((t) => [t, dialog.choiceLabel(t)]),
      fits: boxes.map(([b, o]) => [b.buttons.map((x) => x.button), !!b.image, dialog.dialogFits(b, o)]),
    },
    talk: { categories: talk.CATEGORY_BUTTONS, tones: talk.TONE_LABELS },
    levelUp: {
      crowns: crowns.map((c) => [c, lvl.crownTitle(c)]),
      ask: [lvl.askOne(), lvl.starHowto(), lvl.askDone(), lvl.askView()],
      statKeys: stats.STAT_KEYS_ORDER,
      maxStat: stats.MAX_STAT_VALUE,
      laneOghma: view.LANE_OGHMA,
      figure: view.STAR_FIGURE,
    },
    leveling: { text: leveling.LEVELING_FACE_TEXT, tags: leveling.LEVELING_FACE_TAGS, watchdogMs: leveling.LEVELING_FACE_WATCHDOG_MS },
    death: {
      id: death.ENHANCED_DEATH_ID,
      keys: [['', false, false], ['Press F11 to load', false, false], ['f11', false, true], ['F11', true, false]].map((a) => [a, death.deathKeys(...a)]),
    },
    chargen: {
      rail: chargen.STAGE_RAIL,
      ways: chargen.CLASS_WAYS,
      fileExt: chargen.CLASS_FILE_EXT,
      fileNames: ['Spell Blade', '  ', 'Knight of the Rose!', 'a  b--c', null].map((n) => [n, chargen.classFileName(n)]),
      leading: careers.map((c) => {
        const career = Object.fromEntries(stats.STAT_KEYS_ORDER.map((k, i) => [k, c[i]]));
        return [c, chargen.leadingAttributes(career, 3).map((n) => labelOf[n])];
      }),
      repGroups: custom.REP_GROUPS,
      repMax: custom.REP_MAX,
      untangle: plates.map((p) => [p, chargen.untangleLabels(p, { width: 100, height: 60 }).map((q) => [q.x, q.y])]),
    },
    book: {
      leafInset: book.LEAF_INSET,
      faceOfPrefix: book.FACE_OF_PREFIX,
      pages: pageCases.map(([placed, h]) => [placed, h, book.paginateBook(placed, h).map((p) => p.map((r) => [r.text, r.center, r.rowH, r.y]))]),
      bodySize: [[504, 1], [300, 2], [2000, 1], [100, 1]].map(([h, d]) => [h, d, book.bodySize(h, d)]),
      uiScale: [[960, 600, 1], [640, 480, 2], [200, 100, 1]].map(([w, h, d]) => [w, h, d, book.uiScale(w, h, d)]),
      leafSize: [[960, 600], [640, 480], [300, 1000], [10, 10]].map(([w, h]) => [w, h, book.leafSize(w, h)]),
      keys: ['Escape', 'Enter', 'KeyE', 'ArrowRight', 'Space', 'PageUp', 'KeyP', 'KeyQ'].map((k) => [k, book.bookKey(k)]),
    },
    chronicle: {
      sections: chron.CHRONICLE_SECTIONS,
      people: chron.PEOPLE_SECTION,
      entries: entries.map((e) => [e, chron.chronicleEntry(e), chron.chronicleLines(e)]),
      foldKey: chron.foldKey('quests', 2),
      afterToggle,
      allShut,
      afterOpen: [...store],
    },
    port: {
      watchdogMs: port.PORT_WATCHDOG_MS,
      holdRepeat: port.HOLD_REPEAT,
      delays: [0, 1, 9, 10, 30].map((n) => [n, port.holdRepeatDelay(n)]),
      spins: [' 42 ', '1000', '4a', '', '007', '1 2'].map((t) => [t, port.typedSpinValue(t)]),
      centre: port.centreOf([10, 20, 30, 10], 100, 50),
      kinds: Object.values(ports.PORT_SPECS).map((s) => s.kind),
    },
    pad: {
      layoutVersion: pad.PLUS_PAD_LAYOUT_VERSION,
      layout: pad.PLUS_PAD_LAYOUT,
      ui: pad.PLUS_PAD_UI,
      retired: pad.PLUS_PAD_RETIRED,
      crossbarSize: pad.CROSSBAR_SIZE,
      crossbarSet: pad.CROSSBAR_SET,
      crossbarPos: Object.entries(pad.CROSSBAR_POS),
      crossbarHold: pad.CROSSBAR_HOLD,
      codeOf: [0, 3, 7, 9, 15].map((i) => [i, pad.crossbarCodeOf(i)]),
      slots: [[0, 'JoystickButton0'], [1, 'JoystickAxis7Button1'], [1, 'JoystickButton4']].map(([s, c]) => [s, c, pad.crossbarSlot(s, c)]),
      dpadActions: Object.entries(pad.PLUS_DPAD_ACTIONS),
      dpadCodes: Object.entries(pad.DPAD_CODES),
      dpadDefaults: Object.values(pad.PLUS_DPAD_DEFAULTS),
      dpadChoices: pad.DPAD_CHOICES,
      choiceWords: [null, 'Spyglass', 'Nope'].map((a) => [a, pad.dpadChoiceWord(a)]),
      sens: [pad.STICK_SENS_MIN, pad.STICK_SENS_MAX],
      sticks: [[0.5, 0, 3], [0.2, 0, 2], [0.6, 0.6, 2], [0.3, 0.4, 1]].map(([x, y, k]) => [x, y, k, pad.scaleStick(x, y, k)]),
      loot: Object.entries(pad.LOOT_DPAD),
      helm: Object.entries(pad.HELM_DPAD),
      tabGroups: pad.TAB_GROUPS,
      lockPrompts: [pad.lockPrompts(), pad.lockPrompts({ gentle: true })],
      lootPrompts: pad.lootPrompts(),
      windowPrompts: [
        [{}, pad.windowPrompts()],
        [{ tabs: true, quick: true, hotbar: 'off' }, pad.windowPrompts({ tabs: true, quick: true, hotbar: 'off' })],
        [{ tabs: true, hotbar: 'handxb', back: false }, pad.windowPrompts({ tabs: true, hotbar: 'handxb', back: false })],
      ],
    },
    binds: {
      rows: binds.PLUS_BIND_ROWS.map((r) => ({ ...r, sec: r.sec ?? null, ui: r.ui ?? null, keep: !!r.keep })),
      refusals: ['JoystickAxis9Button0', 'JoystickAxis7Button0', 'JoystickAxis1Button1', 'KeyA', 'JoystickButton4', 'JoystickButton12', 42].flatMap((c) =>
        [true, false].map((x) => [c, x, binds.bindRefusal(c, { crossbar: x })]),
      ),
      legendEmpty: binds.plusPadLegend(null, { crossbar: false }),
      emptyStoreOk: binds.bindPlusRow(bindStore, 'nope', 'JoystickButton0').ok,
    },
    cursor: { point: cursor.GAUNTLET_POINT, press: cursor.GAUNTLET_PRESS, hotspot: cursor.CURSOR_HOTSPOT },
  };
}
