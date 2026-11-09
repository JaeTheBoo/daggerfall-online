// AN HEIR'S BIRTH IS JUDGED AGAINST ITS REALM PARENT (server-account/src/realm.js realmParentOf, src/net/realm/
// birthClass.js). The heir's allowances - its parent's class whole, its blood, its Hearth - come from a parent the
// server holds: the account's realm character bound to the line and that parent at its birth (or by migration 0216),
// and that character's kept save. What the line's record says played a parent is never read. A founder, a founder's
// sibling and a member no bound parent bore are born under the plain law. The real Worker over the real migrations
// (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { freshSave, layRecord, recordOf } from '../realmSeat.mjs';
import { STOCK_CAREERS } from '../../src/net/realm/stockClassTable.js';
import { STAT_KEYS_ORDER, STAT_MAX_BONUS_ROLL, rollMaxHealthLevel1 } from '../../src/systems/chargen.js';
import { BLOOD_MAX } from '../../src/systems/legacy/legacyLaw.js';
import { FREE_EDIT_MAX } from '../../src/systems/customClass.js';
import { lawfulBirth, birthSkillsOf } from '../../tools/lib/lawfulBirth.mjs';

const FAM = 'fam-k1x2y3-abc123';
const FAM2 = 'fam-k1x2y3-abc999';
const line = (people, id = FAM) => ({ v: 1, id, surname: 'Hlaalu', model: 'bloodline', rev: 1, people });
const plain = (value) => JSON.parse(JSON.stringify(value));
const statsOf = (value) => Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, value]));
/** Twelve skills other than a class's own: a swap's lists (the shared newborn's own twelve). */
const SWAPPED_LISTS = { primarySkills: [0, 1, 2], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 9, 10, 11] };
/** The Burglar's career as builds before the class revision kept it: CLASS07's armour bits, 0x1ec0. */
const RAW_BURGLAR = { ...plain(STOCK_CAREERS[7]), weaponArmorShieldsBitfield: 0x1ec0 };
/** Every stat at the most a roll reaches plus BLOOD_MAX: lawful for an heir alone. */
const BLOODED = statsOf(FREE_EDIT_MAX + STAT_MAX_BONUS_ROLL + BLOOD_MAX);
/** A parent's kept stats that hand down BLOOD_MAX on every stat (legacyLaw.js bloodGift). */
const HIGH_BORN = statsOf(80);
/** The migration that binds the characters an older line names (server-account/migrations). */
const BIND_LINES = readFileSync(new URL('../../server-account/migrations/0216_bind_lines.sql', import.meta.url), 'utf8');

/** A newborn of `career` at `careerIndex`: the shared lawful birth, with that class's skills and health. */
const bornAs = (career, careerIndex, extra = {}) => {
  const health = rollMaxHealthLevel1(career);
  return { name: 'Heir', goldPieces: 100, items: [], ...lawfulBirth(), careerIndex, career, skills: birthSkillsOf(career), maxHealth: health, health, ...extra };
};
/** The shared newborn's own class, its stats at the most a roll and BLOOD_MAX reach. */
const blooded = () => ({ ...bornAs(lawfulBirth().career, 4), stats: BLOODED });

async function stand() {
  const service = await standService();
  const guest = await service.guest();
  const call = (path, body, secret = guest.secret) => service.call(path, body, secret);
  const put = async (id, lease, save, secret = guest.secret) => {
    const res = await service.fetch(`https://accounts.invalid/v1/realm/${id}/data`, {
      method: 'PUT', body: JSON.stringify(save), headers: { authorization: `Bearer ${secret}`, 'x-realm-lease': lease, 'x-realm-seq': '1' },
    });
    return { status: res.status, error: (await res.json().catch(() => null))?.error ?? null };
  };
  /** A realm character made (as `person` of `lineage`, when given) on the account `secret` opens, its first save
   *  landed, and `kept` laid over it: what it holds after play. */
  const played = async (name, person, kept, lineage = FAM, secret = guest.secret) => {
    const made = (await call('/v1/realm/create', person == null ? { name } : { name, lineage, person }, secret)).body;
    assert.equal((await put(made.id, made.lease, freshSave({ name, characterId: made.id }), secret)).status, 200, `${name}'s first save`);
    layRecord(service.env, made.id, { ...recordOf(service.env, made.id), ...kept });
    return made;
  };
  /** The person made (a row whose first save never landed is taken up again) and its first save asked. */
  const born = async (person, save, lineage = FAM) => {
    const made = (await call('/v1/realm/create', { name: 'Heir', lineage, person })).body;
    assert.ok(made?.id, `person ${person} is made`);
    return put(made.id, made.lease, { ...save, characterId: made.id });
  };
  /** The line and person the realm bound a character to. */
  const boundOf = (id) => {
    const row = service.env.DB._raw.prepare('SELECT lineage_id, person_id FROM realm_characters WHERE id = ?').get(id);
    return { line: row.lineage_id, person: row.person_id };
  };
  return { service, call, put, played, born, boundOf };
}

const REFUSED = { status: 403, error: 'realm-birth' };
const LANDED = { status: 200, error: null };

test('a founder with a line is born under the plain law: a swapped Sorcerer, stats at 88 and a custom class off its affinity are refused', async () => {
  const { call, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }]) });
  const sorcerer = { ...plain(STOCK_CAREERS[3]), ...SWAPPED_LISTS, swapped: true };
  assert.deepEqual(await born(1, bornAs(sorcerer, 3)), REFUSED, 'a swapped Sorcerer');
  assert.deepEqual(await born(1, blooded()), REFUSED, 'stats at 88');
  const wayfarer = lawfulBirth();
  assert.equal(wayfarer.careerIndex, 4, "the shared newborn's class is closest to the Healer");
  assert.deepEqual(await born(1, bornAs(wayfarer.career, 9)), REFUSED, 'a custom class at index 9');
  assert.deepEqual(await born(1, bornAs(wayfarer.career, 4)), LANDED, 'born as creation makes one');
});

test('a member no realm parent bore is born under the plain law: a parent never played, or played on another account', async () => {
  const { service, call, played, born } = await stand();
  const other = await service.guest();
  const sorcerer = { ...plain(STOCK_CAREERS[3]), ...SWAPPED_LISTS, swapped: true };
  // the other account's own line of that id, its person 4 played there
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 4 }]) }, other.secret);
  const theirs = await played('Stranger', 4, { careerIndex: 3, career: plain(sorcerer), stats: HIGH_BORN }, FAM, other.secret);
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }, { id: 3, parents: [4] }, { id: 4, characterId: theirs.id }]) });
  assert.deepEqual(await born(2, bornAs(sorcerer, 3)), REFUSED, 'a parent no realm character played');
  assert.deepEqual(await born(2, blooded()), REFUSED, 'and no blood');
  assert.deepEqual(await born(3, bornAs(sorcerer, 3)), REFUSED, "a parent another account's character plays in its own line of that id");
  assert.deepEqual(await born(3, blooded()), REFUSED, 'nor its blood');
});

test("a character the line names is no parent unless the realm bound it to that line and person: not the account's plain one, not another line's", async () => {
  const { call, played, born } = await stand();
  const sorcerer = { ...plain(STOCK_CAREERS[3]), ...SWAPPED_LISTS, swapped: true };
  const cee = await played('Cee', null, { careerIndex: 3, career: plain(sorcerer), stats: HIGH_BORN });
  await call('/v1/realm/lineage', { id: FAM2, record: line([{ id: 5 }], FAM2) });
  const theirs = await played('Other founder', 5, { stats: HIGH_BORN }, FAM2);
  await call('/v1/realm/lineage', {
    id: FAM,
    record: line([
      { id: 1 }, { id: 2, parents: [1] },
      { id: 5, characterId: cee.id }, { id: 6, parents: [5] },
      { id: 9, characterId: theirs.id }, { id: 7, parents: [9] },
    ]),
  });
  await played('Founder', 1, { stats: HIGH_BORN });
  assert.deepEqual(await born(6, blooded()), REFUSED, 'a plain character the line names: no blood');
  const other = { ...plain(STOCK_CAREERS[3]), primarySkills: [20, 21, 22], majorSkills: [23, 24, 25], minorSkills: [26, 27, 28, 29, 30, 31], swapped: true };
  assert.deepEqual(await born(6, bornAs(other, 3)), REFUSED, 'nor its swap');
  assert.deepEqual(await born(6, bornAs(sorcerer, 3)), REFUSED, 'nor its class');
  assert.deepEqual(await born(7, blooded()), REFUSED, "another line's founder the line names");
  assert.deepEqual(await born(2, blooded()), LANDED, "the bound founder's own heir");
});

test("the raw Burglar, swapped, is born to the heir of the parent who kept it - and the blood the parent's kept stats hand down", async () => {
  const { service, call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }, { id: 3 }]) });
  const swapped = { ...RAW_BURGLAR, ...SWAPPED_LISTS, swapped: true };
  const parent = await played('Parent', 1, { careerIndex: 7, career: plain(swapped), stats: statsOf(50) });
  assert.deepEqual(await born(3, bornAs(swapped, 7)), REFUSED, "the parent's sibling has no realm parent");
  assert.deepEqual(await born(2, bornAs(swapped, 7, { stats: BLOODED })), REFUSED, 'a parent of 50 hands down no blood');
  layRecord(service.env, parent.id, { ...recordOf(service.env, parent.id), stats: HIGH_BORN });
  assert.deepEqual(await born(2, bornAs(swapped, 7, { stats: BLOODED })), LANDED, 'a parent of 80 hands down BLOOD_MAX');
});

test('a ClassFile career at -1 is born to the heir at 0, the index the line records for it', async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }]) });
  await played('Parent', 1, { careerIndex: -1, career: plain(RAW_BURGLAR) });
  assert.deepEqual(await born(2, bornAs(RAW_BURGLAR, 7)), REFUSED, "at its name's index");
  assert.deepEqual(await born(2, bornAs(RAW_BURGLAR, 0)), LANDED);
});

test("an heir carries its parent's lists or ones its parent's swaps gave up, nothing else; a parent who never swapped holds it to its own", async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }, { id: 3 }, { id: 4, parents: [3] }]) });
  const { career } = lawfulBirth();   // a custom class at 9, off today's affinity, as an older build made it
  const handed = plain([career.primarySkills, career.majorSkills, career.minorSkills]);
  await played('Swapped since', 1, { careerIndex: 9, career: { ...plain(career), primarySkills: [12, 13, 14], swapped: true }, swappedFrom: [handed] });
  await played('Never swapped', 3, { careerIndex: 9, career: { ...plain(career), primarySkills: [12, 13, 14] } });
  assert.deepEqual(await born(4, bornAs(career, 9)), REFUSED, 'held to the lists its parent kept');
  assert.deepEqual(await born(2, bornAs(career, 9)), LANDED, 'the lists its parent gave up');
});

test("a bound parent's swap hands down only lists it held: a real heir with twelve other skills is refused", async () => {
  const { service, call, born, boundOf } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }]) });
  assert.deepEqual(await born(1, bornAs(lawfulBirth().career, 4)), LANDED, 'the founder');
  const founder = service.env.DB._raw.prepare('SELECT id FROM realm_characters WHERE lineage_id = ? AND person_id = 1').get(FAM).id;
  assert.deepEqual(boundOf(founder), { line: FAM, person: 1 });
  const sorcerer = plain(STOCK_CAREERS[3]);
  const first = { primarySkills: [20, 21, 22], majorSkills: [23, 24, 25], minorSkills: [26, 27, 28, 29, 30, 31] };
  const listsOf = (c) => [c.primarySkills, c.majorSkills, c.minorSkills];
  // swapped twice: the stock lists gave way to `first`, and `first` to SWAPPED_LISTS
  layRecord(service.env, founder, {
    ...recordOf(service.env, founder), careerIndex: 3, career: { ...sorcerer, ...SWAPPED_LISTS, swapped: true },
    swappedFrom: [listsOf(sorcerer), listsOf(first)],
  });
  const never = { primarySkills: [12, 13, 14], majorSkills: [15, 16, 17], minorSkills: [18, 19, 32, 33, 34, 0] };
  assert.deepEqual(await born(2, bornAs({ ...sorcerer, ...never, swapped: true }, 3)), REFUSED, 'lists the parent never held');
  assert.deepEqual(await born(2, bornAs({ ...sorcerer, ...first, swapped: true }, 3)), LANDED, 'lists its swap gave up');
});

test('an heir reads at most two parents, and none when the plain law takes its first save', async () => {
  const { service, call, born } = await stand();
  const parents = Array.from({ length: 3000 }, (_, i) => 1000 + i);
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 6, parents }, { id: 7, parents }]) });
  const db = service.env.DB;
  const prepare = db.prepare.bind(db);
  let reads = 0;
  db.prepare = (sql) => {
    if (/^SELECT obj FROM realm_characters WHERE .*lineage_id.*person_id/.test(sql)) reads++;
    return prepare(sql);
  };
  assert.deepEqual(await born(6, blooded()), REFUSED);
  assert.equal(reads, 2, 'the first two parents the line names');
  reads = 0;
  assert.deepEqual(await born(7, bornAs(lawfulBirth().career, 4)), LANDED);
  assert.equal(reads, 0, 'the plain law took it');
});

test("a line's parents that are not whole numbers are a bad request when the heir's law reads them; the plain law takes a lawful newborn", async () => {
  const { call, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 6, parents: [{}] }, { id: 7, parents: [1, 'x'] }, { id: 8, parents: [{}] }]) });
  const shape = { status: 400, error: 'lineage-parents' };
  assert.deepEqual(await born(6, blooded()), shape);
  assert.deepEqual(await born(7, blooded()), shape);
  assert.deepEqual(await born(8, bornAs(lawfulBirth().career, 4)), LANDED);
});

test("a fallen parent's tombstone keeps the save its heir is judged against", async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }]) });
  const swapped = { ...RAW_BURGLAR, ...SWAPPED_LISTS, swapped: true };
  const fallen = await played('Fallen', 1, { careerIndex: 7, career: plain(swapped), stats: HIGH_BORN });
  assert.equal((await call('/v1/realm/die', { id: fallen.id, lease: fallen.lease })).status, 200, 'the tombstone');
  assert.deepEqual(await born(2, bornAs(swapped, 7, { stats: BLOODED })), LANDED, "the fallen parent's heir");
});

test('migration 0216 binds an unbound character that exactly one stored person of its own account names, when no character holds that line and person', async () => {
  const { service, call, played, born, boundOf } = await stand();
  const raw = service.env.DB._raw;
  const swapped = { ...RAW_BURGLAR, ...SWAPPED_LISTS, swapped: true };
  const crossed = await played('Crossed', null, { careerIndex: 7, career: plain(swapped), stats: HIGH_BORN });
  raw.prepare('UPDATE realm_characters SET origin_id = ? WHERE id = ?').run('card-crossed', crossed.id);   // come through customs
  const twice = await played('Twice', null, {});
  const taken = await played('Taken', null, {});
  const doubled = await played('Doubled', null, {});
  const lone = await played('Lone', null, {});
  // fallen, so the account has room for the birth below: a tombstone holds no slot, and is bound as the living are
  raw.prepare("UPDATE realm_characters SET dead_at = 1, dead_why = 'fell' WHERE id IN (?, ?, ?, ?)").run(twice.id, taken.id, doubled.id, lone.id);
  await call('/v1/realm/lineage', {
    id: FAM,
    record: line([
      { id: 1, characterId: taken.id }, { id: 5, characterId: crossed.id }, { id: 6, parents: [5] },
      { id: 7, characterId: twice.id }, { id: 8, characterId: twice.id }, { id: 9, characterId: doubled.id }, { id: 9 },
    ]),
  });
  const founder = await played('Founder', 1, {});
  await call('/v1/realm/lineage', { id: FAM2, record: line([{ id: 2, characterId: founder.id }], FAM2) });   // a bound one named again
  const other = await service.guest();
  await service.call('/v1/realm/lineage', { id: FAM2, record: line([{ id: 3, characterId: lone.id }], FAM2) }, other.secret);
  assert.deepEqual(await born(6, bornAs(swapped, 7, { stats: BLOODED })), REFUSED, 'a customs character the line names, unbound');
  raw.exec(BIND_LINES);
  assert.deepEqual(boundOf(crossed.id), { line: FAM, person: 5 }, 'named by one person alone');
  assert.deepEqual(boundOf(founder.id), { line: FAM, person: 1 }, 'a birth binding stands');
  for (const [name, { id }] of Object.entries({ twice, taken, doubled, lone })) {
    assert.deepEqual(boundOf(id), { line: null, person: null }, `${name} stays unbound`);
  }
  assert.deepEqual(await born(6, bornAs(swapped, 7, { stats: BLOODED })), LANDED, "the customs parent's heir, once bound");
  raw.exec(BIND_LINES);
  assert.deepEqual(boundOf(crossed.id), { line: FAM, person: 5 }, 'asked again, nothing moves');
});
