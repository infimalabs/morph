//! Infer signed net port transfers, not gross traffic, from inventory measurements.
//! cargo run --release --example port_meter -- 7
#[path = "port_meter/forest.rs"]
mod forest;
use forest::Forest;
use morph::credit::{Credit, Share};
use std::array;

const EDGES: [(usize, usize); 7] = [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 2), (5, 6)]; // vertex 7 is isolated

fn move_units(stock: &mut [i64], from: usize, to: usize, amount: i64) {
    assert!(0 <= amount && amount <= stock[from]);
    stock[from] -= amount;
    stock[to] += amount;
}

fn moving_boundary() {
    // Eight fixed sites. Nearest whole-site first cuts: golden 1/φ -> 5,
    // plastic ρ^-3 -> 3, custom half -> 4. These are charts, not actuators.
    let (golden, plastic, half) = (5, 3, 4);
    let before = [1, 2, 3, 4, 5, 6, 7, 8];
    let first = |stock: &[i64; 8], cut: usize| stock[..cut].iter().sum::<i64>();
    let swept = first(&before, golden) - first(&before, plastic);
    for sent in [0_i64, 2, -1] {
        let mut after = before;
        if sent >= 0 {
            move_units(&mut after, plastic - 1, plastic, sent);
        } else {
            move_units(&mut after, plastic, plastic - 1, -sent);
        }
        let apparent = first(&before, golden) - first(&after, plastic);
        assert_eq!(apparent - swept, sent); // fixed plastic boundary
        assert_eq!(first(&before, half), first(&after, half)); // transfer inside prefix
        println!(
            "golden -> plastic display: apparent rightward {apparent}, swept stock {swept}, net transfer {sent}"
        );
    }
}

fn replay(net: &Forest<'_>) {
    let mut stock = [256i64; 8];
    let mut credit = [Credit::EVEN; 7];
    let mut measured = vec![0; net.meters.len()];
    for t in 0..8 {
        let before = stock;
        let mut receipt = [0; 7];
        for (i, &(u, v)) in EDGES.iter().enumerate() {
            let k = 5 + ((t + 2 * i) % 9) as u64;
            let w = ((3 * t + i) % 8) as u64;
            let (f, c) = credit[i].grant(k, Share::of(w, 8 - w).unwrap());
            credit[i] = c;
            let (a, b) = (f as i64, (k - f) as i64);
            move_units(&mut stock, u, v, a);
            move_units(&mut stock, v, u, b);
            receipt[i] = a - b;
        }
        let delta: [_; 8] = array::from_fn(|i| i128::from(stock[i]) - i128::from(before[i]));
        for (&e, meter) in net.meters.iter().zip(&mut measured) {
            *meter = receipt[e];
        }
        let mut recovered = [0; 7];
        let mut residual = delta;
        net.recover(&mut residual, &measured, &mut recovered)
            .unwrap();
        assert_eq!(recovered, receipt);
        if t == 0 || t == 7 {
            println!(
                "window {t}: stock changes {delta:?}, two meter readings {measured:?} -> net {recovered:?}"
            );
        }
    }
    println!(
        "all 56 signed net receipts recovered; final stock {stock:?}, total {}",
        stock.iter().sum::<i64>()
    );
}

fn blind(circulating: i64, net: &Forest<'_>) {
    let quiet = [64; 8];
    let mut moving = quiet;
    let mut receipts = [0; 7];
    for (e, &(u, v)) in EDGES[..3].iter().enumerate() {
        move_units(&mut moving, u, v, circulating);
        receipts[e] = circulating;
    }
    assert_eq!(moving, quiet);
    let varying: Vec<_> = net
        .meters
        .iter()
        .copied()
        .filter(|&e| receipts[e] != 0)
        .collect();
    assert_eq!(varying.len(), 1);
    let measured: [i64; 2] = array::from_fn(|i| receipts[net.meters[i]]);
    let mut recovered = [0; 7];
    net.recover(&mut [0; 8], &measured, &mut recovered).unwrap();
    assert_eq!(recovered, receipts);
    println!(
        "blind: suppress meter on {:?}. Quiet net [0;7] and circulation {receipts:?} have identical snapshots and remaining meters",
        EDGES[varying[0]]
    );
    let mut roundtrip = quiet;
    move_units(&mut roundtrip, 5, 6, circulating);
    move_units(&mut roundtrip, 6, 5, circulating);
    assert_eq!(roundtrip, quiet);
    println!(
        "gross loss: {} crossings on 5--6 and none have the same zero net, even with every net meter",
        2 * circulating
    );
}

fn main() -> Result<(), &'static str> {
    let mut args = std::env::args().skip(1);
    let k: i64 = args
        .next()
        .as_deref()
        .unwrap_or("7")
        .parse()
        .map_err(|_| "expected integer transferred amount")?;
    if !(1..=64).contains(&k) || args.next().is_some() {
        return Err("expected one circulation amount from 1 to 64");
    }
    let net = Forest::new(8, &EDGES);
    println!(
        "8 sites, 3 components, 7 oriented ports {EDGES:?}; meter edge indices {:?}",
        net.meters
    );
    replay(&net);
    blind(k, &net);
    moving_boundary();
    let mut impossible = [1, 0, 0, 0, 0, -1, 0, 0];
    let refusal = net.recover(&mut impossible, &[0, 0], &mut [0; 7]);
    assert_eq!(refusal, Err("unbalanced component"));
    assert_eq!(
        net.recover(&mut [1, 0, 0, 0, 0, 0, 0, 0], &[0, 0], &mut [0; 7]),
        Err("unbalanced component")
    );
    println!("global change zero but component changes +1 and -1: {refusal:?}");
    println!(
        "8-byte counters/window: 16 extra bytes if delta already measured, 80 with all deltas vs 56 direct, or 56 omitting redundant component totals"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_faults_can_pass_every_stock_check() {
        let net = Forest::new(8, &EDGES);
        let mut tags = [false; 9];
        for a in -1..=1 {
            for b in -1..=1 {
                let mut got = [0; 7];
                net.recover(&mut [0; 8], &[a, b], &mut got).unwrap();
                assert_eq!(got, [a, a, a, b, b, b, 0]);
                let tag = (a + 3 * b).rem_euclid(9) as usize;
                assert!(!tags[tag]);
                tags[tag] = true;
            }
        }

        // Compare the reconstruction with independent receipts for a quiet window.
        for (errors, direct, checksum) in [
            ([1, 0], 1, 3),
            ([0, 1], 0, 3),
            ([1, -1], 1, 0),
            ([8, 0], 8, 0),
        ] {
            let mut got = [0; 7];
            net.recover(&mut [0; 8], &errors, &mut got).unwrap();
            assert_eq!(got[1], direct);
            assert_eq!(got.iter().sum::<i64>().rem_euclid(8), checksum);
        }

        let mut stock = [64; 8];
        move_units(&mut stock, 0, 1, 1);
        let mut delta = stock.map(|x| i128::from(x - 64));
        let mut got = [0; 7];
        let mut early = delta;
        net.recover(&mut delta, &[0, 0], &mut got).unwrap();
        assert_eq!(got, [1, 0, 0, 0, 0, 0, 0]);
        early[1] = 0; // Only the destination was sampled before the transfer.
        for mut bad in [early, [1, 0, 0, 0, 0, 0, 0, 0]] {
            assert_eq!(
                net.recover(&mut bad, &[0, 0], &mut got),
                Err("unbalanced component")
            );
        }
    }

    #[test]
    fn parallel_ports_need_a_meter_but_a_reversed_tree_edge_does_not() {
        let edges = [(1, 0), (0, 1), (1, 2)];
        let f = Forest::new(3, &edges);
        assert_eq!(f.meters, [1]);
        let mut got = [0; 3];
        f.recover(&mut [3, -7, 4], &[2], &mut got).unwrap();
        assert_eq!(got, [5, 2, 4]);
    }
}
