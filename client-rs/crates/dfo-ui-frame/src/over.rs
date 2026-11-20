//! A page laid over the game from the pause menu (`src/ui/firmamentOver.js`): the revenant's stars open over the
//! world, the window under it steps down while it stands, and closing it brings the window back with the revenant's
//! row focused again. The JS mounts a DOM chunk; here [`OverPage`] keeps the slot and answers what the host does.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverOut {
    /// Lay the page's window down (`below`).
    Below,
    /// Mount the page for this id.
    Mount(String),
    /// The page closed itself: bring the window back (`back`) and focus this row.
    Back(Option<String>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OverPage {
    up: Option<String>,
    last: Option<String>,
}

impl OverPage {
    /// `hook(id)` / `open`: nothing while one stands or the host is gone.
    pub fn open(&mut self, id: &str, alive: bool) -> Vec<OverOut> {
        self.last = Some(id.to_string());
        if self.up.is_some() || !alive {
            return Vec::new();
        }
        self.up = Some(id.to_string());
        vec![OverOut::Below, OverOut::Mount(id.to_string())]
    }

    /// The page's own exit.
    pub fn exited(&mut self, alive: bool) -> Vec<OverOut> {
        if self.up.take().is_none() || !alive {
            return Vec::new();
        }
        vec![OverOut::Back(self.last.clone())]
    }

    /// `drop`: the host takes it down; no way back is asked for.
    pub fn drop_page(&mut self) {
        self.up = None;
    }

    pub fn up(&self) -> bool {
        self.up.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_page_at_a_time_and_back_to_its_row() {
        let mut o = OverPage::default();
        assert_eq!(o.open("r1", true), vec![OverOut::Below, OverOut::Mount("r1".into())]);
        assert!(o.open("r2", true).is_empty());
        assert_eq!(o.exited(true), vec![OverOut::Back(Some("r2".into()))]);
        assert!(o.open("r3", false).is_empty());
        assert!(!o.up());
    }
}
