//! stub
pub const UNPORTED: &[(&str, &str)] = &[];
#[derive(Default)]
pub struct MentorHost;
impl MentorHost {
    pub fn frame(&mut self, _f: &super::WinFrame, _r: &dyn super::feed::WindowRows) -> super::WinOut {
        super::WinOut::default()
    }
}
