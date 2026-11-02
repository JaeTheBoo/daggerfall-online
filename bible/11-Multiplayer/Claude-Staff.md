# Claude as Staff

Claude is a staff account that only monitors and reports. It reads what the account service already stored about players and
writes suggestions for staff members to accept or dismiss. It never acts, it is not visible to players, and it never talks in
chat. Staff meet it in the Staff Panel as a list of suggestions. The code is `server-account/src/claudeStaff.js`,
`staffClaude.js` and `staffOrder.js`.

## How it works

**The switch.** `CLAUDE_STAFF` in `server-account/wrangler.toml` is `"on"`; `"off"` stops it at the next deploy. Off, or with no `ANTHROPIC_API_KEY`, the
minute job returns before it reads a row or opens a connection. It does not change `MOD_AI`.

**No sign-in.** Claude runs inside the account service on its minute clock, like the chat reviewer. It writes as the staff
account named by `CLAUDE_STAFF_HANDLE` (default `Claude`). A panel sign-in or enrolment for that handle is always refused
with `staff-login`, so nobody can drive the account from a panel.

**The sweep.** Every 15 minutes it gathers what is new since its last run and sends one batched call to
`CLAUDE_STAFF_MODEL`, answered under a JSON schema. The sources are the chat-report cases with the reviewer's shadow verdict,
Network bursts, the Monster watch, the bot check's reaction timing, copies found, gains no witness explains, trade holds and
the bot-ring query. With fewer than `CLAUDE_STAFF_QUIET_MIN` players online it runs every two hours instead and covers
everything since the last run; it is `"0"`, so the sweep always runs every 15 minutes. The last run is one row in `claude_state`.

**What the model sees.** Players' words go in as JSON inside one tag, with every `<` and `>` escaped, and the prompt says they
are data. Accounts are labelled P1, P2 and so on; no name or id is sent. A call the API never answered is given back. The
day's calls are capped by `CLAUDE_STAFF_DAILY_MAX` and counted in `mod_ai_days` under the key `<day>:claude`.

**Hands off.** When a subject has an open case that a staff member holds with a live claim, or an active freeze, the sweep
writes no suggestion for that subject and leaves the case alone.

**The bot-ring query.** It needs no model. A receiver is a candidate only when all three hold: two or more accounts sent it
goods in free one-way trades (at least three each, nothing or almost nothing back); each of those accounts plays a scripted
pattern (round the clock, near-equal gaps between harvests, or the same four hours each night in the UTC small hours); and
the receiver claimed little from raids, bounties and camps. Free trades alone flag nothing.

**Suggestions.** Each row in `claude_suggestions` has a kind, the subject account, an optional case id, an urgency, a
summary, the evidence as stored, and one suggested act from the staff doors that already exist (mute, trade hold, watch).
Suggestions show on the Staff Panel only; Claude posts no Discord card.
**The risk score.** `CLAUDE_STAFF_WRITER` is `"script"`, so plain code writes the reports and no model is called. Each
finding adds points to the player's score in `claude_risk`. The score halves for every day since it was last raised, and
stops at 100. At 40 the player gets a report that reads "Risk N of 100" with what was found. At 70 it is urgent. Turn
angles and death rates are not used, because strong players would trip them.

**The points.** Item copies add 40 each, up to 60. Unexplained gains add 30, plus 10 per extra finding, up to 50. Gold for
nothing from scripted givers adds 35, and node materials alone add 25. A scripted node farmer adds 30, plus 15 when it feeds a guild
treasury or vault and 10 at 60 or more harvests an hour played. A trade hold adds 25, and so do bot-fast reactions. Credible chat reports add 10 each, up
to 30, plus 10 for a reviewer verdict of severity 2 or more. Network bursts and the Monster watch add 5.

**The node farmers.** The busiest node harvesters in the window are read for the same scripted signs as bot-ring givers.
One that shows them is reported as a bot ring with `farmer` set, beside the gold it put in guild treasuries and the pieces it
put in guild vaults.

**The Risk tab.** `/v1/staff/claude/risk` lists the top 50 players by score as it stands now, for Admins and Moderators
alike. Each player shows the findings from the last seven days that nobody dismissed. A node farmer's findings show its
harvests, hours played and harvests an hour. Claude writes to no watchlist.

**Trades.** Players give each other items for free all the time, and that is never a problem. The bot-ring query counts
gold given for nothing back, and materials given free only from a giver who farmed nodes in the window.
Admins read all suggestions; Moderators read the chat reports only.

**Deciding.** Only accounts in `CLAUDE_ORDER_HANDLES` may accept or dismiss, and a refusal is audited as denied. Accepting
records the decision and nothing else. The panel then runs the act through its own door under the deciding member's session,
so the audit log shows who decided and who acted. `/v1/staff/claude/digest` gives those members counts and the top pending
items since a time.

**Orders from outside the panel.** A member on `CLAUDE_ORDER_HANDLES` enrols an Ed25519 public key from their own signed-in
session (`/v1/staff/order-key/add`; two live at most; revoked, never deleted). A request to `POST /v1/staff/order` signed by
that key runs one panel door as that member. The signature covers the handle, a second and a hash of the path and body, and
works once. The same dispatcher a panel session uses checks the role, owner and claim rules, and every audit row carries
`via: claude-project`. Sign-in, key, invite, claim, hiding, following and order-key doors are refused, and every refusal is the word `staff-login`. An order is never an owner: Team, cutting a member off and the audit log answer `staff-owner` to it and stay with a live panel session. No
password is stored and no session outlives the request.

**On a phone.** `staff/index.html` (daggerfalljs.dev/staff/, code in `src/tools/staffPhone.js`) lists the same suggestions
read-only, for staff away from the panel. It signs in through the panel's doors: name, password and the phone's own staff
key, registered once with a Team invite code like any new computer. Its session lives in the tab's memory only. It shows
a report's `evidence.risk` score and its facts, and lists open reports urgent first, then by risk. Each report opens its
player, and an Admin can find any player by name. The player view offers the panel's own acts (mute, freeze, trade hold,
ban, rename, sign out, message, watch) through the same doors under the member's session, so roles and the audit log are the
panel's. A Risk tab lists `/v1/staff/claude/risk`: the players by score, each finding with its facts. It never accepts or dismisses a suggestion.

**Keeping.** The hourly job deletes suggestions after 30 days.

## Open

- The scripted-play signs are starting numbers to tune against real accounts.
- The in-game staff tag for the account belongs to the client and the relay, not to this service.
