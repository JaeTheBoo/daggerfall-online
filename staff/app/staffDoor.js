// The Actions tab's staff session. It is opened at the service's game door with this browser's game sign-in, kept
// in the tab's own session storage so it ends with the tab, and sent as `x-staff-session` on each staff request.
// A session the service has ended is opened again once, so a member who idled past its 30 minutes is not stopped.
// The service asks the role again on every request; this module only carries the token.

/** The service's game door (server-account/src/staffGameDoor.js) and the header a staff request carries. */
export const GAME_DOOR_PATH = '/v1/staff/game-door';
export const STAFF_SESSION_HEADER = 'x-staff-session';
/** Where the tab keeps its staff session: session storage, so a closed tab forgets it. */
export const STAFF_TOKEN_KEY = 'dagger.staff.session';

/**
 * One POST of JSON to the service. Answers `{ ok: true, data, status }` or `{ ok: false, error, status }`; a request
 * that could not be made is `offline`. Never throws.
 * @param {{ fetch: typeof fetch, base: string, headers?: Record<string, string> }} io @param {string} path @param {object} body
 */
export async function postJson({ fetch, base, headers = {} }, path, body) {
  let response;
  try {
    response = await fetch(`${base}${path}`, {
      method: 'POST',
      headers: { accept: 'application/json', 'content-type': 'application/json', ...headers },
      body: JSON.stringify(body ?? {}),
    });
  } catch {
    return { ok: false, error: 'offline' };
  }
  let data = null;
  try {
    data = await response.json();
  } catch {
    data = null;
  }
  if (!response.ok) return { ok: false, error: typeof data?.error === 'string' ? data.error : 'server', status: response.status };
  if (!data || typeof data !== 'object') return { ok: false, error: 'offline', status: response.status };
  return { ok: true, data, status: response.status };
}

/** The staff session a tab kept, or null. A shape, not a truth: only the service says whether it holds. */
export function keptSession(tabStorage) {
  try {
    const kept = JSON.parse(tabStorage?.getItem?.(STAFF_TOKEN_KEY) ?? 'null');
    return typeof kept?.session === 'string' && kept.session ? kept : null;
  } catch {
    return null;
  }
}

/**
 * The tab's door to the staff routes.
 * @param {{
 *   fetch: typeof fetch, base: string, tabStorage: any,
 *   gameSession: () => ({ secret: string } | null),
 *   now?: () => number,
 *   mockAnswer?: (path: string, body: any) => any,
 * }} deps `mockAnswer` answers for the service while the page shows made-up numbers, and null otherwise
 */
export function createStaffDoor({ fetch, base, tabStorage, gameSession, now = () => Date.now(), mockAnswer = () => null }) {
  let held = keptSession(tabStorage);

  const keep = (session) => {
    held = session;
    try {
      if (session) tabStorage?.setItem?.(STAFF_TOKEN_KEY, JSON.stringify(session));
      else tabStorage?.removeItem?.(STAFF_TOKEN_KEY);
    } catch {
      // a tab that keeps nothing asks the door again on its next request
    }
  };

  /** The game door, asked with the game's own session. */
  async function open() {
    const mocked = mockAnswer(GAME_DOOR_PATH, {});
    if (mocked) {
      keep(mocked.data);
      return { ok: true, data: held };
    }
    const game = gameSession();
    if (!game?.secret) return { ok: false, error: 'auth', status: 401 };
    const answer = await postJson({ fetch, base, headers: { authorization: `Bearer ${game.secret}` } }, GAME_DOOR_PATH, {});
    if (!answer.ok) return answer;
    const { session, role, handle, owner, expiresAt } = answer.data;
    keep({ session, role, handle, owner: !!owner, expiresAt });
    return { ok: true, data: held };
  }

  const fresh = () => !!held && Number.isFinite(held.expiresAt) && held.expiresAt * 1000 > now();

  /** One staff request, the session opened first when the tab holds none that is still within its life. */
  async function call(path, body = {}) {
    const mocked = mockAnswer(path, body);
    if (mocked) return mocked;
    if (!fresh()) {
      const opened = await open();
      if (!opened.ok) return opened;
    }
    const send = () => postJson({ fetch, base, headers: { [STAFF_SESSION_HEADER]: held.session } }, path, body);
    let answer = await send();
    if (!answer.ok && answer.error === 'staff-session') {
      keep(null);
      const opened = await open();
      if (!opened.ok) return opened;
      answer = await send();
    }
    return answer;
  }

  /** Ends this tab's staff session at the service and forgets it here. */
  async function signOut() {
    const session = held?.session;
    keep(null);
    if (session && !mockAnswer('/v1/staff/logout', {})) await postJson({ fetch, base, headers: { [STAFF_SESSION_HEADER]: session } }, '/v1/staff/logout', {});
  }

  return { open, call, signOut, who: () => held };
}
