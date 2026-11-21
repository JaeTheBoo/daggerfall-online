// The audit's small rule gaps against the Rust (crates/dfo-rulesp book_lines, work_words, marks_lines): a translation's
// book laid (src/ui/bookReader.js layoutLocalizedBookLines over src/formats/textRsc.js markupTokens), the work tab's
// pay and walled-writ words (src/ui/workTab.js paidText, writWalledText), and the Marks book's strike and find lines
// (src/net/marksBook.js createMarksBook's strikeLine, findLine) with the book's state before and after.
const src = '../../../src/';
const { layoutLocalizedBookLines } = await import(`${src}ui/bookReader.js`);
const { paidText, writWalledText } = await import(`${src}ui/workTab.js`);
const { createMarksBook } = await import(`${src}net/marksBook.js`);
const { rulespCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulespCases();
const rng = mulberry32(80);
const pick = (a) => a[Math.floor(rng() * a.length)];

const BITS = ['Hello', ' world', '[/center]', '[/left]', '[/font=4]', '[/font=x]', '[/color=ff8000]', '[/color=FF8000]', '[/color=12]',
  '[/scale=1.5]', '[/scale=-2]', '[/scale=.25]', '[/scale=3.]', '[/scale=x]', '[/image=a.png]', '[/image]', '[/pos:x=3,y=9]', '[/pos:x=3]',
  '[/newline]', '[/end]', '[/record]', '[/input]', '[/unknown]', '[/open', 'ü', 'é', '\n', '\n', '\n\n', '[', ']', '/', '[/font=12][/center]Title'];
for (let n = 0; n < 220; n++) {
  const s = Array.from({ length: Math.floor(rng() * 9) }, () => pick(BITS)).join('');
  add('book', [s], layoutLocalizedBookLines(s));
}
for (let n = 0; n < 40; n++) {
  const pay = pick([0, 1, 114, 2500, 1234567]), tax = pick([0, 0, 6, 1200]);
  add('paid', [pay, tax], paidText(pay, tax));
  const k = pick([1, 3, 1000, 25000]), mat = pick(['iron ore', 'Oak logs']);
  add('walled', [k, mat], writWalledText(k, mat));
}
const MARKS = () => pick([null, 7, [], {}, { struck: 5, balance: 120 }, { struck: 0, why: 'cap', balance: 300 }, { why: 'cap' }, { struck: 12 },
  { struck: 3, balance: 1.5 }, { combat: { earned: 40, max: 150 }, struck: 2, balance: 50 }, { combat: { earned: 'x' }, why: 'cap' }, { why: 'other', balance: 9 }]);
const FOUND = () => pick([null, 'x', {}, { struck: 4, balance: 80, today: { found: 2, max: 5 } }, { struck: 0, today: { found: 5, max: 5 } },
  { struck: 2.5, balance: 10 }, { struck: 6 }, { balance: 33, today: { found: 'n' } }]);
for (let n = 0; n < 160; n++) {
  const book = createMarksBook({ door: {}, store: null });
  // the state the lines meet: a balance and a day already read, or none
  if (rng() < 0.5) book.set(pick([10, 999]));
  const before = JSON.parse(JSON.stringify(book.state));
  const strike = rng() < 0.5;
  const arg = strike ? MARKS() : FOUND();
  const kind = strike ? pick(['gate', 'raid', 'serpent', 'eg', 'star']) : pick(['gather', 'pile', 'chest', 'corpse']);
  const line = strike ? book.strikeLine(arg, kind) : book.findLine(arg, kind);
  add(strike ? 'strike' : 'find', [before, arg, kind], [line, JSON.parse(JSON.stringify(book.state))]);
}
console.log(`h_gaps: ${write('h_gaps.json')} cases`);
