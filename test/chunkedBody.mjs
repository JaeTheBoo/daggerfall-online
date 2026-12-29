// A request body that arrives in chunks and so announces no length, as a stranger's upload does. Not a .test.js: a
// helper.

/** The chunk an upload is cut into, unless a test says another. */
export const CHUNK_BYTES = 64 * 1024;

/**
 * A body of `total` spaces in chunks of `chunkBytes`. `stats` counts the bytes its reader took and whether it let the
 * rest go. Every chunk is one array written over again, so a reader that keeps chunks and copies them late is found out.
 * @param {number} total @param {number} [chunkBytes]
 */
export function chunked(total, chunkBytes = CHUNK_BYTES) {
  const stats = { pulled: 0, letGo: false };
  const chunk = new Uint8Array(chunkBytes);
  const body = new ReadableStream(
    {
      pull(controller) {
        chunk.fill(0);
        if (stats.pulled >= total) return controller.close();
        const size = Math.min(chunkBytes, total - stats.pulled);
        stats.pulled += size;
        return controller.enqueue(chunk.fill(0x20).subarray(0, size));
      },
      cancel() {
        stats.letGo = true;
      },
    },
    { highWaterMark: 0 },
  );
  return { body, stats };
}

/** A POST to `url` whose body is `total` bytes in chunks, with what its reader took of it. @param {string} url @param {number} total @param {Record<string, string>} [headers] */
export function chunkedPost(url, total, headers = {}) {
  const { body, stats } = chunked(total);
  return { request: new Request(url, /** @type {any} */ ({ method: 'POST', headers, body, duplex: 'half' })), stats };
}
