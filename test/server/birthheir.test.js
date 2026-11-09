// AN HEIR'S BIRTH IS JUDGED AGAINST ITS REALM PARENT (server-account/src/realm.js realmParentOf, src/net/realm/
// birthClass.js). The heir's allowances - its parent's class whole, its blood, its Hearth - come from a parent the
// server holds: the account's realm character that played a parent the line names, and that character's kept save.
// A founder, a founder's sibling and a member no realm parent bore are born under the plain law, whatever the line
// says. The real Worker over the real migrations (test/accountDb.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { freshSave, layRecord, recordOf, seatRealm } from '../realmSeat.mjs';
import { STOCK_CAREERS } from '../../src/net/realm/stockClassTable.js';
import { STAT_KEYS_ORDER, STAT_MAX_BONUS_ROLL, rollMaxHealthLevel1 } from '../../src/systems/chargen.js';
import { BLOOD_MAX } from '../../src/systems/legacy/legacyLaw.js';
import { FREE_EDIT_MAX } from '../../src/systems/customClass.js';
import { lawfulBirth, birthSkillsOf } from '../../tools/lib/lawfulBirth.mjs';

const FAM = 'fam-k1x2y3-abc123';
const line = (people) => ({ v: 1, id: FAM, surname: 'Hlaalu', model: 'bloodline', rev: 1, people });
const plain = (value) => JSON.parse(JSON.stringify(value));
/** Twelve skills other than a class's own: a swap's lists (the shared newborn's own twelve). */
const SWAPPED_LISTS = { primarySkills: [0, 1, 2], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 9, 10, 11] };
/** The Burglar's career as builds before the class revision kept it: CLASS07's armour bits, 0x1ec0. */
const RAW_BURGLAR = { ...plain(STOCK_CAREERS[7]), weaponArmorShieldsBitfield: 0x1ec0 };
/** Every stat at the most a roll reaches plus BLOOD_MAX: lawful for an heir alone. */
const BLOODED = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, FREE_EDIT_MAX + STAT_MAX_BONUS_ROLL + BLOOD_MAX]));

/** A newborn of `career` at `careerIndex`: the shared lawful birth, with that class's skills and health. */
const bornAs = (career, careerIndex, extra = {}) => {
  const health = rollMaxHealthLevel1(career);
  return { name: 'Heir', goldPieces: 100, items: [], ...lawfulBirth(), careerIndex, career, skills: birthSkillsOf(career), maxHealth: health, health, ...extra };
};

async function stand() {
  const service = await standService();
  const guest = await service.guest();
  const call = (path, body) => service.call(path, body, guest.secret);
  const put = async (id, lease, save) => {
    const res = await service.fetch(`https://accounts.invalid/v1/realm/${id}/data`, {
      method: 'PUT', body: JSON.stringify(save), headers: { authorization: `Bearer ${guest.secret}`, 'x-realm-lease': lease, 'x-realm-seq': '1' },
    });
    return { status: res.status, error: (await res.json().catch(() => null))?.error ?? null };
  };
  /** A realm character made (as `person` of the line, when given), its first save landed, and `kept` laid over it:
   *  what it holds after play. */
  const played = async (name, person, kept) => {
    const made = (await call('/v1/realm/create', person == null ? { name } : { name, lineage: FAM, person })).body;
    assert.equal((await put(made.id, made.lease, freshSave({ name, characterId: made.id }))).status, 200, `${name}'s first save`);
    layRecord(service.env, made.id, { ...recordOf(service.env, made.id), ...kept });
    return made;
  };
  /** The person made (a row whose first save never landed is taken up again) and its first save asked. */
  const born = async (person, save) => {
    const made = (await call('/v1/realm/create', { name: 'Heir', lineage: FAM, person })).body;
    assert.ok(made?.id, `person ${person} is made`);
    return put(made.id, made.lease, { ...save, characterId: made.id });
  };
  return { service, call, put, played, born };
}

const REFUSED = { status: 403, error: 'realm-birth' };
const LANDED = { status: 200, error: null };

test('a founder with a line is born under the plain law: a swapped Sorcerer, stats at 88 and a custom class off its affinity are refused', async () => {
  const { call, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }]) });
  const sorcerer = { ...plain(STOCK_CAREERS[3]), ...SWAPPED_LISTS, swapped: true };
  assert.deepEqual(await born(1, bornAs(sorcerer, 3)), REFUSED, 'a swapped Sorcerer');
  assert.deepEqual(await born(1, { ...bornAs(lawfulBirth().career, 4), stats: BLOODED }), REFUSED, 'stats at 88');
  const wayfarer = lawfulBirth();
  assert.equal(wayfarer.careerIndex, 4, "the shared newborn's class is closest to the Healer");
  assert.deepEqual(await born(1, bornAs(wayfarer.career, 9)), REFUSED, 'a custom class at index 9');
  assert.deepEqual(await born(1, bornAs(wayfarer.career, 4)), LANDED, 'born as creation makes one');
});

test('a member no realm parent bore is born under the plain law: a parent never played, or played on another account', async () => {
  const { service, call, born } = await stand();
  const other = await service.guest();
  const theirs = await seatRealm(service.env, other.secret, 'Stranger', { ...freshSave(), careerIndex: 3, career: { ...plain(STOCK_CAREERS[3]), ...SWAPPED_LISTS, swapped: true } });
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }, { id: 3, parents: [4] }, { id: 4, characterId: theirs.id }]) });
  const sorcerer = { ...plain(STOCK_CAREERS[3]), ...SWAPPED_LISTS, swapped: true };
  assert.deepEqual(await born(2, bornAs(sorcerer, 3)), REFUSED, 'a parent no realm character played');
  assert.deepEqual(await born(2, { ...bornAs(lawfulBirth().career, 4), stats: BLOODED }), REFUSED, 'and no blood');
  assert.deepEqual(await born(3, bornAs(sorcerer, 3)), REFUSED, "a parent named by another account's character");
});

test("the raw Burglar, swapped, is born to the heir of the parent who kept it - its blood with it", async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }, { id: 3 }]) });
  const swapped = { ...RAW_BURGLAR, ...SWAPPED_LISTS, swapped: true };
  await played('Parent', 1, { careerIndex: 7, career: plain(swapped) });
  assert.deepEqual(await born(3, bornAs(swapped, 7)), REFUSED, "the parent's sibling has no realm parent");
  assert.deepEqual(await born(2, bornAs(swapped, 7, { stats: BLOODED })), LANDED, 'the heir');
});

test('a ClassFile career at -1 is born to the heir at 0, the index the line records for it', async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }]) });
  await played('Parent', 1, { careerIndex: -1, career: plain(RAW_BURGLAR) });
  assert.deepEqual(await born(2, bornAs(RAW_BURGLAR, 7)), REFUSED, "at its name's index");
  assert.deepEqual(await born(2, bornAs(RAW_BURGLAR, 0)), LANDED);
});

test('a parent who swapped after the heir was recorded holds no list against it; one who never swapped does', async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }, { id: 3 }, { id: 4, parents: [3] }]) });
  const { career } = lawfulBirth();   // a custom class at 9, off today's affinity, as an older build made it
  await played('Swapped since', 1, { careerIndex: 9, career: { ...plain(career), primarySkills: [12, 13, 14], swapped: true } });
  await played('Never swapped', 3, { careerIndex: 9, career: { ...plain(career), primarySkills: [12, 13, 14] } });
  assert.deepEqual(await born(4, bornAs(career, 9)), REFUSED, 'held to the lists its parent kept');
  assert.deepEqual(await born(2, bornAs(career, 9)), LANDED, 'the lists it was handed');
});

test("a fallen parent's tombstone keeps the save its heir is judged against; a parent come through customs is found by its realm id", async () => {
  const { call, played, born } = await stand();
  await call('/v1/realm/lineage', { id: FAM, record: line([{ id: 1 }, { id: 2, parents: [1] }]) });
  const swapped = { ...RAW_BURGLAR, ...SWAPPED_LISTS, swapped: true };
  const fallen = await played('Fallen', 1, { careerIndex: 7, career: plain(swapped) });
  assert.equal((await call('/v1/realm/die', { id: fallen.id, lease: fallen.lease })).status, 200, 'the tombstone');
  assert.deepEqual(await born(2, bornAs(swapped, 7)), LANDED, "the fallen parent's heir");
  // customs binds no line: the line names its character by the realm's id
  const crossed = await played('Crossed', null, { careerIndex: 7, career: plain(swapped) });
  await call('/v1/realm/lineage', { id: FAM, record: { ...line([{ id: 1 }, { id: 2, parents: [1] }, { id: 5, characterId: crossed.id }, { id: 6, parents: [5] }]), rev: 2 }, base: 1 });
  assert.deepEqual(await born(6, bornAs(swapped, 7)), LANDED, "the customs parent's heir");
});
