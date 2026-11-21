//! Arena's ports past the Bay (src/scenes/tamrielPortsHost.js): the port on a pixel off the Bay, and the nearest one
//! within a pixel (dfo-hosts `sea::ports::arena_port_near`), for the harbour book's town. Which Arena place stands on
//! a pixel and whether it is a port is the world's (`arena_port_at`, handed in).

use dfo_hosts::sea::ports::arena_port_near;
use dfo_terrain::in_bay;

#[derive(Debug, Default)]
pub struct PortsHost;

impl PortsHost {
    /// `arenaPortAt(x, y)`: the Bay's own pixels have no Arena port.
    pub fn port_at<T>(&self, x: i32, y: i32, arena_port_at: &impl Fn(i32, i32) -> Option<T>) -> Option<T> {
        if in_bay(x, y) {
            None
        } else {
            arena_port_at(x, y)
        }
    }

    pub fn port_near<T>(&self, x: i32, y: i32, arena_port_at: impl Fn(i32, i32) -> Option<T>) -> Option<T> {
        arena_port_near(x, y, |x, y| self.port_at(x, y, &arena_port_at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_past_the_bay_is_found_and_none_on_it() {
        let h = PortsHost;
        let every = |x: i32, y: i32| Some((x, y));
        assert_eq!(h.port_near(2000, 300, every), Some((2000, 300)));
        assert_eq!(h.port_at(200, 200, &every), None, "the Bay's own pixel");
    }
}
