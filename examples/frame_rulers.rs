//! FRAME.REG and FRAME.BALL: decisions before and after a priced change of reader.
use morph::experimental::frame::{BallRead, SixRegister};

#[cfg(test)]
#[path = "frame_rulers/address_bias.rs"]
mod address_bias;
#[cfg(test)]
#[path = "frame_rulers/analyzer_loss.rs"]
mod analyzer_loss;
#[path = "frame_rulers/block_modes.rs"]
mod block_modes;
#[path = "frame_rulers/checkpoint.rs"]
mod checkpoint;
#[path = "frame_rulers/connector.rs"]
mod connector;
#[cfg(test)]
#[path = "frame_rulers/curved_cut.rs"]
mod curved_cut;
#[cfg(test)]
#[path = "frame_rulers/delay_ring.rs"]
mod delay_ring;
#[cfg(test)]
#[path = "frame_rulers/delayed_copy.rs"]
mod delayed_copy;
#[path = "frame_rulers/demix.rs"]
mod demix;
#[path = "frame_rulers/diffraction.rs"]
mod diffraction;
#[path = "frame_rulers/e6.rs"]
mod e6;
#[path = "support/exact.rs"]
pub mod exact;
#[path = "support/golden_receiver.rs"]
mod golden_receiver;
#[path = "frame_rulers/golden_split.rs"]
mod golden_split;
#[cfg(test)]
#[path = "frame_rulers/handoff.rs"]
mod handoff;
#[cfg(test)]
#[path = "frame_rulers/heights.rs"]
mod heights;
#[path = "frame_rulers/interval.rs"]
mod interval;
#[cfg(test)]
#[path = "frame_rulers/null_chart.rs"]
mod null_chart;
#[path = "frame_rulers/port_error.rs"]
mod port_error;
#[path = "frame_rulers/prefix_counts.rs"]
mod prefix_counts;
#[cfg(test)]
#[path = "frame_rulers/pulse.rs"]
mod pulse;
#[path = "frame_rulers/recovery.rs"]
mod recovery;
#[cfg(test)]
#[path = "frame_rulers/recurrence_admission.rs"]
mod recurrence_admission;
#[cfg(test)]
#[path = "frame_rulers/round_trip.rs"]
mod round_trip;
#[cfg(test)]
#[path = "support/rewrite.rs"]
mod signed;
#[path = "frame_rulers/spacing.rs"]
mod spacing;
#[path = "frame_rulers/split_clock.rs"]
mod split_clock;
#[cfg(test)]
#[path = "frame_rulers/squares.rs"]
mod squares;
#[path = "frame_rulers/stride.rs"]
mod stride;
#[cfg(test)]
#[path = "frame_rulers/switching_boosts.rs"]
mod switching_boosts;
#[path = "frame_rulers/three_ports.rs"]
mod three_ports;
#[cfg(test)]
#[path = "frame_rulers/two_speed.rs"]
mod two_speed;

// Every entry here has coefficients in -1..=1. Even squared trace differences
// fit in i64; these comparisons are not an unbounded distance API.
fn inverse_read(entry: SixRegister) -> [i64; 3] {
    let moved = entry.undo_golden().unwrap();
    let reading = moved.plastic_trace().unwrap();
    assert_eq!(moved.golden_step(), Some(entry));
    reading
}

fn opposing_reads(entry: SixRegister) -> ([i64; 3], [i64; 3]) {
    let moved = entry.golden_step().unwrap();
    let forward = moved.plastic_trace().unwrap();
    let restored = moved.undo_golden().unwrap();
    assert_eq!(restored, entry);
    let inverse = inverse_read(restored);
    let difference = std::array::from_fn(|j| forward[j] - inverse[j]);
    let cheaper = (entry.plastic_trace().unwrap(), inverse_read(entry));
    assert_eq!((difference, inverse), cheaper);
    (difference, inverse)
}

fn squared(a: &[i64; 3], b: &[i64; 3]) -> i64 {
    a.iter().zip(b).map(|(x, y)| (x - y).pow(2)).sum()
}

// This is a sign edit followed by the existing golden step, not golden alone.
fn signed_golden(mut x: SixRegister) -> Option<SixRegister> {
    for a in &mut x.0[0] {
        *a = a.checked_neg()?;
    }
    x.golden_step()
}

// Six powers of ζ, each written u − ζv on the integer lattice.
const UNITS: [(i64, i64); 6] = [(1, 0), (0, -1), (-1, -1), (-1, 0), (0, 1), (1, 1)];

fn check_clock_entry(entry: SixRegister) {
    let [a, b] = entry.0;
    let mut r = entry;
    for (u, v) in UNITS {
        for j in 0..3 {
            // Multiply (a − ζb)(u − ζv), using ζ² = ζ − 1.
            assert_eq!(r.0[0][j], a[j] * u - b[j] * v);
            assert_eq!(r.0[1][j], a[j] * v + b[j] * (u - v));
        }
        let next = signed_golden(r).unwrap();
        assert_eq!(
            next.plastic_step().unwrap(),
            signed_golden(r.plastic_step().unwrap()).unwrap()
        );
        r = next;
    }
    assert_eq!(r, entry);
}

fn check_clock_marks() {
    // Exact finite rim with the same two return times as the reciprocal cuts.
    use morph::experimental::rim::Rim;
    let rim = Rim::from_ends([40, 48, 64]).unwrap();
    let mut marks = [16, 0];
    let mut s = [1, 1, 1, 3, 2]; // last two short-rule discrepancies are (1,0)
    for k in 0..=6 {
        let beat = (3 * ((marks[0] - 16) / 24) + 4 * (marks[1] / 24)) % 6;
        assert_eq!(beat, k % 6);
        let [a, b, c, d, e] = s;
        assert_eq!((d - b - a, e - c - b), UNITS[beat as usize]);
        s = [b, c, d, e, e + a]; // actual long join, not an imposed error clock
        let next = marks.map(|m| rim.step(m).unwrap());
        assert_eq!(next.map(|m| rim.inverse().step(m).unwrap()), marks);
        marks = next;
    }
    assert_eq!(signed_golden(SixRegister([[i64::MIN; 3]; 2])), None);
    assert_eq!(signed_golden(SixRegister([[-1; 3], [i64::MAX; 3]])), None);
    println!("C6: two rim levels and a long-join discrepancy agree at all six beats");
}

fn check_probe_distances() {
    let rows: Vec<_> = (0..3usize.pow(6))
        .map(|mut digits| {
            let mut entry = SixRegister([[0; 3]; 2]);
            for slot in entry.0.iter_mut().flatten() {
                *slot = (digits % 3) as i64 - 1;
                digits /= 3;
            }
            check_clock_entry(entry);
            (entry, opposing_reads(entry))
        })
        .collect();
    let (mut pairs, mut blind) = (0, 0);
    for (k, (x, (p, i))) in rows.iter().enumerate() {
        for (y, (q, j)) in &rows[..k] {
            let residual = squared(p, q);
            let direct = squared(&x.0[0], &y.0[0]) + squared(&x.0[1], &y.0[1]);
            assert_eq!(residual + squared(i, j), 5 * direct);
            pairs += 1;
            blind += usize::from(residual == 0);
        }
    }
    assert_eq!((rows.len(), pairs, blind), (729, 265_356, 734));
    println!(
        "{pairs} pairs: subtraction missed {blind}; retaining the inverse recovered every distance"
    );

    for (a, b) in [(0, 1), (1, -1)] {
        let (p, i) = opposing_reads(SixRegister([[0, a, 0], [0, b, 0]]));
        assert_eq!(p, [0, 1, 0]); // same difference, different decision
        assert_eq!(2 * p[1] - i[1], 5 * a);
        println!("difference {p:?}, inverse {i:?}: entry A[1]={a}");
    }
}

// At the exact fold, divide each physical multiplier by 2^(-1/3).
// The normalized step satisfies z^3 = 3z + 2; no rounded charge is involved.
fn check_fold_reads() {
    let read = |mut state: [i64; 3]| {
        std::array::from_fn::<_, 4, _>(|_| {
            let [a, b, c] = state;
            state = [2 * c, a + 3 * c, b]; // z times the coefficient polynomial
            (3 * a + 6 * c, b - 2 * c) // regular trace and derivative at -1
        })
    };
    let one = read([1, 0, 0]);
    let hidden = read([-1, -1, 1]); // 1 + (z-2)(z+1)
    let traces = one.map(|(trace, _)| trace);
    assert_eq!(traces, hidden.map(|(trace, _)| trace));
    assert_eq!(traces, [3, 0, 6, 6]);
    let slopes = one.map(|(_, slope)| slope);
    let other = hidden.map(|(_, slope)| slope);
    assert_eq!(slopes, [0, 1, -2, 3]);
    assert_eq!(other, [-3, 4, -5, 6]);
    println!("fold: same traces {traces:?}; slopes {slopes:?} vs {other:?}");
}

fn checked(mode: &str, result: Result<(), &'static str>) {
    if let Err(reason) = result {
        eprintln!("{mode}: {reason}");
        std::process::exit(2);
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some(mode @ "--connector") => {
            return checked(mode, connector::input(std::env::args().skip(2)));
        }
        Some(mode @ "--checkpoint") => {
            return checked(mode, checkpoint::input(std::env::args().skip(2)));
        }
        Some(mode @ ("--e6" | "--e8")) => {
            return checked(mode, e6::input(mode, std::env::args().skip(2)));
        }
        Some("--block-identity") => return block_modes::identity::run(),
        Some("--coupling") => return stride::run(),
        Some("--demix") => {
            let mut samples = std::env::args().skip(2).peekable();
            let rung = match samples.peek().map(String::as_str) {
                None => return demix::run(),
                Some("salem") => Some(demix::ladder::Rung::Salem),
                Some("parent") => Some(demix::ladder::Rung::Parent),
                _ => None,
            };
            let result = if let Some(rung) = rung {
                samples.next();
                rung.run(samples)
            } else {
                demix::stream::run(samples).map_err(str::to_owned)
            };
            if let Err(reason) = result {
                eprintln!("--demix: {reason}");
                std::process::exit(2);
            }
            return;
        }
        Some("--diffraction") => return diffraction::run(),
        Some("--prefix-counts") => return prefix_counts::run(),
        Some(mode @ "--interval") => {
            return checked(mode, interval::input(std::env::args().skip(2)));
        }
        Some("--recover") => return recovery::run(),
        Some("--spacing") => return spacing::run(),
        Some("--cover") => return spacing::cover::run(),
        Some("--port-error") => return port_error::run(),
        Some("--impulse-structure") => return golden_split::run_structure(),
        Some("--split-clock") => return split_clock::run(),
        Some("--three-ports") => return three_ports::run(),
        Some("--phase-ports") => return three_ports::phase_ports(),
        Some("--electrode") => {
            let dir = std::env::args_os().nth(2).unwrap_or_else(|| ".".into());
            if let Err(refusal) = demix::electrode::run(dir.as_ref()) {
                eprintln!("{}: {refusal}", dir.to_string_lossy());
                std::process::exit(1);
            }
            return;
        }
        Some(mode) => {
            eprintln!("unknown frame_rulers mode {mode:?}");
            std::process::exit(2);
        }
        None => {}
    }
    // Both stationary observations agree. Ask a question about the *entry*
    // coefficient, not about the temporary state used to read it.
    let one = SixRegister([[1, 0, 0], [0; 3]]);
    let hidden = SixRegister([[1, -1, 0], [0, 2, 0]]);
    assert_eq!(one.golden_trace(), hidden.golden_trace());
    assert_eq!(one.plastic_trace(), hidden.plastic_trace());
    for entry in [one, hidden] {
        let before = entry.plastic_trace().unwrap();
        let moved = entry.golden_step().unwrap();
        let after = moved.plastic_trace().unwrap();
        let restored = SixRegister::from_plastic_pair(before, after).unwrap();
        assert_eq!(restored, entry);
        assert_eq!(moved.undo_golden(), Some(entry));
        println!(
            "plastic numerator {before:?} -> {after:?}: entry A[1] < 0 = {}",
            restored.0[0][1] < 0
        );
    }
    assert_eq!(SixRegister::from_plastic_pair([0; 3], [1, 0, 0]), None);
    let big = SixRegister([[i64::MAX; 3], [1; 3]]);
    assert_eq!(big.golden_step(), None);
    assert_eq!(big.plastic_trace(), None);
    // Widen before combining: 2*MAX would overflow i64, but the trace fits.
    assert_eq!(
        SixRegister([[i64::MAX; 3], [-i64::MAX; 3]]).plastic_trace(),
        Some([i64::MAX; 3])
    );
    println!("384 payload bits; nonintegral pair, step and read overflow refused");

    let tolerance = 1e-13;
    let start = BallRead::from_disk(0.75).unwrap();
    assert_eq!((start.skin, start.bulk), (0.5, 0.875));
    let moved = BallRead::from_disk(1.0 - (1.0 - start.disk) / 4.0).unwrap();
    let decoded = BallRead::from_skin_bulk(moved.skin, moved.bulk, tolerance).unwrap();
    let restored = BallRead::from_disk(1.0 - 4.0 * (1.0 - decoded.disk)).unwrap();
    assert_eq!(restored, start); // dyadic witness, not a bitwise f64 inverse contract
    assert!(start.bulk < 0.9 && moved.bulk >= 0.9);
    assert_eq!(BallRead::from_skin_bulk(0.5, 0.5, tolerance), None);
    assert_eq!(
        BallRead::from_skin_bulk(1.0 - 2.0_f64.powi(-30), 1.0, tolerance),
        None
    );
    println!("inside cut, move and undo: {start:?} -> {moved:?} -> {restored:?}");
    println!("inconsistent pair and unresolved rim refused");
    check_clock_marks();
    check_probe_distances();
    check_fold_reads();
}
