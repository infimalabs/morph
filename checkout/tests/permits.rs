#[allow(dead_code)]
#[path = "support/admission.rs"]
mod admission;
#[allow(dead_code)]
#[path = "support/permits.rs"]
mod permits;

use crate::permits::{Admit, Error, Event, Pool, Receipt, Request, Stage};
use std::{collections::BTreeSet, num::NonZeroU64};

const ID: NonZeroU64 = NonZeroU64::MIN;
fn commit<const N: usize>(pool: &mut Pool<N>, id: u64, mode: Admit) -> Receipt {
    pool.accept(pool.next_request(id).unwrap(), mode)
        .unwrap()
        .receipt
}

#[test]
fn restart_shrink_fences_pending_starts_and_racing_readers() {
    let mut pool = Pool::<3>::new(ID, 3).unwrap();
    let unrelated = commit(&mut pool, 10, Admit::Start);
    pool.observe(unrelated, Event::Running).unwrap();
    let held = commit(&mut pool, 20, Admit::Reserve);
    let first = pool.next_request(30).unwrap();
    let contender = pool.next_request(40).unwrap();
    let pending = pool.accept(first, Admit::Start).unwrap().receipt;
    assert_eq!(pool.accept(contender, Admit::Start), Err(Error::Conflict));
    let mut restored = Pool::restore(pool.snapshot().clone()).unwrap();
    let replay = restored.accept(first, Admit::Start).unwrap();
    assert_eq!(
        (replay.receipt, replay.stage, replay.replay),
        (pending, Stage::Pending, true)
    );
    restored.resize(1).unwrap();
    let usage = restored.usage();
    assert_eq!((usage.active, usage.pending, usage.reserved), (1, 1, 1));
    assert_eq!((usage.free, usage.excess), (0, 2));
    let next = restored.next_request(40).unwrap();
    assert_eq!(restored.accept(next, Admit::Start), Err(Error::Full));
    restored.observe(pending, Event::Failed).unwrap();
    assert_eq!(restored.usage().failed, 1);
    assert_eq!(
        restored.observe(pending, Event::Running),
        Err(Error::InvalidTransition)
    );
    assert_eq!(restored.accept(next, Admit::Start), Err(Error::Full));
    restored.observe(pending, Event::ConfirmReturn).unwrap();
    assert_eq!(restored.usage().excess, 1);
    assert_eq!(restored.accept(first, Admit::Start), Err(Error::Retired));
    restored.observe(held, Event::Begin).unwrap();
    restored.observe(held, Event::Running).unwrap();
    restored.observe(held, Event::ConfirmReturn).unwrap();
    assert_eq!((restored.usage().excess, restored.usage().free), (0, 0));
    restored.resize(3).unwrap();
    let new = restored.accept(next, Admit::Start).unwrap().receipt;
    assert_eq!(new.slot, held.slot);
    let before = restored.snapshot().clone();
    assert_eq!(
        restored.observe(held, Event::ConfirmReturn),
        Err(Error::StaleReceipt)
    );
    assert_eq!(
        restored.observe(pending, Event::Failed),
        Err(Error::StaleReceipt)
    );
    assert_eq!(
        restored.observe(
            Receipt {
                slot: usize::MAX,
                ..new
            },
            Event::ConfirmReturn
        ),
        Err(Error::StaleReceipt)
    );
    assert_eq!(restored.snapshot(), &before);
    restored.observe(unrelated, Event::Running).unwrap();
    restored.observe(new, Event::Running).unwrap();
    assert_eq!(restored.usage().active, 2);
    // A separate observation can offer the same last slot. It is not a second right.
    let second_reader = Pool::restore(before).unwrap();
    assert_eq!(restored.usage().free + second_reader.usage().free, 2);
    assert_eq!(restored.usage().free, 1);
}

#[test]
fn invalid_snapshot_and_generation_exhaustion_cannot_release_a_slot() {
    let mut pool = Pool::<2>::new(ID, 2).unwrap();
    let one = commit(&mut pool, 1, Admit::Start);
    let two = commit(&mut pool, 2, Admit::Start);
    let before = pool.snapshot().clone();
    let mut invalid = before.clone();
    invalid.slots[two.slot] = invalid.slots[one.slot];
    assert_eq!(Pool::restore(invalid), Err(Error::InvalidSnapshot));
    let mut invalid = before.clone();
    invalid.slots[two.slot].as_mut().unwrap().id = one.request.id;
    assert_eq!(Pool::restore(invalid), Err(Error::InvalidSnapshot));
    let mut invalid = before.clone();
    invalid.watermark = 0;
    assert_eq!(Pool::restore(invalid), Err(Error::InvalidSnapshot));
    let mut invalid = before.clone();
    invalid.capacity = 3;
    assert_eq!(Pool::restore(invalid), Err(Error::Capacity));
    assert_eq!(pool.resize(3), Err(Error::Capacity));
    let wrong = Receipt {
        request: Request {
            pool: NonZeroU64::new(2).unwrap(),
            ..one.request
        },
        ..one
    };
    assert_eq!(
        pool.observe(wrong, Event::ConfirmReturn),
        Err(Error::WrongPool)
    );
    assert_eq!(
        pool.accept(wrong.request, Admit::Start),
        Err(Error::WrongPool)
    );
    assert_eq!(
        pool.accept(pool.next_request(one.request.id).unwrap(), Admit::Start),
        Err(Error::Conflict)
    );
    assert_eq!(pool.snapshot(), &before);

    let mut almost = before;
    almost.watermark = u64::MAX - 1;
    let mut pool = Pool::restore(almost).unwrap();
    pool.observe(two, Event::ConfirmReturn).unwrap();
    let last = commit(&mut pool, 3, Admit::Start);
    assert_eq!(pool.next_request(4), Err(Error::Exhausted));
    pool.observe(last, Event::ConfirmReturn).unwrap();
    assert_eq!(pool.next_request(4), Err(Error::Exhausted));
    assert_eq!((pool.usage().pending, pool.usage().free), (1, 1));
    assert_eq!(pool.accept(last.request, Admit::Start), Err(Error::Retired));
}

#[derive(Clone, Default)]
struct Sets {
    capacity: usize,
    issued: BTreeSet<u64>,
    reserved: BTreeSet<u64>,
    pending: BTreeSet<u64>,
    active: BTreeSet<u64>,
    failed: BTreeSet<u64>,
}

impl Sets {
    fn used(&self) -> usize {
        self.reserved.len() + self.pending.len() + self.active.len() + self.failed.len()
    }

    fn stage(&self, id: u64) -> Option<Stage> {
        [
            (Stage::Reserved, &self.reserved),
            (Stage::Pending, &self.pending),
            (Stage::Active, &self.active),
            (Stage::Failed, &self.failed),
        ]
        .into_iter()
        .find_map(|(stage, set)| set.contains(&id).then_some(stage))
    }

    fn adopt(&mut self, id: u64, mode: Admit) -> Result<(Stage, bool), Error> {
        if let Some(stage) = self.stage(id) {
            return Ok((stage, true));
        }
        if self.issued.contains(&id) {
            return Err(Error::Retired);
        }
        if id != (self.issued.len() + 1) as u64 {
            return Err(Error::OutOfOrder);
        }
        if self.used() >= self.capacity {
            return Err(Error::Full);
        }
        self.issued.insert(id);
        Ok((
            match mode {
                Admit::Reserve => {
                    self.reserved.insert(id);
                    Stage::Reserved
                }
                Admit::Start => {
                    self.pending.insert(id);
                    Stage::Pending
                }
            },
            false,
        ))
    }

    fn observe(&mut self, id: u64, event: Event) -> Result<(), Error> {
        self.stage(id).ok_or(Error::StaleReceipt)?;
        match event {
            Event::Begin if self.reserved.remove(&id) || self.pending.contains(&id) => {
                self.pending.insert(id);
            }
            Event::Running if self.pending.remove(&id) || self.active.contains(&id) => {
                self.active.insert(id);
            }
            Event::Failed
                if self.pending.remove(&id)
                    || self.active.remove(&id)
                    || self.failed.contains(&id) =>
            {
                self.failed.insert(id);
            }
            Event::ConfirmReturn => {
                self.pending.remove(&id);
                self.active.remove(&id);
                self.failed.remove(&id);
                self.reserved.remove(&id);
            }
            _ => return Err(Error::InvalidTransition),
        }
        Ok(())
    }
}

fn histories(pool: &Pool<2>, model: &Sets, receipts: [Option<Receipt>; 2], left: usize) {
    let usage = pool.usage();
    assert_eq!(
        (usage.reserved, usage.pending, usage.active, usage.failed),
        (
            model.reserved.len(),
            model.pending.len(),
            model.active.len(),
            model.failed.len()
        )
    );
    assert_eq!(usage.free, model.capacity.saturating_sub(model.used()));
    assert_eq!(usage.excess, model.used().saturating_sub(model.capacity));
    if left == 0 {
        return;
    }
    for capacity in 0..=2 {
        let mut pool = Pool::restore(pool.snapshot().clone()).unwrap();
        let mut model = model.clone();
        model.capacity = capacity;
        pool.resize(capacity).unwrap();
        histories(&pool, &model, receipts, left - 1);
    }
    for index in 0..2 {
        let id = (index + 1) as u64;
        let request = Request {
            pool: ID,
            generation: NonZeroU64::new(id).unwrap(),
            id,
        };
        for mode in [Admit::Reserve, Admit::Start] {
            let mut next = Pool::restore(pool.snapshot().clone()).unwrap();
            let mut model = model.clone();
            let mut seen = receipts;
            let got = next.accept(request, mode).map(|accepted| {
                seen[index] = Some(accepted.receipt);
                (accepted.stage, accepted.replay)
            });
            assert_eq!(got, model.adopt(id, mode));
            if got.is_err() {
                assert_eq!(next, *pool);
            }
            histories(&next, &model, seen, left - 1);
        }
        for event in [
            Event::Begin,
            Event::Running,
            Event::Failed,
            Event::ConfirmReturn,
        ] {
            let mut next = Pool::restore(pool.snapshot().clone()).unwrap();
            let mut model = model.clone();
            let receipt = receipts[index].unwrap_or(Receipt { request, slot: 0 });
            let got = next.observe(receipt, event);
            assert_eq!(got, model.observe(id, event));
            if got.is_err() {
                assert_eq!(next, *pool);
            }
            histories(&next, &model, receipts, left - 1);
        }
    }
}

#[test]
fn bounded_histories_agree_with_independent_sets() {
    let model = Sets {
        capacity: 2,
        ..Sets::default()
    };
    histories(&Pool::new(ID, 2).unwrap(), &model, [None; 2], 4);
}
