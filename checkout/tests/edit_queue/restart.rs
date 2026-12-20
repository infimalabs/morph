use super::advice::{Bill, Decision, Offer, Policy, Queue, Search};
use super::model::{COUNT, Host, Patch, Stamp, historical_sizes};

#[derive(Clone, Debug, Eq, PartialEq)]
struct Image {
    generation: u64,
    anchor: Stamp,
    queue: Queue,
    // At most one unacknowledged write: this replay has one integration lane.
    applying: Option<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Permit(u64);

#[derive(Debug, Eq, PartialEq)]
enum Refusal {
    Busy,
    Fence,
    Image,
    Authority,
    CommitEvidence,
}

#[derive(Default)]
struct Ledger {
    approved: Option<Image>,
    fence: u64,
    live: bool,
}

impl Ledger {
    fn claim(&mut self) -> Permit {
        assert!(!self.live);
        self.live = true;
        self.fence += 1;
        Permit(self.fence)
    }

    fn check(&self, token: Permit) -> Result<(), Refusal> {
        if self.live && token == Permit(self.fence) {
            Ok(())
        } else {
            Err(Refusal::Fence)
        }
    }

    fn crash(&mut self, token: Permit) {
        self.check(token).unwrap();
        self.live = false;
    }

    fn save(&mut self, token: Permit, host: &Host, queue: Queue, applying: Option<usize>) -> Image {
        self.check(token).unwrap();
        assert!(applying.is_none_or(|id| queue.ready.contains(&id)));
        let generation = self
            .approved
            .as_ref()
            .map_or(1, |image| image.generation + 1);
        let image = Image {
            generation,
            anchor: host.stamp,
            queue,
            applying,
        };
        self.approved = Some(image.clone());
        image
    }

    fn apply(
        &self,
        token: Permit,
        host: &mut Host,
        patches: &[Patch; COUNT],
        id: usize,
    ) -> Result<(), Refusal> {
        self.check(token)?;
        let image = self.approved.as_ref().ok_or(Refusal::Image)?;
        if image.applying != Some(id) || image.anchor != host.stamp {
            return Err(Refusal::Authority);
        }
        host.commit(id, &patches[id])
            .map_err(|_| Refusal::Authority)
    }

    fn open(&mut self, mut image: Image, host: &Host) -> Result<(Permit, Queue), Refusal> {
        if self.live {
            return Err(Refusal::Busy);
        }
        if self.approved.as_ref() != Some(&image) {
            return Err(Refusal::Image);
        }
        if image.anchor.rules != host.stamp.rules {
            return Err(Refusal::Authority);
        }
        if image.anchor != host.stamp {
            let receipt = host.receipt.ok_or(Refusal::CommitEvidence)?;
            if Some(receipt.id) != image.applying
                || receipt.before != image.anchor
                || receipt.after != host.stamp
            {
                return Err(Refusal::CommitEvidence);
            }
            image.queue.finish(receipt.id, true);
        }
        Ok((self.claim(), image.queue))
    }
}

fn next(
    queue: &mut Queue,
    host: &Host,
    patches: &[Patch; COUNT],
    budget: usize,
    bill: &mut Bill,
) -> Decision {
    queue.decide(
        Offer {
            host,
            patches,
            tick: 1,
            observation: 0,
            trim: false,
            policy: Policy::FirstFit,
            search: Search::Morph,
        },
        budget,
        bill,
    )
}

fn finish(mut queue: Queue, mut host: Host, patches: &[Patch; COUNT]) -> (Vec<usize>, String, u32) {
    let mut bill = Bill::default();
    let mut actions = Vec::new();
    loop {
        match next(&mut queue, &host, patches, COUNT, &mut bill) {
            Decision::Try(id) => {
                actions.push(id);
                host.commit(id, &patches[id]).unwrap();
                queue.finish(id, true);
            }
            Decision::Complete => return (actions, host.file.bytes(), bill.probes),
            other => panic!("fixture did not finish: {other:?}"),
        }
    }
}

fn fixture() -> (Host, Queue, [Patch; COUNT]) {
    let (file, patches, caps) = historical_sizes();
    let mut host = Host::new(file, caps);
    host.commit(0, &patches[0]).unwrap();
    let mut queue = Queue::new(&[2, 1]);
    queue.prepare(&patches, host.size.0, caps.0, false, &mut Bill::default());
    (host, queue, patches)
}

#[derive(Clone, Copy, Debug)]
enum Cut {
    Prepared,
    PartialPreview,
    BeforeAck,
}

#[test]
fn restart_consumes_the_right_next_edit_and_bytes_at_each_cut() {
    for cut in [Cut::Prepared, Cut::PartialPreview, Cut::BeforeAck] {
        let (mut host, mut queue, patches) = fixture();
        let (mut whole_host, mut whole, _) = fixture();
        let mut ledger = Ledger::default();
        let permit = ledger.claim();
        let applying = match cut {
            Cut::Prepared => None,
            Cut::PartialPreview => {
                for (q, h) in [(&mut queue, &host), (&mut whole, &whole_host)] {
                    assert_eq!(
                        next(q, h, &patches, 1, &mut Bill::default()),
                        Decision::InspectMore
                    );
                }
                None
            }
            Cut::BeforeAck => {
                assert_eq!(
                    next(&mut queue, &host, &patches, COUNT, &mut Bill::default()),
                    Decision::Try(1)
                );
                whole_host.commit(1, &patches[1]).unwrap();
                whole.finish(1, true);
                Some(1)
            }
        };
        let save = ledger.save(permit, &host, queue, applying);
        if let Some(id) = applying {
            ledger.apply(permit, &mut host, &patches, id).unwrap();
        }
        ledger.crash(permit);
        let (new, resumed) = ledger.open(save.clone(), &host).unwrap();
        assert_eq!(ledger.open(save, &host), Err(Refusal::Busy));
        assert_eq!(
            ledger.apply(permit, &mut host, &patches, 1),
            Err(Refusal::Fence)
        );
        if applying.is_some() {
            assert_eq!(
                ledger.apply(new, &mut host, &patches, 1),
                Err(Refusal::Authority)
            );
        }
        let resumed = finish(resumed, host, &patches);
        assert_eq!(resumed, finish(whole, whole_host, &patches));
        let (mut fresh_host, mut fresh, _) = fixture();
        if applying.is_some() {
            fresh_host.commit(1, &patches[1]).unwrap();
            fresh.withdraw(1);
        }
        let independent = finish(fresh, fresh_host, &patches);
        assert_eq!((&resumed.0, &resumed.1), (&independent.0, &independent.1));
        assert_eq!(
            independent.2 - resumed.2,
            u32::from(matches!(cut, Cut::PartialPreview))
        );
        println!(
            "{cut:?}: resumed IDs {:?}, {} probes vs {} fresh",
            resumed.0, resumed.2, independent.2
        );
    }
}

#[test]
fn approved_bytes_of_an_old_or_forked_intent_do_not_grant_a_second_attempt() {
    let (mut host, queue, patches) = fixture();
    let mut ledger = Ledger::default();
    let permit = ledger.claim();
    let old = ledger.save(permit, &host, queue.clone(), None);
    let save = ledger.save(permit, &host, queue, Some(1));
    ledger.crash(permit);
    assert_eq!(ledger.open(old, &host), Err(Refusal::Image));
    let mut fork = save.clone();
    fork.queue.withdraw(1);
    assert_eq!(ledger.open(fork, &host), Err(Refusal::Image));
    let original = host.stamp;
    for rules in [
        super::model::Rules {
            owner: 2,
            ..original.rules
        },
        super::model::Rules {
            path: 2,
            ..original.rules
        },
        super::model::Rules {
            epoch: 1,
            ..original.rules
        },
        super::model::Rules {
            latched: true,
            ..original.rules
        },
    ] {
        host.stamp.rules = rules;
        assert_eq!(ledger.open(save.clone(), &host), Err(Refusal::Authority));
    }
    host.stamp = original;
    let (new, _) = ledger.open(save.clone(), &host).unwrap();
    ledger.apply(new, &mut host, &patches, 1).unwrap();
    ledger.crash(new);
    let receipt = host.receipt.take();
    // Without the commit witness, even the right byte count cannot resolve a lost ACK.
    assert_eq!(
        ledger.open(save.clone(), &host),
        Err(Refusal::CommitEvidence)
    );
    host.receipt = receipt;
    host.file.0[COUNT] = host.file.0[COUNT].replace('!', "?");
    host.stamp.base += 1;
    assert_eq!(host.size, host.file.measured(None));
    assert_eq!(ledger.open(save, &host), Err(Refusal::CommitEvidence));
}
