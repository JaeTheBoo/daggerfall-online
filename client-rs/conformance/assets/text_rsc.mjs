// TEXT.RSC through src/formats/textRsc.js (+ rscTable.js): for every record, its bytes, plain text, rows of each
// variant and tokens, read from the file alone ({table:null}) and with the carried Internal_RSC rows.
import { TextRsc, encodeRscRecord } from '../../../src/formats/textRsc.js';
import { INTERNAL_RSC, parseRscMarkup } from '../../../src/formats/rscTable.js';
import { fnv, readArena2 } from './_util.mjs';
import { canonHash } from './_canon.mjs';

function record(t, id) {
  const n = t.variantCount(id);
  const rows = [];
  const tokens = [];
  for (let v = 0; v < n; v++) {
    rows.push(t.linesById(id, v));
    tokens.push(t._variantTokens(id, v));
  }
  return { bytes: fnv(t.bytesById(id)), plain: canonHash(t.plainText(id)), variants: n, rows: canonHash(rows), tokens: canonHash(t.tokensById(id)), variantTokens: canonHash(tokens) };
}

export default function (arena2) {
  const bytes = readArena2(arena2, 'TEXT.RSC');
  const file = new TextRsc().load(bytes, { table: null });
  const ids = [...file._byId.keys()];
  const records = {};
  for (const id of ids) records[id] = record(file, id);
  let missing = 0;
  while (file.hasRecord(missing)) missing++;
  const withTable = new TextRsc().load(bytes);
  const table = {};
  for (const id of Object.keys(INTERNAL_RSC)) table[id] = { ...record(withTable, Number(id)), plainText: withTable.plainText(Number(id)) };
  const markup = ['a[/record]b', 'x[/center]y[/end]ignored', 'p[/pos:x=1,y=2]q[/font=3]r\nline', 'plain', '', 'é[/newline]ü'];
  return {
    recordCount: file.recordCount,
    ids,
    records,
    table,
    missing: { id: missing, bytes: file.bytesById(missing), plain: file.plainText(missing), variants: file.variantCount(missing) },
    markup: markup.map((s) => [s, parseRscMarkup(s)]),
    encode: [['a\nb', 'é~'], []].map((v) => [v, Array.from(encodeRscRecord(v))]),
  };
}
