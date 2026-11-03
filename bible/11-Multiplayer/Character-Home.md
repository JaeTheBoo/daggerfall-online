# A character's home

The classic MMO split for a realm character. The account service becomes **the vault**: it keeps sign-in, tokens, the
database and the saves. While a player plays, their character lives in **its home**, a Durable Object in the relay
that holds the save in memory and sends it back to the vault to keep it. Today the page writes its own save and the
account service judges it. With homes, the page tells its home, and the home commits.

The vault and the homes run behind a switch, and nothing uses them yet. Steps a and b are built: the vault's API, and
the home that takes a checkpoint and commits in groups. The page still writes its own save.

## The numbers it is built on

At about 1,300 load bots on the beta (`Hosting.md`):

| Measure | Value |
| --- | --- |
| The account service's CPU at peak | 0.3 of a core |
| Its requests | about 150 to 200 a second |
| The account store's ceiling | about 900 heartbeats a second |
| The ping between the dedicated box and the VPS | 1 ms at its lowest, about 18 ms on average under load |

So the vault is not short of speed, and a hop to the VPS costs little. The home buys two things. **Authority:** what
a character holds is what its home holds, not what a page says. **Fewer requests:** many characters' commits go in
one request and one transaction.

Checkpoints are a small part of today's load. The page checkpoints every five minutes (`ONLINE_CHECKPOINT_MS`) and
before each act, about 4 a second at 1,300 players. Most requests come from the page's other clocks: the heartbeat
and its parts, the yards and the board each minute, Renown each minute for a fighter, mail every three minutes
(`tools/loadHarness.mjs` `accountClocks`). The requests fall when step d folds those clocks into the home's socket.

## How it works

### The vault

The vault's routes (`server-account/src/vault.js`, wire in `src/net/realm/vaultWire.js`) answer only a request that
carries `VAULT_KEY`. A service without the key answers 404 on all four.

- **Checkout** `{ tok, id }`: the player's identity token must name that very realm character (`rc` 1, `ci` the id).
  The vault takes the character as a join takes it (`realm.js` `joinRealm`): a new lease, the next **epoch**, the
  account's other characters let go. It answers `{ id, player, lease, epoch, seq, save, summary }`. An account may
  check out 30 times a minute.
- **Commit** `{ entries }`: up to 64 characters and 32 MiB of saves. Each entry is `{ player, id, lease, epoch, seq,
  save, summary }`, at the vault's sequence plus one. Each answer is `{ id, ok, seq, tradeHeld, locked }` or `{ id,
  error }`.
- **Release** `{ player, id, lease, epoch }`: the lease given up, if that checkout still holds it.
- **Peek** `{ player, id, lease, epoch }`: the record under that checkout, `{ id, seq, save, summary }`. A death held
  for a Resurrect answers `{ id, seq, dead: true }`.

**The epoch is the fence.** Every join counts `lease_epoch` up (migration 0211), whether a tab's join or a home's
checkout. A commit lands only while its lease and its epoch both still stand. So a tab that joins, a staff rollback,
a seizure or a second checkout leaves an older home's commit refused `stale`, and that home lets the character go.

**A commit is a checkpoint.** `realm.js` splits `checkpointRealm` into its reads (`checkpointReads`), its judgement
and object (`planCheckpoint`) and its settling (`settleCheckpoint`). The tab's checkpoint and the vault's commit both
run them, so the judge, the ledger, the budget, the first save's law, the ban and the freeze stand the same for both.

### The home

**One a character.** The `Character` class (`server/src/characterHome.js`, wire in `src/net/realm/charHome.js`) is
keyed by the realm id. The page opens a socket to `/char/<realm id>` on the relay.

| Frame | From | What it says |
| --- | --- | --- |
| `hello { tok }` | page | The player's identity token. The home takes each token once. |
| `ready { seq, summary }` | home | The save, in parts. |
| `ck { n, summary }` | page | A checkpoint, in parts. |
| `ckd { n }` | home | That checkpoint is kept in the home's storage. |
| `saved { seq, held, why, locked }` | home | A commit landed: the judge's hold and the locked pieces. |
| `no { why }` | home | A frame or a save refused. |
| `lend { n }` | page | The page asks for the lease to run an act. |
| `lent { n, lease, seq }` | home | What waited is committed. The act runs under this lease and sequence. |
| `acted { n, seq }` | page | The act is over, at the sequence it answered. |
| `back { n, seq }` | home | The home read the record again and holds it at `seq`. |
| `lost { why }` | home | A newer checkout, a death or a ban took the character. Close 4410. |
| `bye` | both | The page leaves. The home commits, gives the lease back, says `bye` and closes 1000. |

**The first hello checks out.** The home asks the vault with the hello's token and keeps the lease, the epoch, the
sequence and the save. A later hello for the same player takes the same checkout. The newest socket holds the
character: an older one is closed 4409. A save rides in parts of 256 Ki characters, since a socket's frame is
bounded.

**Each checkpoint is kept before it is answered.** The home writes the save to its own storage in parts under a new
generation, then its record, then drops the old parts. A home that wakes from storage, after a crash or a deploy,
commits what it kept under the lease it kept.

**When it commits.** A checkpoint that changes the level, the gold or any piece's count (`urgentPrintOf`) is due in 2
seconds. Any other change is due in 3 minutes. A piece's wear is left out, so a fight does not make every
checkpoint urgent. A socket that closes leaves the character in its home for 30 seconds, for a reconnect. Past that,
the home commits what waits, then gives the lease back. A `bye` does the same at once.

**When the vault is away**, the home tries again after 2 seconds, doubling to a minute. A commit whose answer was
lost may have landed. If the next answer is `seq` with the vault one on, that was the home's own write: it takes the
new sequence and sends its newest save after it. Any other `seq` means the record moved under the home, and the
home lets the character go. A refusal no retry clears, such as the first save's law, waits for the page's next
checkpoint.

**An act borrows the lease.** An act that pays or costs gold names the record's lease and sequence (`realm.js`
`prepareRealmRecord`). The page asks its home with `lend`. The home commits what waits, then answers `lent`. Until the
act is over, the home refuses a `ck` with `held`, as the page holds its checkpoints while an act runs. The page runs
the act on its route, as it does today, then says `acted`. The home reads the record again (`peek`) and holds what it
reads, the act's change with it. A lease not given back within a minute is taken back the same way.

**Only the home checkpoints.** A checkout marks its lease as a home's (`lease_home`). The account service refuses a
plain checkpoint under that lease with `home`, so a page cannot go around its home. Acts, a death and a wedding still
run under it. A tab's join takes a new lease, and the mark goes with the old one.

### Group commit

A **vault line** (`VaultLine`) gathers commits for one second, then sends them as one request. A relay runs 16 lines,
and a character's line is fixed by its id (`lineOf`). The vault reads every entry's rows in one batch and writes every
entry in one more: one transaction for the group. If one entry's guard refuses the group's batch, as when a tab
joined between the read and the write, each entry lands alone and only that one is refused.

### On our boxes

The relay has three namespaces: `ROOMS`, `CHARACTERS` and `VAULT_LINES` (`infra/relay/relayConfig.mjs`). A process
owns the objects of each whose id hashes to it, and a peer's door names the namespace (`x-dfo-room-ns`). A change of
the count re-lays every namespace the state holds, rooms and homes alike (`relayMigrate.mjs --to <state> --procs <n>`).
A home left at its old process would wake there under a checkout the new owner replaced, and lose what it kept.

### The switches

- The relay: `CHAR_HOME = "on"` and the `VAULT_KEY` secret. Off, `/char/` answers 404. It reaches the vault through
  its `ACCOUNTS` binding, or `VAULT_URL` where it has none.
- The account service: the same `VAULT_KEY` secret, and `IDENTITY_PUBLIC_KEY` to verify a checkout's token.

## The steps

| Step | What | State |
| --- | --- | --- |
| a | The vault's API: checkout, commit, release, the lease and its epoch | built |
| b | The home: it takes the checkpoint, keeps it and commits in groups | built |
| c | The page sends its checkpoint to its home and stops writing its own save | next |
| d | The heartbeat, yards, board, mail and Renown clocks ride the home's socket, answered from caches on the box | later |
| e | The vault moves to the VPS, behind WireGuard | later |

**Step c** also moves the acts. An act that pays or costs gold (a trade, a deposit, a home) names the record's lease
and sequence (`realm.js` `prepareRealmRecord`). With a home, the page has no lease. So the page asks its home for
the act. The home commits what waits, sends the act to the vault under its own lease, and takes the record the act
leaves as its own. Step c also moves the save's own judge (`judge.js` `judgeSave`) into the home, so the home refuses
a piece no honest page mints before it is in memory. The ledger and the budget stay with the vault, which holds their
rows.

## Open

- The page does not use the homes yet. Until step c, a gold act from a page whose character is in a home is refused
  `lease`.
- A home's storage is one more copy of the save. A box lost before a commit loses up to 2 seconds of gold and items,
  and up to 3 minutes of the rest.
- The address rate limit on main counts every route from one address. On a merge, the vault's routes must be left out
  of it, or the relay's address is the limit for every home.
- Saves go plain between the home and the vault. Packing them comes with step e, when the hop leaves the box.
