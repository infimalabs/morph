use super::{Errors, Loss, conjugate, errors, minus, norm, recording, split, times};

mod learned;
mod transfer;

const AGES: [usize; 5] = [1, 10, 100, 500, 1000];

// With r = c - (2b-a) and q = (b-a)², compare r and r - q/a.
// Clearing N(a) before taking the trace keeps every product degree four.
fn correction(a: [i128; 2], b: [i128; 2], c: [i128; 2], cost: &Errors) -> f64 {
    let step = minus(b, a);
    let r = minus(minus(c, b), step);
    let q = times(step, step);
    let [u, v] = times(conjugate(times(a, r)), q);
    let square = norm(q);
    assert_eq!(cost.numerators[2] - cost.numerators[0], 2 * u - v - square);
    square as f64 / cost.denominator as f64
}

#[test]
fn curvature_includes_a_nonzero_correction_tie_but_not_a_zero_input() {
    for (a, b, c) in [([0, 0], [2, 1], [1, 1]), ([2, 1], [0, 0], [1, 1])] {
        assert!(errors([a, b], b, c).is_none());
    }
    // a=1, b=3: line 5, correction 4, midpoint 7. A zero target counts.
    for c in [0, 7, 9] {
        let (a, b, c) = ([1, 0], [3, 0], [c, 0]);
        let cost = errors([a, b], b, c).unwrap();
        assert_eq!(correction(a, b, c, &cost), 16.);
        let [ratio, _, line] = cost.numerators;
        assert_eq!(line.cmp(&ratio), c[0].cmp(&7));
    }
}

// Same 3,000 target times for every lag. Block boundaries group losses;
// they never reset history or choose a forecast.
fn survey(
    row: impl Fn(usize) -> [i64; 3],
    expected: [[usize; 3]; 5],
    improves: bool,
    transfer_wins: [usize; 5],
    learned: [(u128, usize); 5],
) {
    let z = |i| split(row(i)).1;
    for (lag, wins) in AGES.into_iter().zip(expected) {
        let mut loss = Loss::default();
        let mut block_gain = [0.; 4];
        let mut block_wins = [0; 4];
        let mut energy = 0.;
        let mut peak = 0.;
        let mut smallest = i128::MAX;
        let mut issued = 0;
        for t in 2000..5000 {
            let (a, b, c) = (z(t - 2 * lag), z(t - lag), z(t));
            let Some(cost) = errors([a, b], b, c) else {
                continue;
            };
            let square = correction(a, b, c, &cost);
            energy += square;
            peak = f64::max(peak, square);
            smallest = smallest.min(cost.denominator);
            let [ratio, _, line] = cost.numerators;
            let block = (t - 2000) / 750;
            block_gain[block] += (line - ratio) as f64 / cost.denominator as f64;
            block_wins[block] += usize::from(ratio < line);
            loss.score(&cost);
            issued += 1;
        }
        let means = loss.total.map(|sum| sum / issued as f64);
        let relative = (energy / loss.total[2]).sqrt();
        println!(
            "lag {lag}, {issued} issued, means {means:?}, wins {:?}, ties {}, \
             correction/bend {relative}, peak correction {}, min divisor norm {smallest}, \
             block gains {block_gain:?}, wins over line {block_wins:?}",
            loss.wins,
            loss.ties,
            peak.sqrt()
        );
        assert_eq!(loss.wins, wins);
        assert!(
            block_gain
                .iter()
                .all(|&gain| if improves { gain > 0. } else { gain < 0. })
        );
    }
    transfer::survey(z, transfer_wins);
    learned::survey(z, learned);
}

#[test]
#[ignore = "pipe the verified Rennes CSV on stdin"]
fn curvature_on_rennes() {
    let rows = recording();
    survey(
        |i| rows[i],
        [
            [1501, 0, 1499],
            [1767, 0, 1233],
            [1942, 0, 1058],
            [3000, 0, 0],
            [3000, 0, 0],
        ],
        true,
        [0, 1512, 278, 233, 1646],
        [
            (6_053_718_442, 0),
            (5_957_666_532, 478),
            (6_027_289_472, 529),
            (6_027_289_472, 529),
            (5_721_805_463, 513),
        ],
    );
}
