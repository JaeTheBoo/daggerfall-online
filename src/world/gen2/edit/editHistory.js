// @ts-check
// WG2 UNDO AND REDO: the editor's documents are frozen values, so a step
// back is the document before - nothing is undone by hand, and nothing a later step changed can leak into an earlier
// one. A new change after an undo drops the steps that were undone. The stack keeps LIMIT steps.
export const LIMIT = 200;

/** @param {any} doc */
export const historyOf = (doc) => ({ past: [], now: doc, future: [] });
/** @param {{ past: any[], now: any, future: any[] }} history @param {any} doc */
export const commitEdit = (history, doc) => (doc === history.now ? history : { past: [...history.past, history.now].slice(-LIMIT), now: doc, future: [] });
/** @param {{ past: any[], now: any, future: any[] }} history */
export const undo = (history) => (history.past.length ? { past: history.past.slice(0, -1), now: history.past[history.past.length - 1], future: [history.now, ...history.future] } : history);
/** @param {{ past: any[], now: any, future: any[] }} history */
export const redo = (history) => (history.future.length ? { past: [...history.past, history.now], now: history.future[0], future: history.future.slice(1) } : history);
