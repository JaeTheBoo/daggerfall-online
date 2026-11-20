//! A sparse Hermitian positive-definite system solved directly (`src/poi/sparseCholesky.js`): the UV unwrap's normal
//! equations, factored in a nested dissection's order so the fill stays near-linear on a surface.
//!
//! - [`order_by_dissection`]: the elimination order, the set split at the median of its longest side, the vertices
//!   along the cut last.
//! - [`upper_csc`]: the upper triangle in compressed columns from (row, column, value) triples, duplicates summed.
//! - [`cholesky`]: L with A = L L^H (CSparse's up-looking cs_chol), or None where A is not positive definite.
//! - [`solve_cholesky`]: L L^H x = b.

/// The elimination order for a mesh's vertices: `order[k]` is the vertex eliminated k-th.
pub fn order_by_dissection(points: &[[f64; 3]], neighbours: &[Vec<usize>], leaf: usize) -> Vec<usize> {
    let n = points.len();
    let mut side = vec![0u8; n];
    let mut out = Vec::with_capacity(n);
    let mut set: Vec<usize> = (0..n).collect();
    recurse(points, neighbours, leaf, &mut side, &mut out, &mut set);
    out
}

/// The median by selection (Hoare's FIND, as Wirth writes it): the first `half` hold the lower coordinates on `ax`.
fn split_at_median(points: &[[f64; 3]], set: &mut [usize], ax: usize) -> usize {
    let half = set.len() >> 1;
    let (mut lo, mut hi) = (0isize, set.len() as isize - 1);
    while lo < hi {
        let piv = points[set[half]][ax];
        let (mut i, mut j) = (lo, hi);
        loop {
            while points[set[i as usize]][ax] < piv {
                i += 1;
            }
            while piv < points[set[j as usize]][ax] {
                j -= 1;
            }
            if i <= j {
                set.swap(i as usize, j as usize);
                i += 1;
                j -= 1;
            }
            if i > j {
                break;
            }
        }
        if j < half as isize {
            lo = i;
        }
        if (half as isize) < i {
            hi = j;
        }
    }
    half
}

fn recurse(
    points: &[[f64; 3]],
    neighbours: &[Vec<usize>],
    leaf: usize,
    side: &mut [u8],
    out: &mut Vec<usize>,
    set: &mut [usize],
) {
    if set.len() <= leaf {
        out.extend_from_slice(set);
        return;
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &v in set.iter() {
        for a in 0..3 {
            let c = points[v][a];
            if c < lo[a] {
                lo[a] = c;
            }
            if c > hi[a] {
                hi[a] = c;
            }
        }
    }
    let ax = if hi[1] - lo[1] > hi[0] - lo[0] {
        if hi[2] - lo[2] > hi[1] - lo[1] {
            2
        } else {
            1
        }
    } else if hi[2] - lo[2] > hi[0] - lo[0] {
        2
    } else {
        0
    };
    let half = split_at_median(points, set, ax);
    for &v in &set[half..] {
        side[v] = 2;
    }
    let (mut low, mut sep) = (Vec::new(), Vec::new());
    for &v in &set[..half] {
        if neighbours[v].iter().any(|&nb| side[nb] == 2) {
            sep.push(v);
        } else {
            low.push(v);
        }
    }
    for &v in &set[half..] {
        side[v] = 0;
    }
    // a split that separates nothing is a leaf after all
    if low.is_empty() {
        out.extend_from_slice(set);
        return;
    }
    recurse(points, neighbours, leaf, side, out, &mut low);
    recurse(points, neighbours, leaf, side, out, &mut set[half..]);
    out.extend_from_slice(&sep);
}

/// A Hermitian matrix's upper triangle in compressed columns (`ap`, `ai`, real `ar`, imaginary `az`).
#[derive(Debug, Clone, PartialEq)]
pub struct Csc {
    pub ap: Vec<usize>,
    pub ai: Vec<usize>,
    pub ar: Vec<f64>,
    pub az: Vec<f64>,
}

/// The upper triangle from triples: a triple below the diagonal mirrored above it, conjugated; each column's rows
/// sorted by insertion and duplicates summed. `vz` None: every value real.
pub fn upper_csc(n: usize, i: &[usize], j: &[usize], vr: &[f64], vz: Option<&[f64]>) -> Csc {
    let count = i.len();
    let mut col_start = vec![0usize; n + 1];
    for t in 0..count {
        col_start[i[t].max(j[t]) + 1] += 1;
    }
    for c in 0..n {
        col_start[c + 1] += col_start[c];
    }
    let mut next = col_start[..n].to_vec();
    let mut ri = vec![0usize; count];
    let mut rr = vec![0f64; count];
    let mut rz = vec![0f64; count];
    for t in 0..count {
        let below = i[t] > j[t];
        let col = if below { i[t] } else { j[t] };
        let p = next[col];
        next[col] += 1;
        ri[p] = if below { j[t] } else { i[t] };
        rr[p] = vr[t];
        rz[p] = match vz {
            Some(z) if below => -z[t],
            Some(z) => z[t],
            None => 0.0,
        };
    }
    let mut ap = vec![0usize; n + 1];
    let mut w = 0usize;
    for c in 0..n {
        let (p0, p1) = (col_start[c], col_start[c + 1]);
        for p in p0 + 1..p1 {
            let (r, vr, vz) = (ri[p], rr[p], rz[p]);
            let mut q = p as isize - 1;
            while q >= p0 as isize && ri[q as usize] > r {
                let u = q as usize;
                ri[u + 1] = ri[u];
                rr[u + 1] = rr[u];
                rz[u + 1] = rz[u];
                q -= 1;
            }
            let u = (q + 1) as usize;
            ri[u] = r;
            rr[u] = vr;
            rz[u] = vz;
        }
        let first = w;
        for p in p0..p1 {
            if w > first && ri[w - 1] == ri[p] {
                rr[w - 1] += rr[p];
                rz[w - 1] += rz[p];
            } else {
                ri[w] = ri[p];
                rr[w] = rr[p];
                rz[w] = rz[p];
                w += 1;
            }
        }
        ap[c + 1] = w;
    }
    ri.truncate(w);
    rr.truncate(w);
    rz.truncate(w);
    Csc { ap, ai: ri, ar: rr, az: rz }
}

/// The factor L (lower, compressed columns, each column's real diagonal first).
#[derive(Debug, Clone, PartialEq)]
pub struct Factor {
    pub n: usize,
    pub col_ptr: Vec<usize>,
    pub row_idx: Vec<usize>,
    pub re: Vec<f64>,
    pub im: Vec<f64>,
}

/// L with A = L L^H, A given by its upper triangle; None where A is not positive definite.
pub fn cholesky(n: usize, a: &Csc) -> Option<Factor> {
    let (ap, ai, ar, az) = (&a.ap, &a.ai, &a.ar, &a.az);
    // the elimination tree
    let mut parent = vec![usize::MAX; n];
    let mut ancestor = vec![usize::MAX; n];
    for k in 0..n {
        for &row in &ai[ap[k]..ap[k + 1]] {
            let mut i = row;
            while i != usize::MAX && i < k {
                let next = ancestor[i];
                ancestor[i] = k;
                if next == usize::MAX {
                    parent[i] = k;
                }
                i = next;
            }
        }
    }
    let mut mark = vec![usize::MAX; n];
    let mut s = vec![0usize; n];
    // row k of L's pattern: the reach of A(0:k-1, k) in the tree, topologically ordered into s[top..n]
    let ereach = |k: usize, mark: &mut [usize], s: &mut [usize]| -> usize {
        let mut top = n;
        mark[k] = k;
        for &row in &ai[ap[k]..ap[k + 1]] {
            let mut i = row;
            if i > k {
                continue;
            }
            let mut len = 0;
            while mark[i] != k {
                s[len] = i;
                len += 1;
                mark[i] = k;
                i = parent[i];
            }
            while len > 0 {
                top -= 1;
                len -= 1;
                s[top] = s[len];
            }
        }
        top
    };
    let mut counts = vec![1usize; n];
    for k in 0..n {
        let top = ereach(k, &mut mark, &mut s);
        for &q in &s[top..n] {
            counts[q] += 1;
        }
    }
    mark.fill(usize::MAX);
    let mut lp = vec![0usize; n + 1];
    for k in 0..n {
        lp[k + 1] = lp[k] + counts[k];
    }
    let nnz = lp[n];
    let mut li = vec![0usize; nnz];
    let mut lr = vec![0f64; nnz];
    let mut lz = vec![0f64; nnz];
    let mut c = lp[..n].to_vec();
    let mut xr = vec![0f64; n];
    let mut xz = vec![0f64; n];
    for k in 0..n {
        let top = ereach(k, &mut mark, &mut s);
        xr[k] = 0.0;
        xz[k] = 0.0;
        for p in ap[k]..ap[k + 1] {
            let i = ai[p];
            if i <= k {
                xr[i] += ar[p];
                xz[i] += az[p];
            }
        }
        let mut d = xr[k];
        xr[k] = 0.0;
        xz[k] = 0.0;
        for &i in &s[top..n] {
            let lii = lr[lp[i]];
            let (yr, yz) = (xr[i] / lii, xz[i] / lii);
            xr[i] = 0.0;
            xz[i] = 0.0;
            for p in lp[i] + 1..c[i] {
                let (r, a_r, a_z) = (li[p], lr[p], lz[p]);
                xr[r] -= a_r * yr - a_z * yz;
                xz[r] -= a_r * yz + a_z * yr;
            }
            d -= yr * yr + yz * yz;
            let p = c[i];
            c[i] += 1;
            li[p] = k;
            lr[p] = yr;
            lz[p] = -yz;
        }
        if d.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        let p = c[k];
        c[k] += 1;
        li[p] = k;
        lr[p] = d.sqrt();
        lz[p] = 0.0;
    }
    Some(Factor { n, col_ptr: lp, row_idx: li, re: lr, im: lz })
}

/// L L^H x = b by a forward and a backward substitution: x's real and imaginary parts.
pub fn solve_cholesky(l: &Factor, b_re: &[f64], b_im: Option<&[f64]>) -> (Vec<f64>, Vec<f64>) {
    let (n, lp, li, lr, lz) = (l.n, &l.col_ptr, &l.row_idx, &l.re, &l.im);
    let mut xr = b_re.to_vec();
    let mut xz = b_im.map(|b| b.to_vec()).unwrap_or_else(|| vec![0.0; n]);
    for j in 0..n {
        let d = lr[lp[j]];
        xr[j] /= d;
        xz[j] /= d;
        let (yr, yz) = (xr[j], xz[j]);
        for p in lp[j] + 1..lp[j + 1] {
            let r = li[p];
            xr[r] -= lr[p] * yr - lz[p] * yz;
            xz[r] -= lr[p] * yz + lz[p] * yr;
        }
    }
    for j in (0..n).rev() {
        let (mut sr, mut sz) = (xr[j], xz[j]);
        for p in lp[j] + 1..lp[j + 1] {
            let (r, a_r, a_z) = (li[p], lr[p], lz[p]);
            sr -= a_r * xr[r] + a_z * xz[r];
            sz -= a_r * xz[r] - a_z * xr[r];
        }
        let d = lr[lp[j]];
        xr[j] = sr / d;
        xz[j] = sz / d;
    }
    (xr, xz)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matrix_not_positive_definite_is_refused() {
        // [[1, 2], [2, 1]]: eigenvalues 3 and -1
        let a = upper_csc(2, &[0, 0, 1], &[0, 1, 1], &[1.0, 2.0, 1.0], None);
        assert!(cholesky(2, &a).is_none());
    }

    #[test]
    fn a_hermitian_system_solves() {
        // A = [[4, 1+i], [1-i, 3]], b = A [1, i]
        let a = upper_csc(2, &[0, 0, 1], &[0, 1, 1], &[4.0, 1.0, 3.0], Some(&[0.0, 1.0, 0.0]));
        let l = cholesky(2, &a).expect("positive definite");
        // b0 = 4 + (1+i) i = 3 + i; b1 = (1-i) + 3i = 1 + 2i
        let (re, im) = solve_cholesky(&l, &[3.0, 1.0], Some(&[1.0, 2.0]));
        assert!((re[0] - 1.0).abs() < 1e-12 && im[0].abs() < 1e-12);
        assert!(re[1].abs() < 1e-12 && (im[1] - 1.0).abs() < 1e-12);
    }
}
