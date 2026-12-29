// @ts-check
// The one way a server reads an upload it has not yet decided to trust. A body sent in chunks announces no length, so
// a reader that waits for all of it holds whatever a stranger sends. This one stops at the most its door takes. It
// copies what arrives into one buffer, so a body cut into tiny chunks costs no more memory than a whole one.

/** The room the first bytes are read into; it doubles as they fill it. Most doors' whole body fits. */
const FIRST_ROOM_BYTES = 16 * 1024;

/**
 * A request's body, `max` bytes at most, or null past that. One that announces more is refused unread, and one that
 * runs past it as it arrives is let go there. The bytes have a buffer of their own, no longer than they are.
 * @param {Request} request @param {number} max
 * @returns {Promise<Uint8Array<ArrayBuffer> | null>}
 */
export async function bodyUpTo(request, max) {
  const announced = Number(request.headers.get('content-length'));
  if (Number.isFinite(announced) && announced > max) return null;
  if (!request.body) return new Uint8Array(0);
  const reader = request.body.getReader();
  let room = new Uint8Array(Math.min(max, FIRST_ROOM_BYTES));
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return room.slice(0, size);
    const grown = size + value.byteLength;
    if (grown > max) {
      // a sender already gone has nothing left to let go
      await reader.cancel().catch(() => {});
      return null;
    }
    if (grown > room.byteLength) {
      const wider = new Uint8Array(Math.min(max, Math.max(grown, 2 * room.byteLength)));
      wider.set(room.subarray(0, size));
      room = wider;
    }
    room.set(value, size);
    size = grown;
  }
}
