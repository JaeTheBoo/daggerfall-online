// @ts-check
// The page's build at the game server's door. A page plays by the rules of the build it was loaded from, and a
// game server deployed with a build (GS_BUILD) keeps that build's rules alone: a page of another build is seated
// nowhere and told why, and loads the new build (ui/updateScreen.js pageOutdated). The tag is the page's own word,
// so it keeps out a page that is old, not one that was changed: the server's own rules answer that.

/** The close a game server gives the hello of a page of another build. */
export const CLOSE_OLD_PAGE = 4005;
/** Its reason, said in the close: at most 123 bytes. */
export const OLD_PAGE_WORD = 'this game is out of date: a new version is loading';

/** A build tag as a built page carries it (scripts/buildTag.mjs: the commit's short hash). @param {unknown} raw */
export const buildTagOk = (raw) => typeof raw === 'string' && /^[0-9a-f]{7,40}$/.test(raw);

/** A game server's build from its setting, or null: a server with none seats a page of any build. @param {unknown} raw */
export const pageBuildOf = (raw) => (buildTagOk(raw) ? /** @type {string} */ (raw) : null);

/**
 * Whether a page whose hello names `tag` is of `build`: one is the other's start, as git shortens a commit to as many
 * digits as its repository needs. Under no build, every page is.
 * @param {string | null} build @param {unknown} tag
 */
export function samePageBuild(build, tag) {
  if (!build) return true;
  if (!buildTagOk(tag)) return false;
  const t = /** @type {string} */ (tag);
  return build.startsWith(t) || t.startsWith(build);
}
