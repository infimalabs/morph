//! Compare different coordinates on the same lattice of legal integer cuts.
#[path = "centered/future.rs"]
pub(super) mod future;
#[path = "centered/readings.rs"]
mod readings;
use morph::split::Weights;

#[derive(Clone, Copy, Debug)]
enum Chart {
    LeftEven,
    Half,
    Unit,
}

// Centered interval [-s/2,s/2]. After multiplying by 2*N*W,
// its lattice sites are s*(2*j-N)*W; the exact target is s*N*(2*p-W).
// A nearest tie chooses the site closer to zero, then the left site.
fn centered(n: i64, p: i64, w: i64, s: i64) -> i64 {
    let lo = n * p / w;
    let target = s * n * (2 * p - w);
    let key = |j| {
        let site: i64 = s * (2 * j - n) * w;
        ((site - target).abs(), site.abs(), j)
    };
    if key(lo) <= key(lo + 1) { lo } else { lo + 1 }
}

fn cells<const K: usize>(parts: [i64; K], n: i64, chart: Chart) -> [i64; K] {
    let floats = parts.map(|v| v as f64);
    let mut ends = Weights::of(&floats).unwrap().ends(n as u64);
    let w = parts.iter().sum();
    let (mut p, mut prev) = (0, 0);
    let widths = parts.map(|v| {
        p += v;
        let end = match chart {
            Chart::LeftEven => ends.next().unwrap() as i64,
            Chart::Half => centered(n, p, w, 1),
            Chart::Unit => centered(n, p, w, 2),
        };
        let width = end - prev;
        assert!(width >= 0);
        prev = end;
        width
    });
    assert_eq!(prev, n);
    widths
}

fn sweep<const K: usize>(name: &str, parts: [i64; K]) {
    let w: i64 = parts.iter().sum();
    let mut rev = parts;
    rev.reverse();
    for chart in [Chart::LeftEven, Chart::Half, Chart::Unit] {
        let (mut mirrors, mut ties, mut cut_err, mut cell_err) = (0, 0, 0, 0);
        for n in 0..=4096 {
            let widths = cells(parts, n, chart);
            let mut back = cells(rev, n, chart);
            back.reverse();
            mirrors += i64::from(widths == back);
            let mut err = 0;
            for (width, part) in widths.into_iter().zip(parts) {
                let delta = width * w - n * part;
                err += delta;
                ties += i64::from(2 * err.abs() == w);
                cell_err = cell_err.max(delta.abs());
                cut_err = cut_err.max(err.abs());
            }
            assert_eq!(err, 0);
            assert!(2 * cut_err <= w);
        }
        println!(
            "{name} {chart:?} mirrors {mirrors}/4097 ties {ties} max-cut {cut_err}/{w} max-cell {cell_err}/{w}"
        );
    }
}

pub(super) fn print() {
    println!("sizes 0..=4096; outward weights in A,B,C order; errors in slots");
    sweep("golden", [400520, 400520, 247536]);
    sweep("plastic", [451055, 340491, 257030]);
    sweep("thirds", [1, 1, 1]);
    sweep("halves", [1, 1]);
    sweep("quarters", [1, 2, 1]);
    readings::print();
    future::cut_census();
}

#[test]
fn tie_at_one_quarter_distinguishes_center_tie_from_even_site() {
    for chart in [Chart::Half, Chart::Unit, Chart::LeftEven] {
        assert_eq!(cells([1, 2, 1], 0, chart), [0, 0, 0]);
        assert_eq!(cells([7], 3, chart), [3]);
    }
    assert_eq!(cells([1, 2, 1], 2, Chart::Half), [1, 0, 1]);
    assert_eq!(cells([1, 2, 1], 2, Chart::LeftEven), [0, 2, 0]);
    assert_eq!(cells([1, 1], 1, Chart::Half), [0, 1]);
}
