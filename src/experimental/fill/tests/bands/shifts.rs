//! The 14-gon's law by powers with its whole pattern shifted.
//! Replay: cargo test --release --features experimental --lib fourteen_shifted_whole -- --ignored --nocapture
//!
//! A common shift keeps every partner's offsets from dot `i` (modulo
//! one in turn and height). The ball is the same all round its axis,
//! so crowding is one function of height share, order share and index:
//! a shift changes where that function is sampled, not the function.
//!
//! The order share moves from the middle of its slot to either edge,
//! which puts dot 0 at the centre or the last dot on the shell. The
//! height share moves by a half or a quarter, which takes the pole off
//! the share's seam.

use super::{Cover, Point, crowding_profile, deal, print_bands};
use std::{println, vec::Vec};

/// `share + by` on the circle of shares. A share on the grid of 2⁻⁵³
/// stays on it in both branches, so nothing is rounded.
fn turned(share: f64, by: f64) -> f64 {
    let rest = 1. - by;
    if share < rest {
        share + by
    } else {
        share - rest
    }
}

#[test]
fn a_shift_wraps_a_share_without_rounding() {
    // The grid of shares: 2⁻⁵³, the step just below one.
    let step = f64::EPSILON / 2.;
    let last = 1. - step;
    assert_eq!(turned(last, 0.5), 0.5 - step);
    assert_eq!(turned(last, 0.25), 0.25 - step);
    assert_eq!(turned(0.5 - step, 0.5), last);
    assert_eq!(turned(0.75, 0.25), 0.);
}

#[test]
#[ignore = "release measurement of the 14-gon by powers under whole shifts"]
fn fourteen_shifted_whole() {
    type Shift = fn(f64, f64, Point) -> Point;
    let shifts: [(&str, Shift); 5] = [
        ("as dealt", |_, _, p| p),
        ("order inner edge", |i, n, [t, h, _]| [t, h, i / n]),
        ("order outer edge", |i, n, [t, h, _]| [t, h, (i + 1.) / n]),
        ("height by a half", |_, _, [t, h, o]| [t, turned(h, 0.5), o]),
        ("height by a quarter", |_, _, [t, h, o]| {
            [t, turned(h, 0.25), o]
        }),
    ];
    for count in [100_000, 1_048_576] {
        let dealt = deal(Some([1, -2, -1]), count);
        println!("{count} dots: band, dots, pair, crowded, median, hole, sheet gap");
        for (name, shift) in shifts {
            let shares: Vec<Point> = dealt
                .iter()
                .enumerate()
                .map(|(i, &p)| shift(i as f64, count as f64, p))
                .collect();
            let cover = Cover::new(&shares);
            let near = cover.distances(|_, _| {});
            print_bands(name, cover.by_band(&near));
            crowding_profile(&shares, &near);
        }
    }
}
