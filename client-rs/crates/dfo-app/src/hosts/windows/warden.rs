//! stub
pub const UNPORTED: &[(&str, &str)] = &[];
#[derive(Default)]
pub struct WagonWarden;
impl WagonWarden {
    pub fn tick(&mut self, _f: &super::WinFrame, _r: &dyn super::feed::WindowRows) -> super::WinOut {
        super::WinOut::default()
    }
}
