use super::{accounting::*, image::*};
use morph::credit::{ReservationError as Error, TicketParts};
use std::{
    io::{Read, Write},
    path::Path,
    process::{Command, Output, Stdio},
    time::Instant,
};

const CHECKS: Binding<2> = Binding {
    name: "checks",
    account: 15,
    roster: [101, 102],
    unit: 1,
};
const TENANTS: Binding<3> = Binding {
    name: "tenants",
    account: 16,
    roster: [201, 202, 203],
    unit: 2,
};

fn terms<const M: usize>(widths: [u64; M], ready: [bool; M], reserve: u64) -> Terms<M> {
    Terms {
        widths,
        ready,
        reserve,
    }
}

pub(super) fn run(process: bool) {
    // A dispatcher charges estimated check ticks before either worker returns.
    // One root is fenced out of new work but can still return a bill.
    let checks = [
        terms([9, 1], [true; 2], 1),
        terms([7, 3], [true; 2], 1),
        terms([0, 10], [false, true], 2),
        terms([7, 3], [true; 2], 1),
    ];
    // A tenant service charges delivered units. Availability and shares change
    // while two prior rationing decisions remain open, under another identity.
    let tenants = [
        terms([2, 6, 2], [true; 3], 2),
        terms([0, 7, 3], [false, true, true], 1),
        terms([5, 0, 5], [true, false, true], 3),
        terms([5, 4, 1], [true; 3], 1),
    ];
    for reverse in [false, true] {
        run_host(CHECKS, checks, reverse, process, dispatch_wave);
        run_host(TENANTS, tenants, reverse, process, deliver_service);
    }
    reject_fork(checks[..2].try_into().unwrap(), process);
    if process {
        measure(CHECKS, checks);
        measure(TENANTS, tenants);
    }
}

fn reject_fork(offers: [Terms<2>; 2], process: bool) {
    let generation = 1;
    let checkpoint = |offers: [Terms<2>; 2]| {
        let mut live = Live::new(CHECKS.account);
        let receipts = offers.map(|offer| live.apply(Event::Start(offer)).unwrap().unwrap());
        (Image::from(&live).encode(CHECKS, generation), receipts)
    };
    let (approved, receipts) = checkpoint(offers);
    let (fork, other) = checkpoint([offers[1], offers[0]]);
    assert_eq!(receipts, other);
    assert_ne!(approved, fork);
    let events = [Event::Bill(receipts[0], 0), Event::Start(offers[1])];
    let direct = |bytes: &[u8], cancelled, next| {
        // Both genuinely issued histories pass shape and accept the receipt.
        let restored = checked(bytes, CHECKS, generation).unwrap();
        assert_eq!(restored.owed, [-4, 4]);
        assert_eq!(restored.book.header().next, 2);
        assert!(
            receipts
                .iter()
                .all(|&parts| restored.book.ticket(parts).is_ok())
        );
        let mut ledger = decode(bytes, CHECKS, generation).unwrap().direct();
        let mut transcript = Vec::new();
        let bill = ledger.apply(events[0]);
        assert_eq!((bill, ledger.owed), (Ok(None), cancelled));
        report(&mut transcript, bill, &ledger.owed, ledger.header.next);
        let pick = ledger.apply(events[1]);
        assert_eq!(pick.unwrap().unwrap().recipient, next);
        report(&mut transcript, pick, &ledger.owed, ledger.header.next);
        transcript
    };
    let expected = direct(&approved, [-3, 3], 1);
    assert_ne!(direct(&fork, [-1, 1], 0), expected);
    let store = Store::new().unwrap();
    store.commit(&approved).unwrap();
    let rejected = request(&fork, &events);
    let accepted = request(&approved, &events);
    if process {
        let output = child_process(CHECKS.name, generation, &store, &rejected);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, b"checkpoint refused: UnapprovedImage\n");
        let output = child_process(CHECKS.name, generation, &store, &accepted);
        assert!(output.status.success());
        assert_eq!(output.stdout, expected);
    } else {
        let approved = store.read().unwrap();
        assert_eq!(
            resume(CHECKS, generation, &approved, &rejected),
            Err(Refusal::UnapprovedImage)
        );
        assert_eq!(
            resume(CHECKS, generation, &approved, &accepted),
            Ok(expected)
        );
    }
    assert_eq!(store.read().unwrap(), approved);
    println!(
        "same-generation fork refused; approved cancellation leaves [-3, 3], next recipient 1 (fork: 0)"
    );
}

struct Proof<const M: usize> {
    live: Live<M>,
    direct: Direct<M>,
    history: History<M>,
    events: Vec<Event<M>>,
    report: Vec<u8>,
}

impl<const M: usize> Proof<M> {
    fn event(&mut self, event: Event<M>) -> Answer {
        let before = self.direct.owed;
        let direct = self.direct.apply(event);
        self.history.check(event, direct, &self.direct, before);
        let answer = self.live.apply(event);
        let image = Image::from(&self.live);
        assert_eq!(answer, direct);
        assert_eq!(image.owed, self.direct.owed);
        assert_eq!(image.header, self.direct.header);
        assert_eq!(image.slots, self.direct.slots);
        self.events.push(event);
        report(&mut self.report, answer, &image.owed, image.header.next);
        answer
    }

    fn start(&mut self, terms: Terms<M>) -> TicketParts {
        self.event(Event::Start(terms)).unwrap().unwrap()
    }

    fn bill(&mut self, parts: TicketParts, actual: u64, expected: Answer) {
        assert_eq!(self.event(Event::Bill(parts, actual)), expected);
    }
}

// The dispatcher cannot start its deferred check until a worker returns.
fn dispatch_wave(proof: &mut Proof<2>, [a, b]: [TicketParts; 2], waiting: Terms<2>, reverse: bool) {
    let [(first, first_cost), (later, later_cost)] = if reverse {
        [(b, 5), (a, 0)]
    } else {
        [(a, 0), (b, 5)]
    };
    proof.bill(first, first_cost, Ok(None));
    let new = proof.start(waiting);
    assert_eq!(new.slot, first.slot);
    proof.bill(first, first_cost, Err(Error::Ticket));
    proof.bill(later, later_cost, Ok(None));
    proof.bill(new, waiting.reserve, Ok(None));
}

// The service can deliver another grant while both prior bills are in flight.
// That grant uses the provisional balances and its own changed roster shares.
fn deliver_service(proof: &mut Proof<3>, [a, b]: [TicketParts; 2], offer: Terms<3>, reverse: bool) {
    let new = proof.start(offer);
    assert_ne!(new.slot, a.slot);
    assert_ne!(new.slot, b.slot);
    let bills = if reverse {
        [(b, 8), (a, 0)]
    } else {
        [(a, 0), (b, 8)]
    };
    for (receipt, delivered) in bills {
        proof.bill(receipt, delivered, Ok(None));
        proof.bill(receipt, delivered, Err(Error::Ticket));
    }
    proof.bill(new, offer.reserve + 2, Ok(None));
}

fn run_host<const M: usize>(
    binding: Binding<M>,
    offers: [Terms<M>; 4],
    reverse: bool,
    process: bool,
    continue_work: impl FnOnce(&mut Proof<M>, [TicketParts; 2], Terms<M>, bool),
) {
    let mut proof = Proof {
        live: Live::new(binding.account),
        direct: Direct::new(binding.account),
        history: History::new(),
        events: Vec::new(),
        report: Vec::new(),
    };
    let [a, b] = [proof.start(offers[0]), proof.start(offers[1])];
    let image = Image::from(&proof.live);
    let initial = image.encode(binding, 1);
    let store = Store::new().unwrap();
    store.commit(&initial).unwrap();
    proof.events.clear();
    proof.report.clear();

    let foreign = TicketParts {
        account: binding.account + 1,
        ..a
    };
    proof.bill(foreign, 0, Err(Error::Ticket));
    proof.bill(b, u64::MAX, Err(Error::Overflow));
    continue_work(&mut proof, [a, b], offers[2], reverse);
    let empty = Image::from(&proof.live).encode(binding, 2);
    // Stop before publication: neither truncated staging bytes nor an earlier
    // well-shaped image can substitute for the independently approved generation.
    store.stage(&empty[..empty.len() - 1]).unwrap();
    assert!(matches!(
        checked(&empty[..empty.len() - 1], binding, 2),
        Err(Refusal::Format)
    ));
    assert_eq!(store.read().unwrap(), initial);
    verify_recovery(binding, 1, &store, &proof, process);
    store.commit(&empty).unwrap();
    assert!(checked(&initial, binding, 1).is_ok());
    assert!(matches!(
        checked(&initial, binding, 2),
        Err(Refusal::Generation)
    ));
    check_bad_images(binding, image, &initial);

    proof.events.clear();
    proof.report.clear();
    let reuse = proof.start(offers[3]);
    assert_eq!((reuse.slot, reuse.sequence), (a.slot, 3));
    proof.bill(a, 0, Err(Error::Ticket));
    proof.bill(reuse, offers[3].reserve + 1, Ok(None));
    proof.bill(reuse, 1, Err(Error::Ticket));
    verify_recovery(binding, 2, &store, &proof, process);
    println!(
        "{} reverse={reverse}: two pending, then empty restart; images {} / {} bytes; final {:?}",
        binding.name,
        initial.len(),
        empty.len(),
        proof.live.owed
    );
}

fn check_bad_images<const M: usize>(binding: Binding<M>, mut image: Image<M>, original: &[u8]) {
    let mut reversed = binding;
    reversed.roster.reverse();
    assert!(matches!(
        checked(original, reversed, 1),
        Err(Refusal::Binding)
    ));
    assert!(matches!(
        checked(original, Binding { unit: 0, ..binding }, 1),
        Err(Refusal::Binding)
    ));
    image.slots[1] = image.slots[0];
    assert!(matches!(
        checked(&image.encode(binding, 1), binding, 1),
        Err(Refusal::Shape)
    ));
    assert!(checked(original, binding, 1).is_ok());
}

fn verify_recovery<const M: usize>(
    binding: Binding<M>,
    generation: u64,
    store: &Store,
    proof: &Proof<M>,
    process: bool,
) {
    let bytes = store.read().unwrap();
    let request = request(&bytes, &proof.events);
    let resumed = if process {
        let output = child_process(binding.name, generation, store, &request);
        assert!(
            output.status.success(),
            "child fixture {}: {}",
            binding.name,
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    } else {
        resume(binding, generation, &bytes, &request).unwrap()
    };
    assert_eq!(
        resumed, proof.report,
        "{} generation {generation}",
        binding.name
    );
    let image = decode(&bytes, binding, generation).unwrap();
    let mut direct = image.direct();
    let mut expected = Vec::new();
    for &event in &proof.events {
        let answer = direct.apply(event);
        report(&mut expected, answer, &direct.owed, direct.header.next);
    }
    assert_eq!(expected, resumed);
    // Totals and next sequence cannot tell which original terms to undo.
    if generation == 1 {
        let mut totals = Direct {
            slots: [None; SLOTS],
            ..image.direct()
        };
        let first_valid_bill = proof
            .events
            .iter()
            .copied()
            .find(|event| {
                matches!(
                    event, Event::Bill(ticket, cost)
                        if ticket.account == binding.account && *cost != u64::MAX
                )
            })
            .unwrap();
        assert_eq!(totals.apply(first_valid_bill), Err(Error::Ticket));
    }
}

fn resume<const M: usize>(
    binding: Binding<M>,
    generation: u64,
    approved: &[u8],
    input: &[u8],
) -> Result<Vec<u8>, Refusal> {
    let mut input = Reader(input);
    let candidate = input.frame()?;
    if candidate != approved {
        return Err(Refusal::UnapprovedImage);
    }
    let mut live = checked(candidate, binding, generation)?;
    let mut result = Vec::new();
    while !input.0.is_empty() {
        let answer = live.apply(input.event()?);
        report(&mut result, answer, &live.owed, live.book.header().next);
    }
    Ok(result)
}

fn child_process(name: &str, generation: u64, store: &Store, input: &[u8]) -> Output {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([name, &generation.to_string()])
        .arg(store.current())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

pub(super) fn serve(name: &str, generation: u64, approved: &Path) -> Result<(), Refusal> {
    // A trusted launch names the current committed file, independently of
    // the candidate image and receipts on stdin.
    let approved = std::fs::read(approved).unwrap();
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).unwrap();
    let result = match name {
        "checks" => resume(CHECKS, generation, &approved, &input),
        "tenants" => resume(TENANTS, generation, &approved, &input),
        _ => panic!("unknown generated caller"),
    };
    std::io::stdout().write_all(&result?).unwrap();
    Ok(())
}

fn time<T>(rounds: u32, mut f: impl FnMut() -> T) -> f64 {
    let start = Instant::now();
    for _ in 0..rounds {
        std::hint::black_box(f());
    }
    start.elapsed().as_secs_f64() * 1e9 / f64::from(rounds)
}

fn measure<const M: usize>(binding: Binding<M>, offers: [Terms<M>; 4]) {
    const HISTORY: usize = 256;
    const TRIALS: u32 = 4_096;
    let new = || Live::<M>::new(binding.account);
    let mut live = new();
    let mut old = Vec::new();
    for i in 0..HISTORY {
        let issue = Event::Start(offers[i % offers.len()]);
        let parts = live.apply(issue).unwrap().unwrap();
        let bill = Event::Bill(parts, offers[i % offers.len()].reserve);
        live.apply(bill).unwrap();
        old.extend([issue, bill]);
    }
    for terms in &offers[..2] {
        let issue = Event::Start(*terms);
        live.apply(issue).unwrap();
        old.push(issue);
    }
    let logical = Image::from(&live);
    let bytes = logical.encode(binding, 1);
    let direct = logical.direct();
    let rebuild = || replay_direct(binding.account, std::hint::black_box(&old));
    let rebuilt = rebuild();
    assert_eq!(
        (rebuilt.slots, rebuilt.owed, rebuilt.header),
        (direct.slots, direct.owed, direct.header)
    );
    let setup = time(TRIALS, new);
    let plain = time(TRIALS, || Direct::<M>::new(binding.account));
    let save = time(TRIALS, || {
        Image::from(std::hint::black_box(&live)).encode(binding, 1)
    });
    let restore = time(TRIALS, || {
        checked(std::hint::black_box(&bytes), binding, 1).unwrap()
    });
    let direct_restore = time(TRIALS, || {
        decode(std::hint::black_box(&bytes), binding, 1)
            .unwrap()
            .direct()
    });
    let full = time(TRIALS / 8, rebuild);
    let short = &old[..2];
    let mut short_live = new();
    for &event in short {
        short_live.apply(event).unwrap();
    }
    let short_image = Image::from(&short_live).encode(binding, 1);
    let short_replay = time(TRIALS, || {
        replay_direct(binding.account, std::hint::black_box(short))
    });
    let short_restore = time(TRIALS, || {
        checked(std::hint::black_box(&short_image), binding, 1).unwrap()
    });
    let issue = Event::Start(offers[3]);
    let first = logical.slots[0].unwrap();
    let retained = TicketParts {
        account: binding.account,
        denominator: GRID,
        sequence: first.sequence,
        slot: 0,
        recipient: first.recipient,
    };
    let (lib_issue, direct_issue) = event_times(TRIALS, issue, &logical);
    let (lib_bill, direct_bill) =
        event_times(TRIALS, Event::Bill(retained, first.reserved + 1), &logical);
    let mut tape = Vec::new();
    for &event in &old {
        command(&mut tape, event);
    }
    println!(
        "{}: checkpoint {}B, replay {}B ({} events), width scratch {}B, live/direct account {}B/{}B",
        binding.name,
        bytes.len(),
        tape.len(),
        old.len(),
        size_of::<[[u64; M]; SLOTS]>(),
        size_of::<Live<M>>(),
        size_of::<Direct<M>>()
    );
    println!(
        "  ns/op: setup {setup:.0}/{plain:.0} (library/direct), snapshot {save:.0}, restore {restore:.0}/{direct_restore:.0} (direct assumes trusted shape), replay {full:.0}; issue {lib_issue:.0}/{direct_issue:.0}, correction {lib_bill:.0}/{direct_bill:.0}"
    );
    println!(
        "  short history (two events): decoded replay {short_replay:.0} ns, checked restore {short_restore:.0} ns"
    );
}

fn replay_direct<const M: usize>(account: u64, events: &[Event<M>]) -> Direct<M> {
    let mut again = Direct::new(account);
    for &event in events {
        again.apply(event).unwrap();
    }
    again
}

fn event_times<const M: usize>(rounds: u32, event: Event<M>, image: &Image<M>) -> (f64, f64) {
    // Prepare separate accounts outside the measured section. Each call wins
    // or settles the same logical turn; neither measurement clones on the clock.
    let mut actual: Vec<_> = (0..rounds).map(|_| image.restore().unwrap()).collect();
    let mut direct = vec![image.direct(); rounds as usize];
    let ns = |start: Instant| start.elapsed().as_secs_f64() * 1e9 / f64::from(rounds);
    let start = Instant::now();
    for state in &mut actual {
        std::hint::black_box(state.apply(std::hint::black_box(event))).unwrap();
    }
    let a = ns(start);
    let start = Instant::now();
    for state in &mut direct {
        std::hint::black_box(state.apply(std::hint::black_box(event))).unwrap();
    }
    let b = ns(start);
    (a, b)
}
