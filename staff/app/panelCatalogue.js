// @ts-check
// Every door of the staff panel's API, once: what it is called, who may open it, the fields it takes and what a
// person should know before pressing. The Tools page is drawn from this list, and a pin holds it to the service's
// own list of staff routes (test/staff/panel_catalogue.test.js), so a route the service gains is a tool the panel owes.
//
// `role` is the least role: 'mod' any staff member, 'admin', or 'owner'. `kind` 'act' changes something; `danger`
// asks for a second press. `oneOf` names fields of which one is needed. `paging` says how the next page is asked:
// 'from/next' and 'before/next' send the answer's `next` back; 'before/id' is a route that answers no `next`, paged
// by its last row's id while a page comes back full (`page` rows, or the `limit` asked).

/**
 * @typedef {{ name: string, type: 'id'|'string'|'int'|'bool'|'enum'|'object'|'array'|'text', required?: boolean, enum?: (string|number)[], note?: string }} ToolField
 * @typedef {{ path: string, group: string, title: string, what: string, role: 'mod'|'admin'|'owner', kind: 'read'|'act', danger?: boolean, paging?: string, page?: number, oneOf?: string[], body: ToolField[], notes: string }} StaffTool
 */

/** The groups, in the order the Tools page shows them, each with its heading. */
export const TOOL_GROUPS = Object.freeze(/** @type {Array<[string, string]>} */ ([
  ['reports', 'Reports and sanctions'],
  ['appeals', 'Appeals'],
  ['desk', 'Notes, watchlist and boards'],
  ['players', 'Players'],
  ['message', 'Message on screen'],
  ['freeze', 'Freeze and staff chat'],
  ['follow', 'Follow'],
  ['hidden', 'Hide me'],
  ['realm', 'Characters, trades and fixes'],
  ['give', 'Give an item'],
  ['census', 'Item census'],
  ['economy', 'Economy'],
  ['events', 'Events'],
  ['feeds', 'Network, monsters and bots'],
  ['status', 'Server status'],
  ['claude', 'Suggestions'],
  ['orders', 'Signed orders'],
  ['gifts', 'Gift codes'],
  ['team', 'Team and audit'],
  ['session', 'Session and keys'],
]));

/** @type {readonly StaffTool[]} */
export const STAFF_TOOLS = Object.freeze([
  {
    path: '/v1/staff/gifts', group: 'gifts', title: 'Gift codes', what: 'Lists the gift codes made, newest first, with how many times each was redeemed.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'from', type: 'int', note: 'Offset of the page.' },
    ],
    notes: 'A code\'s state is open, spent, lapsed or void. The code itself is shown once, when it is made.',
  },
  {
    path: '/v1/staff/gift/make', group: 'gifts', title: 'Make a gift code', what: 'Makes a code that gives Aurum to each account that redeems it.', role: 'owner', kind: 'act', danger: true,
    body: [
      { name: 'aurum', type: 'int', required: true, note: '1 to 5000: the Aurum one redemption gives.' },
      { name: 'uses', type: 'int', required: true, note: '1 to 1000: how many accounts may redeem it.' },
      { name: 'days', type: 'int', required: true, note: '1 to 90: how long it stands.' },
      { name: 'note', type: 'text', note: 'What it is for, max 120. Staff alone read it.' },
    ],
    notes: 'The answer\'s `code` is shown this once: copy it now. An account redeems a code once.',
  },
  {
    path: '/v1/staff/gift/void', group: 'gifts', title: 'Void a gift code', what: 'Ends a gift code, so nobody else redeems it.', role: 'owner', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'The code\'s id from the list, not the code.' },
    ],
    notes: 'Aurum already given stays given.',
  },
  {
    path: '/v1/staff/ai-score', group: 'desk', title: 'AI check scorecard', what: 'Shows how often the AI check agreed with staff decisions on cases.', role: 'admin', kind: 'read',
    body: [
      { name: 'days', type: 'int', note: '1 to 90. Default 30.' },
      { name: 'mode', type: 'enum', enum: ['shadow', 'on'], note: 'The reviewer mode the cases were read in. Default shadow.' },
    ],
    notes: '`total` has the same fields as a category, without `category`. `rate` is agreed / cases, 0 to 1, or null.',
  },
  {
    path: '/v1/staff/appeal/answer', group: 'appeals', title: 'Answer an appeal', what: 'Grants an appeal, which lifts the sanction, or upholds it.', role: 'mod', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Appeal id from /v1/staff/appeals.' },
      { name: 'grant', type: 'bool', required: true, note: 'true lifts the ban or mute. false upholds it.' },
      { name: 'answer', type: 'text', note: 'Words for the player, max 500 (longer is cut). Line breaks kept.' },
    ],
    notes: 'One answer an appeal, final. appeal-own: you set this ban, so you may not uphold it. A Moderator cannot grant against an Admin\'s sanction (admin-sanction). `status` answers granted or upheld.',
  },
  {
    path: '/v1/staff/appeals', group: 'appeals', title: 'Player appeals', what: 'Lists players\' appeals against bans and mutes, open ones first.', role: 'mod', kind: 'read', paging: 'from/next',
    body: [
      { name: 'all', type: 'bool', note: 'true also lists answered appeals. Default: open only.' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `kind` is ban or mute; `status` open, granted or upheld. `sanction` is what stands now: null or {kind, until, reason}. `mine` true: you set the ban, so you may grant it but not uphold it.',
  },
  {
    path: '/v1/staff/audit', group: 'team', title: 'Audit log', what: 'Reads the staff audit log, newest first, with optional filters.', role: 'owner', kind: 'read', paging: 'before/id', page: 100,
    body: [
      { name: 'actor', type: 'id', note: 'Account id of the staff member who acted (a team row\'s id).' },
      { name: 'target', type: 'string', note: 'Account id (or other target word) the row is about. Cut to 64.' },
      { name: 'act', type: 'string', note: 'Exact act word, e.g. ban, login, refused. Cut to 64.' },
      { name: 'before', type: 'int', note: 'Row id: answers rows with a smaller id.' },
      { name: 'limit', type: 'int', note: '1 to 100. Default 100.' },
    ],
    notes: 'No `next` key is answered: Next page asks with `before` = the last row\'s id, and fewer rows than `limit` is the end. `outcome` is ok, denied or failed. Rows are kept 30 days. Never through /v1/staff/order.',
  },
  {
    path: '/v1/staff/ban', group: 'reports', title: 'Ban a player', what: 'Bans an account for some days or for good, and closes the case.', role: 'mod', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
      { name: 'click', type: 'string', required: true, note: 'One-time id for this press, /^[\\w-]{8,64}$/. Required: the same click sent twice is one act (answers repeat true).' },
      { name: 'days', type: 'int', required: true, note: '0 to 365. 0 bans for good.' },
      { name: 'reason', type: 'text', note: 'Shown to the banned player. One line, max 200.' },
    ],
    notes: '`until` is unix seconds (253402300799 for good). Closes the case it answers as actioned. Staff and yourself are protected. A Moderator cannot shorten an Admin\'s ban (admin-sanction) or act on a spawn case (not-developer).',
  },
  {
    path: '/v1/staff/banned', group: 'reports', title: 'Banned accounts', what: 'Lists every account banned now, soonest to lift first or newest first.', role: 'mod', kind: 'read', paging: 'from/next',
    body: [
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent: the ban that lifts soonest first, bans for good last.' },
      { name: 'from', type: 'string', note: 'Cursor: send the answer\'s `next` string unchanged.' },
    ],
    notes: '`bannedBy` is null or {id, name}. `banAdmin` true: only an Admin may unban. Guests are listed too. Unban with /v1/staff/unban.',
  },
  {
    path: '/v1/staff/board/moderate', group: 'desk', title: 'Moderate a board note', what: 'Removes a reported board note, or restores it so reports no longer hide it.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Note id from /v1/staff/board/reported, /^[A-Za-z0-9_-]{16,40}$/.' },
      { name: 'act', type: 'enum', required: true, enum: ['remove', 'restore'], note: 'remove deletes the note for good; restore shows it again.' },
    ],
    notes: 'remove cannot be undone.',
  },
  {
    path: '/v1/staff/board/reported', group: 'desk', title: 'Reported board notes', what: 'Lists notice board notes that players reported.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `hidden` true: its reports hide it from players. Act with /v1/staff/board/moderate and the note\'s `id`.',
  },
  {
    path: '/v1/staff/case', group: 'reports', title: 'Read one case', what: 'Reads an account\'s open case with its chat lines, strike record and claim.', role: 'mod', kind: 'read', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
    ],
    notes: '`case` is {id, target, kind, name, status, reports, credible, reasons, notes, ai, auto, lines:[{at, sub, name, tab, text}]}. `record` is /v1/staff/strikes\' record. `claim` is null or {by, name, until, mine}. Side effect: if you hold the claim, the read renews it for 30 minutes.',
  },
  {
    path: '/v1/staff/cases', group: 'reports', title: 'Open report cases', what: 'Lists the open cases, ranked by urgency or newest, a page of 25.', role: 'mod', kind: 'read', paging: 'from/next',
    body: [
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent (most urgent first).' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'A Moderator gets chat cases only; an Admin every kind (chat, spawn). `level` is low, medium or high; `why` an array of words. `claim` is null or {by, name, until, mine, idle}. `lost` (first page only) lists cases an Admin took from you: {id, target, name, by}.',
  },
  {
    path: '/v1/staff/census', group: 'census', title: 'Item and gold census', what: 'Counts one kind across the game and ranks who holds the most.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'kind', type: 'string', required: true, note: 'gold, marks, or an item template: t<index> (a number or digits also work).' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
      { name: 'days', type: 'int', note: 'Days of trend, 1 to 90 (higher is capped). Default 30.' },
    ],
    notes: 'Page of 25 holders (500 ranked at most). `where` is {carried, stores, vaults, market}. `legacyGold` only for gold. `trend` is [{day, carried, stores, vaults, market, holders, total}]. Kept 10 minutes; `at` says when it was read.',
  },
  {
    path: '/v1/staff/census/find', group: 'census', title: 'Find a census kind', what: 'Searches the item kinds, gold and Marks a census can count.', role: 'admin', kind: 'read',
    body: [
      { name: 'q', type: 'string', note: 'Part of an item name, a template index, or gold, marks, silver. Max 60. Empty answers none.' },
    ],
    notes: 'At most 20 kinds. Use `kind` with /v1/staff/census and /v1/staff/census/jumps.',
  },
  {
    path: '/v1/staff/census/jumps', group: 'census', title: 'Census jumps', what: 'Lists the characters whose count of one kind rose most recently.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'kind', type: 'string', required: true, note: 'gold or an item template t<index>. marks answers census-no-tally.' },
      { name: 'hours', type: 'int', note: 'Window, 1 to 72 (higher is capped). Default 24.' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25, 50 at most. A hint, never proof: a find, a craft or a trade rises too. Item rows\' `from` and `to` are counts, not paging.',
  },
  {
    path: '/v1/staff/chat', group: 'freeze', title: 'Read a staff chat', what: 'Reads the staff chat thread with one player, newest lines first.', role: 'mod', kind: 'read', paging: 'before/next', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'before', type: 'int', note: 'Line id: send the answer\'s `next`.' },
    ],
    notes: 'Page of 50. `staff` true: a staff line, with `by` the staff handle. `frozen` is null or {until, reason}. `open` false: nothing can be sent. Poll with `poll: true`.',
  },
  {
    path: '/v1/staff/chat-close', group: 'freeze', title: 'Close a staff chat', what: 'Closes a Talk chat thread with a player.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: 'A freeze\'s thread closes only with /v1/staff/unfreeze (freeze-thread).',
  },
  {
    path: '/v1/staff/chat-send', group: 'freeze', title: 'Send a chat line', what: 'Sends a staff line in the open chat thread with a player.', role: 'mod', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'text', type: 'text', required: true, note: '1 to 240 characters, one line.' },
    ],
    notes: 'no-thread: open one first with /v1/staff/talk (or a freeze). `line` is {id, at, staff, text, by}. `live` false: stored, but the relay nudge did not go; the player reads it on their next poll.',
  },
  {
    path: '/v1/staff/chats', group: 'freeze', title: 'Open staff chats', what: 'Lists the open staff chat threads, those waiting on staff first.', role: 'mod', kind: 'read', paging: 'from/next',
    body: [
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `waiting` true: the player wrote last.',
  },
  {
    path: '/v1/staff/claim', group: 'reports', title: 'Claim a case', what: 'Takes an open case so other members cannot act on it.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
    ],
    notes: 'A Moderator holds one case at a time (staff-one-case) and cannot take a held one (staff-claimed). An Admin takes any; the old holder sees it in `lost`. A claim lasts 30 minutes after the holder\'s last look or act and ends with the session. Never through /v1/staff/order.',
  },
  {
    path: '/v1/staff/claude/decide', group: 'claude', title: 'Decide a suggestion', what: 'Records accept or dismiss on one of Claude\'s pending suggestions.', role: 'mod', kind: 'act',
    body: [
      { name: 'id', type: 'int', required: true, note: 'Suggestion id from /v1/staff/claude/list.' },
      { name: 'decision', type: 'enum', required: true, enum: ['accept', 'dismiss'], note: 'accept or dismiss.' },
    ],
    notes: 'Only a member on CLAUDE_ORDER_HANDLES may decide; anyone else, Admin or Moderator, answers staff-admin. Accept only records the decision: run the suggested `action` through its own route. `status` answers accepted or dismissed.',
  },
  {
    path: '/v1/staff/claude/digest', group: 'claude', title: 'Claude digest', what: 'Counts Claude\'s suggestions since a time and lists the top pending ones.', role: 'mod', kind: 'read',
    body: [
      { name: 'since', type: 'int', note: 'Unix seconds, 0 or more. Default: one hour ago.' },
    ],
    notes: 'Only a member on CLAUDE_ORDER_HANDLES; anyone else answers staff-admin. `counts` is [{kind, urgency, status, n}]. `top` holds 10 at most, urgent first. A Moderator on the list gets report suggestions only.',
  },
  {
    path: '/v1/staff/claude/list', group: 'claude', title: 'Claude\'s suggestions', what: 'Lists Claude\'s suggestions for staff, newest first.', role: 'mod', kind: 'read', paging: 'before/id', page: 50,
    body: [
      { name: 'status', type: 'enum', enum: ['pending', 'accepted', 'dismissed'], note: 'Default: every status.' },
      { name: 'before', type: 'int', note: 'Suggestion id: answers those with a smaller id.' },
      { name: 'limit', type: 'int', note: '1 to 50. Default 50.' },
    ],
    notes: 'No `next` key is answered: Next page asks with `before` = the last id, and fewer than `limit` is the end. A Moderator sees kind report only; an Admin every kind (report, bot-ring, net, monster, dupe, gains, hold, reactions). `urgency` is urgent or normal. `action` is the suggested act, or null.',
  },
  {
    path: '/v1/staff/contested', group: 'census', title: 'Contested pieces', what: 'Lists item copies the ledger flagged, unchecked ones first.', role: 'admin', kind: 'read', paging: 'before/next',
    body: [
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent (most urgent first).' },
      { name: 'before', type: 'string', note: 'Cursor: send the answer\'s `next` string (tier|at|uid|char) unchanged.' },
      { name: 'char', type: 'string', note: 'Only this character\'s pieces (r + 20 hex).' },
      { name: 'open', type: 'bool', note: 'true: only pieces with no trail check yet.' },
    ],
    notes: 'Page of 25. `item` is {t, m, name}. `copy`, `first`, `claimant` are null or {char, name, player, handle, at}. `trail` is null or {at, by, byName, found, note}. A bad `char` or `before` answers body.',
  },
  {
    path: '/v1/staff/contested/piece', group: 'census', title: 'One piece\'s trail', what: 'Reads every copy, the ledger row and the craft record of one piece.', role: 'admin', kind: 'read',
    body: [
      { name: 'uid', type: 'string', required: true, note: 'The piece\'s ledger id: 16 hex characters.' },
    ],
    notes: '`ledger` is null or {state, char, name, player, handle, at, claim}. `craft` is null or {owner, handle, char, maker, t, m, quality, madeAt, boughtWith}. Read this before recording a trail check.',
  },
  {
    path: '/v1/staff/contested/trail', group: 'census', title: 'Record a trail check', what: 'Records that staff checked a contested piece\'s trail and what they found.', role: 'admin', kind: 'act',
    body: [
      { name: 'uid', type: 'string', required: true, note: 'The piece\'s ledger id: 16 hex characters.' },
      { name: 'char', type: 'string', required: true, note: 'The character the copy is written on (the row\'s copy.char), r + 20 hex.' },
      { name: 'found', type: 'enum', required: true, enum: ['copier', 'innocent', 'unclear'], note: 'What the check found.' },
      { name: 'note', type: 'text', required: true, note: '1 to 500 characters after trimming.' },
    ],
    notes: 'Required before /v1/staff/item/take or /v1/staff/market/remove on a copy written on that character. A new check replaces the old one. `trail` is {at, by, byName, found, note}.',
  },
  {
    path: '/v1/staff/cut', group: 'team', title: 'Cut off a member', what: 'Revokes a staff member\'s keys and sessions and suspends their role.', role: 'owner', kind: 'act', danger: true,
    body: [
      { name: 'handle', type: 'string', required: true, note: 'Handle of the staff member. Not yourself.' },
    ],
    notes: 'Ends their panel and game sessions, deletes their invites, and suspends the role until an owner invites them again. `relay` false means the relay did not take every close order.',
  },
  {
    path: '/v1/staff/dismiss', group: 'reports', title: 'Dismiss a case', what: 'Closes an account\'s open case with no action.', role: 'mod', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
      { name: 'click', type: 'string', note: 'One-time id for this press, /^[\\w-]{8,64}$/. Optional: the same click sent twice is one act (answers repeat true).' },
    ],
    notes: 'Cannot be undone: the case closes as dismissed, and its automatic mutes are voided (one still running is lifted). A Moderator cannot dismiss a spawn case (not-developer).',
  },
  {
    path: '/v1/staff/econ/economy', group: 'economy', title: 'Economy overview', what: 'Reads gold and Marks totals, sources, sinks and the richest.', role: 'admin', kind: 'read',
    body: [
      { name: 'days', type: 'int', note: '1 to 14 (higher is capped). Default 7.' },
    ],
    notes: '`gold` is {held, leftOut, worth, sources, sinks, inGames}; `marks` {accounts, holders, guilds, escrow, minted, burnt}; `richest` {characters, floor, guilds}. Kept 10 minutes and may be answered up to an hour old: show `asOf`.',
  },
  {
    path: '/v1/staff/econ/guilds', group: 'economy', title: 'Guild wealth', what: 'Ranks guilds by treasury gold, Marks, vault items or members.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'sort', type: 'enum', enum: ['gold', 'realm', 'legacy', 'marks', 'vault', 'members'], note: 'Default gold.' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 50, 2000 ranked at most. `vault` is {slots, items}. Kept 10 minutes.',
  },
  {
    path: '/v1/staff/econ/harvests', group: 'economy', title: 'Node harvesting activity', what: 'Ranks players by bot-like node harvesting, or reads one player\'s day.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'target', type: 'id', note: 'Optional: one account. Changes the answer to {asOf, player}.' },
      { name: 'name', type: 'string', note: 'Optional: handle or guest name, when target is not sent.' },
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent (most urgent first).' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'List: page of 50, kept 5 minutes. With target or name the answer is {asOf, player}: one row (or undefined) that also has `harvests` [{node, kind, material, qty, at}], max 500. `day` is {harvests, perHour, nodes, last, hourly[24], materials}.',
  },
  {
    path: '/v1/staff/econ/shop', group: 'economy', title: 'Shop demand', what: 'Reads the shop\'s orders, payments and Aurum buys by day and ware.', role: 'admin', kind: 'read',
    body: [
      { name: 'days', type: 'int', note: '1 to 90. Default 30.' },
    ],
    notes: 'Door in staffEconomy.js; the read is staffShop.js shopDemand. In the answer `days` is the list of day rows, not the number. `wares` and `totals` are {wareId: {opened, paid, refunded, disputed, cents, bought, aurum}}. `refundsOwed` is [{order, ware, cents, why, paidAt}].',
  },
  {
    path: '/v1/staff/econ/stream', group: 'economy', title: 'Market and trade stream', what: 'Reads market sales, order fills, bids, trades and vault moves, newest first.', role: 'admin', kind: 'read', paging: 'before/next',
    body: [
      { name: 'target', type: 'id', note: 'Optional filter: account id (either side of a deal).' },
      { name: 'name', type: 'string', note: 'Optional filter: handle or guest name, when target is not sent.' },
      { name: 'since', type: 'int', note: 'Unix seconds. Never more than 7 days before `until`.' },
      { name: 'until', type: 'int', note: 'Unix seconds. Default now.' },
      { name: 'kinds', type: 'array', note: 'Any of sale, fill, bid, trade, vault. Default all.' },
      { name: 'before', type: 'string', note: 'Cursor: send the answer\'s `next` string (at|key) unchanged.' },
      { name: 'item', type: 'string', note: 'Exact material or item name, max 64.' },
      { name: 'priceMin', type: 'int', note: 'Price at least this (0 or more).' },
      { name: 'priceMax', type: 'int', note: 'Price at most this.' },
      { name: 'region', type: 'int', note: 'Region index, 0 to 70.' },
    ],
    notes: 'Page of 50. `from` and `to` are {id, name, char}. Rows also carry, by kind: item, units, price, total, cut, usual, state (bid); trade {aGave, bGave}; guild, move (vault). `flags` is [{flag, why}] with flag price, repeat, new or one-sided; `level` low, medium or high.',
  },
  {
    path: '/v1/staff/enroll', group: 'session', title: 'Enroll a new key', what: 'Registers this extension\'s key with an owner\'s invite and opens a session.', role: 'mod', kind: 'act',
    body: [
      { name: 'handle', type: 'string', required: true, note: 'Staff handle. Trimmed and lower-cased, max 64.' },
      { name: 'password', type: 'string', required: true, note: 'The account\'s game password.' },
      { name: 'invite', type: 'string', required: true, note: 'The one-time invite code an owner minted with /v1/staff/invite (4 groups of 5, lasts 24 h). Spent by this call.' },
      { name: 'pub', type: 'string', required: true, note: 'The new Ed25519 public key: raw 32 bytes, base64url, no padding.' },
      { name: 'ts', type: 'int', required: true, note: 'Unix seconds when signed, within 300 s of the service clock.' },
      { name: 'sig', type: 'string', required: true, note: 'Ed25519 signature, 64 bytes base64url, over `dfo-staff:v1:enroll:<handle lower-case>:<ts>`.' },
      { name: 'label', type: 'string', note: 'A name for this computer\'s key, cut to 64.' },
    ],
    notes: 'No session header. Same answer as /v1/staff/login. At most 5 live keys an account (staff-keys-full, 409). A key this account already holds signs in and spends no invite; a key another holds is key-taken (409). Every other refusal is staff-login.',
  },
  {
    path: '/v1/staff/event', group: 'events', title: 'Run a staff event', what: 'Starts, ends or clears a staged monster event, or calls its boss.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'op', type: 'enum', required: true, enum: ['start', 'end', 'boss', 'clear'], note: 'start stages one; end ends a live one; boss spawns its mini boss now; clear takes ended ones off the list.' },
      { name: 'ev', type: 'object', note: 'Required for start: {rg, loc, px, py, nm, ct, mt, n, m, b, bs, bh?, hp?, mins?, eb?}. See notes.' },
      { name: 'id', type: 'string', note: 'Event id, /^[a-z0-9]{6,12}$/. Required for end and boss, and for clear without all.' },
      { name: 'all', type: 'int', note: 'With op clear: the number 1 clears every ended or failed event.' },
    ],
    notes: 'ev: rg region 0-255; loc -1 area, 0-9999 Bay town, or a negative town index past the Bay; px, py world pixel (a Bay town 0-999, 0-499); nm place name max 48; ct truthy for a city; mt 1-12 monster ids (0-4095, not 39 or 146); n monsters 1-500; m meter kills 1 to n; b boss id; bs boss size 150-300; bh health times 1-100 (default 10); hp exact boss health 0-1000000; mins 0-1440 (0: until ended); eb truthy ends it at the boss\'s fall. A refused start answers `event-bad-<field>` (400): event, runs, region, place, pixel, town, monsters, total, meter, boss, size, health. At most 4 live (event-full). start, end, boss answer {ok, event}; clear {ok, cleared}; a live event is never cleared (event-live).',
  },
  {
    path: '/v1/staff/events', group: 'events', title: 'Staff events', what: 'Lists staff events, newest first, with their live kill meters.', role: 'admin', kind: 'read', paging: 'before/next',
    body: [
      { name: 'before', type: 'int', note: 'Send the answer\'s `next`.' },
    ],
    notes: 'Page of 30. `state` is starting, live, ended or failed. `boss` is none, due, up or fallen. `relay` (first page only, else null) false means the relay did not answer, so meters may be stale. `max` is the most live events. `top` is the board [name, kills, killer].',
  },
  {
    path: '/v1/staff/evidence', group: 'realm', title: 'Kept removals', what: 'Lists the items staff removed and kept, newest first.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'target', type: 'id', note: 'Optional filter: account id.' },
      { name: 'name', type: 'string', note: 'Optional filter: handle or guest name, when target is not sent.' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `kind` is player, listing or auction. `canPutBack` true: /v1/staff/evidence/return still works (kept, inside 30 days).',
  },
  {
    path: '/v1/staff/evidence/return', group: 'realm', title: 'Put back a removal', what: 'Gives a kept removal back to the player or the market.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Evidence id from /v1/staff/evidence (or a removal\'s answer).' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
    ],
    notes: 'Within 30 days only (staff-evidence-gone after, or once returned). A market removal answers {ok, evidence, kind}; a player\'s also seq, shown, playing. `shown` true: the record already showed the piece, so none was added.',
  },
  {
    path: '/v1/staff/findings', group: 'realm', title: 'Character findings', what: 'Reads one character\'s save judge findings, hold state and wealth by hour.', role: 'admin', kind: 'read',
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
    ],
    notes: '`character` is {id, name, held, heldUntil, strikes, lawHolds, dupes, review, wealth, allowance, seq, clean_seq, purse}. `purse` is the `was` a /v1/staff/fix/mend names. `findings` holds the last 100. `removalKept` is an evidence id or null.',
  },
  {
    path: '/v1/staff/fix/bank', group: 'realm', title: 'Set a bank balance', what: 'Sets a character\'s total bank gold to a named amount.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
      { name: 'ticket', type: 'string', required: true, note: 'Ticket name, /^[a-z0-9][a-z0-9-]{2,47}$/. One act per ticket per character: the same ticket again answers the first row with repeat true.' },
      { name: 'was', type: 'int', required: true, note: 'The bank total as staff read it (any finite number; the profile\'s banks total). Must still be the record\'s total.' },
      { name: 'gold', type: 'int', required: true, note: 'The bank total to set, 0 to 2147483647.' },
    ],
    notes: 'Every branch\'s gold is folded into the Empire account, which is then set. bank-none: the record keeps no Empire account. bank-moved: the total is no longer `was`.',
  },
  {
    path: '/v1/staff/fix/letter', group: 'realm', title: 'Fix a guild letter', what: 'Sends a crime guild\'s invitation letter again, or calls it off.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
      { name: 'ticket', type: 'string', required: true, note: 'Ticket name, /^[a-z0-9][a-z0-9-]{2,47}$/. One act per ticket per character: the same ticket again answers the first row with repeat true.' },
      { name: 'guild', type: 'enum', required: true, enum: ['db', 'tg'], note: 'db Dark Brotherhood, tg Thieves Guild.' },
      { name: 'op', type: 'enum', required: true, enum: ['send', 'cancel'], note: 'send: the letter comes again. cancel: a letter on its way is called off.' },
    ],
    notes: 'No gold moves. letter-member: a member already. letter-quest: the initiation quest is held. letter-pending: a letter is on its way. letter-none: no letter to call off.',
  },
  {
    path: '/v1/staff/fix/mend', group: 'realm', title: 'Mend a negative purse', what: 'Sets a character\'s negative purse to zero and gives the gold owed.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
      { name: 'ticket', type: 'string', required: true, note: 'Ticket name, /^[a-z0-9][a-z0-9-]{2,47}$/. One act per ticket per character: the same ticket again answers the first row with repeat true.' },
      { name: 'was', type: 'int', required: true, note: 'The purse as staff read it (findings\' character.purse). Must be below 0 and still the record\'s purse.' },
      { name: 'gold', type: 'int', required: true, note: 'Gold owed, 0 to 2147483647, given as one letter of credit. 0: the purse set to nothing.' },
    ],
    notes: 'mend-moved: the purse is no longer `was`; read findings again. `held` is the hold the character stands under after it, or null.',
  },
  {
    path: '/v1/staff/fix/repair', group: 'realm', title: 'Repair a faction flag', what: 'Clears one faction flag on a character\'s record and gives gold back.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
      { name: 'ticket', type: 'string', required: true, note: 'Ticket name, /^[a-z0-9][a-z0-9-]{2,47}$/. One act per ticket per character: the same ticket again answers the first row with repeat true.' },
      { name: 'faction', type: 'int', required: true, note: 'FACTION.TXT id, 1 to 65535. Must be a faction of the record.' },
      { name: 'flag', type: 'enum', required: true, enum: [16, 64], note: 'The flag bit to clear: 16 RulerImmune, 64 Summoned.' },
      { name: 'gold', type: 'int', required: true, note: '0 to 1000000, given as a letter of credit. 0: the flag alone.' },
    ],
    notes: 'The record moves one save on and the playing tab loses its seat. repair-ticket: the ticket names another kind of fix on this character. seq: the record moved; read again.',
  },
  {
    path: '/v1/staff/follow', group: 'follow', title: 'Follow a player', what: 'Mints a hidden spectator token that follows one player.', role: 'mod', kind: 'act',
    body: [
      { name: 'sub', type: 'id', required: true, note: 'Account id of the player to follow. Not yourself.' },
      { name: 'room', type: 'string', note: 'The relay room the follow is entering, /^[\\w:.,#@+-]{1,128}$/. A private room (home, caravan, boat cabin) is logged by name.' },
    ],
    notes: 'Writes only audit rows, but mints a relay token: hand `token` to the game client. A token opens one room once, so ask again for each room. Needs a live panel session: never through /v1/staff/order.',
  },
  {
    path: '/v1/staff/freeze', group: 'freeze', title: 'Freeze a player', what: 'Freezes an account for some minutes and opens a staff chat with it.', role: 'admin', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'minutes', type: 'int', required: true, note: '1 to 10080 (one week).' },
      { name: 'reason', type: 'text', required: true, note: 'Shown to the player. One line, max 200.' },
    ],
    notes: '`live` false means saved but not live yet: the relay did not take the order. The service retries each minute, or press /v1/staff/freeze-push. Staff are protected. freeze-moved: another Admin acted at the same time; read again.',
  },
  {
    path: '/v1/staff/freeze-push', group: 'freeze', title: 'Push a freeze again', what: 'Sends an account\'s freeze state to the relay again.', role: 'admin', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: 'Always answers ok; read `live` for whether the relay took it. Does nothing when the act is live already.',
  },
  {
    path: '/v1/staff/freezes', group: 'freeze', title: 'Frozen players', what: 'Lists frozen accounts and freeze acts the relay has not taken yet.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 50. `live` false rows come first: offer /v1/staff/freeze-push. `chat` is null or {open, lastAt, waiting}; `waiting` true: the player wrote last.',
  },
  {
    path: '/v1/staff/gains', group: 'realm', title: 'Unexplained gains', what: 'Lists characters with wealth past their allowance and accounts with excess XP.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'days', type: 'int', note: '1 to 30. Default 7.' },
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent (most urgent first).' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `char` is {id, name} or null (an XP-only row). `wealth` is null or {past, gained, times, now, gold, items, held}. Kept 5 minutes by the service.',
  },
  {
    path: '/v1/staff/hide', group: 'hidden', title: 'Hide me', what: 'Reads or sets whether this member\'s own game is hidden from players.', role: 'mod', kind: 'act',
    body: [
      { name: 'on', type: 'bool', note: 'true Hide me, false Show myself. Omit to read the switch.' },
    ],
    notes: 'With no `on` it only reads. Off until pressed. After a change the panel must tell the open game to remake its links (the staff hook\'s relink) for it to take effect at once. Needs a live panel session: never through /v1/staff/order.',
  },
  {
    path: '/v1/staff/home', group: 'status', title: 'Home roll-up', what: 'Reads the top items of every watch this member may see.', role: 'mod', kind: 'read',
    body: [
      { name: 'n', type: 'enum', enum: [3, 5, 10], note: 'How many items a watch. Default 5.' },
    ],
    notes: '`items` is [{level, why, sub, name}]. A Moderator gets the reports and watchlist watches; an Admin also economy, gains, contested, bursts, monsters, freeze, status. `failed` true: that watch could not be read. Worst watch first.',
  },
  {
    path: '/v1/staff/invite', group: 'team', title: 'Invite a staff member', what: 'Mints a one-time 24 hour invite code for a listed staff member.', role: 'owner', kind: 'act', danger: true,
    body: [
      { name: 'handle', type: 'string', required: true, note: 'Handle of a member a role list names (Admin or Moderator).' },
    ],
    notes: '`invite` is shown once: hand it to the member for /v1/staff/enroll. A new invite replaces the old one. It also lifts a cut (clears the suspension). Needs a live panel session: never through /v1/staff/order.',
  },
  {
    path: '/v1/staff/item/catalogue', group: 'give', title: 'Item catalogue', what: 'Reads the item, material and enchantment lists that Add an item picks from.', role: 'admin', kind: 'read',
    body: [],
    notes: 'Dispatched by staffRealm.js; built in staffGive.js. `letter` is the letter of credit\'s template index. `materials` is {Weapons: [[value, name]], Armor: [[value, name]]}. `enchants` is [{key, name, side, weaponOnly, params: [[param, name, cost]]}]. Fixed while the service runs: read it once.',
  },
  {
    path: '/v1/staff/item/give', group: 'give', title: 'Add an item', what: 'Previews, then gives a newly minted item to a character.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'template', type: 'int', required: true, note: 'Item template index: an `i` from /v1/staff/item/catalogue.' },
      { name: 'group', type: 'string', note: 'One of the template\'s `groups`. Default: its first.' },
      { name: 'material', type: 'int', note: 'A material value from the catalogue. Only for group Weapons or Armor (default: the first); any other group refuses it.' },
      { name: 'count', type: 'int', note: 'Stack size, 1 to 2147483647. Default 1. More than 1 only for a template that `stacks`.' },
      { name: 'gold', type: 'int', note: 'Only for the letter of credit template: its worth, 1 to 2147483647.' },
      { name: 'enchant', type: 'array', note: 'Up to `enchantMax` of {key, param} from the catalogue\'s enchants.' },
      { name: 'confirm', type: 'bool', note: 'Omit for the preview. true gives the item.' },
      { name: 'seq', type: 'int', note: 'Required with confirm: the `seq` the preview answered.' },
      { name: 'reason', type: 'enum', enum: ['bug-refund', 'event-prize', 'compensation', 'testing', 'other'], note: 'Required with confirm.' },
      { name: 'note', type: 'text', note: 'Staff note, max 300. Optional.' },
    ],
    notes: 'giveAct is in staffRealm.js; the piece is minted by staffGive.js. Preview answers character, seq, piece, findings, cost, power, worth, playing. Confirm needs seq, reason and note, and answers {ok, seq, piece, playing}. A piece with any `findings` is never given (staff-item-unlawful). The confirm mints a fresh piece from the same fields.',
  },
  {
    path: '/v1/staff/item/purge-dupes', group: 'realm', title: 'Destroy flagged copies', what: 'Previews, then destroys every item copy flagged on a character.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'keep', type: 'bool', note: 'true keeps one of each flagged piece and destroys only the extra copies.' },
      { name: 'confirm', type: 'bool', note: 'Omit for the preview. true destroys.' },
      { name: 'seq', type: 'int', note: 'Required with confirm: the `seq` the preview answered.' },
      { name: 'reason', type: 'enum', enum: ['duplicated', 'duped-gold', 'bug-reward', 'other'], note: 'Required with confirm.' },
      { name: 'note', type: 'text', note: 'Staff note, max 300. Optional.' },
    ],
    notes: 'Not kept as evidence: it cannot be put back, and asks no trail check. Preview answers character, seq, playing, dupes, held, hidden, bins (+keep, extra, lifts). Confirm needs seq, reason and note, and answers {ok, seq, dupes, held, hidden, bins, playing} (+keep, extra, lifted). Also empties matching pieces from chests of homes the account owns.',
  },
  {
    path: '/v1/staff/item/take', group: 'realm', title: 'Remove an item', what: 'Previews, then takes one item from a character and keeps it as evidence.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'at', type: 'array', note: '[list, index]: the item row\'s li and i from the profile\'s inventories tab. Send at or key.' },
      { name: 'key', type: 'string', note: 'The item\'s ledger key (the row\'s `key`). Finds the piece when `at` is absent; with `at`, it must match.' },
      { name: 'confirm', type: 'bool', note: 'Omit for the preview. true takes the item.' },
      { name: 'seq', type: 'int', note: 'Required with confirm: the `seq` the preview answered.' },
      { name: 'reason', type: 'enum', enum: ['duplicated', 'duped-gold', 'bug-reward', 'other'], note: 'Required with confirm.' },
      { name: 'note', type: 'text', note: 'Staff note, max 300. Optional.' },
      { name: 'trail', type: 'bool', note: 'true confirms the trail check. Required with confirm when the preview says contested.' },
    ],
    notes: 'Preview answers character, seq, at, piece, key, worth, contested, trail, playing. Confirm needs seq, reason and note, and answers {ok, evidence, until, seq, playing}. seq: the record moved; preview again. staff-trail: contested and no trail true, or the character\'s own copy has no recorded check. Kept 30 days; put back with /v1/staff/evidence/return.',
  },
  {
    path: '/v1/staff/key/forget', group: 'session', title: 'Forget a key', what: 'Revokes one of this account\'s own extension keys for good.', role: 'mod', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Key id from /v1/staff/keys.' },
    ],
    notes: 'The key never signs in again and its sessions end. Forgetting the `current` key ends this session. Own keys only.',
  },
  {
    path: '/v1/staff/keys', group: 'session', title: 'My extension keys', what: 'Lists the live extension keys registered to this account.', role: 'mod', kind: 'read',
    body: [],
    notes: '`current` marks the key this session signed in with. Not reachable through /v1/staff/order.',
  },
  {
    path: '/v1/staff/limit/set', group: 'status', title: 'Set a status limit', what: 'Sets or clears the amber and red limit of one status number.', role: 'admin', kind: 'act',
    body: [
      { name: 'metric', type: 'enum', required: true, enum: ['players.registered', 'players.tabs', 'players.breaches', 'load.rps', 'load.slow', 'load.refused', 'load.errors', 'load.dbWait', 'activity.listings', 'activity.sales', 'activity.vault', 'activity.store', 'activity.trades', 'activity.minted', 'activity.burned'], note: 'The number the limit is for.' },
      { name: 'amber', type: 'int', note: 'A number 0 or more (decimals allowed), or null for none. At most `red`.' },
      { name: 'red', type: 'int', note: 'A number 0 or more (decimals allowed), or null for none.' },
    ],
    notes: 'Both null (or omitted) clears the limit. amber above red answers body.',
  },
  {
    path: '/v1/staff/limits', group: 'status', title: 'Status limits', what: 'Reads the amber and red limits set on the status numbers.', role: 'mod', kind: 'read',
    body: [],
    notes: '`limits` is {metric: {amber, red, by, byName, at}}. `metrics` is {metric: description}: every metric a limit may be set on.',
  },
  {
    path: '/v1/staff/login', group: 'session', title: 'Sign in', what: 'Opens a staff session with the password and the extension key\'s signature.', role: 'mod', kind: 'act',
    body: [
      { name: 'handle', type: 'string', required: true, note: 'Staff handle. Trimmed and lower-cased by the service, max 64.' },
      { name: 'password', type: 'string', required: true, note: 'The account\'s game password.' },
      { name: 'pub', type: 'string', required: true, note: 'The extension\'s Ed25519 public key: raw 32 bytes, base64url, no padding. Must be a key enrolled for this account and handle (or the owner\'s OWNER_KEYS config key).' },
      { name: 'ts', type: 'int', required: true, note: 'Unix seconds when signed. Within 300 s of the service clock, and later than this key\'s last used ts (one sign-in a second per key).' },
      { name: 'sig', type: 'string', required: true, note: 'Ed25519 signature, 64 bytes base64url, over the UTF-8 text `dfo-staff:v1:login:<handle lower-case>:<ts>`.' },
    ],
    notes: 'No session header. Every refusal is the one word staff-login (401). `role` is \'admin\' or \'moderator\' (the code\'s word for Moderator), `owner` a boolean. Send `session` as header `x-staff-session` on every other route. Idle limit idleS (1800 s), whole life 8 h (expiresAt). A retry must sign a later ts. Tries: 30 per address and 5 per handle and address in 15 min, then `rate` (429). Every route is POST with a JSON object body of at most 4096 bytes; refusals answer `{ error }`.',
  },
  {
    path: '/v1/staff/logout', group: 'session', title: 'Sign out', what: 'Ends this staff session, or every session of this account.', role: 'mod', kind: 'act',
    body: [
      { name: 'all', type: 'bool', note: 'true ends every staff session of this account. Default: this session only.' },
    ],
    notes: 'Also closes the session\'s hidden (Hide me) sockets. Not reachable through /v1/staff/order.',
  },
  {
    path: '/v1/staff/market/pull', group: 'realm', title: 'Pull a market listing', what: 'Ends an open listing or auction and returns the goods to the seller.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'listing', type: 'string', required: true, note: 'Listing or auction id (from /v1/staff/market/reported or a profile\'s market tab), /^[A-Za-z0-9_-]{4,40}$/.' },
      { name: 'reason', type: 'enum', required: true, enum: ['duplicated', 'duped-gold', 'bug-reward', 'other'], note: 'Why it is removed.' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
    ],
    notes: 'market-gone: the listing is not open any more.',
  },
  {
    path: '/v1/staff/market/remove', group: 'realm', title: 'Remove a market listing', what: 'Ends an open listing or auction and keeps its goods as evidence.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'listing', type: 'string', required: true, note: 'Listing or auction id (from /v1/staff/market/reported or a profile\'s market tab), /^[A-Za-z0-9_-]{4,40}$/.' },
      { name: 'reason', type: 'enum', required: true, enum: ['duplicated', 'duped-gold', 'bug-reward', 'other'], note: 'Why it is removed.' },
      { name: 'note', type: 'text', required: true, note: 'Staff note, max 300. Required: empty answers staff-note.' },
      { name: 'trail', type: 'bool', note: 'true confirms the trail was checked. Required when the ledger contests the piece.' },
    ],
    notes: 'The goods are kept 30 days (`until`); /v1/staff/evidence/return with `evidence` puts them back. staff-trail: the piece is contested; send trail true, and record a check on the seller character\'s own copy first (/v1/staff/contested/trail).',
  },
  {
    path: '/v1/staff/market/reported', group: 'desk', title: 'Reported market listings', what: 'Lists open market listings and auctions that players reported.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `type` is listing or auction. Use `id` as `listing` in /v1/staff/market/pull or /v1/staff/market/remove.',
  },
  {
    path: '/v1/staff/me', group: 'session', title: 'My session', what: 'Reads this session\'s handle, role, owner flag and expiry times.', role: 'mod', kind: 'read',
    body: [],
    notes: '`role` is \'admin\' or \'moderator\'. On ANY session route, `poll: true` in the body means the request does not count as activity (idleAt does not move): use it for timers. A dead session answers staff-session (401); over 120 requests a minute answers rate (429).',
  },
  {
    path: '/v1/staff/message', group: 'message', title: 'Message on screen', what: 'Shows a short message in the middle of one player\'s screen.', role: 'mod', kind: 'act', danger: true,
    body: [
      { name: 'target', type: 'id', required: true, note: 'Account id. A name is not accepted here.' },
      { name: 'text', type: 'text', required: true, note: '1 to 200 characters, one line (white space is collapsed).' },
    ],
    notes: 'One message every 5 seconds a staff member (staff-message-rate, 429). `message` is a /v1/staff/messages row; its `state` is sent, delivered, ok, not-confirmed or old-game, with `label` the words to show.',
  },
  {
    path: '/v1/staff/messages', group: 'message', title: 'Sent messages', what: 'Lists on-screen messages and whether each was delivered and acknowledged.', role: 'mod', kind: 'read', paging: 'before/next',
    body: [
      { name: 'target', type: 'id', note: 'Optional filter: the player\'s account id.' },
      { name: 'before', type: 'int', note: 'Send the answer\'s `next`.' },
    ],
    notes: 'Page of 50. A Moderator sees only their own messages; an Admin everyone\'s. `staff` is {id, name}. Kept 30 days.',
  },
  {
    path: '/v1/staff/mod/add', group: 'team', title: 'Add a Moderator', what: 'Makes a registered player a panel Moderator.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'handle', type: 'string', required: true, note: 'Handle of a registered account that is not staff, banned or cut off.' },
    ],
    notes: 'A member an owner cut off answers staff-suspended: only an owner\'s invite brings them back.',
  },
  {
    path: '/v1/staff/mod/remove', group: 'team', title: 'Remove a Moderator', what: 'Removes a panel-added Moderator and revokes their keys and sessions.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'handle', type: 'string', required: true, note: 'Handle of a Moderator added from the panel.' },
    ],
    notes: 'A Moderator the config names answers staff-config. A player who is no panel Moderator answers no-staff.',
  },
  {
    path: '/v1/staff/mods', group: 'team', title: 'Panel Moderators', what: 'Lists the Moderators added from the panel and those the config names.', role: 'admin', kind: 'read',
    body: [],
    notes: '`config` is an array of lower-case handles the config lists (not Admins); the panel cannot remove those.',
  },
  {
    path: '/v1/staff/monster/flag', group: 'feeds', title: 'Flag a spawner', what: 'Opens a spawn case on a player from the monster watch.', role: 'admin', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'note', type: 'text', note: 'Added to the case line. Max 200.' },
    ],
    notes: 'Answers the spawn case\'s id (the one already open, if any). Spawn cases are an Admin\'s. flag-failed (500): try again a second later.',
  },
  {
    path: '/v1/staff/monsters', group: 'feeds', title: 'Monster watch', what: 'Ranks players by monsters owned, spawn asks over budget and refusals.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `monsters` is measured, not measured or no report: say which. `live` is null or {owned, regular, elite, boss, sea}. `asks` is [{kind, asks, budget}]; `others` {n, readers}.',
  },
  {
    path: '/v1/staff/mute', group: 'reports', title: 'Mute a player', what: 'Mutes an account for some minutes, or lifts its mute, and closes the case.', role: 'mod', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
      { name: 'click', type: 'string', required: true, note: 'One-time id for this press, /^[\\w-]{8,64}$/. Required: the same click sent twice is one act (answers repeat true).' },
      { name: 'minutes', type: 'int', required: true, note: '0 to 10080 (one week). 0 lifts the mute.' },
      { name: 'reason', type: 'text', note: 'Kept in the strike record. One line, max 200.' },
    ],
    notes: '`until` is unix seconds (0 when lifted). A mute closes the case it answers as actioned; minutes 0 touches no case. `click` is required even for a lift. Staff and yourself are protected. A Moderator cannot shorten or lift an Admin\'s mute (admin-sanction) or act on a spawn case (not-developer). staff-claimed: another member holds the case. A repeated click answers {ok, repeat, target, name}.',
  },
  {
    path: '/v1/staff/net', group: 'feeds', title: 'Network bursts', what: 'Ranks players the relay reported for sending too many frames.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'window', type: 'enum', enum: ['10s', '1m', '10m'], note: 'The window the rate is ranked by. Default 10s.' },
      { name: 'kind', type: 'enum', enum: ['all', 'move', 'act', 'hit', 'trade', 'foe', 'chat', 'other'], note: 'Only players who sent this kind of frame. Default all.' },
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent (most urgent first).' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. Only players over a relay limit are ever listed. `asOf` is when the last window came (null: none): show it, missing data is not all quiet. `perS` is {frames, bytes}.',
  },
  {
    path: '/v1/staff/notes', group: 'desk', title: 'Staff notes', what: 'Reads the shared staff notes on one player, newest first.', role: 'mod', kind: 'read', paging: 'before/next', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'before', type: 'int', note: 'Note id: send the answer\'s `next`.' },
    ],
    notes: 'Page of 25. The newest 200 notes a player are kept.',
  },
  {
    path: '/v1/staff/notes/add', group: 'desk', title: 'Add a staff note', what: 'Adds a short shared staff note to one player.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'text', type: 'text', required: true, note: '1 to 500 characters after trimming; control characters become spaces.' },
    ],
    notes: '`note` is {id, at, by, byName, text}. A note cannot be edited or removed.',
  },
  {
    path: '/v1/staff/notice', group: 'desk', title: 'Post a server notice', what: 'Posts a server notice on every notice board for 1 to 14 days.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'subject', type: 'text', required: true, note: 'Max 60 characters.' },
      { name: 'body', type: 'text', required: true, note: 'Max 800 characters and 40 lines.' },
      { name: 'days', type: 'int', required: true, note: '1 to 14.' },
      { name: 'rid', type: 'string', required: true, note: 'Request id you make up, /^[A-Za-z0-9_-]{8,40}$/. The same rid again answers the first notice with repeat true.' },
    ],
    notes: 'Every player sees it. The panel has no route that removes a notice.',
  },
  {
    path: '/v1/staff/order', group: 'orders', title: 'Signed order', what: 'Runs one staff route from outside the panel, proven by an order key signature.', role: 'mod', kind: 'act', danger: true,
    body: [
      { name: 'handle', type: 'string', required: true, note: 'The ordering member\'s handle. Trimmed, lower-cased, max 64.' },
      { name: 'ts', type: 'int', required: true, note: 'Unix seconds when signed. Within 300 s of the service clock and later than the key\'s last used ts.' },
      { name: 'path', type: 'string', required: true, note: 'The staff route to run, e.g. /v1/staff/cases. Must be a staff route and not a forbidden one.' },
      { name: 'body', type: 'object', note: 'The route\'s own body. Default {}. Must be an object, not an array or null.' },
      { name: 'sig', type: 'string', required: true, note: 'Ed25519 signature, base64url, by an enrolled order key over `dfo-staff:v1:order:<handle lower-case>:<ts>:<sha256 hex of path + "\\n" + canonical JSON of body>`.' },
    ],
    notes: 'No session header. The answer is the named route\'s own answer or error. Canonical JSON: object keys sorted, undefined dropped, no spaces. The member must be staff, on CLAUDE_ORDER_HANDLES and not banned. An order is never an owner. Forbidden paths: login, enroll, logout, keys, key/forget, invite, claim, release, order, order-key/*, hide, follow. The whole request stays under 4096 bytes. Not for the panel UI itself.',
  },
  {
    path: '/v1/staff/order-key/add', group: 'orders', title: 'Add an order key', what: 'Enrolls a public key that may sign orders as this member.', role: 'mod', kind: 'act', danger: true,
    body: [
      { name: 'publicKey', type: 'string', required: true, note: 'Ed25519 public key: raw 32 bytes, base64url, no padding.' },
      { name: 'label', type: 'text', required: true, note: 'A name for the key, 1 to 40 characters.' },
    ],
    notes: 'Only a member on CLAUDE_ORDER_HANDLES (anyone else answers staff-admin). At most 2 live keys (order-keys-full). order-key-bad: not a key, no label, or the key is already enrolled. Needs a live panel session.',
  },
  {
    path: '/v1/staff/order-key/list', group: 'orders', title: 'Order keys', what: 'Lists this member\'s order keys, or another member\'s for an owner.', role: 'mod', kind: 'read',
    body: [
      { name: 'handle', type: 'string', note: 'Another member\'s handle. Owner only; omit for your own keys.' },
    ],
    notes: 'The newest 20, revoked ones included (`revokedAt` set). Naming another member without being an owner answers staff-owner.',
  },
  {
    path: '/v1/staff/order-key/revoke', group: 'orders', title: 'Revoke an order key', what: 'Revokes an order key for good.', role: 'mod', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Key id from /v1/staff/order-key/list, max 64.' },
    ],
    notes: 'Your own keys; an owner may revoke any member\'s. Another member\'s key answers no-key for a non-owner.',
  },
  {
    path: '/v1/staff/player', group: 'players', title: 'Player profile', what: 'Reads a player\'s summary card and one tab of their profile.', role: 'admin', kind: 'read', paging: 'from/next', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'tab', type: 'enum', enum: ['overview', 'skills', 'equipment', 'inventories', 'market', 'trades', 'economy', 'history'], note: 'Omit to open the profile: answers card, badges, first and the first tab\'s data.' },
      { name: 'char', type: 'string', note: 'Character id for skills, equipment, inventories and economy. Default: the living one played last.' },
      { name: 'section', type: 'enum', enum: ['listings', 'sales', 'purchases', 'auctions', 'bids', 'orders', 'fills', 'findings', 'acts', 'against', 'filed'], note: 'One section of the market or history tab to page with `from`.' },
      { name: 'from', type: 'int', note: 'Offset of the page for inventories, trades, economy gains, or the named `section`.' },
      { name: 'where', type: 'enum', enum: ['carried', 'bag', 'wagon', 'furnisher', 'repairer', 'home', 'other', 'stores', 'vault', 'escrow', 'deliveries', 'market-gold', 'letters'], note: 'Inventories filter: the place.' },
      { name: 'q', type: 'string', note: 'Inventories filter: part of an item name, max 32.' },
      { name: 'type', type: 'string', note: 'Inventories filter: an item group from the answer\'s `groups`, max 32.' },
      { name: 'quality', type: 'int', note: 'Inventories filter: quality at least this.' },
      { name: 'min', type: 'int', note: 'Inventories filter: worth at least this much gold.' },
      { name: 'order', type: 'enum', enum: ['name', 'worth', 'count'], note: 'Inventories sort, applied before paging.' },
      { name: 'days', type: 'int', note: 'Economy tab range, 1 to 30. Default 7.' },
    ],
    notes: 'With `tab`, only target, tab and data come back. `badges` is {tab: {count, level, why}}. `data` by tab: overview {account, sanctions, openCases, devices, characters}; skills {character, seq, savedAt, judgedSeq, saved, trustedLevel, save, findings}; equipment {…, worn, findings}; inventories {…, purse, banks, groups, items, next, total, findings} (page 50; each item has where, li, i, name, key, count, worth: use at [li, i] and `seq` for /v1/staff/item/take); market and history {section: {rows, next}}; trades {keptDays, next, trades}; economy {days, char, hours, gains, next, characters}.',
  },
  {
    path: '/v1/staff/player/devices', group: 'players', title: 'Player devices', what: 'Lists the devices an account is signed in on.', role: 'admin', kind: 'read', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: 'At most 50 devices, the last seen first.',
  },
  {
    path: '/v1/staff/player/rename', group: 'players', title: 'Rename a player', what: 'Changes an account\'s handle, or one of its characters\' names.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'target', type: 'id', required: true, note: 'Account id. A name is not accepted here.' },
      { name: 'to', type: 'string', required: true, note: 'The new name. A handle: 3 to 24 characters, starts with a letter, no spaces, not an email. A character name: max 32, no control characters.' },
      { name: 'char', type: 'string', note: 'Character id (r + 20 hex) of this account. Given: renames that character. Omitted: renames the account\'s handle.' },
    ],
    notes: 'A handle on any role or title list is never renamed, to or from (rename-listed). rename-taken: another account has the name. rename-moved: the name changed under the act; read again. `char` is in the answer only for a character rename.',
  },
  {
    path: '/v1/staff/player/signout', group: 'players', title: 'Sign out everywhere', what: 'Ends every game session of a registered account.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'target', type: 'id', required: true, note: 'Account id. A name is not accepted here.' },
    ],
    notes: 'Refused for a guest account (no-handle): its sessions are its only way in. `revoked` counts the sessions ended.',
  },
  {
    path: '/v1/staff/players', group: 'players', title: 'Search players', what: 'Searches registered accounts by handle or character name prefix.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'q', type: 'string', note: 'Prefix of a handle or a character name, any case, max 32. Empty lists everyone.' },
      { name: 'online', type: 'bool', note: 'true: only accounts playing now.' },
      { name: 'ban', type: 'enum', enum: ['not-banned', 'banned', 'all'], note: 'Default not-banned.' },
      { name: 'from', type: 'string', note: 'Cursor: send the answer\'s `next` string (the last handle).' },
    ],
    notes: 'Page of 25, by handle. Guests (no handle) are never listed. `characters` is [{id, name, playing, dead, held}].',
  },
  {
    path: '/v1/staff/reactions', group: 'feeds', title: 'Bot check reactions', what: 'Reads a player\'s combat reaction times beside the population\'s.', role: 'admin', kind: 'read', paging: 'before/next', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'before', type: 'int', note: 'Send the answer\'s `next`.' },
    ],
    notes: 'Page of 25 episodes. `player` and `population` are the same summary fields. `pattern` true at 5 or more episodes. A reaction time carries network delay: it can flag a player, never prove botting.',
  },
  {
    path: '/v1/staff/reactions/keep', group: 'feeds', title: 'Keep reactions as evidence', what: 'Keeps a player\'s reaction rows for 90 days, or lets them expire.', role: 'admin', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'keep', type: 'bool', note: 'true keeps the rows 90 days. Anything else lets them go at their 14 days again.' },
    ],
    notes: '`rows` counts the rows changed. `keptUntil` is null when let go.',
  },
  {
    path: '/v1/staff/release', group: 'reports', title: 'Release a case', what: 'Lets go of a case this member has claimed.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
    ],
    notes: 'Answers no-case when you do not hold the claim. Never through /v1/staff/order.',
  },
  {
    path: '/v1/staff/rollback', group: 'realm', title: 'Roll back a character', what: 'Previews, then rolls a character back to its last clean save.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'confirm', type: 'bool', note: 'Omit for the preview. true does the rollback.' },
      { name: 'note', type: 'text', note: 'Staff note, max 300. Optional.' },
    ],
    notes: 'Preview (no confirm) answers character, from, to, cleanAt, blocked, removalKept, playing, held, keepsStaffHold, wealth {now, then}, notUndone {stores, drakes, marketPurse}. `blocked` is null or the word a confirm would be refused with. Confirm answers {ok, seq, held}. Refused while a staff removal from the character is kept (staff-remove-pending).',
  },
  {
    path: '/v1/staff/settings', group: 'desk', title: 'My panel settings', what: 'Reads this member\'s saved panel settings document.', role: 'mod', kind: 'read',
    body: [],
    notes: '`settings` is {} and `at` null when nothing was saved.',
  },
  {
    path: '/v1/staff/settings/save', group: 'desk', title: 'Save panel settings', what: 'Replaces this member\'s saved panel settings document.', role: 'mod', kind: 'act',
    body: [
      { name: 'settings', type: 'object', required: true, note: 'The whole document. Allowed keys only: home, lists, order, look, window, alerts, nameplates. At most 4000 bytes of JSON.' },
    ],
    notes: 'Shapes: home {watches: [{id (max 40), top?: 3|5|10, show?: bool}] max 40}; order {menu|tabs|lists: \'urgent\'|\'usual\'}; look \'ember\'|\'iliac\'|\'8bit\'; lists, window, alerts, nameplates any object. The game\'s staff view reads nameplates {dist: 50|100|200|350, esp: bool, lines: bool}. Any other key answers settings-bad. The whole request body must stay under 4096 bytes.',
  },
  {
    path: '/v1/staff/status', group: 'status', title: 'Server status', what: 'Reads the server status tiles: players, load, activity and health.', role: 'admin', kind: 'read',
    body: [],
    notes: '`level` is grey, amber or red. The health tile has `checks` in place of values and sources. Poll with `poll: true`. Parts are kept 10 s to 5 min by the service.',
  },
  {
    path: '/v1/staff/strikes', group: 'reports', title: 'Strike record', what: 'Reads an account\'s strikes, next penalty, current mute or ban and last acts.', role: 'mod', kind: 'read', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'case', type: 'string', note: 'Case id from /v1/staff/cases. Default: the account\'s open chat case (an Admin: else its spawn case).' },
    ],
    notes: '`record` is {ok, target, name, strikes, next, mutedUntil, bannedUntil, banReason, history:[{kind, until, reason, by, case, at, voided?}]}. `next` is a mute\'s minutes or the word ban. `claim` is the open case\'s claim or null.',
  },
  {
    path: '/v1/staff/talk', group: 'freeze', title: 'Open a staff chat', what: 'Opens a staff chat thread with a player who is not frozen.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: '`why` is talk or freeze. The player joins on the first staff line (`playerIn`). If a thread is open already it answers that thread.',
  },
  {
    path: '/v1/staff/team', group: 'team', title: 'Staff team', what: 'Lists every staff member with keys, live sessions, invite and suspension.', role: 'owner', kind: 'read',
    body: [],
    notes: '`role` is the role their lists give (\'admin\' or \'moderator\'), even while `suspended`.',
  },
  {
    path: '/v1/staff/trade-hold', group: 'realm', title: 'Hold trade', what: 'Puts a staff trade hold on one character, or every character of an account.', role: 'admin', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'id', type: 'string', note: 'Realm character id: holds that one character. Omit it and send target or name to hold every living character of the account.' },
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'note', type: 'text', note: 'Staff note, max 300. Optional.' },
    ],
    notes: '`held` is [{id, name}] of the characters now held. With `id` present, target and name are ignored. A staff hold stands through a rollback; only /v1/staff/trade-unhold lifts it.',
  },
  {
    path: '/v1/staff/trade-holds', group: 'realm', title: 'Trade holds', what: 'Lists characters whose trade is held or flagged for review.', role: 'admin', kind: 'read', paging: 'from/next',
    body: [
      { name: 'sort', type: 'enum', enum: ['urgent', 'newest'], note: 'Default urgent (most urgent first).' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 25. `account` is {id, name}. `held` is the hold\'s kind (staff, law, budget, …) or null. Use a character `id` with findings, trade-unhold, rollback and the fix routes.',
  },
  {
    path: '/v1/staff/trade-unhold', group: 'realm', title: 'Lift a trade hold', what: 'Lifts a character\'s trade hold, excuses its finding and refills its allowance.', role: 'admin', kind: 'act', danger: true,
    body: [
      { name: 'id', type: 'string', required: true, note: 'Realm character id, shape r + 20 hex.' },
      { name: 'note', type: 'text', note: 'Staff note, max 300. Optional.' },
    ],
    notes: 'More than a lift: the standing finding is excused (the same finding holds nothing again), strikes and timed holds are cleared and the allowance is refilled. Say so on the button.',
  },
  {
    path: '/v1/staff/unban', group: 'reports', title: 'Unban a player', what: 'Lifts an account\'s ban and keeps the record.', role: 'mod', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
      { name: 'click', type: 'string', note: 'One-time id for this press, /^[\\w-]{8,64}$/. Optional: the same click sent twice is one act (answers repeat true).' },
    ],
    notes: '`until` answers 0. A ban an Admin set is lifted by an Admin alone (admin-sanction; /v1/staff/banned\'s `banAdmin`). Touches no case.',
  },
  {
    path: '/v1/staff/unfreeze', group: 'freeze', title: 'Unfreeze a player', what: 'Lifts an account\'s freeze and closes its freeze chat.', role: 'admin', kind: 'act', danger: true, oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: '`until` answers 0 and `reason` null. `live` false: saved, not live yet.',
  },
  {
    path: '/v1/staff/watch', group: 'desk', title: 'My watchlist', what: 'Lists the players this member watches.', role: 'mod', kind: 'read',
    body: [],
    notes: 'One page: at most `max` (50) players. `next` is always null. Each member has their own list.',
  },
  {
    path: '/v1/staff/watch/add', group: 'desk', title: 'Watch a player', what: 'Adds a player to this member\'s watchlist.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: '`repeat` true when already watched. At most 50 players (watch-full).',
  },
  {
    path: '/v1/staff/watch/events', group: 'desk', title: 'Watchlist events', what: 'Reads who on the watchlist is online and their events of the last day.', role: 'mod', kind: 'read', paging: 'from/next',
    body: [
      { name: 'since', type: 'int', note: 'Unix seconds: events after it. Never older than 24 hours ago. For the next poll send the last answer\'s `cursor`.' },
      { name: 'until', type: 'int', note: 'Unix seconds: events up to it. For further pages of one read send the first page\'s `cursor`.' },
      { name: 'from', type: 'int', note: 'Offset of the page: send the answer\'s `next`. Default 0.' },
    ],
    notes: 'Page of 50. `online` is [{sub, name, at}]. Event `kind`: report (+reason, case) for everyone; an Admin also gets case (+case), flag (+flag, character), trade (+with, withName, gold, items) and sale (+side, with, withName, total, currency, units, what). Good for polling with `poll: true`.',
  },
  {
    path: '/v1/staff/watch/remove', group: 'desk', title: 'Stop watching', what: 'Removes a player from this member\'s watchlist.', role: 'mod', kind: 'act', oneOf: ['target'],
    body: [
      { name: 'target', type: 'id', note: 'Account id. Send target or name: one is required. A valid id is looked up by id alone.' },
      { name: 'name', type: 'string', note: 'Handle (any case) or a guest name, max 64. Used when target is not a valid id.' },
    ],
    notes: '',
  },
]);
