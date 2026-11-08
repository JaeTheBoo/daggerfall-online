// @ts-check
// THE STAFF PANEL'S ITEM MAKER: Admins alone make (a Moderator is refused: making items is a developer's, toyboxLaw.js
// TOYBOX_DEV_ONLY's Create Item) one piece with the game's own maker (buildToyboxItem, held to
// the item law) and send it to a player's post (devToybox.js grantItem, audited 'toybox-give', door 'panel').
// /v1/staff/maker/catalogue {} -> the form's tables. /v1/staff/maker/make { to, spec, confirm?, note? } -> a preview that
// gives nothing, or with `confirm: true` the grant { ok, post, item, name, to, playing }. A refusal is { error } with the
// spec's own words, 'toybox-unlawful' and its `findings`, 'no-player', 'ambiguous', 'dev-target-guest' or 'body'.
import { buildToyboxItem } from '../../src/systems/toybox/toyboxItem.js';
import { toyboxMakerCatalogue } from '../../src/systems/toybox/toyboxMakerCatalogue.js';
import { displayName } from './accounts.js';
import { giveCatalogue } from './staffGive.js';
import { grantItem, targetOf } from './devToybox.js';

export const MAKER_ROUTES = Object.freeze(['/v1/staff/maker/catalogue', '/v1/staff/maker/make']);
/** The longest note an audit row keeps. */
export const MAKER_NOTE_MAX = 200;

/** The enchantments the maker offers, as the staff give desk lists them. */
const enchantsOf = () => {
  const { enchants, enchantMax } = giveCatalogue();
  return { enchants, enchantMax };
};

/**
 * @param {{ db: any, nowS: number, rand: (b: Uint8Array<ArrayBuffer>) => Uint8Array }} ctx @param {any} _env
 * @param {string} path @param {any} body @param {any} who the panel session @param {any} _audit
 */
export async function staffItemMaker(ctx, _env, path, body, who, _audit) {
  if (who.role !== 'admin') return { error: 'staff-admin' };
  if (path === '/v1/staff/maker/catalogue') return { ...toyboxMakerCatalogue(), ...enchantsOf() };
  if (body.confirm !== undefined && typeof body.confirm !== 'boolean') return { error: 'body' };
  if (body.note != null && typeof body.note !== 'string') return { error: 'body' };
  const note = typeof body.note === 'string' ? body.note.replace(/\s+/g, ' ').trim().slice(0, MAKER_NOTE_MAX) : '';
  if (body.confirm === true) {
    const granted = await grantItem(ctx, who.player, who.role, body, { door: 'panel', note, keyId: who.keyId ?? null });
    return 'error' in granted ? granted : { ...granted, name: granted.item.name ?? null };
  }
  const made = buildToyboxItem(body.spec, { rand: ctx.rand });
  if (!('item' in made)) return { error: made.error };
  const found = await targetOf(ctx.db, who.player, body.to);
  if (!('row' in found)) return found;
  return {
    ok: true,
    preview: true,
    name: made.item.name ?? null,
    item: made.item,
    findings: made.findings,
    lawful: made.findings.length === 0,
    cost: made.cost,
    power: made.power,
    to: { account: found.row.id, name: displayName(found.row), self: found.row.id === who.player.id },
  };
}
