//! The Season window's reads in the world (`src/scenes/seasonBookHost.js`): when each board is asked of the service
//! and what the window shows for it. The window is [`crate::menu::enhanced_season`].
//!
//! A standing cannot move while the game is paused, so a board is asked when the window opens (its first read), at
//! most once a minute however often it opens, and never while it stays open. Nothing is asked on a hidden page,
//! while the account service is busy, for a guest or for no one signed in. Every answer is the account's that asked:
//! a different account's reads are dropped. An answer of another season is no standing, and a new season asks again.
//!
//! Departure: the JS fires the asks itself and settles promises. Here [`SeasonReads::source`] answers the asks to
//! send ([`SeasonAsk`]); the caller sends them and hands each reply to [`SeasonReads::answer`] or
//! [`SeasonReads::arena_done`]. The captain's ledger (`sea`) is the caller's to pass to the window as it is.

/// A board asked no oftener than this, ms, and only at a window's opening.
pub const SEASON_BOARD_FRESH_MS: f64 = 60_000.0;
/// The boards the window asks of the service, by the window's row.
pub const SEASON_BOARDS: [&str; 3] = ["spire", "iliac", "gambit"];

/// A board's reply. `season`: the season it says it is of (`boardSeasonOf`), none when it does not say.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer<D> {
    Ok {
        season: Option<i64>,
        data: D,
    },
    /// No session or an auth failure: the read is dropped, never kept.
    SignedOut,
    /// Any other failure: the last good answer stays.
    Failed,
}

/// What the window shows for a board.
#[derive(Debug, Clone, PartialEq)]
pub enum Shown<D> {
    Asking,
    Failed,
    Ok(D),
}

/// An ask to send now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeasonAsk {
    /// One of [`SEASON_BOARDS`].
    Board(&'static str),
    /// The arena holds a board that is not this account's: ask it to refresh.
    ArenaRefresh,
    /// The arena holds none: fetch it.
    ArenaFetch,
}

/// What the host already holds of the arena, read each call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArenaNow {
    /// The arena's board: a stamp that changes with each new board, and the season it says.
    pub board: Option<(u64, Option<i64>)>,
}

/// The window's read: whether someone is signed in, a guest, each board, and the arena (None: no arena live).
#[derive(Debug, Clone, PartialEq)]
pub struct SeasonSource<D> {
    pub signed_in: bool,
    pub guest: bool,
    pub boards: Vec<(&'static str, Shown<D>)>,
    /// The arena's board stamp when shown.
    pub arena: Option<Shown<u64>>,
    pub asks: Vec<SeasonAsk>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum State {
    Asking,
    Ok,
    Failed,
}

#[derive(Debug, Clone)]
struct Read<D> {
    state: State,
    data: Option<(Option<i64>, D)>,
    at: f64,
    out: bool,
    asked_for: Option<i64>,
}

impl<D> Read<D> {
    fn fresh() -> Read<D> {
        Read { state: State::Asking, data: None, at: f64::NEG_INFINITY, out: false, asked_for: None }
    }

    /// Never while one is out; at once for a season never asked for; else only at an opening, a minute on.
    fn wants(&self, season: i64, opening: bool, now: f64) -> bool {
        !self.out && (self.asked_for != Some(season) || (opening && now - self.at >= SEASON_BOARD_FRESH_MS))
    }

    fn ask(&mut self, season: i64, now: f64) {
        self.out = true;
        self.at = now;
        self.asked_for = Some(season);
    }

    fn pending(&self) -> Shown<()> {
        if self.out || self.state == State::Asking {
            Shown::Asking
        } else {
            Shown::Failed
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Turn {
    opening: bool,
    now: f64,
    season: i64,
    may: bool,
}

#[derive(Debug, Clone)]
struct ArenaRead {
    read: Read<()>,
    board: Option<u64>,
    who: Option<String>,
}

/// `createSeasonBook`'s state.
#[derive(Debug, Clone)]
pub struct SeasonReads<D> {
    reads: Vec<(&'static str, Read<D>)>,
    arena: ArenaRead,
    whose: Option<Option<String>>,
}

impl<D: Clone> Default for SeasonReads<D> {
    fn default() -> Self {
        SeasonReads { reads: Vec::new(), arena: ArenaRead { read: Read::fresh(), board: None, who: None }, whose: None }
    }
}

impl<D: Clone> SeasonReads<D> {
    /// The window's read. `opening`: its first read, which may ask a board. `now`: a monotonic clock, ms. `season`:
    /// the realm's season now (dfo-arena `arena_season_of`). `who`: the signed-in account. `quiet`: the page is hidden
    /// or the service is busy. `arena`: the arena when it is live.
    #[allow(clippy::too_many_arguments)]
    pub fn source(
        &mut self,
        opening: bool,
        now: f64,
        season: i64,
        who: Option<&str>,
        guest: bool,
        quiet: bool,
        arena: Option<ArenaNow>,
    ) -> SeasonSource<D> {
        let who_now = who.map(str::to_string);
        if self.whose.as_ref() != Some(&who_now) {
            // another account's reads go with it; the arena's board stays bound to the account it landed under
            self.whose = Some(who_now);
            self.reads.clear();
            self.arena.read = Read::fresh();
        }
        let mut out =
            SeasonSource { signed_in: who.is_some(), guest, boards: Vec::new(), arena: None, asks: Vec::new() };
        let Some(who) = who.filter(|_| !guest) else {
            return out;
        };
        let asking = !quiet;
        for id in SEASON_BOARDS {
            if !self.reads.iter().any(|(k, _)| *k == id) {
                self.reads.push((id, Read::fresh()));
            }
            let r = &mut self.reads.iter_mut().find(|(k, _)| *k == id).expect("pushed").1;
            if asking && r.wants(season, opening, now) {
                r.ask(season, now);
                out.asks.push(SeasonAsk::Board(id));
            }
            let shown = match &r.data {
                Some((s, d)) if s.is_none_or(|s| s == season) => Shown::Ok(d.clone()),
                _ => match r.pending() {
                    Shown::Asking => Shown::Asking,
                    _ => Shown::Failed,
                },
            };
            out.boards.push((id, shown));
        }
        let ask = Turn { opening, now, season, may: asking };
        out.arena = arena.map(|a| self.arena_view(a, who, ask, &mut out.asks));
        out
    }

    fn arena_view(&mut self, a: ArenaNow, who: &str, t: Turn, asks: &mut Vec<SeasonAsk>) -> Shown<u64> {
        let Turn { opening, now, season, may } = t;
        if let Some((stamp, _)) = a.board {
            if self.arena.board != Some(stamp) {
                self.arena.board = Some(stamp);
                self.arena.who = Some(who.to_string());
            }
        }
        let mine = a.board.filter(|(_, s)| self.arena.who.as_deref() == Some(who) && s.is_none_or(|s| s == season));
        let r = &mut self.arena.read;
        if may && !r.out && (r.wants(season, opening, now) || (a.board.is_some() && mine.is_none())) {
            r.ask(season, now);
            asks.push(if a.board.is_some() { SeasonAsk::ArenaRefresh } else { SeasonAsk::ArenaFetch });
        }
        match mine {
            Some((stamp, _)) => Shown::Ok(stamp),
            None => match r.pending() {
                Shown::Asking => Shown::Asking,
                _ => Shown::Failed,
            },
        }
    }

    /// A board's reply: kept until a newer one comes; a failure keeps the last good one; signed out drops it.
    pub fn answer(&mut self, id: &str, a: Answer<D>) {
        let Some((_, r)) = self.reads.iter_mut().find(|(k, _)| *k == id) else {
            return;
        };
        match a {
            Answer::Ok { season, data } => {
                r.data = Some((season, data));
                r.state = State::Ok;
            }
            Answer::SignedOut => {
                r.data = None;
                r.state = State::Failed;
            }
            Answer::Failed => {
                if r.data.is_none() {
                    r.state = State::Failed;
                }
            }
        }
        r.out = false;
    }

    /// The arena's ask settled: `got` whether it came back with a board (a refresh that left none fails).
    pub fn arena_done(&mut self, got: bool) {
        let r = &mut self.arena.read;
        r.state = if got { State::Ok } else { State::Failed };
        r.out = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boards(s: &SeasonSource<u32>) -> Vec<Shown<u32>> {
        s.boards.iter().map(|(_, b)| b.clone()).collect()
    }

    #[test]
    fn asks_at_opening_once_a_minute_and_keeps_answers() {
        let mut r = SeasonReads::<u32>::default();
        let s = r.source(true, 0.0, 3, Some("a"), false, false, None);
        assert_eq!(s.asks.len(), 3);
        assert_eq!(boards(&s), vec![Shown::Asking; 3]);
        r.answer("spire", Answer::Ok { season: Some(3), data: 7 });
        r.answer("iliac", Answer::Failed);
        r.answer("gambit", Answer::Ok { season: Some(2), data: 9 });
        let s = r.source(false, 1000.0, 3, Some("a"), false, false, None);
        assert!(s.asks.is_empty());
        // gambit answered last season: no standing
        assert_eq!(boards(&s), vec![Shown::Ok(7), Shown::Failed, Shown::Failed]);
        // opening again within the minute asks nothing; past it, everything
        assert!(r.source(true, 30_000.0, 3, Some("a"), false, false, None).asks.is_empty());
        assert_eq!(r.source(true, 61_000.0, 3, Some("a"), false, false, None).asks.len(), 3);
        // a failure keeps the last good answer
        r.answer("spire", Answer::Failed);
        assert_eq!(boards(&r.source(false, 62_000.0, 3, Some("a"), false, false, None))[0], Shown::Ok(7));
    }

    #[test]
    fn quiet_guest_and_another_account() {
        let mut r = SeasonReads::<u32>::default();
        assert!(r.source(true, 0.0, 1, Some("a"), false, true, None).asks.is_empty());
        let g = r.source(true, 0.0, 1, Some("a"), true, false, None);
        assert!(g.boards.is_empty() && g.asks.is_empty() && g.guest);
        let s = r.source(true, 0.0, 1, None, false, false, None);
        assert!(!s.signed_in && s.boards.is_empty());
        r.source(true, 0.0, 1, Some("a"), false, false, None);
        r.answer("spire", Answer::Ok { season: None, data: 1 });
        // another account: the reads go, and everything is asked again
        let b = r.source(false, 10.0, 1, Some("b"), false, false, None);
        assert_eq!(b.asks.len(), 3);
        assert_eq!(boards(&b)[0], Shown::Asking);
        // signed out drops the answer
        r.answer("spire", Answer::SignedOut);
        assert_eq!(boards(&r.source(false, 20.0, 1, Some("b"), false, false, None))[0], Shown::Failed);
    }

    #[test]
    fn the_arena_board_is_the_account_it_landed_under() {
        let mut r = SeasonReads::<u32>::default();
        let none = ArenaNow { board: None };
        let s = r.source(true, 0.0, 2, Some("a"), false, false, Some(none));
        assert!(s.asks.contains(&SeasonAsk::ArenaFetch));
        assert_eq!(s.arena, Some(Shown::Asking));
        r.arena_done(true);
        let got = ArenaNow { board: Some((5, Some(2))) };
        assert_eq!(r.source(false, 1.0, 2, Some("a"), false, false, Some(got)).arena, Some(Shown::Ok(5)));
        // account b: the board the arena still holds is a's, so it is refreshed, not shown
        let b = r.source(false, 2.0, 2, Some("b"), false, false, Some(got));
        assert!(b.asks.contains(&SeasonAsk::ArenaRefresh));
        assert_eq!(b.arena, Some(Shown::Asking));
        r.arena_done(false);
        // a board not this account's is asked again at every read the service allows
        assert_eq!(r.source(false, 3.0, 2, Some("b"), false, true, Some(got)).arena, Some(Shown::Failed));
        assert_eq!(r.source(false, 4.0, 2, Some("b"), false, false, Some(got)).asks, vec![SeasonAsk::ArenaRefresh]);
    }
}
