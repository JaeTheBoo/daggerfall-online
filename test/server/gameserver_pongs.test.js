// A socket whose pongs stop (game-server/src/seatLag.js pingSeat), over real sockets: one that answers no ping for
// PONG_DEAD_MS is ended, so a line that is gone leaves its seat; one that answers, however late, stands.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocketServer, WebSocket } from 'ws';
import { pingSeat, PONG_DEAD_MS, LAG_PING_MS } from '../../game-server/src/seatLag.js';

/** A server socket and its client, the client answering pings by itself or not. */
async function pair(t, { autoPong = true } = {}) {
  const wss = new WebSocketServer({ port: 0, host: '127.0.0.1' });
  const served = new Promise((resolve) => wss.on('connection', resolve));
  await new Promise((r) => wss.on('listening', r));
  const client = new WebSocket(`ws://127.0.0.1:${wss.address().port}`, { autoPong });
  const ws = await served;
  t.after(() => {
    client.terminate();
    ws.terminate();
    wss.close();
  });
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  return { ws, client, closed };
}

test('pongs: a socket that answers no ping for the wait is ended and its seat told; one that answers stands', { timeout: 20_000 }, async (t) => {
  assert.ok(PONG_DEAD_MS >= 10 * LAG_PING_MS, 'a line stalled for some seconds is not ended');
  const silent = await pair(t, { autoPong: false });
  let dead = 0;
  const stop = pingSeat(silent.ws, () => {}, undefined, 50, 400, () => dead++);
  t.after(stop);
  const live = await pair(t);
  const lags = [];
  const stopLive = pingSeat(live.ws, (ms) => lags.push(ms), undefined, 50, 400, () => assert.fail('a socket that answers is not ended'));
  t.after(stopLive);
  assert.equal(await silent.closed, 1006, 'the silent socket was ended');
  assert.equal(dead, 1, 'and its seat told once');
  await new Promise((r) => setTimeout(r, 300));
  assert.equal(live.ws.readyState, WebSocket.OPEN, 'the socket that answers stands');
  assert.ok(lags.length > 3, 'and is measured');
});

test('pongs: a late pong, for a ping already followed by another, is an answer too', { timeout: 20_000 }, async (t) => {
  const slow = await pair(t, { autoPong: false });
  // the client answers each ping a while later, after the next has gone: no pong measures, but each says the line stands
  slow.client.on('ping', (data) => setTimeout(() => slow.client.readyState === WebSocket.OPEN && slow.client.pong(data), 120));
  let dead = 0;
  const stop = pingSeat(slow.ws, () => {}, undefined, 50, 400, () => dead++);
  t.after(stop);
  await new Promise((r) => setTimeout(r, 1200));
  assert.deepEqual([slow.ws.readyState, dead], [WebSocket.OPEN, 0], 'a slow line stands');
});
