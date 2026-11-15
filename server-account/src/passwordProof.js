// @ts-check
// A door behind a session that asks for the account's password again. A guess there is a guess at the password, so
// it spends the sign-in's own allowance: one password, one allowance, whichever door is tried.
import { overRate, clearRate } from './accounts.js';
import { verifyPassword } from './passwordPepper.js';

/**
 * Null when `password` is the account's, else the refusal: `rate` or `bad-login`. An account with no password has
 * none to prove, and is refused nothing. @param {any} ctx @param {any} player @param {unknown} password
 */
export async function passwordRefused(ctx, player, password) {
  if (!player?.password) return null;
  const bucket = `login:${player.handle_lc}`;
  if (await overRate(ctx, bucket)) return 'rate';
  if (!(await verifyPassword(password, player.password, { subtle: ctx.subtle }))) return 'bad-login';
  await clearRate(ctx, bucket);
  return null;
}
