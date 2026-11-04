// @ts-check
// WG2 PUBLISHING: a document's road to the world - draft (its author's alone), review (a reviewer and the validators
// read it), staging (a multiplayer-compatible world tries it) and published (a versioned world revision). Each step has
// its gate: a draft goes to review only clean; review to staging only approved by someone else; staging to published
// only when its staging checks passed and the change from the live publication was checked against the protected
// property and meets none (propertyGuard.js). Publication is atomic - every region's new print in one record - and a
// rollback is a new revision that publishes the one before, under the same check. History is never rewritten.
import { canonicalJson } from '../../../formats/worldData/worldDataJson.js';
import { fnv1a } from '../../../formats/fnv1a.js';

const NEXT = Object.freeze({ draft: 'review', review: 'staging', staging: 'published' });

/** A document's print. @param {any} doc */
export const docPrint = (doc) => fnv1a(new TextEncoder().encode(canonicalJson(doc))).toString(16).padStart(8, '0');

/** A history: its revisions, newest last. @returns {{ revisions: any[] }} */
export const newHistory = () => ({ revisions: [] });
/** The order a revision was last published in (each publication's log entry carries the next number), or 0. @param {any} rev */
const publishedSeq = (rev) => Math.max(0, ...rev.log.filter((e) => e.to === 'published').map((e) => e.seq ?? 0));
/** The number the history's next publication takes. @param {{ revisions: any[] }} history */
const nextSeq = (history) => 1 + Math.max(0, ...history.revisions.map(publishedSeq));

/** Save a draft: a new revision of the document. @param {{ revisions: any[] }} h @param {any} doc @param {{ author: string, note: string, at: string }} who */
export function saveDraft(h, doc, who) {
  const n = h.revisions.length + 1, parent = [...h.revisions].reverse().find((r) => r.state === 'published')?.n ?? 0;
  const rev = Object.freeze({ n, state: 'draft', doc, print: docPrint(doc), parent, author: who.author, note: who.note, at: who.at, log: Object.freeze([]) });
  return { revisions: [...h.revisions, rev] };
}

/**
 * Move a revision a step on, if its gate opens. `checks`: problems (validation's words), approver, staging (passed:
 * bool), property (propertyGuard's conflicts). Answers the new history or the reasons it may not move.
 * @param {{ revisions: any[] }} h @param {number} n @param {{ by: string, at: string, problems?: string[], staged?: boolean, conflicts?: any[] }} step
 */
export function advanceRevision(h, n, step) {
  const rev = h.revisions.find((r) => r.n === n);
  if (!rev) return { refused: ['no such revision'] };
  const to = NEXT[rev.state], why = [];
  if (!to) why.push(`a ${rev.state} revision goes no further`);
  if (rev.state === 'draft' && (step.problems ?? []).length) why.push(...(step.problems ?? []).map((p) => `invalid: ${p}`));
  if (rev.state === 'review' && step.by === rev.author) why.push('a revision is approved by someone other than its author');
  if (rev.state === 'staging' && !step.staged) why.push('its staging checks have not passed');
  if (rev.state === 'staging') why.push(...guarded(step.conflicts));
  // a revision is made over the publication live when it was drafted: published over another, it would undo that one
  if (to === 'published' && rev.parent !== (published(h)?.n ?? 0)) why.push(`made over #${rev.parent}, not the live #${published(h)?.n ?? 0}: draft it again from the live one`);
  if (why.length) return { refused: why };
  const entry = to === 'published' ? { from: rev.state, to, by: step.by, at: step.at, seq: nextSeq(h) } : { from: rev.state, to, by: step.by, at: step.at };
  const moved = Object.freeze({ ...rev, state: to, log: Object.freeze([...rev.log, entry]) });
  const revisions = h.revisions.map((r) => (r.n === n ? moved : to === 'published' && r.state === 'published' ? Object.freeze({ ...r, state: 'retired' }) : r));
  return { history: { revisions } };
}

/** The gate's words on a change's protected-property conflicts, one each. A change never checked is the caller's fault,
 *  not a conflict a designer resolves: it throws. @param {any[] | undefined} conflicts */
function guarded(conflicts) {
  if (!Array.isArray(conflicts)) throw new Error('wg2: a change published unchecked against the protected property');
  return conflicts.map((conflict) => `protected: ${conflict.why}`);
}

/** The live published revision, or null. @param {{ revisions: any[] }} h */
export const published = (h) => h.revisions.find((r) => r.state === 'published') ?? null;

/** The revision a rollback publishes again: the publication before the live one, in the order they were published,
 *  whatever their numbers; null with none. @param {{ revisions: any[] }} h */
export function rollbackTarget(h) {
  const live = published(h), liveSeq = live ? publishedSeq(live) : 0;
  return live ? h.revisions.filter((rev) => rev.state === 'retired' && publishedSeq(rev) > 0 && publishedSeq(rev) < liveSeq).sort((a, b) => publishedSeq(b) - publishedSeq(a))[0] ?? null : null;
}

/** Roll back: a new revision publishing the document of rollbackTarget's - straight to published, since it was
 *  published once - when `who.conflicts`, the change's from the live document back to that one, holds none.
 *  @param {{ revisions: any[] }} h @param {{ by: string, at: string, conflicts?: any[] }} who */
export function rollback(h, who) {
  const live = published(h), before = rollbackTarget(h);
  if (!live || !before) return { refused: ['nothing published before the live revision'] };
  const why = guarded(who.conflicts);
  if (why.length) return { refused: why };
  const n = h.revisions.length + 1;
  const rev = Object.freeze({ n, state: 'published', doc: before.doc, print: before.print, parent: live.n, author: who.by, note: `rollback to ${before.n}`, at: who.at, log: Object.freeze([{ from: 'rollback', to: 'published', by: who.by, at: who.at, seq: nextSeq(h) }]) });
  return { history: { revisions: [...h.revisions.map((r) => (r.n === live.n ? Object.freeze({ ...r, state: 'retired' }) : r)), rev] } };
}

/** What changed between two documents: each layer's operations added and removed (by their content). @param {any} a @param {any} b */
export function docDiff(a, b) {
  const out = [];
  const names = new Set([...(a?.layers ?? []).map((l) => l.name), ...(b?.layers ?? []).map((l) => l.name)]);
  for (const name of names) {
    const la = a?.layers.find((l) => l.name === name), lb = b?.layers.find((l) => l.name === name);
    const ka = (la?.ops ?? []).map(canonicalJson), kb = (lb?.ops ?? []).map(canonicalJson);
    const added = kb.filter((k) => !ka.includes(k)).map((k) => JSON.parse(k)), removed = ka.filter((k) => !kb.includes(k)).map((k) => JSON.parse(k));
    if (added.length || removed.length || !la || !lb) out.push({ layer: name, added, removed, layerAdded: !la, layerRemoved: !lb });
  }
  return out;
}
