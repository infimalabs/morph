//! Move the index on the two turns, not on the radial order.

use super::{Cover, Point, body, deal, neighbours};
use crate::{cover, turn};
use std::{println, vec::Vec};

/// `offset` is the even dot's displacement in quarter grid units. The
/// odd dot takes its negative. Floor only after choosing the sign: the
/// stored steps are odd, so rounding a half step first could split a ray.
fn shifted(clock: cover::Powers<3>, count: u64, offset: [i128; 2]) -> Vec<Point> {
    let steps = clock.steps();
    (0..count)
        .map(|i| {
            let sign = if i % 2 == 0 { 1 } else { -1 };
            let share = |k: usize| {
                let phase = i.wrapping_mul(steps[k]);
                turn::share(phase.wrapping_add(((sign * offset[k]) >> 2) as u64))
            };
            [share(0), share(1), turn::order(i, count)]
        })
        .collect()
}

fn report(name: impl core::fmt::Display, shares: &[Point]) {
    let cover = Cover::new(shares);
    let mut same = 0;
    let near: Vec<_> = (0..shares.len())
        .map(|i| {
            let (j, distance) = cover.nearest(i).expect("neighbour within three spacings");
            same += usize::from(i % 2 == j % 2 && distance < 0.75);
            distance
        })
        .collect();
    let caps = near
        .iter()
        .zip(shares)
        .filter_map(|(&d, p)| (!body(p)).then_some(d));
    let (cap_pair, cap_crowded, cap_median) = neighbours(caps.collect());
    let (pair, crowded, median) = neighbours(near);
    println!(
        "{} {name} {pair:.6} {crowded} {median:.6} {cap_pair:.6} {cap_crowded} {cap_median:.6} {same}",
        shares.len()
    );
}

#[test]
#[ignore = "compares orbit offsets on the ball and in its polar caps"]
fn alternating_steps_on_the_fourteen_gon() {
    let law = [1, -2, -1];
    let clock = cover::powers(law).unwrap();
    let u = i128::from(clock.steps()[0]);
    let v = i128::from(clock.steps()[1]);
    println!("count shift pair crowded median cap_pair cap_crowded cap_median same_parity_crowded");
    for n in [4096, 100_000] {
        report("crystal", &deal(None, n));
        report("plain", &deal(Some(law), n));
        // Opposite quarter revolutions differ by half a revolution.
        report("opposite", &shifted(clock, n, [1 << 64, 0]));
        for (part, step) in [("turn", [u, 0]), ("height", [0, v]), ("both", [u, v])] {
            for quarters in [1_i128, -1, 2, -2] {
                let dots = shifted(clock, n, step.map(|s| quarters * s));
                if step == [u, v] && quarters.abs() == 2 {
                    let first = usize::from(quarters < 0);
                    for pair in dots[first..].chunks_exact(2) {
                        assert_eq!(pair[0][..2], pair[1][..2]);
                        assert!(pair[0][2] < pair[1][2]);
                    }
                }
                report(format_args!("{part}{quarters:+}"), &dots);
            }
        }
    }
}
