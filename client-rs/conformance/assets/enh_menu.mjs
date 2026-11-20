// The Enhanced skins' menu group, run through the JS that owns it: src/ui/enhanced/enhancedMenu.js and the screens it
// opens (controls, report, account, season, pass, post, the Bring online button, the chunk notice). The crate
// dfo-ui-enhanced's tests/menu.rs matches these: the pure helpers over sample inputs, the constants and the label lists.
// No game data.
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

export default async function () {
  const menu = await import('../../../src/ui/enhanced/enhancedMenu.js');
  const controls = await import('../../../src/ui/enhanced/enhancedControls.js');
  const report = await import('../../../src/ui/enhanced/enhancedReport.js');
  const account = await import('../../../src/ui/enhanced/enhancedAccount.js');
  const season = await import('../../../src/ui/enhanced/enhancedSeason.js');
  const pass = await import('../../../src/ui/enhanced/enhancedPass.js');
  const post = await import('../../../src/ui/enhanced/enhancedPost.js');
  const bring = await import('../../../src/ui/enhanced/bringOnlineButton.js');
  const chunk = await import('../../../src/ui/enhanced/enhancedChunk.js');
  const flow = await import('../../../src/ui/accountFlow.js');
  const settingsMap = await import('../../../src/ui/settings/settingsMap.js');
  const overhauls = await import('../../../src/systems/overhauls.js');
  const law = await import('../../../src/net/battlePassLaw.js');
  const privateReport = await import('../../../src/net/privateReport.js');

  const bars = [['Off', 'On'], ['Full', 'Half', 'Quarter', 'Off'], ['Pixel', 'Smooth']].flatMap((labels) =>
    labels.map((_, at) => ({ labels, at, reading: menu.barReading({ labels, at }) })),
  );
  const ticks = [
    null,
    { held: 'cap' },
    { held: 'master' },
    { held: 'lock' },
    { ready: true, wait: 61 },
    { ready: true, wait: 30 },
    { ready: true, wait: 0 },
    { have: 3, need: 9 },
  ].map((p) => [p, menu.skillTickText(p)]);
  const ui = overhauls.OVERHAUL_PANELS.find((p) => p.id === 'ui');
  const s1 = 's1';
  const panels = law.PASS_TRACKS.map((track) => [track, law.passPanelsOf(s1, track).map((p) => p.items.map((it) => it.grant))]);
  const firsts = panels.map(([track, pages]) => {
    const bought = pages[0] ?? [];
    return [track, bought, pass.passLandingPage(s1, track, bought)];
  });
  const flows = [
    null,
    { stage: 'loading' },
    { stage: 'out' },
    { stage: 'in', account: {} },
    { stage: 'in', account: { handle: 'a' }, pass: { open: true }, aurum: { open: false } },
    { stage: 'in', account: { handle: 'a' }, pass: { open: true }, aurum: { open: true } },
  ].map((f) => [f, pass.passCannot(f)]);
  return {
    menu: {
      pauseTabIds: menu.PAUSE_TAB_IDS,
      systemPanes: menu.SYSTEM_PANES,
      homeOffline: menu.HOME_OFFLINE,
      homeLinks: menu.HOME_LINKS,
      syncTitle: menu.ONLINE_SYNC_TITLE,
      syncNote: menu.ONLINE_SYNC_NOTE,
      syncSame: menu.ONLINE_SYNC_SAME,
      resetAllAsk: menu.RESET_ALL_ASK,
      allOffAsk: menu.ALL_OFF_ASK,
      featureKeysNote: menu.FEATURE_KEYS_NOTE,
      offLabel: menu.OFF_LABEL,
      bars,
      ticks,
      offline: ['continue', 'new', 'load', 'test', 'online', 'settings'].map((id) => [id, menu.offlineSection(id)]),
      categories: settingsMap.CATEGORIES.map((c) => [c.id, c.title]),
      uiPanel: { title: ui.title, effect: ui.effect, online: ui.online, options: ui.options.map((o) => [o.id, o.name, typeof o.by === 'function' ? o.by() : o.by, o.blurb]) },
    },
    controls: {
      multipleAssignments: controls.MULTIPLE_ASSIGNMENTS,
      sharedKeyPrefix: controls.SHARED_KEY_PREFIX,
      defaultsPrompt: controls.DEFAULTS_PROMPT,
      confirmLabel: controls.CONFIRM_LABEL,
      unsavedRow: controls.UNSAVED_ROW,
      unsavedCount: [0, 1, 2, 7].map((n) => [n, controls.unsavedCount(n)]),
      fixedHead: controls.FIXED_KEYS_HEAD,
      fixedNote: controls.FIXED_KEYS_NOTE,
    },
    report: {
      myState: [
        [true, 'open'],
        [false, 'open'],
        [false, 'fixed'],
        [true, 'wontfix'],
        [false, 'duplicate'],
      ].map(([read, state]) => [read, state, report.myReportStateText({ read, state })]),
      build: [
        {},
        { update: '412', build: 'abc', app: 'desktop' },
        { build: 'abc', app: 'browser' },
        { update: '9' },
      ].map((ctx) => [ctx, report.reportBuildText(ctx)]),
      kinds: ['exploit', 'bug', 'security'].map((k) => [k, privateReport.reportKindText(k)]),
      states: ['open', 'fixed', 'wontfix', 'duplicate'].map((k) => [k, privateReport.reportStateText(k)]),
      keys: [
        [{ view: 'reading', reportId: 'r7' }, null],
        [{ view: 'inbox', which: 'closed' }, null],
        [{ view: 'inbox' }, null],
        [{ view: 'report' }, { state: 'guest' }],
        [{ view: 'report' }, { state: 'signed-out' }],
        [{ view: 'report' }, { state: 'in' }],
      ].map(([keep, box]) => [keep, box, report.reportPaneKey(keep, box)]),
    },
    account: {
      stages: flow.STAGES,
      fields: flow.FIELDS,
      copy: Object.fromEntries(Object.keys(account.STAGE_COPY).map((k) => [k, [account.STAGE_COPY[k].tag, account.STAGE_COPY[k].title, account.STAGE_COPY[k].blurb]])),
      acts: Object.fromEntries(Object.keys(account.STAGE_ACTS).map((k) => [k, [account.STAGE_ACTS[k].submit, account.STAGE_ACTS[k].back]])),
      nameAs: account.NAME_AS_CHOICES,
      glyphs: Object.keys(account.GLYPH_LABEL).map((k) => [k, account.GLYPH_LABEL[k]]),
      played: [0, 59, 60, 3599, 3600, 3725, 90061].map((s) => [s, account.playedText(s)]),
    },
    season: {
      tickMs: season.SEASON_TICK_MS,
      left: [-5, 0, 999, 1000, 247000, 14829000, 86400000, 2692800000].map((ms) => [ms, season.seasonLeftText(ms)]),
    },
    pass: { panels, firsts, flows },
    post: {
      tickMs: post.POST_TICK_MS,
      refusals: ['signed-out', 'busy', 'post-needs-account', 'nope', undefined].map((w) => [w ?? null, post.postRefusalText(w)]),
      rarity: ['rare', 'legendary', 'Rare', '', 'a'.repeat(17), null].map((r) => [r, post.postRarity(r)]),
    },
    bring: {
      customsOpen: bring.CUSTOMS_OPEN,
      cases: [
        [true, true, true],
        [false, true, true],
        [false, false, false],
        [false, false, true],
      ].map(([testRoom, realmCopy, customsOpen]) => [testRoom, realmCopy, customsOpen, bring.bringOnlineButton({ testRoom }, { realmCopy, customsOpen })]),
    },
    chunk: {
      reload: chunk.RELOAD_TEXT,
      broken: chunk.BROKEN_TEXT,
      errors: [
        'TypeError: Failed to fetch dynamically imported module: https://x/y.js',
        'error loading dynamically imported module',
        'Importing a module script failed.',
        'x is not a function',
      ].map((m) => [m, chunk.isChunkLoadError(new Error(m))]),
    },
  };
}
