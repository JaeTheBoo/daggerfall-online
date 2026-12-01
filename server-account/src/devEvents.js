// @ts-check
// THE TOYBOX'S EVENTS, THE SERVICE'S SIDE: a developer's own game session stages an invasion or a dragon attack at a
// city. The event is a staff event with its toybox fields (src/net/staffEvent/toyboxEvent.js), stored and audited as
// the Staff Panel's events are (staffEvents.js), then signed as a `sevent` order and pushed to the hub, which keeps it in
// its book and says it to every player online.
//
// A developer or a moderator alone (titles.js isDeveloper, isModerator). Every staging and every refusal after that check is a staff_audit row.
import { isDeveloper, isModerator } from './titles.js';
import { auditStatement } from './staff.js';
import { stageToyboxEvent, DEV_EVENT_ACT } from './toyboxStaging.js';

/** The route the game's session calls. */
export const DEV_EVENT_PATH = '/v1/dev/event';
/** The audit row's act (toyboxStaging.js), as this module has always named it. */
export { DEV_EVENT_ACT };
/** The refusals' statuses (any other is 400). */
export const DEV_EVENT_STATUS = Object.freeze({
  'not-developer': 403,
  'event-full': 409,
  'event-relay-old': 409,
  'event-relay': 503,
});

/**
 * STAGE ONE from the game's session: `{ kind: 'invasion'|'dragon', city: { rg, loc, px, py, nm }, family? }`. Answers
 * stageToyboxEvent's answer, or `not-developer` for an account that is neither a developer nor a moderator.
 * @param {any} ctx @param {any} me the session's player @param {any} env @param {any} body
 */
export async function devStageEvent(ctx, me, env, body) {
  const { db, nowS } = ctx;
  const dev = isDeveloper(me, env);
  if (!dev && !isModerator(me, env)) return { error: 'not-developer' };
  const role = dev ? 'admin' : 'moderator';
  const audit = (/** @type {object} */ detail, outcome = /** @type {'ok'|'failed'} */ ('ok')) =>
    auditStatement(db, nowS, { actor: me, role, act: DEV_EVENT_ACT, detail, outcome });
  return stageToyboxEvent(ctx, env, me, body, audit);
}
