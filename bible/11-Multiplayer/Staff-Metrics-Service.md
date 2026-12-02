# Staff metrics: the account service's part

The game server and the relay's homes each count what they do and tell the account service once a minute. The
service keeps what they tell and serves it to its admins, for the staff's metrics page. This page is the service's
part: the two doors, the tables, the sweep and the reads. The shapes both sides hold a batch to are
`src/net/metricsLaw.js`; how a batch travels is `src/net/gsMetricsLaw.js`. It is staff work: no player patch notes
describe it.

## How it works

**The switch.** All of it is off unless `STAFF_METRICS` is `on` (`server-account/src/staffMetrics.js` `metricsOn`).
Off, the two doors and the five reads answer `not-found` like any unknown path, the hour's sweep runs no statement,
and nothing is written. The name `METRICS` is taken: on the service and on the relay it is the request counter's
binding, so the switch has its own name on all three sides.

**The two doors.** Each takes one batch (`metricBatchOk`) and keeps it in one transaction
(`keepMetricBatch`). A batch whose id is kept already answers `{ ok, known }` and writes nothing. A bad shape is
refused whole.

| Door | Proof | Kept | Refused |
|---|---|---|---|
| `POST /v1/gs/metrics` | the game server's signature in `x-gs-metrics-sig`, under the grant feed's key and audience | 202 `{ ok, rows, ev, rooms }` | 503 `gs-closed`, 400 `gs-shape`, 401 `gs-signature`, 413 `too-large` |
| `POST /v1/vault/metrics` | the vault's key, as the vault's other paths | 200 `{ ok, rows, ev, rooms }` | 404 `not-found` (no key), 400 `body`, 400 `metrics-shape`, 413 `too-large` |

The first takes only a batch whose `src` is `gs`, the second only `home`.

**What is kept** (migration `0224_staff_metrics.sql`):

| Table | A row | Kept |
|---|---|---|
| `metric_minutes` | a key's number for a source and a minute: `v` the tellers' values added, `n` how many told, `most` the largest one | 35 days |
| `metric_hours` | an hour of the minutes, both sources together: `v` its total, `m` its minutes with a row, `most` its largest minute | 400 days |
| `metric_events` | one event, with its kind's gravity (`sev`) and its detail as JSON | 30 days |
| `metric_rooms` | a room's minute: its most seats and foes, its tick time summed, its slowest tick | 7 days |
| `metric_batches` | a batch's id, its source and when it came | a day |

An event's time is held near its batch's minute, so no event stands in the future.

**The hours.** A batch may name a minute up to half an hour old. An hour is final once it ended 32 minutes ago,
and the hour's sweep then writes its row (`rollMetricHours`), the oldest first. A minute's rows go only once
their hour is rolled. A series by the hour reads the hours and, past where they end, the minutes; both give the
same numbers. A year of one key by the hour is under nine thousand rows.

**The sweep.** The hour's cron runs `sweepMetrics` inside its `staff-chat` job, so no job's share of a firing shrinks: the final hours rolled up, then each
table's rows past their keep, 5,000 rows a statement, within the job's share of the firing.

**Who reads.** The reads take a staff session that holds Metrics, `x-staff-session`, as the staff doors do
(`staff.js` `staffGrantOf`): an Admin's, or a staff position's that names it (`Staff-Page.md`, Staff positions). No
session, or one the service no longer holds, answers 401 `staff-session`. A position without Metrics answers 403
`staff-grant`. Where Discord is not the only way in, a Moderator no position names gets 403 `staff-admin`. On the beta the Discord roles Project Lead and
Lead Developer make an Admin, and Discord's word is asked again as at every staff door. A game session reads nothing here, so no script on the game's pages does.
The answers carry the service's usual CORS headers.

**The reads.** All are `GET` and answer JSON. `from` and `to` are in ms; unnamed, the span is the last hour.

| Path | Query | Answer |
|---|---|---|
| `/v1/metrics/now` | - | `{ ok, on, now, last: { gs, home }, minute: { gs, home }, head }` |
| `/v1/metrics/keys` | `from`, `to` | `{ ok, from, to, keys: [{ k, join, src }] }` |
| `/v1/metrics/series` | `from`, `to`, `step`, `keys` | `{ ok, from, to, step, keys: { k: { join, pts } } }` |
| `/v1/metrics/events` | `from`, `to`, `kinds`, `c`, `r`, `before`, `limit` | `{ ok, ev, more }` |
| `/v1/metrics/rooms` | `from`, `to` | `{ ok, from, to, rooms }` |

`now`: `last` is when each source's newest batch came, or null after a day of silence. `head` holds the gauges of
each source's newest settled minute, the sources added; `minute` says which minute that is. A minute is settled 90
seconds after it starts, so every teller's batch for it has come.

`keys`: the keys with a row in the span, at most 400 days. `src` is `gs`, `home` or `both`.

`series`: `step` is in minutes: 1 to 59, or a multiple of 60 up to 1440. Under an hour the span is at most 7 days,
else 400. `keys` is a comma list of up to 40; `gold.*` takes `gold` and every key under it. A point is
`[t, v, most]`, `t` the bucket's start on the clock's own grid. Tellers and sources add inside each minute first.
For a `sum`, `v` is the bucket's total and `most` its largest minute. For a `gauge`, `v` is the mean over the
bucket's minutes and `most` the largest minute. A bucket with no row is left out; a key named and never told has
no points.

`events`: the newest first by the event's time, at most 31 days. `kinds` is a comma list, `c` a character's id,
`r` a room's key. `limit` is 200 unnamed and 2,000 at most. `before` is the last id of the page before, and
`more` says another page waits. Each event is `{ id, at, src, k, w, sev, c, cn, a, an, r, x, y, n, d }`: `cn` the
character's name and `an` the account's, null where the service knows none. An event that names a character and
no account is given the character's account.

`rooms`: one row a room over the span, at most 31 days and 400 rooms, the most tick time first and then the most
seats: `{ r, x, y, seats, foes, tickMs, tickMost, ticks, minutes }`.

A refused read answers 400 with one word: `span`, `step`, `keys`, `too-many-keys`, `too-many-points` (over 20,000
points), `kinds`, `filter`, `limit` or `before`.

**The fake feed.** `tools/metricsFake.mjs` posts made-up batches through the two real doors: players rising and
falling, a tick spike with a crowded room, gold, loot and a scatter of events at real rooms. The seed and the
minute alone decide a batch, so a minute told again is known. With `--stand` it stands a local account service with
the measure on, an admin and a plain account, and hours of older minutes written straight into its database. The
admin is the stand's owner, and its staff session is in `metrics-dev.json`.

```sh
node tools/metricsFake.mjs --stand --history 48
```

## Open

- Live has no `STAFF_METRICS` line. It is the beta's until the owner says so.
- The Cloudflare deploy of the service was not run with these tables. The beta's service is plain Node on the VPS,
  or `workerd` on one box (`Hosting.md`, One box).
