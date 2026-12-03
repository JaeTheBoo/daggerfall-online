// The desktop app's way back from a Discord sign-in (RFC 8252): a listener on a loopback port, which the account service
// sends the system browser to once Discord has answered, with the sign-in's state and its one-time pass in the query.
// A loopback address always names the computer that finished Discord's page, so a sign-in begun somewhere else sends
// its pass to nobody who began it. One listener a sign-in: it hears only the state it was told to expect, and closes
// once that comes, once it runs out, or when it is let go.
'use strict';

const http = require('node:http');

/** The path the account service sends the browser to (server-account/src/discordLogin.js BACK_RE). */
const BACK_PATH = '/discord';
/** How long one listener waits for its sign-in, ms: the service's own life for one. */
const BACK_WAIT_MS = 600_000;
const WORD_RE = /^[A-Za-z0-9_-]{32}$/;

/** The page the browser shows once it has been sent back. @param {string} words */
const pageOf = (words) =>
  `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Daggerfall Online</title></head><body style="margin:0;min-height:100vh;display:grid;place-items:center;background:#0e1116;color:#e6e1d6;font:16px/1.5 system-ui,sans-serif"><p>${words}</p></body></html>`;

/**
 * Opens one listener on 127.0.0.1: `{ back, expect, received, close }`. `back` is the address to hand the service,
 * `expect(state)` names the sign-in it may hear, and `received` resolves to `{ state, pass }` from that sign-in's
 * visit, or null once it runs out or is let go (`close`).
 * @param {{ waitMs?: number, createServer?: typeof http.createServer }} [opts]
 * @returns {Promise<{ back: string, expect: (state: string) => void, received: Promise<{ state: string, pass: string } | null>, close: () => void }>}
 */
function listenForDiscord({ waitMs = BACK_WAIT_MS, createServer = http.createServer } = {}) {
  return new Promise((ready, fail) => {
    /** @type {(value: { state: string, pass: string } | null) => void} */
    let settle = () => {};
    const received = new Promise((done) => { settle = done; });
    let expected = '';
    let timer = null;
    let over = false;
    const server = createServer((request, response) => {
      const url = new URL(request.url ?? '/', 'http://127.0.0.1');
      const state = url.searchParams.get('state') ?? '';
      const pass = url.searchParams.get('pass') ?? '';
      const ours = !over && request.method === 'GET' && url.pathname === BACK_PATH && !!expected && state === expected && WORD_RE.test(pass);
      response.writeHead(ours ? 200 : 404, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store', 'referrer-policy': 'no-referrer' });
      response.end(pageOf(ours ? 'Discord has answered. You can close this tab and go back to Daggerfall Online.' : 'There is no sign-in to finish here.'));
      if (ours) end({ state, pass });
    });
    /** @param {{ state: string, pass: string } | null} value */
    const end = (value) => {
      if (over) return;
      over = true;
      clearTimeout(timer);
      settle(value);
      server.close();
    };
    server.on('error', fail);
    server.listen(0, '127.0.0.1', () => {
      timer = setTimeout(() => end(null), waitMs);
      const address = server.address();
      const port = typeof address === 'object' && address ? address.port : 0;
      ready({ back: `http://127.0.0.1:${port}${BACK_PATH}`, expect: (state) => { expected = String(state ?? ''); }, received, close: () => end(null) });
    });
  });
}

module.exports = { BACK_PATH, BACK_WAIT_MS, listenForDiscord };
