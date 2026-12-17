//! FRAME.REG: integer trace numerators from the same held source, one known step apart.
use morph::experimental::frame::SixRegister;

// Received minus clean, indexed by (v - 3u) mod 5. At most one unit per column pair.
const ERROR: [(i64, i64); 5] = [(0, 0), (0, 1), (1, 0), (-1, 0), (0, -1)];

fn recover(mut before: [i64; 3], mut after: [i64; 3]) -> Option<SixRegister> {
    for (u, v) in before.iter_mut().zip(&mut after) {
        let s = (i128::from(*v) - 3 * i128::from(*u)).rem_euclid(5);
        let (du, dv) = ERROR[s as usize];
        *u = u.checked_sub(du)?;
        *v = v.checked_sub(dv)?;
    }
    SixRegister::from_plastic_pair(before, after)
}

// Ordinary integer reader: try every point in the allowed diamond; accept only a
// representable pair that both forward equations reproduce. No syndrome table.
fn literal(u: i64, v: i64) -> Option<(i64, i64)> {
    let mut found = None;
    for du in -1_i64..=1 {
        for dv in -(1 - du.abs())..=(1 - du.abs()) {
            let (Some(x), Some(y)) = (u.checked_add(du), v.checked_add(dv)) else {
                continue;
            };
            let (x, y) = (i128::from(x), i128::from(y));
            let b = (2 * y - x) / 5;
            let a = (x - b) / 2;
            if (2 * a + b, a + 3 * b) == (x, y) {
                assert!(found.replace((a as i64, b as i64)).is_none());
            }
        }
    }
    found
}

pub(super) fn run() {
    let mut trials = 0;
    for a in -2..=2 {
        for b in -2..=2 {
            let entry = SixRegister([[a, b, -a], [b, -a, a - b]]);
            let moved = entry.golden_step().unwrap();
            let clean = (
                entry.plastic_trace().unwrap(),
                moved.plastic_trace().unwrap(),
            );
            assert_eq!(moved.undo_golden(), Some(entry));
            for mut faults in 0..5_usize.pow(3) {
                let (mut u, mut v) = clean;
                for j in 0..3 {
                    let (du, dv) = ERROR[faults % 5];
                    faults /= 5;
                    u[j] += du;
                    v[j] += dv;
                    assert_eq!(literal(u[j], v[j]), Some((entry.0[0][j], entry.0[1][j])));
                }
                assert_eq!(recover(u, v), Some(entry));
                assert_eq!(
                    SixRegister::from_plastic_pair(u, v),
                    ((u, v) == clean).then_some(entry)
                );
                trials += 1;
            }
        }
    }
    // Each required correction is outside a port's i64 field. No partial state is returned.
    for (u, v) in [(i64::MAX, -1), (i64::MIN, 3), (1, i64::MAX), (2, i64::MIN)] {
        assert_eq!(literal(u, v), None);
        assert_eq!(recover([0, 0, u], [1, 0, v]), None);
    }
    // An in-range repair near MAX must not refuse just because 3*u exceeds i64.
    let expected = SixRegister::from_plastic_pair([i64::MAX; 3], [1; 3]).unwrap();
    assert_eq!(recover([i64::MAX; 3], [2; 3]), Some(expected));

    let column = |a, b| SixRegister([[a, 0, 0], [b, 0, 0]]);
    let before = |r: SixRegister| r.plastic_trace().unwrap();
    let after = |r: SixRegister| before(r.golden_step().unwrap());
    let (zero, one, alias) = (column(0, 0), column(1, 0), column(-1, 2));
    assert_eq!((before(zero)[0], after(zero)[0]), (0, 0));
    assert_eq!((before(one)[0], after(one)[0]), (2, 1));
    assert_eq!(recover([2, 0, 0], [0; 3]), Some(one)); // two errors from zero, one from one
    assert_eq!(before(zero), before(alias)); // any repeated stationary read still collides
    let switched = (before(zero), after(column(5, 0)));
    assert_eq!(switched, (before(alias), after(alias)));
    assert_eq!(
        SixRegister::from_plastic_pair(switched.0, switched.1),
        Some(alias)
    );
    println!("{trials} bounded-error pairs recovered by both readers; four field overruns refused");
    println!(
        "2 triple reads, 1 golden move, 1 undo; neither radius two nor a changed source is protected"
    );
}
