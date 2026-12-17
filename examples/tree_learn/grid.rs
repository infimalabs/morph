use super::{CAP, LEAVES};
use morph::split::Weights;

pub(super) type Grid = [u16; LEAVES];
pub(super) const LEVELS: [usize; 3] = [4, 16, 64];

fn widths(weights: &[f64], total: u16, out: &mut [u16]) {
    let mut last = 0;
    for (slot, end) in out
        .iter_mut()
        .zip(Weights::of(weights).unwrap().ends(total.into()))
    {
        *slot = (end - last) as u16;
        last = end;
    }
    assert_eq!(last, u64::from(total));
}

pub(super) fn shared(mass: &[f64; LEAVES]) -> Grid {
    let mut out = [0; LEAVES];
    widths(mass, CAP, &mut out);
    out
}

/// All four consecutive child counts must reconstruct their own parent, up to the root.
pub(super) fn totals(leaves: &Grid) -> [u16; 85] {
    let mut tree = [0u16; 85];
    tree[21..].copy_from_slice(leaves);
    for i in (0..21).rev() {
        tree[i] = tree[4 * i + 1..=4 * i + 4].iter().sum();
    }
    tree
}

/// Replay local rounding on the *same* desired masses; never feed it to the learner.
pub(super) fn errors(mass: &[f64; LEAVES], shared: &[u16; 85], worst: &mut [[f64; 3]; 2]) {
    let mut desired = [0.0; 85];
    desired[21..].copy_from_slice(mass);
    for i in (0..21).rev() {
        desired[i] = desired[4 * i + 1..=4 * i + 4].iter().sum();
    }
    let mut nested = [0u16; 85];
    nested[0] = CAP;
    for i in 0..21 {
        let total = nested[i];
        let r = 4 * i + 1..=4 * i + 4;
        widths(&desired[r.clone()], total, &mut nested[r.clone()]);
        assert_eq!(nested[r].iter().sum::<u16>(), total);
    }
    let mut start = 1;
    for (d, count) in LEVELS.into_iter().enumerate() {
        for i in start..start + count {
            let ideal = f64::from(CAP) * desired[i] / desired[0];
            worst[0][d] = worst[0][d].max((f64::from(shared[i]) - ideal).abs());
            worst[1][d] = worst[1][d].max((f64::from(nested[i]) - ideal).abs());
        }
        start += count;
    }
}
