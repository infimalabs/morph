//! Does the contrast orbit bend, or only turn about zero? Turning about
//! zero is the sweep between two contrasts; bending is the sweep between
//! two successive increments, twice the oriented area of three contrasts.
use super::{hexagon, recording, sweep, sweep_extrema};

fn step(from: [i64; 3], to: [i64; 3]) -> [i64; 3] {
    std::array::from_fn(|j| to[j] - from[j])
}

// The bend is a sum of three sweeps, each linear in each row it holds, so
// its extremes over every half-count rounding (×4) lie on the hexagons.
fn bend_extrema(p: [i64; 3], q: [i64; 3], r: [i64; 3]) -> (i128, i128) {
    let [p, q, r] = [p, q, r].map(hexagon);
    let mut range = (i128::MAX, i128::MIN);
    for p in p {
        for q in q {
            for r in r {
                let bend = sweep(step(p, q), step(q, r));
                range = (range.0.min(bend), range.1.max(bend));
            }
        }
    }
    range
}

// At each index: the measured sign and the sign every rounding keeps (0
// if none), or None if the reading needs a missing frame or one beyond the
// tape. A bend is centred on its middle frame; a turn starts at its first.
fn signs(rows: &[Option<[i64; 3]>], lag: usize, bend: bool) -> Vec<Option<(i8, i8)>> {
    let sign = |x: i128| x.signum() as i8;
    let kept = |(lo, hi): (i128, i128)| sign(lo).max(0) + sign(hi).min(0);
    (0..rows.len())
        .map(|t| {
            let first = if bend { t.checked_sub(lag)? } else { t };
            let window = rows.get(first..=t + lag)?;
            let frames: Option<Vec<_>> = window.iter().copied().collect();
            let frames = frames?;
            let (old, new) = (frames[0], frames[frames.len() - 1]);
            Some(if bend {
                let middle = frames[lag];
                let measured = sweep(step(old, middle), step(middle, new));
                (sign(measured), kept(bend_extrema(old, middle, new)))
            } else {
                (sign(sweep(old, new)), kept(sweep_extrema(old, new)))
            })
        })
        .collect()
}

type Changes = Vec<(usize, usize)>;

// Each change of sign as the last index of the old sign and the first of
// the new. Zeros between them are a plateau; a gap forgets the old sign.
fn changes(signs: impl Iterator<Item = Option<i8>>) -> Changes {
    let mut last: Option<(i8, usize)> = None;
    let mut found = Vec::new();
    for (i, sign) in signs.enumerate() {
        match sign {
            None => last = None,
            Some(0) => {}
            Some(sign) => {
                if let Some((old, j)) = last
                    && old != sign
                {
                    found.push((j, i));
                }
                last = Some((sign, i));
            }
        }
    }
    found
}

// Measured and kept changes, then how many signs no rounding keeps.
fn survey(rows: &[Option<[i64; 3]>], lag: usize, bend: bool) -> (Changes, Changes, usize) {
    let signs = signs(rows, lag, bend);
    // Reading the tape backwards negates every sign at the mirrored index.
    let reversed: Vec<_> = rows.iter().rev().copied().collect();
    let mirror = |&s: &Option<(i8, i8)>| s.map(|(m, k)| (-m, -k));
    let mut back = self::signs(&reversed, lag, bend);
    if !bend {
        // A turn is indexed by its first frame, which reversal makes last;
        // the frames rotated round from the end read nothing.
        back.rotate_right(lag);
    }
    assert!(
        back.iter()
            .rev()
            .eq(signs.iter().map(mirror).collect::<Vec<_>>().iter())
    );
    let measured = changes(signs.iter().map(|s| s.map(|s| s.0)));
    let kept = changes(signs.iter().map(|s| s.map(|s| s.1)));
    let loose = signs
        .iter()
        .flatten()
        .filter(|s| s.0 != 0 && s.1 == 0)
        .count();
    (measured, kept, loose)
}

// Contrasts (x, y) as raw rows: A − B = x and B − C = y.
fn contrasts(points: impl Iterator<Item = (i64, i64)>) -> Vec<Option<[i64; 3]>> {
    points.map(|(x, y)| Some([x + y, y, 0])).collect()
}

#[test]
fn a_bend_changes_sign_only_where_the_orbit_does() {
    // A line off zero turns one way about zero and never bends.
    let line = contrasts((0..120).map(|t| (t, 2 * t + 5)));
    for lag in [1, 10] {
        let turn = signs(&line, lag, false);
        assert!(turn.iter().flatten().all(|&(m, _)| m == -1));
        assert_eq!(survey(&line, lag, true), (vec![], vec![], 0));
        assert!(
            signs(&line, lag, true)
                .iter()
                .flatten()
                .all(|&s| s == (0, 0))
        );
    }
    // y = (t − 60)³: the bend at lag k is exactly 6k³(t − 60).
    let cubic = contrasts((0..120i64).map(|t| (t, (t - 60).pow(3))));
    for lag in [1, 10] {
        let k = lag as i64;
        let bends = signs(&cubic, lag, true);
        assert_eq!(bends[60], Some((0, 0)));
        for (t, s) in bends.iter().enumerate() {
            let exact = 6 * k.pow(3) * (t as i64 - 60);
            assert!(s.is_none_or(|(m, _)| i64::from(m) == exact.signum()));
        }
        let (measured, kept, loose) = survey(&cubic, lag, true);
        println!("cubic, lag {lag}: measured {measured:?}, kept {kept:?}, loose {loose}");
        // The change is known once frame 61 + lag arrives. At lag 1 the
        // rounding of the steep cubic hides every sign.
        assert_eq!(measured, [(59, 61)]);
        assert_eq!(kept, if lag == 1 { vec![] } else { vec![(59, 61)] });
    }
    // Missing the inflection frame leaves no change to report.
    let mut holed = cubic.clone();
    holed[60] = None;
    let (measured, kept, _) = survey(&holed, 10, true);
    assert_eq!((measured, kept), (vec![], vec![]));
    // A rounded circle beside zero, two turns: about zero it turns back and
    // forth, but it always bends one way. At lag 1 rounding flips 127 bends,
    // and no flip survives every rounding.
    let circle = contrasts((0..240).map(|t| {
        let angle = std::f64::consts::TAU * t as f64 / 120.0;
        (
            (300.0 + 100.0 * angle.cos()).round() as i64,
            (100.0 * angle.sin()).round() as i64,
        )
    }));
    let (measured, kept, _) = survey(&circle, 1, false);
    assert_eq!(measured, [(34, 35), (84, 85), (154, 155), (204, 205)]);
    assert_eq!(kept, [(24, 43), (76, 87), (144, 163), (196, 207)]);
    let (measured, kept, loose) = survey(&circle, 1, true);
    assert_eq!((measured.len(), kept, loose), (127, vec![], 183));
    let (measured, kept, _) = survey(&circle, 10, false);
    assert_eq!(measured, [(31, 32), (78, 79), (151, 152), (198, 199)]);
    assert_eq!(kept, [(30, 33), (77, 80), (150, 153), (197, 200)]);
    assert_eq!(survey(&circle, 10, true), (vec![], vec![], 0));
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn rennes_bends_and_turns() {
    let rows: Vec<_> = recording().into_iter().map(Some).collect();
    // Measured changes, kept changes and signs no rounding keeps, for the
    // turn about zero and then the bend.
    for (lag, turn, bend) in [
        (1, [0, 0, 0], [3497, 3491, 15]),
        (10, [0, 0, 0], [592, 590, 5]),
        (50, [0, 0, 0], [38, 38, 0]),
        (100, [0, 0, 0], [0, 0, 0]),
    ] {
        for (is_bend, expected) in [(false, turn), (true, bend)] {
            let (measured, kept, loose) = survey(&rows, lag, is_bend);
            println!(
                "lag {lag}, bend {is_bend}: {} measured changes, {} kept, {loose} signs no rounding keeps; first kept {:?}",
                measured.len(),
                kept.len(),
                &kept[..kept.len().min(4)]
            );
            assert_eq!([measured.len(), kept.len(), loose], expected);
        }
    }
}
