//! Hold the mapped reads fixed. Only the time of the planted change varies.
use super::{Fixture, Grid, HELD_OUT, READS, SEED, Selector, onset, positions};

type Tape = [usize; READS];

fn schedule(grid: Grid, selector: Selector, lattice: usize) -> Tape {
    std::array::from_fn(|at| grid.map(positions(selector, at, grid, lattice, None), at))
}

// These controls, unlike the frozen schedules, can invert even a moving cut.
fn backward(grid: Grid, step: usize) -> Tape {
    let cells = grid.cells();
    std::array::from_fn(|at| {
        let requested = (cells - step * at % cells) % cells;
        grid.map(grid.position_for(requested, at), at)
    })
}

// One bit per original target, even if several visits detect the same episode.
fn targets(window: &[usize], cells: usize, fixture: Fixture) -> u64 {
    if fixture == Fixture::Censored {
        return 0;
    }
    let mut seen = 0;
    for (j, &cell) in window.iter().enumerate() {
        let shifted = fixture == Fixture::PhaseShift && j >= window.len() / 2;
        let target = (cell + cells - usize::from(shifted)) % cells;
        seen |= 1 << target;
    }
    seen
}

struct Row {
    seeded: [usize; 2],
    hits: usize,
    blind: u64,
}

fn measure(grid: Grid, fixture: Fixture, tape: &Tape) -> Row {
    let mut by_start = [0; READS];
    let mut hits = 0;
    let mut reached = 0;
    for start in fixture.starts() {
        let window = &tape[start..start + fixture.duration()];
        let mask = targets(window, grid.cells(), fixture);
        by_start[start] = mask;
        reached |= mask;
        hits += mask.count_ones() as usize;
    }
    let seeded = [SEED, SEED + 1].map(|seed| {
        (0..grid.cells())
            .filter(|&target| by_start[onset(seed, grid, fixture, target)] & (1 << target) != 0)
            .count()
    });
    Row {
        seeded,
        hits,
        blind: !reached & (u64::MAX >> (u64::BITS as usize - grid.cells())),
    }
}

// A common denominator for the two legal start counts. The censored tail is fixed.
fn denominator() -> usize {
    Fixture::NewPulse.starts().len() * Fixture::Burst.starts().len()
}

#[derive(Default)]
struct Total {
    seeded: [usize; 2],
    scaled: usize,
    first_blind_pulse: Option<(&'static str, u32)>,
}

fn report(name: &str, make: impl Fn(Grid) -> Tape) -> Total {
    let mut total = Total::default();
    let scale = denominator();
    for grid in HELD_OUT {
        let tape = make(grid);
        for fixture in Fixture::ALL {
            let row = measure(grid, fixture, &tape);
            let starts = fixture.starts().len();
            assert!(scale.is_multiple_of(starts));
            total.scaled += row.hits * (scale / starts);
            let [old, next] = row.seeded;
            total.seeded[0] += old;
            total.seeded[1] += next;
            if fixture == Fixture::NewPulse && row.blind != 0 {
                total
                    .first_blind_pulse
                    .get_or_insert((grid.name, row.blind.trailing_zeros()));
            }
            print!(
                "{name} | {} | {fixture:?} | {old} | {next} | {}/{starts} |",
                grid.name, row.hits
            );
            if fixture == Fixture::Censored {
                print!(" {} unavailable", grid.cells());
            } else {
                for target in 0..grid.cells() {
                    if row.blind & (1 << target) != 0 {
                        print!(" {target}");
                    }
                }
            }
            println!();
        }
    }
    let [old, next] = total.seeded;
    println!(
        "{name} | total | all | {old} | {next} | {}/{scale} ({:.3})",
        total.scaled,
        total.scaled as f64 / scale as f64
    );
    total
}

pub(super) fn run(lattice: usize) {
    println!("Fixed reads, seed {SEED:#x}, lattice {lattice}. Oracle excluded.");
    println!("schedule | grid | event | seed | seed+1 | uniform expected hits | blind targets");
    for selector in Selector::ALL {
        if selector != Selector::Oracle {
            report(selector.name(), |grid| schedule(grid, selector, lattice));
        }
    }
    println!("Map-aware controls only: require a chance for every static one-read pulse.");
    for (name, step) in [("back two", 2), ("back one", 1)] {
        match report(name, |grid| backward(grid, step)).first_blind_pulse {
            Some((grid, cell)) => println!("Reject {name}: {grid} target {cell} unreachable."),
            None => {
                println!("Choose {name}: every target reachable.");
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{TRAINING, detect_held_out, episode, tune_lattice};
    use super::*;

    // Six grids, two single reads and three eight-read windows per grid.
    const CEILING: usize = HELD_OUT.len() * (2 + 3 * Fixture::Burst.duration());

    #[test]
    fn every_original_target_and_start_matches_delivered_trace() {
        let lattice = tune_lattice();
        let (baseline, _) = detect_held_out(lattice);
        for selector in Selector::ALL {
            if selector == Selector::Oracle {
                continue;
            }
            let mut seeded = [0; 2];
            let mut scaled = 0;
            let mut unavailable = 0;
            for grid in HELD_OUT {
                let tape = schedule(grid, selector, lattice);
                for fixture in Fixture::ALL {
                    let row = measure(grid, fixture, &tape);
                    let mut hits = 0;
                    let mut draws = [0; 2];
                    for target in 0..grid.cells() {
                        let starts = [SEED, SEED + 1].map(|s| onset(s, grid, fixture, target));
                        let mut seen = false;
                        for start in fixture.starts() {
                            let (_, answer, correct) =
                                episode(grid, fixture, target, start, |at, _| tape[at]);
                            let mask = targets(
                                &tape[start..start + fixture.duration()],
                                grid.cells(),
                                fixture,
                            );
                            assert_eq!(correct, mask & (1 << target) != 0);
                            assert_eq!(answer.is_some(), correct);
                            if correct {
                                seen = true;
                                hits += 1;
                                for i in 0..2 {
                                    draws[i] += usize::from(start == starts[i]);
                                }
                            }
                        }
                        assert_eq!(row.blind & (1 << target) == 0, seen);
                    }
                    if fixture == Fixture::Censored {
                        unavailable += grid.cells();
                        assert_eq!(hits, 0);
                    }
                    assert_eq!(row.hits, hits);
                    assert_eq!(row.seeded, draws);
                    scaled += hits * denominator() / fixture.starts().len();
                    for i in 0..2 {
                        seeded[i] += draws[i];
                    }
                }
            }
            assert_eq!(unavailable, 218);
            assert_eq!(seeded[0], baseline[selector.index()].hits);
            assert!(scaled <= CEILING * denominator());
            if selector == Selector::Halton {
                assert_eq!(seeded, [160, 134]);
                assert_eq!(scaled, 151 * denominator());
            }
        }
    }

    #[test]
    fn tied_at_the_ceiling_but_only_one_walk_reaches_every_pulse() {
        for step in [2, 1] {
            for grid in HELD_OUT {
                let tape = backward(grid, step);
                for fixture in Fixture::ALL {
                    if fixture == Fixture::Censored {
                        continue;
                    }
                    let row = measure(grid, fixture, &tape);
                    assert_eq!(row.hits, fixture.duration() * fixture.starts().len());
                    if fixture != Fixture::PhaseShift {
                        for cell in 0..grid.cells() {
                            let odd = step == 2 && grid.cells().is_multiple_of(2) && cell % 2 == 1;
                            assert_eq!(row.blind & (1 << cell) != 0, odd);
                        }
                    }
                }
            }
            let score = report("control", |grid| backward(grid, step));
            assert_eq!(score.scaled, CEILING * denominator());
            assert_eq!(score.first_blind_pulse.is_some(), step == 2);
        }
    }

    #[test]
    fn shift_wraps_back_and_can_repeat_the_first_target() {
        let grid = TRAINING[1]; // 5 by 3: exactly the span of a shifted step-two window.
        let cells = grid.cells();
        let tape = backward(grid, 2);
        let duration = Fixture::PhaseShift.duration();
        let shifted = targets(&tape[..duration], cells, Fixture::PhaseShift);
        assert_eq!(shifted.count_ones() as usize, duration - 1);
        let repeated = [0; Fixture::Burst.duration()];
        let wrap = 1 | (1 << (cells - 1));
        assert_eq!(targets(&repeated, cells, Fixture::PhaseShift), wrap);
        assert_eq!(targets(&repeated, cells, Fixture::Burst), 1);
    }
}
