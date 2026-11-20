//! The travel screens dfo-ui's travel map does not hold, ported from `src/ui/travel`: the path and dot pixels with
//! the junction mini-map ([`paths`]), Travel Options' map additions ([`options`]), the control strip a journey shows
//! ([`control`]), the travel popup ([`popup`]), the pace steppers ([`pace`]) and the Overworld view's HUD rules
//! ([`view`]).
//!
//! Nothing here prices a trip, times it or decides a refusal: the caller hands each number and each verdict in, and
//! each press comes back as a request.

pub mod control;
pub mod options;
pub mod pace;
pub mod paths;
pub mod popup;
pub mod view;

/// Travel Options' own words (`src/systems/travel/travelOptionsText.js`), the ones these screens show.
pub struct TravelText {
    pub tip_map: &'static str,
    pub tip_camp: &'static str,
    pub msg_resume: &'static str,
    pub msg_teleport_cost: &'static str,
    pub msg_player_controlled: &'static str,
    pub msg_time_format: &'static str,
    pub msg_no_port: &'static str,
    pub msg_no_dest_port: &'static str,
    pub msg_no_sailing: &'static str,
    pub msg_guild_halls: &'static str,
}

pub const TEXT: TravelText = TravelText {
    tip_map: "Consult Map",
    tip_camp: "Stop to Camp",
    msg_resume: "Resume your journey to {0}?",
    msg_teleport_cost: "Teleportation will cost you {0} gold, is that acceptable?",
    msg_player_controlled: "Player Controlled Journey",
    msg_time_format: " {0} hours {1} mins (approx)",
    msg_no_port: "You cannot travel by ship from here, since there's no port.",
    msg_no_dest_port: "You cannot travel by ship to there, as that location has no port.",
    msg_no_sailing: "Your journey doesn't cross any ocean, so a ship is not needed.",
    msg_guild_halls: "Guild Halls:    ",
};

/// The mod's `format`: `{0}`, `{1}` .. replaced by the arguments; a missing one stays as written.
pub fn format(template: &str, args: &[&str]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        let close = tail.find('}');
        let arg = close.and_then(|c| tail[..c].parse::<usize>().ok().map(|i| (c, i)));
        match arg {
            Some((c, i)) if i < args.len() => {
                out.push_str(args[i]);
                rest = &tail[c + 1..];
            }
            _ => {
                out.push('{');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn format_fills_numbered_holes() {
        assert_eq!(super::format("{0} hours {1} mins {2}", &["3", "5"]), "3 hours 5 mins {2}");
    }
}
