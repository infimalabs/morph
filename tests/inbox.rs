//! Can room-order source reads stop before all journal candidates are priced?
#[path = "inbox/bound.rs"]
mod bound;
#[path = "inbox/pinned.rs"]
mod pinned;
#[allow(dead_code)]
mod support;

use bound::Window;

#[test]
fn a_skipped_source_never_changes_delivery() {
    // Include exact fits, a forced first publication, overflow of a machine
    // sum, and holes filled in every order. The oracle knows every width.
    let options = [0, 1, 2, 4, usize::MAX];
    for code in 0..options.len().pow(4) {
        let widths: [usize; 4] = std::array::from_fn(|i| options[code / 5usize.pow(i as u32) % 5]);
        for budget in [1, 3, 4, usize::MAX] {
            let admitted = (1..4)
                .find(|&i| widths[..=i].iter().map(|&n| n as u128).sum::<u128>() > budget as u128)
                .unwrap_or(4);
            for mut order in 0..24 {
                let mut window = Window::new(4, budget);
                let mut pending = [0, 1, 2, 3];
                let mut known = [None; 4];
                for n in (1..=4).rev() {
                    pending.swap(order % n, n - 1);
                    order /= n;
                    let rank = pending[n - 1];
                    if rank < window.end {
                        known[rank] = Some(widths[rank]);
                        window.observe(widths[rank], budget, |i| known[i].unwrap_or(0));
                    }
                }
                assert!(known[..admitted].iter().all(Option::is_some));
                let measured = (1..4).find(|&i| {
                    known[..=i]
                        .iter()
                        .flatten()
                        .map(|&n| n as u128)
                        .sum::<u128>()
                        > budget as u128
                });
                assert_eq!(measured.unwrap_or(4), admitted);
                let required = if widths[0] > budget {
                    1
                } else {
                    (admitted + 1).min(4)
                };
                assert_eq!(window.end, required);
            }
        }
    }
}
