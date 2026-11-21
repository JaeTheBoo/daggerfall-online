// Part c's small leaves (crates/dfo-sysa): the home's claims mode, the hunt journal's door, the loiter's and the mend's
// tellers, the light in hand, the lands switch, Unity's key codes, Immersive Travel's tables, the locale catalog, a
// localized book, the made levels' law and Mentor Mode's words, each run on the real JS for tests/c_small.rs.
// Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import { setHomeClaims, homeClaimsOn } from '../../../src/systems/homeClaims.js';
import { setHuntJournal, isHuntQuestId, abandonHuntQuest } from '../../../src/systems/huntJournal.js';
import { setLoiterHome, loiterLeft, loiterDone } from '../../../src/systems/loiterHome.js';
import { setMendTeller, mendTold } from '../../../src/systems/mendTold.js';
import { setLightSource, addLightSourceListener, lightSourceListenerCount } from '../../../src/systems/lightSource.js';
import { tamrielLandsOn } from '../../../src/systems/landsSwitch.js';
import { pageParam } from '../../../src/systems/pageQuery.js';
import { isOnlinePage, onlineForcedPref } from '../../../src/systems/online/onlineLane.js';
import { getPref, setPref, _resetForTests as resetPrefs } from '../../../src/systems/uiPrefs.js';
import { isEnhanced } from '../../../src/systems/uiSkin.js';
import { domCodeForKeyCode, keyCodeForDomCode, isBindableKeyCode } from '../../../src/systems/keyCodes.js';
import * as itt from '../../../src/systems/immersiveTravelTables.js';
import * as lc from '../../../src/systems/localeCatalog.js';
import * as lb from '../../../src/systems/localizedBook.js';
import * as ml from '../../../src/systems/madeLevel.js';
import * as mt from '../../../src/systems/mentorText.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261120);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));

// ---- homeClaims.js: a script of sets and asks
for (let s = 0; s < 40; s++) {
  const ops = [];
  const out = [];
  let session = null;
  setHomeClaims(null, null); // each script starts from a page no home has told
  for (let i = 0; i < 8; i++) {
    if (R() < 0.5) {
      session = R() < 0.25 ? null : { lost: R() < 0.3 };
      const claims = pick(['on', 'log', 'off', 'x', null, 1]);
      setHomeClaims(session, claims);
      ops.push(['set', session != null, claims]);
      out.push(null);
    } else {
      if (session && R() < 0.3) session.lost = !session.lost;
      ops.push(['on', !!session?.lost]);
      out.push(homeClaimsOn());
    }
  }
  add('homeClaims', [ops], out);
}

// ---- huntJournal.js
for (const id of ['hunt:abc', 'hunt:', 'hun:x', 'HUNT:a', '', 'hunt:boom', 'hunt:no', 'hunt:yes', null, 5])
  add('isHuntQuestId', [id], isHuntQuestId(id));
for (const door of ['none', 'door']) {
  setHuntJournal(door === 'door' ? { abandon: (id) => (id === 'boom' ? (() => { throw new Error('x'); })() : id === 'no' ? 0 : id) } : null);
  for (const id of ['hunt:abc', 'hunt:', 'hun:x', 'hunt:boom', 'hunt:no', null])
    add('abandonHuntQuest', [door, id], abandonHuntQuest(id));
}

// ---- loiterHome.js: the session's id and the hours told
{
  const got = [];
  const mk = (n) => ({ n, loiter: async (h) => { got.push([n, h]); return { n, h }; } });
  const a = mk(1), b = mk(2);
  const script = [['set', 1], ['done', 3.7], ['done', 0.5], ['done', 'x'], ['left', 2], ['done', 2], ['set', 2], ['left', 1], ['done', 1], ['left', 2], ['done', 5], ['set', 0], ['done', 9], ['set', 1], ['done', -3], ['done', 1e3]];
  const out = [];
  for (const [op, v] of script) {
    if (op === 'set') setLoiterHome(v === 1 ? a : v === 2 ? b : { loiter: 3 });
    else if (op === 'left') loiterLeft(v === 1 ? a : b);
    else out.push(await loiterDone(v));
  }
  add('loiterHome', [script], out);
}

// ---- mendTold.js
{
  const heard = [];
  mendTold({ u: 1 }, []);
  setMendTeller((used, on) => heard.push([used, on]));
  mendTold({ u: 2 }, [{ u: 3 }]);
  setMendTeller(5);
  mendTold({ u: 4 }, []);
  add('mendTold', [], heard);
}

// ---- lightSource.js
{
  const heard = [];
  const warn = console.warn;
  const said = [];
  console.warn = (s) => said.push(s);
  const offA = addLightSourceListener((e, now, was) => heard.push(['a', e.id, now, was]));
  addLightSourceListener(() => { throw new Error('bad'); });
  const e1 = { id: 1 }, e2 = { id: 2, lightSource: { t: 'torch' } };
  const torch = { t: 'torch' }, lamp = { t: 'lamp' };
  const steps = [[1, torch], [1, torch], [1, null], [2, lamp], [1, lamp], [2, null], [2, undefined]];
  for (const [id, it] of steps) setLightSource(id === 1 ? e1 : e2, it);
  offA();
  setLightSource(e1, torch);
  console.warn = warn;
  add('lightSource', [steps.map(([id, it]) => [id, it ?? null])], { heard, said, count: lightSourceListenerCount(), e1: e1.lightSource, e2: e2.lightSource });
}

// ---- landsSwitch.js
resetPrefs?.();
for (const search of ['', '?lands=off', '?online', '?online&lands=off', '?skin=enhanced', '?skin=enhanced&lands=off', '?skin=classic', '?online&skin=classic', '?lands=on'])
  for (const pref of [true, false, undefined]) {
    if (pref === undefined) resetPrefs?.(); else setPref('tamrielLands', pref);
    const forced = onlineForcedPref('tamrielLands', search);
    add('tamrielLandsOn', [{ lands: pageParam('lands', search) ?? null, online: isOnlinePage(search), forced: forced ?? null, pref: !!getPref('tamrielLands'), enhanced: isEnhanced(search) }], tamrielLandsOn(search));
  }

// ---- keyCodes.js
for (const n of ['A', 'a', ' Space ', 'Alpha3', 'Keypad9', 'F15', 'F16', 'None', 'Return', 'Mouse4', 'Mouse5', 'JoystickButton19', 'JoystickButton20', 'Numlock', 'LeftCommand', '', 'Equals'])
  add('domCodeForKeyCode', [n], [domCodeForKeyCode(n), isBindableKeyCode(n)]);
for (const c of ['KeyA', 'Digit0', 'Numpad5', 'Enter', 'NumLock', 'MetaLeft', 'Equal', 'Mouse0', 'IntlBackslash', 'F1', 'JoystickButton3', ''])
  add('keyCodeForDomCode', [c], keyCodeForDomCode(c));

// ---- immersiveTravelTables.js (BAY-OWN dock pixels)
add('immersiveTravelTables', [], [itt.CAPITAL_MAP_IDS, itt.LARGE_DOCK_MAP_IDS, itt.DOCK_PIXEL_IDS]);

// ---- localeCatalog.js
add('LOCALE_CATALOG', [], lc.LOCALE_CATALOG.map((l) => ({ ...l })));
for (const p of ['locales/fr/Port_Strings.csv', 'a/locales/zh-Hans/Internal_Strings.csv', 'xlocales/fr/a.csv', 'locales/fr/a.b.csv', 'locales/fr/a.csv.bak', '/locales/de/X_1.csv', 'locales//a.csv', 'locales/fr/.csv', 'fr/a.csv', '', null])
  add('localeFileOf', [p], lc.localeFileOf(p));
const hasNot = new Set(['ja', 'pt-BR']);
for (const w of ['fr', 'en', 'xx', 'ja', 'qps-ploc', '', 'pt-BR', 'FR'])
  for (const h of [0, 1]) add('resolveLocale', [w, h], lc.resolveLocale(w, h ? (c) => !hasNot.has(c) : undefined));
const langs = [['en-US', 'fr'], ['fr-CA'], ['pt-PT'], ['zh-TW'], ['zh_HK'], ['zh-Hant-CN'], ['zh-CN'], ['zh'], ['no'], ['nn-NO'], ['nb'], ['qps-ploc', 'de'], ['', 'es-MX'], ['xx', 'ru'], ['ja-JP'], ['pt-BR'], ['EN'], [], ['ko-KR', 'en'], ['sr-Latn', 'uk']];
for (const l of langs) for (const h of [0, 1]) add('localeForBrowser', [l, h], lc.localeForBrowser(l, h ? (c) => !hasNot.has(c) : undefined));

// ---- localizedBook.js
for (const f of ['BOK00042.TXT', 'Text/Books/BOK00042-LOC.txt', 'a\\b\\bok1-loc.txt', 'x.y.z', 'noext', '-LOC', '', null, 'dir/Straße-LOC.txt'])
  add('localizedBookName', [f], lb.localizedBookName(f));
const docs = [
  'Title: The Lusty Argonian\r\nAuthor: Anon\nIsNaughty: True\nPrice: 450\nIsUnique: false\nWhenVarSet: v1\nContent:\nline one\n\nline three\r\n',
  'title:  lower  \nPRICE: +12\nisnaughty: yes\nprice: 99999999999\nIsUnique:  TRUE \ncontent:\r\n  kept  \r',
  '',
  '\n',
  'Content:',
  'Price: 1.5\nPrice: -7\nPrice: \nIsNaughty:\nAuthor:\nTitle:x\nContent:\nTitle: inside\n',
  '  Title: padded\t\n\tContent: \nbody',
];
for (const d of docs) {
  const said = [];
  const err = console.error;
  console.error = (s) => said.push(s);
  const lines = lb.readAllLines(d);
  const book = lines.length ? lb.parseLocalizedBook(lines) : null;
  console.error = err;
  add('localizedBook', [d], { lines, book, said });
}

// ---- madeLevel.js
for (const lv of [...ml.MADE_LEVELS, null, 'x'])
  for (const rule of [...ml.MADE_LEVEL_RULE_KEYS, 'nope'])
    add('madeLevel', [lv, rule], [ml.madeLevelRule(lv, rule), ml.madeLevelSays(lv, rule)]);
for (const w of ['court', 'hour', 'spire', 'ketch', 'x', null, 3]) {
  ml.registerMadeLevelHere(() => w);
  add('madeLevelHere', [w], ml.madeLevelHere());
}

// ---- mentorText.js
const ents = [null, {}, { _pupil: true }, { _mentor: { level: 5, realLevel: 30, powerScale: 0.42 } }, { _mentor: { level: 12, realLevel: 40, powerScale: 1 }, _pupil: true }, { _mentor: { level: 3, realLevel: 9, powerScale: 'x' } }, { _mentor: { level: 7, realLevel: 9 } }, { _mentor: null, _pupil: 1 }];
for (const e of ents)
  add('mentor', [e], [mt.mentorStatusText(e), mt.pupilStatusText(e), mt.mentorHudTile(e), mt.mentorTipCard(e), mt.mentorPartyNote(e)]);
for (const k of [0.5, 0.333, 1, NaN, undefined, 0.005, 2.5])
  add('mentorScale', [k ?? null], [mt.firmamentMentoringText(k), mt.pathMentoringText(k)]);
add('mentorFixed', [], [mt.pupilBonusPct(), mt.mentorEndedText(), mt.levelShort(9)]);

console.log(`sysa c_small: ${write('c_small.json')} cases`);
