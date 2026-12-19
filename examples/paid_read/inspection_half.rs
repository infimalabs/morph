pub(super) fn physical(m: u32, gap: u32, rank: u32) -> bool {
    (rank + 2 * m - gap) % (2 * m) < m
}

// Each midpoint half-window takes the upper part of the clean interval.
pub(super) fn bisect(n: u32, read: &mut impl FnMut(u32) -> bool) -> u32 {
    let (mut lo, mut hi) = (0, n);
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if read(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

pub(super) fn recheck(m: u32, rank: u32, read: &mut impl FnMut(u32) -> bool) {
    read(rank);
    read((rank + 1 + m) % (2 * m));
}

pub(super) fn balanced_gap(m: u32, weight: u32, yes_weight: impl FnMut(u32) -> u32) -> u32 {
    let mut yes_weight = yes_weight;
    (0..m)
        .min_by_key(|&g| weight.abs_diff(2 * yes_weight(g)))
        .unwrap()
}
