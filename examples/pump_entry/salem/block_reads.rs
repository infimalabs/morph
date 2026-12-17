//! Which signed reads must leave each block to reproduce the native E12 tick?
use super::super::dot;
use super::{Poly, RANK, State, cartan, coxeter_element, det, tick};
use std::ops::Range;

struct Sender<'a> {
    own: Range<usize>,
    // Equal restrictions of output rows need only one broadcast.
    ports: Vec<(&'a [i128], Vec<usize>)>,
}

fn senders(c: &[Poly], width: usize) -> Vec<Sender<'_>> {
    (0..RANK)
        .step_by(width)
        .map(|start| {
            let own = start..start + width;
            let mut ports: Vec<(&[i128], Vec<usize>)> = Vec::new();
            for (i, row) in c.iter().enumerate().filter(|(i, _)| !own.contains(i)) {
                let read = &row[own.clone()];
                if read.iter().all(|&a| a == 0) {
                    continue;
                }
                if let Some((_, recipients)) = ports.iter_mut().find(|(p, _)| p == &read) {
                    recipients.push(i);
                } else {
                    ports.push((read, vec![i]));
                }
            }
            // In this marked basis the distinct nonzero restrictions already
            // form a basis: their ordinary Euclidean Gram is nonsingular.
            let gram = ports
                .iter()
                .map(|(a, _)| ports.iter().map(|(b, _)| dot(a, b)).collect())
                .collect::<Vec<_>>();
            assert_ne!(det(gram), 0);
            Sender { own, ports }
        })
        .collect()
}

fn packed_tick(c: &[Poly], blocks: &[Sender<'_>], x: &State) -> State {
    let mut next = [0; RANK];
    for Sender { own, ports } in blocks {
        let local = &x[own.clone()];
        for i in own.clone() {
            next[i] += dot(&c[i][own.clone()], local);
        }
        for (read, recipients) in ports {
            let value = dot(read, local);
            for &i in recipients {
                next[i] += value;
            }
        }
    }
    next
}

#[test]
fn packing_the_native_tick_prices_each_shared_read_once() {
    let a = cartan(RANK);
    let c = coxeter_element(&a);
    let two = senders(&c, 6);
    let three = senders(&c, 4);
    for (blocks, ranks) in [(&two, &[2, 2][..]), (&three, &[2, 1, 2][..])] {
        for (block, &rank) in blocks.iter().zip(ranks) {
            assert_eq!(block.ports.len(), rank);
            println!(
                "{:?}: rank {rank}, (local row, output indices) {:?}",
                block.own, block.ports
            );
            for (row, recipients) in &block.ports {
                let j = block.own.start + row.iter().position(|&v| v != 0).unwrap();
                let mut unseen = [0; RANK];
                unseen[j] = 1;
                let mut native = unseen;
                tick(&a, RANK, &mut native);
                let folded = packed_tick(&c, blocks, &unseen);
                for &i in recipients {
                    // This receiver's block starts identically on zero and e_j.
                    assert!(!block.own.contains(&i));
                    assert_ne!(native[i], 0);
                    assert_eq!(folded[i], native[i]);
                }
            }
        }
    }
    for j in 0..RANK {
        let mut x = [0; RANK];
        x[j] = 1;
        let mut native = x;
        for t in 0..12 {
            tick(&a, RANK, &mut native);
            let next = packed_tick(&c, if t % 2 == 0 { &two } else { &three }, &x);
            assert_eq!(
                packed_tick(&c, if t % 2 == 0 { &three } else { &two }, &x),
                next
            );
            assert_eq!(next, native, "basis {j}, tick {}", t + 1);
            x = next;
        }
    }
}
