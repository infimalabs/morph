//! A bounded downstream consumer of the actual integer cells: nonfungible slots,
//! one job per slot per tick, no carry of missed deadlines.
use super::{Chart, cells};

type Slots = [i64; 3];
const MIDDLE: Slots = [0, 2, 0];
const OUTSIDE: Slots = [1, 0, 1];

fn run<const T: usize>(name: &str, parts: Slots, demand: &[Slots; T]) {
    for policy in ["even", "center", "release"] {
        let (grant, cuts) = match policy {
            "even" => (cells(parts, 2, Chart::LeftEven), 2),
            "center" => (cells(parts, 2, Chart::Half), 2),
            _ => ([0; 3], 0),
        };
        // From empty: start two, serve two middle jobs at tick zero. Select
        // once before future demand, hold, and finish empty even if idle.
        let assigned: i64 = grant.iter().sum();
        let moves = assigned - grant[1];
        let service =
            demand.map(|request| std::array::from_fn::<_, 3, _>(|i| request[i].min(grant[i])));
        let served = 2 + service.iter().flatten().sum::<i64>();
        let paid = 2 + T as i64 * assigned;
        let requested = 2 + demand.iter().flatten().sum::<i64>();
        let missed: i64 = demand
            .iter()
            .flat_map(|r| {
                r.iter()
                    .zip(grant)
                    .map(|(&jobs, slots)| (jobs - slots).max(0))
            })
            .sum();
        let idle = paid - served;
        let starts = 2;
        let stops = 2; // Both original workers eventually retire, including early releases.
        let bill = paid + starts + stops + moves + 4 * missed;
        assert_eq!(served + missed, requested);
        assert!(missed >= 0 && idle >= 0);
        println!(
            "{name:15} {policy:7} {grant:?} {requested:2} {served:2} {missed:2} {paid:2} {idle:2} {starts:2} {moves:2} {stops:2} {cuts:2} {bill:2} {service:?}"
        );
    }
}

pub(super) fn cut_census() {
    println!(
        "153 requests (a,b,16-a-b) in ascending (a,b) order; range = half-open input IDs, output code = 17*first width + second width (third fixed by budget)"
    );
    for n in [0, 1, 2, 16] {
        for chart in [Chart::LeftEven, Chart::Half, Chart::Unit] {
            print!("{chart:?} budget {n} flat runs:");
            super::readings::census::<289>((0..=16).flat_map(|a| {
                (0..=16 - a).map(move |b| {
                    let [x, y, _] = cells([a, b, 16 - a - b], n, chart);
                    (17 * x + y) as usize
                })
            }));
        }
    }
}

pub(crate) fn print() {
    println!(
        "trace policy grant requested served missed paid idle starts reassign stops interior-cuts bill future-service-by-tick"
    );
    run("outside", [1, 2, 1], &[OUTSIDE]);
    run("middle", [1, 2, 1], &[MIDDLE]);
    run("outside-middle", [1, 2, 1], &[OUTSIDE, MIDDLE]);
    run("middle-outside", [1, 2, 1], &[MIDDLE, OUTSIDE]);
    run("quiet", [1, 2, 1], &[[0; 3]; 2]);
    run("golden", [400520, 400520, 247536], &[OUTSIDE, MIDDLE]);
    run("plastic", [451055, 340491, 257030], &[OUTSIDE, MIDDLE]);
    cut_census();
}
