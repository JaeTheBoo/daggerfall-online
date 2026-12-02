// A death taken back, and it holds.
//   - the law (src/systems/legacy/revived.js): a death taken back is stamped `revived: [diedAt]`, and every copy that
//     meets the stamp drops THAT death with its remains row and its Succession - the client's merges and the realm's
//     write (legacy.js putLineage) alike;
//   - over the real death: the repo's own putLineage and realmDie write it, the law stamps the stored copy, and a
//     stale device's copy written after it never kills her again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { d1 } from '../../accountDb.mjs';
import { putLineage, realmDie } from '../../../server-account/src/legacy.js';
import { revivedOf, stampRevived, dropRevived, takeRevived } from '../../../src/systems/legacy/revived.js';
import { mergeFacts } from '../../../src/systems/legacy/store.js';
import { mergeLines } from '../../../src/systems/legacy/realmLine.js';
import { readFamily } from '../../../src/systems/legacy/family.js';
import { mergeFamily } from '../../../src/scenes/legacyHost.js';

const P = 'p0123456789abcdef0123456789abcde';
const F = `r${'f'.repeat(20)}`, H = `r${'e'.repeat(20)}`;
const LID = 'fam-abc-abcdef';
const DIED_AT = 999;
const DEAD_S = Date.parse('2026-10-13T18:00:00Z') / 1000;

/** The line as the device writes it: Ysolde (F) the founder; dead of her years in Wayrest; then her heir Tlist (H). */
const fam = (rev, { died = false, heir = false, revived = false } = {}) => ({
  v: 1, id: LID, rev, surname: 'Hlaalu', model: 'enduring', nextId: heir ? 2 : 1, currentId: heir ? 1 : 0,
  people: [
    { id: 0, kind: 'member', given: 'Ysolde', characterId: F, parents: [], children: heir ? [1] : [], toll: 50, born: 1,
      ...(died ? { died: { at: DIED_AT, cause: 'years', place: { mode: 'dungeon', region: 'Wayrest', loc: 'Wayrest' }, by: null } } : {}),
      ...(revived ? { revived: [DIED_AT] } : {}) },
    ...(heir ? [{ id: 1, kind: 'member', given: 'Tlist', characterId: H, parents: [0], children: [], born: 1000 }] : []),
  ],
  remains: died ? [{ id: 'r0', of: 0, name: 'Ysolde Hlaalu', items: [], state: 'lying', by: null, at: DIED_AT }] : [],
  pending: died && !heir ? { fallenId: 0, at: DIED_AT, estate: 3000, bequest: [] } : null,
  houses: [{ regionIndex: 17, mapId: 4242, buildingKey: 7, location: 'Wayrest', by: heir && died ? 1 : 0, ...(heir && died ? { from: 0 } : {}) }],
});

// ── THE LAW ─────────────────────────────────────────────────────────────

test('REVIVE: a stamp drops THAT death - its remains row and its Succession with it - and no other: a later death, another member\'s, another line\'s remains stand (mutants: every death dropped; the remains kept; the Succession kept)', () => {
  const f = fam(3, { died: true });
  f.people.push({ id: 5, kind: 'member', given: 'Old', died: { at: 10, cause: 'years' }, parents: [], children: [] });
  f.remains.push({ id: 'r5', of: 5, at: 10, state: 'lying' });
  assert.equal(dropRevived(f), false, 'nothing stamped, nothing dropped');
  stampRevived(f.people[0], DIED_AT);
  stampRevived(f.people[0], DIED_AT);
  assert.deepEqual(revivedOf(f.people[0]), [DIED_AT], 'a stamp twice is one stamp');
  assert.equal(dropRevived(f), true);
  assert.equal(f.people[0].died, null);
  assert.deepEqual(f.remains.map((r) => r.id), ['r5'], 'her remains go, another\'s stay');
  assert.equal(f.pending, null);
  assert.ok(f.people[1].died, 'another member\'s death stands');
  const later = fam(3, { died: true, revived: true });
  later.people[0].died.at = DIED_AT + 500;
  later.remains[0].at = DIED_AT + 500; later.pending.at = DIED_AT + 500;
  assert.equal(dropRevived(later), false, 'a LATER death is another `at`, and stands');
  assert.ok(later.people[0].died && later.remains.length === 1 && later.pending);
});

test('REVIVE: every merge hears the stamp, whichever copy carries it and whichever is the base - a stale copy\'s death, remains and Succession are never taken back in (mutants: mergeFacts deaf; mergeFamily deaf with the store the base; readFamily drops the stamp)', () => {
  const stamped = fam(150, { heir: true, revived: true });
  const stale = fam(3, { died: true, heir: true });
  // the device's pull, both rev orders (realmLine.js mergeLines)
  for (const [a, b] of [[stale, stamped], [stamped, stale]]) {
    const kept = mergeLines(JSON.parse(JSON.stringify(a)), JSON.parse(JSON.stringify(b)));
    assert.equal(kept.people[0].died, null, 'the pull killed her again');
    assert.deepEqual(revivedOf(kept.people[0]), [DIED_AT]);
    assert.equal(kept.remains.length, 0);
  }
  // mergeFacts straight: the stamped copy the base, the stale one taken in
  const m = readFamily(JSON.parse(JSON.stringify(stamped)));
  mergeFacts(m, readFamily(JSON.parse(JSON.stringify(stale))));
  assert.equal(m.people[0].died, null);
  assert.equal(m.pending ?? null, null, 'the stale copy\'s Succession was taken in');
  // a stale STORE the base (the higher rev), the revived member's own save stamped: loading her plays her
  const store = readFamily(fam(200, { died: true, heir: true }));
  const save = readFamily(fam(1, { revived: true }));
  const loaded = mergeFamily(store, save, F);
  assert.equal(loaded.people.find((p) => p.characterId === F).died, null, 'her own save loaded her as the past');
  assert.deepEqual(readFamily(stamped).people[0].revived, [DIED_AT], 'the family reader dropped the stamp');
  assert.equal(takeRevived(null, stamped), false);
});

// ── THE REALM, OVER THE REAL DEATH ───────────────────────────────────

/** The death as the game writes it: the device's lineage write and the tab's die, then the heir born into the line. */
async function theDeath() {
  const db = d1();
  const raw = db._raw;
  raw.prepare('INSERT INTO players (id, handle, handle_lc, guest_name, created_at, last_seen, password) VALUES (?, ?, ?, ?, 0, 0, ?)').run(P, 'TheHalfinStream', 'thehalfinstream', 'TheHalfinStream', 'x');
  const rc = (id, person, lease, created = 0) => raw.prepare('INSERT INTO realm_characters (id, player, name, seq, bytes, lease, lease_at, created_at, updated_at, obj, lineage_id, person_id) VALUES (?, ?, ?, 5, 100, ?, 0, ?, 0, ?, ?, ?)')
    .run(id, P, id === F ? 'Ysolde' : id, lease, created, `realm/${P}/${id}/5-aaaa`, LID, person);
  const LEASE = 'a'.repeat(32);
  rc(F, 0, LEASE);
  assert.ok((await putLineage({ db, nowS: DEAD_S - 3600 }, P, { id: LID, record: fam(1) })).ok);
  assert.ok((await putLineage({ db, nowS: DEAD_S }, P, { id: LID, record: fam(2, { died: true }), base: 1 })).ok);
  assert.ok((await realmDie({ db, nowS: DEAD_S }, P, { id: F, lease: LEASE, why: 'fell' })).ok);
  rc(H, 1, 'b'.repeat(32), DEAD_S + 60);
  assert.ok((await putLineage({ db, nowS: DEAD_S + 60 }, P, { id: LID, record: fam(3, { died: true, heir: true }), base: 2 })).ok);
  assert.notEqual(raw.prepare('SELECT dead_at FROM realm_characters WHERE id = ?').get(F).dead_at, null, 'the death never entombed her');
  return { db, raw };
}

/** The revival on the stored copy: her death stamped and dropped by the law, the line's rev past every copy's, and her
 *  tombstone cleared. Answers the line's rev. */
function revive(raw) {
  const line = raw.prepare('SELECT rev, record FROM lineages WHERE id = ?').get(LID);
  const record = JSON.parse(line.record);
  stampRevived(record.people.find((p) => p.id === 0), DIED_AT);
  dropRevived(record);
  record.rev = line.rev + 100;
  raw.prepare('UPDATE lineages SET rev = ?, record = ? WHERE id = ?').run(record.rev, JSON.stringify(record), LID);
  raw.prepare('UPDATE realm_characters SET dead_at = NULL, dead_why = NULL, lease = NULL WHERE id = ?').run(F);
  return record.rev;
}

test('REVIVE: and it HOLDS - a stale device\'s copy (the death in it) written after the revival stores no death and entombs nobody; a LATER real death is a death (mutants: putLineage deaf to the stored stamp)', async () => {
  const { db, raw } = await theDeath();
  const rev = revive(raw);
  // the stale device writes its copy on the stored base (a pull read the rev, never the stamp - an older build's)
  const stale = fam(rev + 1, { died: true, heir: true });
  const w = await putLineage({ db, nowS: DEAD_S + 90000 }, P, { id: LID, record: stale, base: rev });
  assert.ok(w.ok);
  const stored = JSON.parse(raw.prepare('SELECT record FROM lineages WHERE id = ?').get(LID).record);
  assert.equal(stored.people[0].died, null, 'the stale copy stored the death again');
  assert.deepEqual(stored.remains, []);
  assert.equal(raw.prepare('SELECT dead_at FROM realm_characters WHERE id = ?').get(F).dead_at, null, 'the stale copy entombed her again');
  // a LATER death - her years are spent - is a death, and the realm entombs her for it
  const lease = 'c'.repeat(32);
  raw.prepare('UPDATE realm_characters SET lease = ? WHERE id = ?').run(lease, F);
  const later = JSON.parse(JSON.stringify(stored));
  later.rev = rev + 2;
  later.people[0].died = { at: DIED_AT + 700, cause: 'years', place: null, by: null };
  assert.ok((await putLineage({ db, nowS: DEAD_S + 99999 }, P, { id: LID, record: later, base: rev + 1 })).ok);
  assert.notEqual(raw.prepare('SELECT dead_at FROM realm_characters WHERE id = ?').get(F).dead_at, null, 'a later death was taken back too');
});
