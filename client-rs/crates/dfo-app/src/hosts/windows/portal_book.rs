//! stub
pub const UNPORTED: &[(&str, &str)] = &[];
#[derive(Default)]
pub struct PortalBookHost;
pub const SCREEN: &str = "portalBook";
impl PortalBookHost {
    pub fn pick(&mut self, _v: &str, _f: &super::WinFrame, _r: &dyn super::feed::WindowRows) -> super::WinOut {
        super::WinOut::default()
    }
}
