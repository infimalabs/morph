//! Reconstruct one sealed interval under at most one bad source.
#[derive(Clone, Copy)]
struct Report {
    a: usize,
    b: usize,
    total: i64,
    epoch: u8,
    source: u32, // one bit per source, not per report
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Exact(i128),
    Unresolved,
    Inconsistent,
    MixedEpoch,
}

#[derive(Clone, Copy)]
struct Link {
    parent: usize,
    offset: i128, // prefix at this boundary minus prefix at parent
}

fn root(links: &[Link], mut at: usize) -> (usize, i128) {
    let mut offset = 0;
    while links[at].parent != at {
        offset += links[at].offset;
        at = links[at].parent;
    }
    (at, offset)
}

// Components are free to translate independently. A conflicting cycle makes
// this deletion impossible, even if that cycle does not touch the query.
fn fit<const N: usize>(
    reports: &[Report],
    ignored: u32,
    (a, b): (usize, usize),
) -> Result<Option<i128>, ()> {
    let mut links: [Link; N] = std::array::from_fn(|parent| Link { parent, offset: 0 });
    for r in reports.iter().filter(|r| r.source & ignored == 0) {
        let (ra, pa) = root(&links, r.a);
        let (rb, pb) = root(&links, r.b);
        let offset = i128::from(r.total) + pa - pb;
        if ra != rb {
            links[rb] = Link { parent: ra, offset };
        } else if offset != 0 {
            return Err(());
        }
    }
    let (ra, pa) = root(&links, a);
    let (rb, pb) = root(&links, b);
    Ok((ra == rb).then_some(pb - pa))
}

fn recover<const N: usize>(reports: &[Report], epoch: u8, query: (usize, usize)) -> Answer {
    if reports.iter().any(|r| r.epoch != epoch) {
        return Answer::MixedEpoch;
    }
    let mut sources = reports.iter().fold(0, |mask, r| mask | r.source);
    let mut ignored = 0; // first test the bank with no damage
    let mut answer = Answer::Inconsistent;
    loop {
        match fit::<N>(reports, ignored, query) {
            Ok(Some(value)) if answer == Answer::Inconsistent || answer == Answer::Exact(value) => {
                answer = Answer::Exact(value);
            }
            Ok(_) => return Answer::Unresolved,
            Err(()) => {}
        }
        if sources == 0 {
            return answer;
        }
        ignored = 1 << sources.trailing_zeros();
        sources &= !ignored;
    }
}

const EPOCH: u8 = 7;

fn measure(cells: &[i64], a: usize, b: usize, source: u32) -> Report {
    Report {
        a,
        b,
        source,
        total: cells[a..b].iter().sum(),
        epoch: EPOCH,
    }
}

fn expected(cells: &[i64]) -> Answer {
    Answer::Exact(cells.iter().map(|&c| i128::from(c)).sum())
}

fn path_majority(reports: &[Report; 6]) -> i128 {
    // These particular three paths are report-disjoint, irrespective of source.
    let mut sums = [0; 3];
    for (sum, pair) in sums.iter_mut().zip(reports.chunks_exact(2)) {
        *sum = i128::from(pair[0].total) + i128::from(pair[1].total);
    }
    sums.sort_unstable();
    sums[1]
}

#[test]
fn source_faults_report_majority_can_confuse_shared_errors() {
    let cells = [4, -2, 7, -1];
    let n = cells.len();
    let query = (0, n);
    let clean: [Report; 6] = std::array::from_fn(|i| {
        let middle = i / 2 + 1;
        let (a, b) = if i % 2 == 0 { (0, middle) } else { (middle, n) };
        measure(&cells, a, b, 1 << i)
    });
    let truth = expected(&cells);
    for i in 0..clean.len() {
        let mut received = clean;
        received[i].total += 1;
        assert_eq!(recover::<5>(&received, EPOCH, query), truth);
        assert_eq!(Answer::Exact(path_majority(&received)), truth);
    }

    let mut received = clean;
    received[0].total += 1;
    assert_eq!(
        recover::<5>(&received[..4], EPOCH, query),
        Answer::Unresolved
    );
    assert_eq!(
        fit::<5>(&received[..4], clean[0].source, query),
        Ok(Some(8))
    );
    assert_eq!(
        fit::<5>(&received[..4], clean[2].source, query),
        Ok(Some(9))
    );

    received[2].source = received[0].source;
    received[2].total += 1;
    assert_eq!(path_majority(&received), 9);
    assert_eq!(recover::<5>(&received, EPOCH, query), Answer::Unresolved);
    assert_eq!(fit::<5>(&received, received[0].source, query), Ok(Some(8)));
    assert_eq!(fit::<5>(&received, received[4].source, query), Ok(Some(9)));

    let disconnected = [measure(&cells, 0, n, 1)];
    assert_eq!(fit::<5>(&disconnected, 1, query), Ok(None));
    assert_eq!(
        recover::<5>(&disconnected, EPOCH, query),
        Answer::Unresolved
    );
    let inconsistent = std::array::from_fn::<_, 3, _>(|i| Report {
        total: clean[0].total + i as i64,
        source: 1 << i,
        ..clean[0]
    });
    assert_eq!(
        recover::<5>(&inconsistent, EPOCH, (0, 1)),
        Answer::Inconsistent
    );
}

// One private pair of intermediate boundaries for each triple of sources.
fn triple_bank(cells: &[i64], sources: usize) -> Vec<Report> {
    let n = cells.len();
    (0u32..1 << sources)
        .filter(|mask| mask.count_ones() == 3)
        .enumerate()
        .flat_map(|(i, mask)| {
            let u = 2 * i + 1;
            [(0, u), (u, u + 1), (u + 1, n)]
                .into_iter()
                .zip(
                    (0..sources)
                        .map(|j| 1 << j)
                        .filter(move |bit| mask & bit != 0),
                )
                .map(|((a, b), bit)| measure(cells, a, b, bit))
        })
        .collect()
}

#[test]
fn source_faults_three_of_five_cuts_do_not_require_source_disjoint_paths() {
    const SOURCES: usize = 5;
    const BRANCHES: usize = 10;
    const CELLS: usize = 2 * BRANCHES + 1;
    let cells: [i64; CELLS] = std::array::from_fn(|i| i as i64 - BRANCHES as i64 + 1);
    let query = (0, CELLS);
    let clean = triple_bank(&cells, SOURCES);
    let truth = expected(&cells);
    let domains: Vec<_> = clean
        .chunks_exact(3)
        .map(|branch| branch.iter().fold(0, |mask, r| mask | r.source))
        .collect();
    assert!(
        domains
            .iter()
            .enumerate()
            .all(|(i, &a)| domains[i + 1..].iter().all(|&b| a & b != 0))
    );
    // Exhaust the single-source corruption locations. Magnitudes vary with
    // the report and sign; the cut proof, not this sweep, covers all values.
    let mut received = clean.clone();
    for source in (0..SOURCES).map(|i| 1 << i) {
        for changed in 0..1 << clean.iter().filter(|r| r.source == source).count() {
            received.copy_from_slice(&clean);
            for (i, r) in received
                .iter_mut()
                .filter(|r| r.source == source)
                .enumerate()
            {
                if changed & (1 << i) != 0 {
                    r.total += (-2_i64).pow(i as u32);
                }
            }
            assert_eq!(recover::<{ CELLS + 1 }>(&received, EPOCH, query), truth);
        }
    }
}

#[test]
fn source_faults_a_two_source_cut_has_two_compatible_worlds() {
    const SOURCES: usize = 4;
    const BRANCHES: usize = 4;
    const CELLS: usize = 2 * BRANCHES + 1;
    const LEFT: u32 = 1;
    const RIGHT: u32 = 2;
    let cells: [i64; CELLS] = std::array::from_fn(|i| i as i64 - BRANCHES as i64);
    let clean = triple_bank(&cells, SOURCES);
    let query = (0, CELLS);
    // Choose the first cut-source edge in each branch. Keep all earlier
    // boundaries on the root's side, and all later ones on the target side.
    let mut side = [0; CELLS + 1];
    side[0] = 1;
    for branch in clean.chunks_exact(3) {
        for r in branch {
            if r.source & (LEFT | RIGHT) != 0 {
                break;
            }
            side[r.b] = 1;
        }
    }
    let shifted = std::array::from_fn::<_, CELLS, _>(|i| cells[i] + side[i + 1] - side[i]);
    let mut received = clean.clone();
    let mut changed = 0;
    for r in &mut received {
        let alternate = measure(&shifted, r.a, r.b, r.source);
        if alternate.total != r.total {
            changed |= r.source;
            if r.source == LEFT {
                r.total = alternate.total;
            }
        }
    }
    assert_eq!(changed, LEFT | RIGHT);
    assert_ne!(expected(&cells), expected(&shifted));
    assert_eq!(
        fit::<{ CELLS + 1 }>(&received, LEFT, query)
            .unwrap()
            .map(Answer::Exact),
        Some(expected(&cells))
    );
    assert_eq!(
        fit::<{ CELLS + 1 }>(&received, RIGHT, query)
            .unwrap()
            .map(Answer::Exact),
        Some(expected(&shifted))
    );
    assert_eq!(
        recover::<{ CELLS + 1 }>(&received, EPOCH, query),
        Answer::Unresolved
    );
}

#[test]
fn source_faults_rejects_a_consistent_cycle_from_mixed_epochs() {
    let (old, new) = ([1, 1], [0, 2]);
    let mut reports = [
        measure(&old, 0, 1, 1),
        measure(&old, 1, 2, 2),
        measure(&new, 0, 2, 4),
    ];
    let query = (1, 2);
    reports[0].epoch -= 1;
    reports[1].epoch -= 1;
    assert_eq!(fit::<3>(&reports, 0, query), Ok(Some(1)));
    assert_eq!(recover::<3>(&reports, EPOCH, query), Answer::MixedEpoch);
    assert_eq!(
        recover::<3>(&reports[2..], EPOCH, query),
        Answer::Unresolved
    );
    reports[0] = measure(&new, 0, 1, 1);
    reports[1] = measure(&new, 1, 2, 2);
    assert_eq!(recover::<3>(&reports, EPOCH, query), expected(&new[1..]));
}
