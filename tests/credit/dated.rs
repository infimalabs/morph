//! An ID keeps its issue date even when another owner takes it.
use super::{Grid, Rule, Run};

#[test]
fn even_the_first_of_62_uniform_grants_can_still_be_needed() {
    let g = Grid::new(64);
    for (rule, fractional, transfer) in [
        (Rule::RepairOnDemand, true, 1),
        (Rule::RepairOnDemand, false, 0),
        (Rule::Capped, false, 1),
    ] {
        let mut run = Run::new(&g, 64, rule);
        for owner in 0..62 {
            assert_eq!(run.turn(&[1; 64])[owner], 1);
        }
        let mut split = [1; 64];
        split[0] = 0;
        if !fractional {
            split[62] = 2;
        }
        let change = run.turn(&split);
        assert_eq!(change[62], 1);
        assert_eq!(change[63], transfer);
        assert_eq!(change[0], -transfer);
        if transfer == 0 {
            assert_eq!(run.owed[63], g.band);
        }
    }
}

#[test]
fn waiting_for_the_due_date_can_cost_two_more_moves() {
    let g = Grid::new(64);
    for early in [false, true] {
        let mut run = Run::new(&g, 64, Rule::Capped);
        let mut owner = [0; 63];
        let mut before = [0; 62];
        let mut earned = [0i64; 64];
        let mut held = [0i64; 64];
        for turn in 0..63 {
            let mut weights = [0; 64];
            match turn {
                0..30 => weights.fill(1),
                30 => {
                    weights.fill(1);
                    weights[0] = 2;
                    weights[31] = 0;
                }
                31..62 => weights[63] = 1,
                _ => weights[31..63].fill(1),
            }
            let ticks = 64 / weights.iter().sum::<usize>();
            let change = run.turn(&weights);
            let mut gains = change
                .iter()
                .enumerate()
                .flat_map(|(i, &x)| std::iter::repeat_n(i, x.max(0) as usize));
            owner[turn] = gains.next().unwrap();
            for (i, &delta) in change.iter().enumerate() {
                earned[i] += (ticks * weights[i]) as i64;
                held[i] += i64::from(delta);
                if delta < 0 {
                    // On this tape every donor holds just one old grant.
                    assert_eq!((delta, held[i]), (-1, 0));
                    *owner[..turn].iter_mut().find(|id| **id == i).unwrap() = gains.next().unwrap();
                }
            }
            assert_eq!(gains.next(), None);
            if turn == 31 && early {
                owner.swap(0, turn);
            }
            if turn == 61 {
                before.copy_from_slice(&owner[..62]);
            }
            if turn == 62 {
                assert_eq!(run.taken, 7);
                assert_eq!(held[63], 31);
                assert!((0..63).all(|i| held[i] == 0 || 64 * held[i] > earned[i] + 1));
                if !early {
                    assert_eq!(owner[0], 0);
                    owner.swap(0, 31);
                }
                assert_eq!(owner[0], 63);
                let moved = (0..62).filter(|&id| owner[id] != before[id]).count();
                assert_eq!(moved, if early { 7 } else { 9 });
            }
            let mut counts = [0; 64];
            for &i in &owner[..=turn] {
                counts[i] += 1;
            }
            assert_eq!(counts, held);
        }
    }
}

#[test]
fn a_steady_destination_can_still_require_61_moves_per_62_issues() {
    // Slot s mod 62 holds the owner of the oldest uncommitted ID. Replace
    // that ID with today's only after settling it at the destination.
    let mut pending: [_; 62] = std::array::from_fn(|i| i);
    let sink = 63;
    let mut held = [1i64; 64];
    held[62..].fill(0);
    let mut moves = 0;
    let g = Grid::new(64);
    let mut aggregate = Run::new(&g, 64, Rule::Capped);
    for _ in 0..62 {
        aggregate.turn(&[1; 64]);
    }
    let mut weights = [0; 64];
    weights[sink] = 1;
    for s in 1usize..=187 {
        let due = &mut pending[(s - 1) % 62];
        if *due != sink {
            moves += 1;
            held[*due] -= 1;
            held[sink] += 1;
        }
        if s == 1 {
            *due = sink;
        }
        held[*due] += 1;
        assert_eq!(held[sink], s as i64 + 1);
        assert!(held[..sink].iter().all(|&n| n == 0 || n == 1));
        assert_eq!(held.iter().sum::<i64>(), s as i64 + 62);
        assert_eq!(moves, s - s.saturating_sub(62).div_ceil(62));
        // For counts alone this issues to the sink without a takeback.
        // With a permanent destination these IDs can also stay put.
        assert_eq!(aggregate.turn(&weights)[sink], 1);
        assert_eq!(aggregate.taken, 0);
    }
}
