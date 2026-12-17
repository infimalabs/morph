//! The marked exterior is the extra simple root, not an expanding eigenvector.
use super::{NULL_ROOT, Poly, apply, cartan, coxeter, coxeter_element, dot, quotient, rank};

const TICKS: usize = 10;
const OUTER: usize = 8; // simple-root order: the branch is last
const PICKUP: usize = 7; // old long tip, in rank-nine coordinates
const PERIOD: usize = 5;

fn after_contact(tick: &[Poly], drive: &[i128; TICKS]) -> Poly {
    let mut state = vec![0; TICKS];
    for &kick in drive {
        state[OUTER] += kick;
        state = apply(tick, &state);
    }
    // Open the link and keep only the nine internal words. No more forcing.
    state.remove(OUTER);
    state
}

fn pickup(tick: &[Poly], mut state: Poly, filter: &[i128]) -> Poly {
    // Independent physical tip measurements, including the handoff tick.
    let samples: Poly = (0..2 * PERIOD + filter.len() - 1)
        .map(|_| {
            let x = state[PICKUP];
            state = apply(tick, &state);
            x
        })
        .collect();
    samples
        .windows(filter.len())
        .map(|w| dot(w, filter))
        .collect()
}

#[test]
fn exterior_drive_can_leave_a_five_beat_read_after_the_link_opens() {
    let inside = coxeter_element(&cartan(9));
    let connected = coxeter_element(&cartan(10));
    // Same marked reflections in the same order, only the attachment removed.
    let mut disconnected = cartan(10);
    disconnected[PICKUP][OUTER] = 0;
    disconnected[OUTER][PICKUP] = 0;
    let cut = coxeter_element(&disconnected);
    let filter = quotient(&coxeter(9), &[1; PERIOD]).unwrap();
    let delta: Poly = (0..8).chain([9]).map(|j| NULL_ROOT[j]).collect();
    assert_eq!(apply(&inside, &delta), delta);
    assert_eq!(pickup(&inside, delta, &filter), [0; 2 * PERIOD]);

    let read =
        |tick: &[Poly], drive: &[i128; TICKS]| pickup(&inside, after_contact(tick, drive), &filter);
    let mut columns = Vec::new();
    for launch in 0..TICKS {
        let drive = std::array::from_fn(|j| i128::from(j == launch));
        let trace = read(&connected, &drive);
        assert_eq!(read(&cut, &drive), [0; 2 * PERIOD]);
        assert_eq!(trace[..PERIOD], trace[PERIOD..]);
        assert_eq!(trace[..PERIOD].iter().sum::<i128>(), 0);
        columns.push(trace[..PERIOD].to_vec());
    }
    // Ten possible one-pulse launches, not ten simultaneous free input ports.
    let reachable = rank(columns.clone());
    assert_eq!(reachable, 4);
    let both = std::array::from_fn(|j| i128::from(j == 0 || j == 1));
    let summed = read(&connected, &both);
    for i in 0..PERIOD {
        assert_eq!(summed[i], columns[0][i] + columns[1][i]);
    }
    assert_eq!(
        read(&connected, &both.map(|x| -x)),
        summed.iter().map(|x| -x).collect::<Poly>()
    );

    // A richer local actuator can already populate the same read space.
    let mut root = vec![0; 9];
    root[PICKUP] = 1;
    let local: Vec<Poly> = (0..9)
        .map(|_| {
            let s = pickup(&inside, root.clone(), &filter);
            root = apply(&inside, &root);
            s[..PERIOD].to_vec()
        })
        .collect();
    let local_rank = rank(local);
    println!(
        "One exterior kick before each possible contact lap, oldest first: {columns:?}. Cut rank 0, connected read rank {reachable}; isolated null-root actuator rank 0, isolated tip actuator rank {local_rank}. Two positive kicks: {:?}; reversing signs reverses the read. Each launch uses {TICKS} preparation ticks and {} post-cut scalar reads for two five-beat cycles.",
        &summed[..PERIOD],
        2 * PERIOD + filter.len() - 1
    );
}
