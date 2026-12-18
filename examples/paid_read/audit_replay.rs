use super::*;

pub(super) fn truth(id: usize, change: bool) -> bool {
    let flip = change && (PHASE..2 * PHASE).contains(&id);
    !id.is_multiple_of(2) ^ flip
}

pub(super) fn witness(id: usize, change: bool) -> Receipt {
    Receipt {
        id,
        arrival: id + if id.is_multiple_of(2) { MAX_DELAY } else { 1 },
        domain: Domain::Witness,
        value: truth(id, change),
    }
}

fn deliver(host: &mut Host, now: usize, change: bool) {
    for id in now.saturating_sub(MAX_DELAY)..host.issues.len() {
        if host.issues[id].audit {
            let label = witness(id, change);
            if label.arrival == now {
                host.settle(label, now);
            }
        }
    }
}

pub(super) fn advance(host: &mut Host, frames: usize, change: bool) {
    for id in host.issues.len()..frames {
        deliver(host, id, change);
        let bench = Receipt {
            id,
            arrival: id,
            domain: Domain::Bench,
            value: !id.is_multiple_of(2),
        };
        let open = id % 8 != 3;
        host.issue([bench; 2], open, || Receipt {
            id,
            arrival: id + usize::from(id.is_multiple_of(4)),
            domain: Domain::Direct,
            value: truth(id, change),
        });
    }
}

pub(super) fn drain(host: &mut Host, change: bool) {
    let end = host.issues.len();
    for now in end..end + MAX_DELAY {
        deliver(host, now, change);
    }
}

pub(super) fn run(arm: Arm, fee: usize, frames: usize, change: bool) -> Host {
    let mut host = Host::new(arm, fee);
    advance(&mut host, frames, change);
    drain(&mut host, change);
    host
}

#[derive(Default, Debug, Eq, PartialEq)]
pub(super) struct Bill {
    pub audit: usize,
    pub read: usize,
    pub switch: usize,
    pub wrong: usize,
    pub holds: usize,
    pub missed_service: usize,
    pub false_service: usize,
    pub delay: Option<usize>,
    pub loss: usize,
}

pub(super) fn score(issues: &[Issue], start: usize, fee: usize, change: bool) -> Bill {
    let mut bill = Bill::default();
    for (offset, issue) in issues.iter().enumerate() {
        let truth = truth(start + offset, change);
        bill.audit += usize::from(issue.audit);
        bill.read += usize::from(issue.read);
        bill.switch += usize::from(issue.switch);
        match issue.decision {
            Some(action) if action == truth => {
                bill.delay.get_or_insert(offset);
            }
            Some(_) => bill.wrong += 1,
            None => bill.holds += 1,
        }
        bill.missed_service += usize::from(truth && issue.decision != Some(true));
        bill.false_service += usize::from(!truth && issue.decision == Some(true));
    }
    bill.loss = bill.audit * AUDIT_FEE
        + bill.read * fee
        + bill.switch * SWITCH_FEE
        + bill.wrong * WRONG
        + bill.holds * HOLD;
    bill
}

pub(super) fn trained(fee: usize) -> Arm {
    // A separate quiet prefix. No scoring observations train a fixed arm.
    let prefix_loss = |use_direct| {
        let host = run(Arm::Fixed(use_direct), fee, PHASE, false);
        score(&host.issues, 0, fee, false).loss
    };
    Arm::Fixed(prefix_loss(true) < prefix_loss(false))
}

pub(super) fn demo() {
    println!(
        "Per-frame deadline; audit {AUDIT_FEE}, switch {SWITCH_FEE}, hold {HOLD}, wrong {WRONG}; at most {AUDIT_CAP} audits."
    );
    for (change, fee) in [(false, 1), (true, 1), (true, 2)] {
        let fixed = trained(fee);
        println!("change={change} read_fee={fee} trained={fixed:?}");
        for arm in [Arm::Hold, fixed, Arm::Agreement, Arm::Audited, Arm::Direct] {
            let host = run(arm, fee, FRAMES, change);
            for (phase, issues) in host.issues.chunks_exact(PHASE).enumerate() {
                let b = score(issues, phase * PHASE, fee, change);
                println!(
                    "{arm:?} phase={phase} audits={} audit_fee={} reads={} read_fee={} switches={} switch_fee={} wrong={} holds={} missed={} false_service={} delay={:?} loss={}",
                    b.audit,
                    b.audit * AUDIT_FEE,
                    b.read,
                    b.read * fee,
                    b.switch,
                    b.switch * SWITCH_FEE,
                    b.wrong,
                    b.holds,
                    b.missed_service,
                    b.false_service,
                    b.delay,
                    b.loss
                );
            }
        }
    }
}
