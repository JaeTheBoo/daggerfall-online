# Integrity

The world runs on each player's own machine, so a modified client can lie about what it found, how hard it hit and how
much it was hurt. Integrity is the set of checks that keeps such a lie from reaching another player: what a character
holds is judged by the account service, every blow between players is refereed by the relay, a boss fight is counted by
the relay, a game server counts each player's health in the dungeons it runs, and a peer's word is bounded at the
reader. Players meet it only when it refuses something: a held trade, a
locked piece, a blow clipped.

## How it works

### The principle and its limit

A kill, a chest's contents and a price stay the client's word; the simulation is not moved to a server. What changes is
what that word can buy. Everything another player can see, take or be ranked against is decided where the client cannot
reach it. A modified client can still invent lawful loot at the rate an honest player earns. It cannot carry an
impossible piece, or a copy that keeps its id, to another player through the service.

### The economy

- **The item law** (`src/systems/item/itemLaw.js`) answers one question: could an honest client have minted this item?
  The account service asks it of every item in a realm checkpoint, a listing, a trade and a vault deposit
  (`server-account/src/judge.js`); the client asks it of every item a peer hands it, through
  `src/systems/loot/loot.js` `validLootItem`. A finding is a proof: the law holds only rules every producer keeps.
- **A worn mark names a real slot.** A save never writes a worn mark outside the equip table, such as -1
  (`src/systems/save/save.js` `savedPackItem`), and a load drops one (`src/systems/equip.js` `fillEquipTable`). The game
  reads any mark as worn, so such a piece was in no slot: hidden from the pack and the doll, and refused by the law.
- **Ids and the ledger** (`src/systems/item/itemIds.js`, `server-account/src/ledger.js`): each piece has an id. A copy
  locks the copied piece, never the character.
- **The verdict** (`server-account/src/verdict.js`) is written in the same batch as the checkpoint. A held character
  cannot hand value to another player; reasons are `staff`, `law` and `budget`. A law hold clears at the next clean
  checkpoint until `STRIKES_FOR_TIMED` holds have come; then it is timed (`LAW_HOLD_S`, then `LAW_HOLD_REPEAT_S`) and
  lifts on its own. Strikes fade after `LAW_FADE_S`. Staff can excuse a finding they judge wrong.
- **The wealth budget** (`server-account/src/budget.js`): between checkpoints, wealth may rise by what the service saw
  (a market sale, a vault piece, a signed win's spoils) and by a bucket that fills with time played, which the service
  measures itself. It ships with `enforce` off: a gain past the bucket is recorded for staff and holds nothing.
- **A stolen piece's worth** (`server-account/src/judge.js` `pieceWealth`): a piece with the stolen mark counts for a
  third of its worth (`STOLEN_WORTH_DIVISOR`), about what a middling counter pays online. So a night of shop theft is
  charged at what it sells for. A counter that pays more is charged the rest, and so is a piece whose mark comes off.
- **The game server's grants** (`server-account/src/gsGrants.js`): in a dungeon the game server runs, the server grants
  each take of loot and reports it to the account service, signed for the service's environment
  (`game-server/src/grantFeed.js`). The service writes each grant once, keyed by its uid, into `gs_grants`. Where
  `GS_GRANT_PUBLIC_KEY` is set, a realm checkpoint reads its character's owed grants, oldest first, in the batch that
  reads its record. Another character's grants are asked of a piece new to the ledger in the ledger's own read of that
  key, so the grants add no round trip. With no key, a checkpoint reads no grant and is judged as before.
- **A grant witnessed**: a granted piece the save brings with its core unchanged is witnessed once, and the ledger
  holds it as its grantee's. The core is the piece's template, material, tier and kind (its Legendary, Aetheric or
  Gilded record, or an artifact). No honest act changes it. An Imbue raises the tier, and a load's repair moves a Wand
  to its home base; both still agree. The roll is left out, so a gem, a lifted curse, the Item Maker or the smith
  changes nothing. The budget is the guard: a grant credits the lower of its worth and the piece's. A grant that lands
  after the save that showed its piece pays that charge back into the bucket at the next save, once.
- **A purse or a stack**: granted gold, and a granted stack (it merges into one held and loses its uid), has no uid to
  find in a save. So it is credited at its worth: first against the checkpoint's own rise, then against what each
  checkpoint since its take took from the bucket (`lateGrants`, the row's `charges`). It never pays back more than its
  worth or a charge, and a charge paid back is gone. So a purse saved before its grant came is paid back as a piece is.
- **A grant found wrong**: a granted piece whose core changed is a law finding that holds that checkpoint and strikes
  nothing, and the piece is not witnessed. Another character showing a granted piece's uid holds nothing: it is a
  `dupe` finding for staff, marked `granted`, and the ledger's copy lock catches a copy. A grant its character never
  brings is let go after the ledger's grace (`GRANT_LET_GO_S`). A piece with no grant is judged as before.
- **A crafted piece** listed, auctioned or filled to a commission leaves its seller's record
  (`server-account/src/craftedPiece.js`).
- **A peer's word** never hands on a letter of credit (`src/systems/peerWord.js`), and a peer's price is held under the
  law's ceiling (`lawPriced` in `src/systems/loot/loot.js`). A purse past `GOLD_INT_MAX` is a law finding.
- **The review**: staff read findings, gains and trades through `server-account/src/review.js` and
  `tools/realmReview.mjs`.

### Fights between players

One referee law (`src/net/siege/siegeRef.js`) runs under sieges, the Royal Tourney, the arena, duels
(`src/net/duel/duelRef.js`) and the open zone (`src/net/wild/wildRef.js`). The relay holds both fighters' vitality and
judges each blow from the striker's look, clipped to the arms the identity token signs (`armsOf`, at most
`ARMS_TOP_MAX`). A spell between players is a number the relay clips (`SIEGE_CASTS`: a rate and a most per cast). No
target's machine applies a peer's harm. A duel's winner and a fall's drop in the open zone are receipts the relay signs
and the account service settles (`src/net/duel/duelReceipt.js`, `src/net/wild/wildReceipt.js`). A duel is outdoors
only.

The same checkpoint verdict reads the kit's might off the judged pack (`src/net/kitMight.js` `kitMightOf`): how much
harder its lawful kit can make one blow or spell than the gate's reference. It is kept on the character's row (`might`),
none while the law holds the character, and the identity token signs it (`mg`, `src/net/mightLaw.js`). An Elite
Breach's purse grows by it; no referee between players reads it.

### Boss fights

In a gate's court, an Abyss Dungeon and a serpent's waters, the relay judges the boss's blows itself from the poses it
holds (`src/net/bossRef.js` `judgeGate`, `judgeRemnant`, `judgeSerpent`) and keeps its own count of each fighter's
body or ship's hull (`src/net/bossBody.js`). The count measures first: each boss receipt carries what it saw. Once
staff set `enforce`, a body the count takes to nothing falls by the relay's word and rises no sooner than
`BODY_RISE_MS`.

### A server's dungeon

In a dungeon the game server runs, the server rolls each foe's blow at a seat and keeps its own count of that seat's
health (`game-server/src/seatVitals.js`, `bible/11-Multiplayer/Server-Combat.md`). What the client's damage door
kept off a blow is held to what the record's powers reach on it, its evasions rolled on the blow's seed. The count
enforces: `GS_VITALS` is `enforce` on the beta (`infra/realm/realm-stack.sh`) and when it is unset. A rise it cannot
account for is cut, and a count at nothing is a death the client is told of. `measure` only logs, for a local check.
Magicka and fatigue are counted and only logged.

### Progression

Every progression claim (Renown, a raid's cleanse, a bounty, the Watch, a silver find, profession XP) is asked of the
account's seated, unheld realm character first (`server-account/src/progress.js` `progressRefusal`), and each stream
is a bucket that play fills, measured first. A family line's record is held to its own law
(`src/systems/legacy/legacyLaw.js`).

### A peer's foes

A reader believes no more of one owner's foes than one honest frame holds, at most `PEER_ELITE_PUPPETS_MAX` elites and
`PEER_REVENANT_PUPPETS_MAX` revenants, and champions within `PEER_CHAMPION_PUPPETS_MAX` (`src/scenes/exteriorFoes.js`).
Server-rolled spawns are in `bible/11-Multiplayer/Spawn-Grants.md`.

## Rules

- The world stays simulated on the client; the server judges only what crosses to another player
  (`bible/11-Multiplayer/Multiplayer.md`).
- A breach freezes trading, never progress: a checkpoint that breaks the law is stored, and every route that hands value
  to another player refuses it (Mac).
- Budgets: measure first, then enforce. The wealth budget, the boss count, the progression buckets and a server
  dungeon's health count ship measuring; staff turn `enforce` on (Mac).
- Characters already in the realm: items judged, wealth baselined (Mac).
- No hold waits on a person: a copy locks its piece, a repeated law hold is timed and lifts on its own (Mac).
- A finding is a proof, never a guess: the item law carries only rules every honest producer keeps
  (`test/systems/item/int1_itemlaw.test.js` mints through the producers and expects no finding).
- Custom clients are allowed (the owner). Players may build and use their own clients. No check tries to tell the
  official client from another: whatever it sends as proof, another client can copy. Release signing protects players
  from fake updates of the official app, and it refuses no other client (`Desktop-App.md`).

## Code and tests

- `src/systems/item/itemLaw.js` - the item law, both ends
- `server-account/src/judge.js`, `server-account/src/verdict.js` - the checkpoint's judgement and hold
- `server-account/src/ledger.js`, `src/systems/item/itemIds.js` - ids and copies
- `server-account/src/budget.js` - the wealth budget
- `src/net/gsGrantLaw.js`, `server-account/src/gsGrants.js`, `game-server/src/grantFeed.js` - the game server's grants
- `server-account/src/progress.js` - progression claims
- `src/net/siege/siegeRef.js`, `src/net/duel/duelRef.js`, `src/net/wild/wildRef.js` - the PvP referee
- `src/net/kitMight.js`, `src/net/mightLaw.js` - the kit's might and its signed form
- `src/net/bossRef.js`, `src/net/bossBody.js` - boss fights
- `src/scenes/exteriorFoes.js` - a peer's foes bounded
- `test/systems/item/int1_itemlaw.test.js` - the law against every honest producer
- `test/server/int16_progress.test.js` - progression claims
- `test/server/int2_judge.test.js`, `test/server/int5_budget.test.js` - the wealth measure, a stolen piece's part, and
  the budget's holds
- `test/server/autohold.test.js` - timed holds and locked pieces
- `test/server/gsgrants_service.test.js` - a grant written once and witnessed once, each grant found wrong, and a late
  purse or stack paid back once, never past its worth or the charge
- `test/server/gameserver_grantfeed.test.js` - the game server's feed of grants
- `test/server/gsgrant_keyscript.test.js` - `grant-key.sh`, run dry
- `test/scenes/foeforge.test.js` - a forged foe frame against an honest one
- `test/systems/hackedgold.test.js` - letters and prices on a peer's word
- `test/systems/strayequipslot.test.js` - a worn mark outside the equip table, on load and on save

## Open

- The wealth budget, the boss count, the progression buckets and a server dungeon's health count measure and do not
  enforce until staff turn them on.
- A magic item whose bounds live in ARENA2 data (MAGIC.DEF, SPELLS.STD) is bounded by the budget and ids, not proven by
  the law.
- A forged sender can still stand a frame's worth of plain foes; each sender is counted apart.
- Something in play writes a worn mark of -1 on a two-handed weapon. The save and the load drop it, but the writer is
  not found.
- A class foe's level and weapon, and which foe is a champion, are the owner's word.
- A take saved before its grant reaches the service is charged as a find, and the next save after the grant lands pays
  it back. A purse or a stack pays back what the checkpoints since its take were charged, up to its worth. Nothing in a
  purse names the save that held it, so a charge in that time for another find is paid back too. A row keeps its last
  `CHARGES_KEPT` charges, and a checkpoint may stand `GRANT_SKEW_S` before the take, for the two clocks.
- The feed's queue lives in memory. A crash, or a stop while the service is not reached, loses the grants it holds, and
  their pieces are charged as finds.
- Another character's grants are asked only of the keys the ledger asks: those new to the character's rows, the first
  `LEDGER_KEYS_MAX`.
- A checkpoint reads at most `GRANT_READ_MAX` owed grants, oldest first. The rest wait for the checkpoints after it,
  each of which credits or lets go the ones it reads.
- A grant's uid is a hash of where the take lay, so a client can know it. A planted uid wins nothing: the grantee's
  save takes the piece in the ledger, and the planter's copy becomes a forged key. A uid posted again for another
  character or piece is a clash: logged and counted, never written.
