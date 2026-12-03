// @ts-check
// A foe whose spawn grant is owed: a stand whose grant did not come in time, or a marked foe taken over from a player
// who left. Its member is asked for again, alone and waited for longer, and laid on the foe when it comes (grantHost.js
// stood). While a marked foe's grant is owed its page asks the game server for none of it (gsLedHost.js stand): an
// ask with no grant would be refused, and the foe would then wait out a refusal's doubling wait after its grant came.

/** How long one owed ask waits for its answer, ms, and how many are asked while none comes. */
export const GRANT_OWED_WAIT_MS = 5_000;
export const GRANT_OWED_TRIES = 3;

/** Whether a foe stands with a mark only a grant gives (net/standGrant.js standMark). @param {any} f */
export const markedFoe = (f) => {
  const e = f?.entity;
  return !!e && (e.eliteFoe === true || e.champion != null || !!e.raidLeader || !!e.staffBoss);
};

/**
 * `mint(kind)` asks the relay for one member of `kind`: a promise of `{ gr, i }`, `{ refused }` or null (no answer).
 * `stood(gr, i, f)` lays a member on its foe, and `live()` says whether the grant law is on for this page now.
 * @param {{ mint: (kind: string) => Promise<any>, stood: (gr: any, i: number, f: any) => void, live: () => boolean }} deps
 */
export function createGrantOwed({ mint, stood, live }) {
  /** Each foe's owed grants, by how many. @type {WeakMap<object, number>} */
  const due = new WeakMap();
  const owe = (/** @type {any} */ f) => {
    due.set(f, (due.get(f) ?? 0) + 1);
    f._grantDue = true;
  };
  const paid = (/** @type {any} */ f) => {
    const n = (due.get(f) ?? 1) - 1;
    if (n > 0) return void due.set(f, n);
    due.delete(f);
    f._grantDue = false;
  };
  return {
    owe,
    paid,
    /** Foe `f` stands with no member of `kind`: one is asked for, again while none comes, until it has one or dies. @param {any} f @param {unknown} kind */
    ask(f, kind) {
      if (!f || f._grant || typeof kind !== 'string' || !live()) return;
      const marked = markedFoe(f);
      if (marked) owe(f);
      const once = (/** @type {number} */ left) =>
        mint(kind).then((m) => {
          if (m && 'gr' in m && !f.dead && !f._grant) stood(m.gr, m.i, f);
          else if (m == null && left > 1 && !f.dead && !f._grant && live()) return once(left - 1);
          if (marked) paid(f);
        });
      void once(GRANT_OWED_TRIES);
    },
  };
}
