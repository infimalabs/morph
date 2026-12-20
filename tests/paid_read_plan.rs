#![no_std]

use morph::paid_read::{ReadPlan, ReadState, prepare_read, price_read};

#[path = "paid_read_plan/locations.rs"]
mod locations;

const MASS: u64 = 4;
const ORIGINAL: [[u64; 2]; 3] = [[0, 8], [8, 0], [4, 4]];
const SWAPPED: [[u64; 2]; 3] = [[8, 0], [0, 8], [4, 4]];
const MODEL: u64 = 7;
const NEXT_MODEL: u64 = 8;
const REPLIES: usize = ORIGINAL.len();

#[derive(Clone, Copy)]
enum Delivery {
    Label { exposure: u64, label: usize },
    Timeout,
}

fn verify(exposure: u64, delivery: Delivery) -> Option<usize> {
    match delivery {
        Delivery::Label {
            exposure: seen,
            label,
        } if seen == exposure && label < 2 => Some(label),
        Delivery::Timeout => Some(2),
        Delivery::Label { .. } => None,
    }
}

struct Saved {
    model: u64,
    risks: ReadState,
    actions: [usize; REPLIES],
}

impl Saved {
    fn restore(&self, model: u64) -> Option<ReadPlan<REPLIES>> {
        if self.model != model {
            return None;
        }
        ReadPlan::restore(self.risks, &self.actions, ORIGINAL[0].len()).ok()
    }
}

fn save(model: u64, rows: &[[u64; 2]; REPLIES]) -> Saved {
    let plan = prepare_read::<_, REPLIES>(rows, MASS).unwrap();
    let (risks, actions) = plan.checkpoint();
    Saved {
        model,
        risks,
        actions: actions.try_into().unwrap(),
    }
}

#[test]
fn restore_at_new_fees_and_only_act_on_a_verified_reply() {
    let saved = save(MODEL, &ORIGINAL);
    let exposure = 42;
    let deliveries = [
        Delivery::Label { exposure, label: 0 },
        Delivery::Label { exposure, label: 1 },
        Delivery::Timeout,
        Delivery::Label { exposure, label: 2 },
        Delivery::Label {
            exposure: exposure - 1,
            label: 1,
        },
    ];
    let expected = [Some(0), Some(1), Some(0), None, None];
    // Read twice before fees change; then hit the tie and return after restart.
    let mut carried = saved.restore(MODEL).unwrap();
    for (trial, (fee, buy)) in [(1, true), (1, true), (2, false), (1, true)]
        .into_iter()
        .enumerate()
    {
        if trial == 3 {
            carried = saved.restore(MODEL).unwrap();
        }
        let rebuilt = prepare_read::<_, REPLIES>(&ORIGINAL, MASS).unwrap();
        let fresh = rebuilt.at_fee(fee).unwrap();
        let resumed = carried.at_fee(fee).unwrap();
        let scalar = price_read(&ORIGINAL, MASS, fee).unwrap();
        assert_eq!(resumed.quote(), scalar);
        assert_eq!(scalar.buy, buy);
        for (delivery, expected) in deliveries.into_iter().zip(expected) {
            let mut attempts = 0;
            let received = resumed.act(|| {
                attempts += 1;
                verify(exposure, delivery)
            });
            assert_eq!(attempts, usize::from(buy));
            assert_eq!(received, if buy { expected } else { Some(0) });
            assert_eq!(received, fresh.act(|| verify(exposure, delivery)));
        }
    }
    assert_eq!(carried.at_fee(1).unwrap().act(|| Some(REPLIES)), None);
}

#[test]
fn equal_quotes_do_not_authorize_a_different_action_order() {
    let saved = save(MODEL, &ORIGINAL);
    let old = saved.restore(MODEL).unwrap();
    assert!(saved.restore(NEXT_MODEL).is_none());
    let changed = save(NEXT_MODEL, &SWAPPED).restore(NEXT_MODEL).unwrap();
    for fee in [1, 2] {
        assert_eq!(
            price_read(&ORIGINAL, MASS, fee),
            price_read(&SWAPPED, MASS, fee)
        );
    }
    let zero = Delivery::Label {
        exposure: 42,
        label: 0,
    };
    assert_eq!(old.at_fee(1).unwrap().act(|| verify(42, zero)), Some(0));
    assert_eq!(changed.at_fee(1).unwrap().act(|| verify(42, zero)), Some(1));
}
