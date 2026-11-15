// @ts-check
// A release's patch notes, read into plain parts and drawn as elements. The notes are text the service stored; no
// part of them is ever set as markup, so nothing in a note can run on the page.

/**
 * @typedef {{ kind: 'title'|'head'|'item'|'para', text: string }} NewsPart
 */

const HEADING = /^ {0,3}(#{1,6})[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*$/;
const ITEM = /^ {0,3}[-*+][ \t]+(.*)$/;
const NOTES_TITLE = /^patch[ \t-]?notes\b[ \t]*[:\-]?[ \t]*(.*)$/i;

/** The longest line of a note that is read: past it a line is cut, so no line can hold a page still. */
export const NEWS_LINE_MAX = 2000;

/** A markdown link as its words alone: the page sends nobody anywhere a note names. @param {string} text */
const plainLinks = (text) => text.slice(0, NEWS_LINE_MAX).replace(/\[([^\]]*)\]\([^)]*\)/g, '$1');

/**
 * The notes as parts, in order: a `title` for each top heading (a "Patch Notes: X" heading is its X), a `head` for a
 * heading under one, an `item` for a list line, a `para` for anything else. Blank lines part paragraphs.
 * @param {unknown} notes @returns {NewsPart[]}
 */
export function newsParts(notes) {
  /** @type {NewsPart[]} */
  const parts = [];
  let para = '';
  const close = () => {
    if (para) parts.push({ kind: 'para', text: para });
    para = '';
  };
  for (const raw of String(notes ?? '').replace(/\r\n?/g, '\n').split('\n')) {
    const line = plainLinks(raw);
    const heading = HEADING.exec(line);
    if (heading) {
      close();
      const text = heading[2].trim();
      if (heading[1].length === 1) {
        const named = NOTES_TITLE.exec(text);
        const title = named ? named[1].trim() : text;
        if (title) parts.push({ kind: 'title', text: title });
      } else if (text) parts.push({ kind: 'head', text });
      continue;
    }
    const item = ITEM.exec(line);
    if (item) {
      close();
      if (item[1].trim()) parts.push({ kind: 'item', text: item[1].trim() });
      continue;
    }
    if (!line.trim()) {
      close();
      continue;
    }
    para = para ? `${para} ${line.trim()}` : line.trim();
  }
  close();
  return parts;
}

/** A line's words with its `**strong**` and `` `code` `` runs marked: `[{ text, strong?, code? }]`. @param {string} text */
export function newsRuns(text) {
  const runs = [];
  let last = 0;
  for (const found of text.matchAll(/\*\*([^*]+)\*\*|`([^`]+)`/g)) {
    if (found.index > last) runs.push({ text: text.slice(last, found.index) });
    if (found[1] != null) runs.push({ text: found[1], strong: true });
    else runs.push({ text: found[2], code: true });
    last = found.index + found[0].length;
  }
  if (last < text.length) runs.push({ text: text.slice(last) });
  return runs;
}

/** A line as nodes: text, with strong and code elements for its marked runs. @param {any} doc @param {any} into @param {string} text */
function drawLine(doc, into, text) {
  for (const run of newsRuns(text)) {
    if (!run.strong && !run.code) {
      into.append(doc.createTextNode(run.text));
      continue;
    }
    const mark = doc.createElement(run.strong ? 'strong' : 'code');
    mark.textContent = run.text;
    into.append(mark);
  }
}

/**
 * Draw parts into an element. `limit` cuts a long post to its first lines for a card; `headTag` and `titleTag` set
 * the levels of its headings.
 * @param {any} doc @param {any} into @param {NewsPart[]} parts
 * @param {{ limit?: number, titleTag?: string, headTag?: string }} [how] @returns {number} the parts drawn
 */
export function drawNews(doc, into, parts, { limit = Infinity, titleTag = 'h3', headTag = 'h4' } = {}) {
  let list = null;
  let drawn = 0;
  for (const part of parts) {
    if (drawn >= limit) break;
    if (part.kind === 'item') {
      if (!list) {
        list = doc.createElement('ul');
        into.append(list);
      }
      const item = doc.createElement('li');
      drawLine(doc, item, part.text);
      list.append(item);
    } else {
      list = null;
      const node = doc.createElement(part.kind === 'title' ? titleTag : part.kind === 'head' ? headTag : 'p');
      drawLine(doc, node, part.text);
      into.append(node);
    }
    drawn += 1;
  }
  return drawn;
}
