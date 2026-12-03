// @ts-check
// The game server's read of the chapter sheet. Its judge prices a hall's training and spells by the sheet a page reads
// (npcChapters.js chapterSheetRead), so the page's price and the judge's agree. The ask is proven by the game server's
// signature with its grant key (src/net/gsChaptersLaw.js), never a session. The switch decides as it does for a page:
// shut, the judge prices every hall as DFU's; a developer's alone, the judge takes DFU's price or the sheet's.
import { openGsChapters } from '../../src/net/gsChaptersLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { chaptersSwitchOf } from '../../src/net/npcChapterLaw.js';
import { grantKeyOf, GS_GRANT_STATUS } from './gsGrants.js';
import { chapterSheetRead } from './npcChapters.js';

/** The status each refusal answers with: the grant door's, and the Chapters shut. */
export const GS_CHAPTERS_STATUS = Object.freeze({ ...GS_GRANT_STATUS, 'chapters-closed': 403 });

/**
 * The sheet for the game server's ask `bytes`, signed `sig`: `{ week, chapters, dev? }`, `dev` while the Chapters are
 * a developer's alone, or `{ error }` (GS_CHAPTERS_STATUS).
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes @param {unknown} sig
 */
export async function gsChapterSheet(ctx, env, bytes, sig) {
  const opened = await openGsChapters(bytes, sig, await grantKeyOf(env, ctx.subtle), {
    subtle: ctx.subtle,
    nowMs: ctx.nowS * 1000,
    audience: gsGrantAudienceOf(env),
  });
  if ('error' in opened) return opened;
  const open = chaptersSwitchOf(env?.CHAPTERS_OPEN);
  if (open === 'off') return { error: 'chapters-closed' };
  const sheet = await chapterSheetRead(ctx, env);
  return open === 'dev' ? { ...sheet, dev: true } : sheet;
}
