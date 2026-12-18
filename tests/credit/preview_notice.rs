//! The only extra observation is a trusted reservation for the final lock.
use super::*;

const N: usize = 4;
const EPOCH: u32 = 17;
const FEE: i64 = 1; // price the peak at one per sixteenth-turn tick

#[derive(Clone, Copy)]
struct Notice {
    epoch: u32,
    release: usize,
    a_only: bool,
}

#[derive(Clone, Copy)]
struct Checkpoint {
    epoch: u32,
    paid_a: i64,
    known: Option<bool>,
}

impl Checkpoint {
    fn issue(
        &mut self,
        prefix: &[Offer],
        delivered: Option<Notice>,
        plans: &[Policy<N>; 3],
    ) -> i64 {
        // A policy compiled for a known lock assumes the opening split
        // has not yet been made. Never switch to it after that commitment.
        if let Some(n) = delivered
            && prefix.len() == 2
            && n.epoch == self.epoch
            && n.release == N
        {
            self.known = Some(n.a_only);
        }
        let plan = &plans[self.known.map_or(0, |a| 1 + usize::from(a))];
        let a = plan[prefix.len() - 1][prefix].grant(self.paid_a).unwrap();
        self.paid_a += a;
        a
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    Skip,
    Timely,
    Late,
    Stale,
    Missing,
}

// This is the delivery fixture, not an input to the dispatcher.
fn replay(request: Request) -> (i64, [[i64; N]; 2]) {
    let public = [false, true].map(|a| [FORCED, SPLIT, FORCED, lock(a)]);
    let plans = [
        minimax(&public, 0).unwrap().1,
        minimax(&public[..1], 0).unwrap().1,
        minimax(&public[1..], 0).unwrap().1,
    ];
    let mut peak = 0;
    let mut grants = [[0; N]; 2];
    for (i, tape) in public.iter().enumerate() {
        let mut live = Checkpoint {
            epoch: EPOCH,
            paid_a: 0,
            known: None,
        };
        grants[i][0] = live.issue(&tape[..1], None, &plans);
        let mut resumed = live;
        for release in 2..=N {
            let delivered = match (request, release) {
                (Request::Timely | Request::Stale, 2) | (Request::Late, 3) => Some(Notice {
                    epoch: EPOCH - u32::from(request == Request::Stale),
                    release: N,
                    a_only: i == 1,
                }),
                _ => None,
            };
            let prefix = &tape[..release];
            let a = resumed.issue(prefix, delivered, &plans);
            assert_eq!(a, live.issue(prefix, delivered, &plans));
            grants[i][release - 1] = a;
            peak = peak.max(Ledger::at(prefix).error(resumed.paid_a));
        }
    }
    let bill = peak + FEE * i64::from(request != Request::Skip);
    println!(
        "{request:?} A grants by final lock B/A: {grants:?}, worst peak={peak} ticks, bill={bill}"
    );
    (bill, grants)
}

#[test]
fn nested_grant_preview_stamped_notice_prices_an_actual_change() {
    use Request::*;
    let (hold, baseline) = replay(Skip);
    let (buy, grants) = replay(Timely);
    assert_eq!(hold, UNIT);
    assert_eq!(buy, UNIT / 2 + FEE);
    assert_eq!(baseline[0], [1, 0, 1, 0]);
    assert_eq!(grants[0], [1, 1, 1, 0]);
    assert_eq!(grants[1], [1, 0, 1, 1]);
    assert_eq!(baseline[1], grants[1]); // no action changes, still charged
    for failed in [Late, Stale, Missing] {
        assert_eq!(replay(failed), (hold + FEE, baseline));
    }
}
