//! Route a finite grant through two levels using only the public Morph interface.
use morph::{partition::Partition, split::Weights};
use std::process::ExitCode;

#[path = "nested_slots/files.rs"]
mod files;
#[path = "nested_slots/joint.rs"]
mod joint;
#[path = "nested_slots/late.rs"]
mod late;
#[path = "nested_slots/rejoin.rs"]
mod rejoin;
#[path = "nested_slots/third.rs"]
mod third;

fn ends<const N: usize>(total: u64, weights: &[f64; N]) -> [u64; N] {
    let mut ends = Weights::of(weights).unwrap().ends(total);
    std::array::from_fn(|_| ends.next().unwrap())
}

// A partition alone has no parent. This host requires the child to account for its whole grant.
fn within(grant: u64, proposal: &[u64]) -> Option<Partition<'_>> {
    Partition::from_ends(proposal).filter(|p| p.total() == grant)
}

fn trial(
    cap: u64,
    root_weights: [f64; 2],
    right_override: Option<[f64; 2]>,
) -> ([u64; 4], [u64; 4]) {
    let right_weights = right_override.unwrap_or(root_weights);
    let parent = ends(cap, &root_weights);
    let root = within(cap, &parent).unwrap();
    let left = ends(parent[0], &root_weights);
    let right = ends(cap - parent[0], &right_weights);
    let children = [
        within(parent[0], &left).unwrap(),
        within(cap - parent[0], &right).unwrap(),
    ];
    let flat_ends = [left[0], parent[0], parent[0] + right[0], cap];
    let flat = within(cap, &flat_ends).unwrap();

    for slot in 0..cap {
        let (side, local) = root.locate(slot).unwrap();
        let (leaf, offset) = children[side].locate(local).unwrap();
        assert_eq!(flat.locate(slot), Some((2 * side + leaf, offset)));
        let local = children[side].rank((leaf, offset)).unwrap();
        assert_eq!(root.rank((side, local)), Some(slot));
    }
    assert_eq!(root.locate(cap), None);
    // Flatten unrounded shares instead. For the dyadic controls below these products are exact.
    let cut = |w: &[f64; 2]| w[0] / (w[0] + w[1]);
    let (p, q) = (cut(&root_weights), cut(&right_weights));
    let products = [p * p, p * (1.0 - p), (1.0 - p) * q, (1.0 - p) * (1.0 - q)];
    (flat_ends, ends(cap, &products))
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next();
    if let Some(extra) = args.next() {
        eprintln!("unexpected argument {extra:?}; see nested_slots --help");
        return ExitCode::from(2);
    }
    match mode {
        None => compare_splits(),
        Some(m) if m == "--help" || m == "-h" => println!(
            "Usage: nested_slots [MODE]
No arguments: compare nested splits with rounding the combined shares once.
  --third   Which slots change hands when a third owner joins?
  --late    Can two owners reserve a cut for a third?
            Also replays overlapping claims on targets with 64-bit atomics.
  --joint   Can two edits leave both row and column totals unchanged?
  --rejoin  Can balances share an update without losing separate bills?
  --files   How many bytes does a handoff write? Uses temporary files."
        ),
        Some(m) if m == "--third" => third::run(),
        Some(m) if m == "--late" => late::run(),
        Some(m) if m == "--joint" => joint::run(),
        Some(m) if m == "--rejoin" => rejoin::run(),
        Some(m) if m == "--files" => files::run().expect("file-backed handoff"),
        Some(m) => {
            eprintln!("unknown mode {m:?}; see nested_slots --help");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn compare_splits() {
    let mut disagreements = [0; 2];
    for cap in 0..=64 {
        for (i, right) in [None, Some([3.0, 1.0])].into_iter().enumerate() {
            let (actual, once) = trial(cap, [1.0, 1.0], right);
            disagreements[i] += usize::from(actual != once);
            if cap == 2 || cap == 8 {
                println!(
                    "cap {cap}, right {}: actual {actual:?}, products rounded once {once:?}",
                    if right.is_some() { "3:1" } else { "inherited" }
                );
            }
        }
    }
    let over = [4, 8];
    assert!(Partition::from_ends(&over).is_some() && within(4, &over).is_none());
    println!("Grant 4 rejects child ends [4, 8]: valid in isolation, over budget here.");
    println!(
        "All occupied slots route and invert at totals 0..=64. Different from once-rounded products: {disagreements:?} of 65 totals (inherited, override)."
    );
}
