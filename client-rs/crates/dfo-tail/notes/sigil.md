# sigil: what was ported, and what was not

Module `dfo_tail::sigil` (`src/sigil.rs`, `src/sigil/*.rs`). Tests: `tests/sigil.rs` (18 tests) on
`conformance/tail/sigil.mjs`, which runs the real JS and records every roll's draws.

`dfo-items` already holds the display side of these files: `dfo_items::sigils` (sigilRank, renownSigilStage,
sigilStageIn, sigilPercent, sigilLines, sigilView, sigilProgressText, sigilRiseLine, setById, setRiseLine,
reachOfRanks, setState, setCardView, setLines, setSigilLines, catchUpText, setSleepText, wornSetPieces,
setPlacesWorn, setReachOf, setIdOf) and `dfo_items::marks` (validSigil, sigilFloor, setPieceKind). This module calls
them and does not port them again.

## Ported

- `src/systems/sigil/sigil.js` to `sigil::grow`: SIGIL_CHANCE_BASE, SIGIL_CHANCE_PER, SIGIL_XP_MAX, sigilParty
  (`sigil_party`), sigilHasBlow, sigilSetId, sigilChance, rollSigil, renownOpens, drinkSigil, sigilBlow
  (`sigil_blow`: the per-weapon carry is the caller's `&mut f64`; `blowRoom` is passed in as `room`).
- `src/systems/sigil/setReach.js` to `sigil::reach`: catchUpXp, validReachRecord, SET_REACH_SAVE_VENDOR, and the
  module state as `SetReach` (recordedReach, noteReach, the save's restore and record).
- `src/systems/sigil/sigilSets.js` to `sigil::sets`: WORLD_SET_IDS, SET_WEAPON_JOIN_IN, rollWorldSet, rollSetSigil,
  rollSetJoin, stageValue, drinkWorn (`drink_worn`, on the equip table's slots; `held` is a slot).
- `src/systems/sigil/sigilSetPowers.js` to `sigil::sets`: awakeTiersOf for the local player (`awake_tiers`) and
  setFold (`set_fold`, the 2-piece stat tiers as one record: the armour each body part gains, attributes, skills,
  resistances, magicka).
- `src/systems/sigil/sigilBroker.js` to `sigil::broker`: BROKER_DAY_MS, brokerDay, brokerTurnsIn, BROKER_PRICES,
  BROKER_LEGENDARY_IN, BROKER_ARMOR_PLACES, BROKER_SHIELDS, BROKER_WEAPONS, stonesIn, stoneCount, stonesToTake,
  spendableStonesIn and lockedStonesIn (`stones_locked`), brokerOfferState, spendStones (and takeFromPack),
  validBrokerRecord, brokerBought and markBrokerBought (`BrokerBought`), OWED_MAX, the vendors, BROKER_OWED_TEXT,
  validOwed (with BROKER_RID_RE, the insignia prices and the Panoply ids, held to the JS by a test),
  insigniaUnheard, BROKER_DISMANTLE_SHARE, dismantleStones, dismantleRefusal (the realm's locked keys are passed
  in), stonesText, wareName, dismantleAsk, DISMANTLE_INSTEAD, DISMANTLE_WORN, DISMANTLED, BROKER_REFUSALS,
  offerSetName.
- `src/scenes/sigilBrokerPool.js` to `sigil::pool`: the constants (BROKER_MOBILE, CAGE_R, CAGE_TURN, BROKER_REACH,
  BROKER_NOTICE_M, BROKER_TURN_RATE, BROKER_FREED_SAY_M, BROKER_SHUT_SEEN_MS, BROKER_GROUND_EVERY, BROKER_BODY_R/H,
  BROKER_BOX_HX/HZ/H, the cage's sizes), BROKER_TEXT (`pool::text`), cageSpotLocal (`cage_spot`, from the day's
  circle and gate spots), brokerPlace, cageTraps, postTraps, brokerFacing, turnToward, tendCage (`CageDoor::tend`),
  hoverName's line (`CageDoor::hover_sub`) and activate's word (`press`). The door and the presses are held to
  `createSigilBroker` driven frame by frame at a pixel past the Bay (1500, 700).

## CLIENT-DECIDES

- `src/systems/sigil/sigil.js:190` rollSigil: whether a won weapon carries a sigil and its power. The server would
  roll it when it mints the drop, with the fight's fighters.
- `src/systems/sigil/sigilSets.js:872`, `:879`, `:885` rollWorldSet, rollSetSigil, rollSetJoin: a won piece's set.
  The server would roll it with the drop.
- `src/systems/sigil/sigil.js:241` drinkSigil and `src/systems/sigil/sigilSets.js:917` drinkWorn: the XP each sigil
  drinks, and so its rank. The server would need the Renown XP of each kill and quest and the worn pieces.
- `src/systems/sigil/setReach.js:30`, `:43` noteReach, catchUpXp: the reach rides the save; the catch-up's rate
  follows it. The server would keep the reach per character.
- `src/systems/sigil/sigil.js:269` sigilBlow: the damage a sigil adds. The server would apply it where it resolves
  the blow.
- `src/systems/sigil/sigilSetPowers.js:267` setFold: the stat tiers fold into the sheet. The server would fold them
  from the worn pieces and the Renown.
- `src/systems/sigil/sigilBroker.js:118`, `:179`, `:198` brokerStock, brokerSale, makeBrokerSale: the day's stock and
  the sale are the client's ("no server checks a sale"). The server would mint the stock from the day and check the
  stones and the day's marks.
- `src/systems/sigil/sigilBroker.js:223` spendStones and `:512` dismantleWare: the pack's Embers taken or given. The
  server would own the purse (the account service already owns the insignia's and the Panoply's half).
- `src/systems/sigil/sigilBroker.js:461`, `:469` validBrokerRecord, markBrokerBought: one of each a day, kept in the
  save. The server would keep the marks.
- `src/scenes/sigilBrokerPool.js:179` (`tendCage`): her door opens on the client's own sight of the faithful's
  falls before the hub's word. The hub's word would be the only one.

## DEAD?

None. Every file is reached: `grep -rln "<stem>" src server game-server server-account` finds sigilBrokerPool in
`src/scenes/world.js`, sigilBroker in `src/net/insignia.js` and `src/net/profBook.js`, sigilSetPowers in
`src/characters/playerEntity.js`, sigilSets in `src/net/gsWire.js` and `src/ui/toolTip.js`, setReach in
`server-account/src/service.js`, sigil.js in `src/combat/techniques.js` and `src/systems/loot/lootRarity.js`.

## Skipped

- brokerStock, brokerSale, makeBrokerSale (`sigilBroker.js:118-221`): the stock mints its pieces with
  `applyRarity`, `createWeapon`, `mintCondition`, `setItemFields` and `mintAetheric`, which no Rust crate holds yet
  (the item minting belongs in `dfo-items`). The rest of the sale (the offer's state, the purse, the take, the
  marks) is ported.
- insigniaSale, panoplySale, settleOwedSales, brokerOwedDoor, emberHands, the owed list's state
  (`sigilBroker.js:241-453`): async I/O around the account service. Its pure parts (validOwed, insigniaUnheard,
  spendStones, BROKER_RID_RE, the prices) are ported.
- The set powers' engine (`sigilSetPowers.js` setBlow, setStrike, setCleave, setCast, setStruck, setSpite,
  setDamageMod, setDeathSave, setHurt, setKill, setCastCost, setAbsorbChance, setRound, setPowerStates, setHudChips,
  the bundles and the Spire's recovery): a combat state machine on entity seams (`entityMods`, `playerDoor`, the
  power ceiling's runner, the HUD) that decides damage and heals on the client. It belongs with the combat host's
  port (`dfo-combat`), where those seams live; the awake tiers it reads (`awake_tiers`) and the fold are here.
- setSetPowersVoice, setSetsWearer, setSetsDueling, setSigilOnline/Renown/Dueling: host wiring; the session is
  `dfo_items::sigils::SigilSession`.
- tierValues: the tiers' numbers at each stage are already in `dfo_items` (`data/sigils.json`); `stage_value` is the
  formula.
- createSigilBroker's sprite, meshes, matrices, collider buckets, the eye's box and the ground's cache
  (`sigilBrokerPool.js:251-705`): drawing and host plumbing.

## RULES-FOUND rows

- `src/scenes/sigilBrokerPool.js` (705 lines, marked dfo-items; dfo-mobiles): its pure rule part is ported here
  (`sigil::pool`): where she stands, the cage's and the post's traps, her turn, her door and her words. Her look (the
  Daedra Seducer's idle records) is drawing and belongs with dfo-mobiles. It holds no item rule: the sale it opens is
  `sigil::broker`'s.
