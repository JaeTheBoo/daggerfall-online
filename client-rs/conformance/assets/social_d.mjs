// The account, save, credits and character-creation screens of crates/dfo-ui-social, run through the JS that owns
// each: the credits table, the account card's fields, boxes and refusals, the save window's rects and words, and the
// chargen rects and layout laws. Numbers, geometry and DFO's own words only; game text is never recorded.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

// the screens reach src/firstVisitPins.js, which `npm install` generates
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

async function credits() {
  const c = await import('../../../src/ui/credits.js');
  const rows = (list) =>
    list.map((r) => [r.title, r.version ?? null, r.author, r.what, r.terms ?? null, r.contact ?? null, r.link ?? null]);
  return { builtOn: rows(c.CREDITS.builtOn), mods: rows(c.CREDITS.mods) };
}

async function account() {
  const a = await import('../../../src/ui/accountFlow.js');
  const fields = Object.fromEntries(Object.entries(a.FIELDS).map(([k, v]) => [k, [...v]]));
  const spec = Object.fromEntries(
    Object.entries(a.FIELD_SPEC).map(([k, v]) => [k, [v.label, v.secret, v.max, v.hint]]),
  );
  const refusals = Object.fromEntries(Object.keys(a.LOCAL_REFUSALS).map((k) => [k, a.LOCAL_REFUSALS[k]]));
  return {
    fields,
    spec,
    agreements: Object.fromEntries(Object.entries(a.AGREEMENTS).map(([k, v]) => [k, [...v]])),
    refusals,
    file: a.recoveryCodesFileName('Sir Mc.Mob'),
    text: a.recoveryCodesText('x', ['a', 'b']),
  };
}

async function save() {
  const s = await import('../../../src/ui/saveWindow.js');
  return { main: s.MAIN_PANEL, rects: s.SW_RECTS, rows: s.SW_LIST_ROWS, text: { ...s.SW_TEXT } };
}

async function chargen() {
  const c = await import('../../../src/ui/chargenArt.js');
  return {
    rects: c.RECTS,
    method: [c.METHOD_PANEL, c.METHOD_CHOOSE_CLASS, c.METHOD_CHOOSE_QUESTIONS],
    bio: [c.BIO_METHOD_PANEL, c.BIO_CHOOSE_GENERATE, c.BIO_CHOOSE_QUESTIONS],
    pick: [c.PICK_PANEL, c.PICK_SCROLL_RECT],
    custom: [c.CUSTOM_HP_UP, c.CUSTOM_HP_DOWN, c.CUSTOM_HELP, c.CUSTOM_ADVANTAGE, c.CUSTOM_DISADVANTAGE, c.CUSTOM_REP, c.CUSTOM_EXIT],
    skills: c.CUSTOM_SKILL_RECTS,
    biog: Array.from({ length: c.BIOG_BUTTONS }, (_, i) => c.biogButtonRect(i)),
    reflex: Array.from({ length: c.REFLEX_COUNT }, (_, i) => c.reflexRowRect(i, c.SUMMARY_REFLEX_ORIGIN)),
  };
}

export default async function () {
  return { credits: await credits(), account: await account(), save: await save(), chargen: await chargen() };
}
