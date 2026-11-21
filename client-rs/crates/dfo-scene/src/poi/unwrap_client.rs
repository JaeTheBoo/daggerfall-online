//! The UV unwrap off the thread that draws the editor (`src/poi/uv/uvUnwrapClient.js` and its worker,
//! `src/poi/uv/uvUnwrapWorker.js`). The JS hands a module Worker a copy of the part's mesh and each unwrap's faces and seams; the
//! worker makes its own session of the same mesh, runs the same unwrap and answers the corners it laid with their UVs.
//!
//! Here that is a [`UnwrapJob`]: it owns its copy of the mesh, so the app can run it on any thread (`std::thread`), and
//! its [`Laid`] answer lands in the editor as one step ([`super::uv_edit::UvEdit::land`]). The JS's worker plumbing
//! (the Worker factory, postMessage, the idle timer that lets a worker go) has no counterpart: a thread ends with its
//! job.

use super::uv_mesh::{edge_key, unwrap_lscm, UnwrapOpts, UvSession};
use super::PoiMesh;

/// How long the JS keeps an idle worker's session (ms); a Rust job ends with its answer, so nothing reads it here.
pub const UV_UNWRAP_IDLE_MS: u64 = 30000;

/// The escape hatch: `?uvthread=off` in the page's query unwraps on the editor's own thread.
pub fn uv_thread_disabled(search: &str) -> bool {
    let b = search.as_bytes();
    let pat = b"uvthread=off";
    (0..b.len()).any(|i| {
        (b[i] == b'?' || b[i] == b'&')
            && b[i + 1..].starts_with(pat)
            && b.get(i + 1 + pat.len()).is_none_or(|c| !(c.is_ascii_alphanumeric() || *c == b'_'))
    })
}

/// An unwrap to run away from the editor: the mesh as it was opened, the faces and the seams (welded pairs) as the
/// editor holds them now.
#[derive(Debug, Clone)]
pub struct UnwrapJob {
    pub mesh: PoiMesh,
    pub faces: Vec<usize>,
    pub seams: Vec<(u32, u32)>,
}

/// The worker's 'laid' answer: the corners it laid and their UVs (two a corner), the pieces, the triangles.
#[derive(Debug, Clone, PartialEq)]
pub struct Laid {
    pub corners: Vec<usize>,
    pub uvs: Vec<f64>,
    pub pieces: usize,
    pub triangles: usize,
}

impl UnwrapJob {
    /// handleUnwrap: a session of the job's own mesh, its seams the editor's, the same unwrap.
    pub fn run(&self) -> Laid {
        let mut s = UvSession::new(&self.mesh, 1e-5);
        s.seams = self.seams.iter().map(|&(a, b)| edge_key(a, b)).collect();
        let pieces = unwrap_lscm(&mut s, &self.faces, UnwrapOpts::default());
        let mut corners = Vec::new();
        let mut uvs = Vec::new();
        for p in &pieces {
            for &f in p {
                for j in 0..3 {
                    let c = f * 3 + j;
                    corners.push(c);
                    uvs.push(s.corner_uv[c * 2]);
                    uvs.push(s.corner_uv[c * 2 + 1]);
                }
            }
        }
        let triangles = corners.len() / 3;
        Laid { corners, uvs, pieces: pieces.len(), triangles }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_escape_hatch_reads_the_query() {
        assert!(super::uv_thread_disabled("?uvthread=off"));
        assert!(super::uv_thread_disabled("?a=1&uvthread=off&b"));
        assert!(!super::uv_thread_disabled("?uvthread=offline"));
        assert!(!super::uv_thread_disabled(""));
    }
}
