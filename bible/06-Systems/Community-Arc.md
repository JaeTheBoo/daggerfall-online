# Community features

The players' own requests for the online game: a chat with channels, resizing, dice, actions, colours and pings; a
loot window with a tab per body; an Inspect card for a player in front of you; duels in a ring of light; letters to
players who are away; and journal pages shown or sent to others. The player meets them in the chat panel, the friends
panel's Letters tab, the F-menu on another player, and the loot window. None is a DFU member: Daggerfall Unity has no
chat or online play.

## How it works

**Channels** (`src/net/chat.js` `CHAT_TABS`; the host is `scenes/world.js`).

| Channel | Who hears | Carried by |
|---|---|---|
| World | everyone online | the World channel |
| Region | everyone in the player's politic region | a room per region, joined once the region has held `CHAT_REGION_HOLD_MS` (5 s) |
| Lang | everyone in the chosen language channel (`/lang`) | a room per language (`CHAT_LANGS`); open only while chosen |
| Trade, LFG | those who listen (below) | a room each |
| Party | the party's members | the hub's link, `ch: 'party'`; open only in a party |
| Guild | the guild's members online | the hub's link, `ch: 'guild'`; open only in a guild |
| Local | bodies within `CHAT_SAY_RANGE` (60) | the presence session's room |
| Private | one player online, and the sender | the hub's link, `ch: 'pm'`; open once `/pm` names a player |

The log keeps each channel's lines (`ChatLog`). Bubbles stand over a speaker's head for a line on any channel the
hearer received, except an out-of-character aside.

**Tabs** (`src/net/chatViews.js`, pure; `src/ui/chatTabDialog.js`). The bar holds the player's own tabs, not the
channels. A tab is a name and the kinds of line it shows: the channels and **System messages**. The first tab is
**Global**, which shows every kind. The **+** stands right after the last tab, and Social at the bar's far end. It
opens the tab popup: a name, a box for each kind, **Cancel** and **Save**. Nothing is kept before **Save**, and a name
the word filter catches is refused (`textCaught`). A right click on a tab opens **Options**, the same popup filled in,
and **Delete**. With no tab left, the bar keeps the **+** and says how to make one. A player keeps at most
`CHAT_VIEWS_MAX` (8) tabs with names of up to `CHAT_VIEW_NAME_MAX` (16) characters, saved as `chatTabs` and
`chatTabActive`.

**What a tab shows.** A tab shows only the kinds ticked for it. The player's own lines and the game's answers show
only where their channel or system messages are ticked. The Staff thread alone shows on every tab: staff must always
reach the player, and no box ticks it. A tab of one channel marks only the lines from other channels; a tab of several
marks each line with its channel. A game notice is one line in each tab that shows system messages. Each tab counts its
own unread lines, never the player's own; the Chat button counts each unread line once, however many tabs show it. The
peek over the world draws the open tab's newest lines, and never a line the tab does not show.

**Trade and LFG follow the tabs.** A tab that shows Trade or LFG listens to it, and with no tab showing it the player
leaves it. When the player joins or leaves another way (`/join`, `/leave`, `/t`, `/lfg`, the picker, Settings), the tab
in front ticks it or every tab unticks it, so a channel listened to is always one a tab shows. On the first look the
tabs decide: Global shows both, so a new player listens to both.

**The channel typed in** (`src/ui/chatTalkPicker.js`, `src/scenes/chatTalkHost.js`). Left of the field stands the
channel a line goes to, in that channel's colour, and the typed text takes the colour too. A click, or Shift+Tab from
the field and then Down, lists each channel the player can talk in now. World, Region, Trade, LFG and Local are always
listed; Party, Guild, Language and Staff only while open. Choosing Trade or LFG joins it. The tab in front never moves
the channel typed in.

**Lines and commands** (`src/net/chatCommands.js`, pure). `/world` `/w`, `/region` `/r`, `/trade` `/tr` `/t`, `/lfg`,
`/guild` `/gu` `/g`, `/party` `/p`, `/local` `/l` `/say` `/s`, `/lc`, `/ooc`, `/pm` `/msg`, `/lang`, `/join`, `/leave`,
`/help` `/?`, and `//text` for a line starting with a slash. A channel command with text says the line on that channel
and makes it the channel typed in. On its own it only switches, or says why it cannot: no party, no guild or no language
chosen. `/ooc` is an aside on Local and switches nothing. A line starting with a slash is a command or is refused in
words, kept in the field to mend. `((text))` on any channel is an aside out of character, drawn dimmed. `/me` says an
action ("Bran looks around"); emote gestures are aimed at players nearby (`EMOTES`). `/rp` draws a roleplay line in
green italics. Emoji stay whole.

**Private messages** (`src/scenes/chatPmHost.js`, `server/src/privateLines.js`). `/pm <name>` makes the private channel
the channel typed in, named for that player; `/pm <name> <words>` says the words to them and switches too. A name of
more than one word goes in quotes. The picker shows the player's name in pink and never lists the private channel. The
hub finds the player by the name's fold (`foldFind`: case, spaces and apostrophes do not matter) and never finds a
hidden staff member. It passes the line to that player's sockets and echoes it to the sender as the receipt. A line the
hub cannot pass on is answered to the sender alone (`{t:'pmfail', to, why}`), and the sender sees a red line: "The
player is offline currently." when nobody online has the name, and "Message could not be received." otherwise.

**What a private line can reach.** A line to the sender's own name, a name two players share or a frozen player goes
nowhere. With no echo in `PM_RECEIPT_MS` (8 s), the sender sees "Message could not be received." too. The sender's own
line wears "To" and the player's name; a line from another player wears "Private" and pings. Dice are never rolled in
one. The hub's budget is `PM_CHAT_ROOM_HZ_MAX` (40 lines a second), apart from every channel's, and a relay from
`PM_RELAY_MIN` (world399) passes private lines. A mute, a block, a report and the new voice's pace hold a private line
as they hold any line (`11-Multiplayer/Chat-Safety-Arc.md`).

**Dice** (`src/net/dice.js`). The client asks `{t:'roll', n, m, k}` (up to `ROLL_DICE_MAX` dice of up to
`ROLL_SIDES_MAX` sides); the relay rolls from its own CSPRNG without bias and says the result as a frame no player can
send.

**The panel** (`src/ui/chatPanel.js`). Opening lands on the newest line. A corner grip drags the width (and the text's
scale with it, `width / 440` within 0.8 to 1.8) and the height; arrow keys step it and a double click resets it, saved
as `chatWidth` and `chatListHeight`. The friends panel places itself beside or below the chat's footprint. Plain lines
take their channel's colour (`src/ui/chatColours.js` `CHANNEL_COLOURS`: World white, Region green, Guild purple, Local
grey, Party teal, Language coral, Trade gold, LFG blue, private messages pink), each at 4.5:1 contrast or better; names
are never their line's colour. The field and the channel picker take the colour of the channel typed in (`talkRules`). A
line naming the player with `@Name` is a ping: a gold wash, a gold count until read, a chime. The roster and the hide
button are `06-Systems/Chat-Roster-And-Names.md`.

**The loot window holds the pile.** Bodies stacked in one place each get a tab in the loot window, since DFU's single
activation ray only strikes the front one.

**Inspect** (`src/ui/profileWindow.js`). The F-menu's first row on another player (`src/ui/socialMenu.js`; on touch the
HUD's button) opens their profile: glyph, name, title, stats, worn gear and duel record.

**Duels.** From the Inspect card's **Challenge**: an ask, a yes, and the challenger's start, within `DUEL_RANGE_M`
(10 m), outdoors only. A challenge stands `DUEL_ASK_TTL_MS` (30 s); a declined one is not re-sent within
`DUEL_REASK_MS`. The ring is `DUEL_RADIUS_M` (12 m) about the midpoint in the world frame; each client's motor keeps its
own body in it, and doors, maps and rest are shut. Weapons, bows and spells all count; the loser drops to 1 health and
both are healed at the end. The relay referees the bout, its blows, the ring and the end (`src/net/duel/duelRef.js`);
the record is claimed once on the account and shown on the profile and the main menu.

**Letters** (`server-account/src/letters.js`, law `src/net/letterLaw.js`). A registered player writes to another by
handle from the friends panel's Letters tab (a friend's row has **Letter**, a letter has **Reply**). The world tab says
when letters arrive. Bounds: `LETTER_SUBJECT_MAX` (60), `LETTER_BODY_MAX` (800), `LETTER_LINES_MAX` (40); refused,
never cut. `LETTERS_SENT_MAX` (20) an hour and `LETTERS_PAIR_MAX` (5) to one reader (`mail-rate`); a reader keeps
`LETTERS_INBOX_MAX` (50) and a full box refuses the sender. Guests can do neither; nobody writes to themselves; a muted
player writes to nobody.

**Journal pages.** The journal is DFU's notebook (`src/systems/notebook.js`). A note has **Share** to show it to a
player standing near, or can be sent as a letter; a page received can be kept in the reader's own journal.

## Rules

- Each request handled head-on and thoroughly (Mac).
- The Inspect card shows glyph, name, title, stats and worn gear (Mac).
- The chat is dragged to resize, with the text (Mac).
- Party chat shows only in a party; World lines do not carry over to Region (Mac).
- Bubbles over the player for chat on any channel (Mac).
- Duels: invited from Inspect, trapped in a transparent ring, weapons, bows and spells count, the loser drops to 1
  health and both are healed, a duel K/D on the profile, outdoors only, recorded per account (Mac).
- One chat tab, **Global**, holds every channel. **+** makes another, a name and the kinds it shows, kept only on
  **Save** beside **Cancel**. A right click on a tab gives **Options** and **Delete** (the owner).
- The channel typed in stands left of the field in its colour, and a click chooses another, private messages aside.
  Typed text takes the channel's colour (the owner).
- `/w`, `/r`, `/t`, `/lfg`, `/g` and `/l` alone switch to World, Region, Trade, LFG, Guild and Local; with text they
  say the line there and switch (the owner).
- Party and Language stay channels. Ticking Trade or LFG on any tab joins it, and Global ticks both (the owner).
- `/pm <target>` switches to a private message to that player, and `/pm <target> <text>` sends one. Private messages
  are pink, and Language moves off pink (the owner).
- A private message that fails tells its sender alone, in red: "The player is offline currently." when the player is
  not online, and "Message could not be received." when it is not received or sent (the owner).
- Private messages follow the same rules as other chat: the filter, mute, block, /report and staff tools (the owner).
- `/rp` italicises in green (Mac).
- Chat colours must all be readable; a name is never its line's colour (Mac).
- A roll is the relay's, never a number the client chose.
- A letter is the account service's, since it outlives a session; the mute stops a letter as it stops a chat line.

## Code and tests

- `src/net/chat.js`, `src/net/chatCommands.js` - channels, commands, lines
- `src/net/chatViews.js`, `src/ui/chatTabDialog.js` - the player's tabs and their popup
- `src/ui/chatTalkPicker.js`, `src/scenes/chatTalkHost.js` - the channel typed in
- `src/scenes/chatPmHost.js`, `server/src/privateLines.js` - private messages
- `src/ui/chatPanel.js`, `src/ui/chatColours.js` - the panel, sizes, colours, pings
- `src/net/dice.js` - dice
- `src/ui/profileWindow.js`, `src/ui/socialMenu.js` - Inspect
- `src/net/duel/` - duels
- `src/net/letterLaw.js`, `src/net/mail.js`, `server-account/src/letters.js` - letters
- `test/net/chat1.test.js`, `test/net/chatchan.test.js`, `test/net/chathelp.test.js` - channels and commands
- `test/net/chatviews.test.js`, `test/ui/chattabs.test.js` - the tabs, their lines, unread, popup and menu, Trade and
  LFG following them
- `test/scenes/chattalkhost.test.js` - the channel typed in
- `test/scenes/chatpmhost.test.js`, `test/net/privatelines.test.js` - private messages: `/pm`, the receipt, the red
  lines, the hub's search and its refusals
- `test/ui/chatscroll.test.js`, `test/ui/chatsize.test.js`, `test/ui/chatcolours1.test.js`, `test/ui/chattrade1.test.js`
  - the panel, sizes, colours, Trade and LFG
- `test/net/dice1.test.js`, `test/net/emote1.test.js` - dice and actions
- `test/ui/lootstack.test.js` - the loot window's tabs
- `test/ui/inspect1.test.js` - Inspect
- `test/net/duel_wire.test.js`, `test/server/duel_record.test.js` - duels
- `test/server/mail1.test.js`, `test/net/journal1.test.js` - letters and pages
