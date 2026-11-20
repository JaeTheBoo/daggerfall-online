// The tutorials' law and words (crates/dfo-sysb/src/swb/tutorials.rs): tutorials.js and tutorialCatalogue.js. The
// catalogue is text, so this part also writes it as the crate's data (data/swb-tutorials.json): the pages as the
// enhanced skin reads them, and the pages the classic skin reads differently.
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import * as T from '../../../src/systems/tutorials.js';
import { setPref, getPref } from '../../../src/systems/uiPrefs.js';
import { mulberry32 } from '../../../src/combat/blood/bloodArt.js';
import { sysbCases } from './cases.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const plain = (p) => ({ id: p.id, group: p.group, title: p.title, trigger: p.trigger, body: [...p.body], points: [...(p.points ?? [])] });
setPref('skin', 'enhanced');
const enhanced = T.TUTORIALS.map(plain);
setPref('skin', 'classic');
const classic = T.TUTORIALS.map(plain).filter((p, i) => JSON.stringify(p) !== JSON.stringify(enhanced[i]));
setPref('skin', 'enhanced');
writeFileSync(
  join(here, '../../crates/dfo-sysb/data/swb-tutorials.json'),
  JSON.stringify({ groups: T.TUTORIAL_GROUPS.map((g) => [g.id, g.title]), tour: [...T.TUTORIAL_TOUR], pages: enhanced, classic }),
);

const c = sysbCases();
const keys = { Inventory: 'I', Run: 'Shift', Jump: '[', Crouch: ']', MoveForwards: 'W', Escape: '' };
const keyName = (a) => keys[a] ?? null;
const texts = [
  '', 'press {Inventory}', '{Run}{Jump}{Crouch} {Nope} {Escape}', '{bad-key} {A1} {} {Inv entory}', null,
  'A very long line that keeps on going so that it wraps more than once over the measure of the parchment here.',
  'one twoooooooooooooooooooooooooooooooooooooooooooooooooooooooooooooo three', 'word', 'a b', '   lots   of\tspace\n\nhere  ',
  'Thé ünïcode wörds — ‘quoted’ ok', 'aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn oooo end',
];
for (const t of texts) {
  c.add('fillKeys', [t, keys], T.fillKeys(t, keyName));
  c.add('fillKeys', [t, null], T.fillKeys(t));
  for (const w of [54, 10, 1, 0, 20, 52]) c.add('wrapTutorialText', [t, w], T.wrapTutorialText(t, w));
}
for (const [i, p] of T.TUTORIALS.entries()) {
  c.add('tutorialRows', [p.id, true, keys, 0, 0, 54], T.tutorialRows(p, { keyName }));
  c.add('tutorialRows', [p.id, true, null, 2, 5, 40 + (i % 20)], T.tutorialRows(p, { page: 2, pages: 5, width: 40 + (i % 20) }));
}
setPref('skin', 'classic');
for (const p of T.TUTORIALS) c.add('tutorialRows', [p.id, false, null, 1, 1, 54], T.tutorialRows(p, { page: 1, pages: 1 }));
setPref('skin', 'enhanced');
for (const g of [...T.TUTORIAL_GROUPS.map((g) => g.id), 'nope']) c.add('tutorialsIn', [g], T.tutorialsIn(g).map((p) => p.id));
for (const id of ['welcome', 'nope', '', 'sea']) c.add('tutorialById', [id], T.tutorialById(id)?.title ?? null);

// the shelf and the trigger: a seeded script of writes and asks
const ids = [...T.TUTORIALS.map((p) => p.id).slice(0, 12), 'nope', 'old-page'];
for (const seed of [1, 2, 3, 4]) {
  const r = mulberry32(seed);
  setPref(T.TUTORIALS_SEEN_PREF, null);
  setPref(T.TUTORIAL_POPUPS_PREF, true);
  T._resetTutorialTriggerForTests();
  const steps = [];
  let queued = [];
  for (let s = 0; s < 40; s++) {
    const op = Math.floor(r() * 9);
    const id = ids[Math.floor(r() * ids.length)];
    let ans;
    if (op === 0) ans = T.markTutorialsSeen([id, ids[Math.floor(r() * ids.length)]]);
    else if (op === 1) ans = T.markTutorialSeen(id);
    else if (op === 2) ans = (T.forgetTutorialsSeen(), null);
    else if (op === 3) ans = T.setTutorialPopups(r() < 0.6);
    else if (op === 4) ans = T.noteFirstUse(id, { after: s });
    else if (op === 5) {
      const on = r() < 0.7;
      ans = (T.setTutorialHandler(on ? (i, o) => (queued.push([i, o?.after ?? null]), true) : null), null);
    } else if (op === 6) ans = (setPref(T.TUTORIALS_SEEN_PREF, ['welcome', 'old', 7, 'movement']), null);
    else if (op === 7) ans = T.tutorialDue(id);
    else ans = T.isTutorialSeen(id);
    steps.push([op, id, ans, [...T.seenTutorials()], T.tutorialPopupsOn(), getPref(T.TUTORIALS_SEEN_PREF), queued]);
    queued = [];
  }
  c.add('shelf', [seed], steps);
}
console.log(`sysb swb_tutorials: ${c.write('swb_tutorials.json')} cases`);
