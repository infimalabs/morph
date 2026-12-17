//! Preflight a nine-stroke return on all possible byte addresses before installing a mapping.
#[cfg(test)]
#[path = "round_trip/machine.rs"]
mod machine;
#[cfg(test)]
#[path = "round_trip/reversal.rs"]
mod reversal;
#[cfg(all(test, feature = "experimental"))]
#[path = "round_trip/transducer.rs"]
mod transducer;

use morph::{
    cubic::{CubicStep, Orientation},
    split::{self, Weights},
};

const SLOTS: u16 = 256;

// Expanding members of the four charge families, then unity. The return
// uses complements of the *represented* outward cuts, not rounded new cuts.
fn lap() -> [u16; 9] {
    let outward = [-2, -1, 1, 2].map(|q| {
        let direction = if q < 0 {
            Orientation::Reciprocal
        } else {
            Orientation::Forward
        };
        let step = CubicStep::new(q.into(), direction).unwrap();
        Weights::of(&split::shares(step.scale()))
            .unwrap()
            .ends(SLOTS.into())
            .next()
            .unwrap() as u16
    });
    let [a, b, c, d] = outward;
    [
        a,
        b,
        c,
        d,
        SLOTS / 2,
        SLOTS - d,
        SLOTS - c,
        SLOTS - b,
        SLOTS - a,
    ]
}

#[derive(Clone, Copy, Debug, Default)]
enum Mapping {
    #[default]
    Echo,
    ReverseFirstPair,
    SwapAtUnity,
    DropOffsetAtUnity,
}

// Move the two half-open pieces [0,cut), [cut,256) without reversing either.
fn exchange(rank: u16, cut: u16) -> u16 {
    if rank < cut {
        rank + (SLOTS - cut)
    } else {
        rank - cut
    }
}

#[derive(Default)]
struct Probe {
    returned: u16,
    first_miss: Option<(u16, u16)>,
    collision: Option<(u16, u16, u16)>,
    moved_slots: u32,
}

fn probe(cuts: &[u16; 9], map: Mapping) -> Probe {
    let mut first_input = [SLOTS; SLOTS as usize];
    let mut result = Probe::default();
    for input in 0..SLOTS {
        let mut rank = input;
        for (i, &cut) in cuts.iter().enumerate() {
            let next = match (i, map) {
                (4, Mapping::DropOffsetAtUnity) => u16::from(rank >= cut) * cut,
                (4, Mapping::Echo | Mapping::ReverseFirstPair) => rank,
                (0 | 8, Mapping::ReverseFirstPair) => exchange(rank, SLOTS - cut),
                _ => exchange(rank, cut),
            };
            result.moved_slots += u32::from(rank.abs_diff(next));
            rank = next;
        }
        if input == rank {
            result.returned += 1;
        } else {
            result.first_miss.get_or_insert((input, rank));
        }
        let previous = &mut first_input[usize::from(rank)];
        if *previous != SLOTS {
            result.collision.get_or_insert((*previous, input, rank));
        } else {
            *previous = input;
        }
    }
    result
}

fn main() {
    let cuts = lap();
    println!("left widths out / unity / back: {cuts:?}; observable: original byte address");
    let mut active = Mapping::default();
    for candidate in [
        active,
        Mapping::ReverseFirstPair,
        Mapping::SwapAtUnity,
        Mapping::DropOffsetAtUnity,
    ] {
        let result = probe(&cuts, candidate);
        if result.returned == SLOTS {
            active = candidate;
        }
        println!(
            "{candidate:?}: {}/256 returned; first mismatch {:?}; collision {:?}; linear slot-distance {}; active {active:?}",
            result.returned, result.first_miss, result.collision, result.moved_slots
        );
    }
}
