//! The naval windows' doors, ported from `src/ui/naval/navalPlunderDoor.js`: each window has one slot and stands one
//! at a time in it; opening a slot that stands shuts the old one first. The doors hold no window here: they answer
//! which stands and turn an open or a close into a request for the app.

/// The six slots the JS door keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavalWindow {
    Plunder,
    Yard,
    EtherChart,
    Shipyard,
    CaptainStars,
    DeckPlan,
}

impl NavalWindow {
    pub const ALL: [NavalWindow; 6] = [
        NavalWindow::Plunder,
        NavalWindow::Yard,
        NavalWindow::EtherChart,
        NavalWindow::Shipyard,
        NavalWindow::CaptainStars,
        NavalWindow::DeckPlan,
    ];

    /// The slot's label, the JS's.
    pub fn label(self) -> &'static str {
        match self {
            NavalWindow::Plunder => "naval-plunder",
            NavalWindow::Yard => "naval-yard",
            NavalWindow::EtherChart => "ether-chart",
            NavalWindow::Shipyard => "shipyard",
            NavalWindow::CaptainStars => "captain-stars",
            NavalWindow::DeckPlan => "deck-plan",
        }
    }
}

/// Why a window left: its own exit's reason (`close`, `leave`, `hold`, `fate`, `overworld` ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoorRequest {
    Opened(NavalWindow),
    Closed { window: NavalWindow, reason: String },
}

/// Which naval windows stand.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NavalDoors {
    open: Vec<NavalWindow>,
}

impl NavalDoors {
    pub fn is_open(&self, w: NavalWindow) -> bool {
        self.open.contains(&w)
    }

    /// Opens `w`; a window already in that slot is shut first (its close comes back as `reason: "close"`).
    pub fn open(&mut self, w: NavalWindow) -> Vec<DoorRequest> {
        let mut out = Vec::new();
        // a reopened window is a new overlay, so it goes back on top
        if self.is_open(w) {
            out.push(DoorRequest::Closed { window: w, reason: "close".into() });
            self.open.retain(|o| *o != w);
        }
        self.open.push(w);
        out.push(DoorRequest::Opened(w));
        out
    }

    /// Shuts `w` for `reason`; nothing when it does not stand.
    pub fn close(&mut self, w: NavalWindow, reason: &str) -> Option<DoorRequest> {
        let i = self.open.iter().position(|&o| o == w)?;
        self.open.remove(i);
        Some(DoorRequest::Closed { window: w, reason: reason.into() })
    }

    /// The window the back key shuts: the last opened.
    pub fn top(&self) -> Option<NavalWindow> {
        self.open.last().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slot_reopened_shuts_its_old_window_first() {
        let mut d = NavalDoors::default();
        assert_eq!(d.open(NavalWindow::Yard), vec![DoorRequest::Opened(NavalWindow::Yard)]);
        let again = d.open(NavalWindow::Yard);
        assert_eq!(again.len(), 2);
        d.open(NavalWindow::EtherChart);
        assert_eq!(d.top(), Some(NavalWindow::EtherChart));
        assert!(d.close(NavalWindow::Plunder, "close").is_none());
        assert!(d.close(NavalWindow::Yard, "leave").is_some());
        assert!(!d.is_open(NavalWindow::Yard));
    }

    #[test]
    fn a_reopened_window_goes_back_on_top() {
        let mut d = NavalDoors::default();
        d.open(NavalWindow::Yard);
        d.open(NavalWindow::EtherChart);
        d.open(NavalWindow::Yard);
        assert_eq!(d.top(), Some(NavalWindow::Yard));
        assert!(d.close(NavalWindow::Yard, "close").is_some());
        assert_eq!(d.top(), Some(NavalWindow::EtherChart));
    }
}
