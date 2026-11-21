//! stub
pub const UNPORTED: &[(&str, &str)] = &[];
#[derive(Default)]
pub struct RealmHolds;
impl RealmHolds {
    pub fn frame(&mut self, _r: &dyn super::feed::WindowRows) -> super::WinOut {
        super::WinOut::default()
    }
}
