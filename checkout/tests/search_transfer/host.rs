use super::image;
use morph::search::{Cursor, Order, Pause, Probe, Scope, Step, UnchangedPrefix, Witness};

#[derive(Clone, Copy, Eq, PartialEq)]
struct Authority {
    actor: u8,
    rule: u8,
    tick: u8,
    eligibility: u8,
}
const AUTHORITY: Authority = Authority {
    actor: 1,
    rule: 0,
    tick: 0,
    eligibility: 0,
};

pub fn scope(view: u64, len: usize) -> Scope {
    Scope { view, rule: 1, len }
}

fn certify<T: Eq>(
    from: (Scope, &[T], Authority),
    to: (Scope, &[T], Authority),
    order: Order,
    covered: usize,
) -> Option<(UnchangedPrefix, usize)> {
    let (old, before, prior) = from;
    let (new, after, current) = to;
    if prior != current || old.rule != new.rule {
        return None;
    }
    assert_eq!((old.len, new.len), (before.len(), after.len()));
    let mut comparisons = 0;
    let len = before
        .iter()
        .zip(after)
        .take(covered)
        .take_while(|(a, b)| {
            comparisons += 1;
            a == b
        })
        .count();
    Some((
        UnchangedPrefix {
            from: old,
            to: new,
            order,
            len,
        },
        comparisons,
    ))
}

pub fn paused<E: std::fmt::Debug, const N: usize>(step: Step<E, N>, cause: Pause) -> Cursor<N> {
    let Step::Paused(cursor, actual) = step else {
        panic!("{step:?}")
    };
    assert_eq!(actual, cause);
    cursor
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Offer {
    id: u32,
    state: u8,
}
const DISPATCH: &str = "ordered-offer";
const SHORTER: &str = "ordered-offer-shorter";
const COVERED: usize = 6;

fn offers() -> [Offer; COVERED + 2] {
    // The host supplies this order; it need not coincide with numeric ID.
    let mut rows = std::array::from_fn(|i| Offer {
        id: 20 - i as u32,
        state: 0,
    });
    rows[COVERED].state = 1;
    rows[COVERED + 1].state = 2;
    rows
}

fn dispatch(row: Offer, late: bool) -> Probe<u32> {
    match row.state {
        1 if !late => Probe::Unknown,
        2 => Probe::Match(row.id),
        _ => Probe::NoMatch,
    }
}

fn dispatch_commit(
    rows: &[Offer],
    current: Scope,
    authorized: bool,
    chosen: Witness<u32>,
) -> Option<u32> {
    (authorized
        && chosen.scope == current
        && dispatch(*rows.get(chosen.slot)?, true) == Probe::Match(chosen.evidence))
    .then_some(chosen.evidence)
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Source {
    seq: u32,
    room: u8,
    author: u8,
    directed: bool,
}
const ROOM: &str = "first-owed";

fn sources() -> [Source; 8] {
    std::array::from_fn(|i| Source {
        seq: 1 + i as u32,
        room: 2,
        author: AUTHORITY.actor,
        directed: false,
    })
}

fn valid_sources(s: &[Source]) -> bool {
    s.windows(2).all(|w| w[0].seq < w[1].seq)
}

fn owed(s: Source, lane: u8) -> bool {
    s.room == 2 && s.author != lane && !s.directed
}

pub fn save() {
    let offers = offers();
    let a = scope(1, offers.len());
    let first = paused(
        Cursor::<0>::new(a, Order::First).inspect(a, a.len, |i| dispatch(offers[i], false)),
        Pause::Unknown,
    );
    image::save(DISPATCH, a, Order::First, &first);
    let shorter = paused(
        Cursor::<0>::new(a, Order::First).inspect(a, COVERED - 1, |i| dispatch(offers[i], false)),
        Pause::Budget,
    );
    image::save(SHORTER, a, Order::First, &shorter);
    let rows = sources();
    let a = scope(3, rows.len());
    assert!(valid_sources(&rows));
    let first = paused(
        Cursor::<0>::new(a, Order::First).inspect::<()>(a, 5, |i| {
            assert!(!owed(rows[i], AUTHORITY.actor));
            Probe::NoMatch
        }),
        Pause::Budget,
    );
    image::save(ROOM, a, Order::First, &first);
}

pub fn open(dispatch: &str, shorter: &str, room: &str) -> Result<[Cursor<0>; 3], image::Refusal> {
    let a = scope(1, offers().len());
    let r = scope(3, sources().len());
    Ok([
        image::open(DISPATCH, dispatch, a, Order::First)?,
        image::open(SHORTER, shorter, a, Order::First)?,
        image::open(ROOM, room, r, Order::First)?,
    ])
}

pub fn resume(dispatch: Cursor<0>, shorter: Cursor<0>, room: Cursor<0>) {
    resume_dispatch(dispatch, shorter);
    resume_room(room);
}

pub fn repair_direct<const N: usize>(saved: &Cursor<N>, proof: UnchangedPrefix) -> Cursor<N> {
    let at = saved.position().min(proof.len);
    let mut gaps = [0; N];
    let mut count = 0;
    for gap in saved.deferred().filter(|&gap| gap < at) {
        gaps[count] = gap;
        count += 1;
    }
    Cursor::restore(proof.to, proof.order, at, &gaps[..count]).unwrap()
}

fn verify_first_coverage(saved: &Cursor<0>, shorter: Cursor<0>, before: &[Offer]) {
    let a = scope(1, before.len());
    let earlier = paused(
        shorter.inspect(a, 1, |i| {
            assert_eq!(i, COVERED - 1);
            dispatch(before[i], false)
        }),
        Pause::Budget,
    );
    assert_eq!(&earlier, saved);
    assert_eq!(
        &paused(
            saved.clone().inspect(a, 1, |i| {
                assert_eq!(i, COVERED);
                dispatch(before[i], false)
            }),
            Pause::Unknown,
        ),
        saved
    );
}

fn resume_dispatch(saved: Cursor<0>, shorter: Cursor<0>) {
    let before = offers();
    verify_first_coverage(&saved, shorter, &before);
    let a = scope(1, before.len());
    let mut after = before.to_vec();
    after.push(Offer { id: 40, state: 2 });
    let b = scope(2, after.len());
    let (proof, checks) = certify(
        (a, &before, AUTHORITY),
        (b, &after, AUTHORITY),
        Order::First,
        saved.position(),
    )
    .unwrap();
    let mut changed = saved.clone();
    assert!(matches!(
        changed
            .clone()
            .inspect::<()>(b, 1, |_| panic!("stale view")),
        Step::Stale(_)
    ));
    changed.transfer(proof).unwrap();
    let mut seen = 0;
    let Step::Found(witness) = changed.inspect(b, b.len, |i| {
        seen += 1;
        dispatch(after[i], true)
    }) else {
        panic!("queued offer")
    };
    let eligible = |row: &Offer| matches!(dispatch(*row, true), Probe::Match(_));
    let direct = after.iter().position(eligible).unwrap();
    let repaired = repair_direct(&saved, proof);
    let suffix = after[repaired.position()..]
        .iter()
        .position(eligible)
        .unwrap();
    let restarted = after[direct];
    let mut unchanged = 0;
    let continued = saved.clone().inspect(a, a.len, |i| {
        unchanged += 1;
        dispatch(before[i], true)
    });
    assert!(
        matches!(continued, Step::Found(w) if w.slot == witness.slot && w.evidence == witness.evidence)
    );
    assert_eq!((direct, restarted.id), (witness.slot, witness.evidence));
    assert_eq!(witness.slot + 1, checks + seen);
    assert_eq!((suffix + 1, unchanged), (seen, seen));
    assert_eq!(
        dispatch_commit(&after, b, true, witness),
        Some(restarted.id)
    );
    assert_eq!(dispatch_commit(&after, b, false, witness), None);
    assert_eq!(dispatch_commit(&after, a, true, witness), None);
    after[witness.slot].state = 0;
    assert_eq!(dispatch_commit(&after, b, true, witness), None);
    // Each authority difference invalidates the same otherwise equal prefix.
    for changed in [
        Authority {
            actor: 2,
            ..AUTHORITY
        },
        Authority {
            rule: 1,
            ..AUTHORITY
        },
        Authority {
            tick: 1,
            ..AUTHORITY
        },
        Authority {
            eligibility: 1,
            ..AUTHORITY
        },
    ] {
        assert!(
            certify(
                (a, &before, AUTHORITY),
                (b, &after, changed),
                Order::First,
                saved.position()
            )
            .is_none()
        );
    }
    after.swap(0, 1);
    let (reordered, tested) = certify(
        (a, &before, AUTHORITY),
        (b, &after, AUTHORITY),
        Order::First,
        saved.position(),
    )
    .unwrap();
    assert_eq!((reordered.len, tested), (0, 1));
    assert!(matches!(
        saved.recheck::<()>(b, 1, |_| panic!("unproved reorder")),
        Step::Stale(_)
    ));
    println!(
        "dispatcher: prefix comparisons={checks}, resumed probes={seen}, fresh probes={}; unchanged={unchanged}, direct suffix={}",
        witness.slot + 1,
        suffix + 1
    );
}

fn resume_room(mut cursor: Cursor<0>) {
    let before = sources();
    let a = scope(3, before.len());
    let mut after = before[..5].to_vec();
    after[4].author = 0;
    assert!(valid_sources(&after));
    let b = scope(4, after.len());
    let (proof, checks) = certify(
        (a, &before, AUTHORITY),
        (b, &after, AUTHORITY),
        Order::First,
        cursor.position(),
    )
    .unwrap();
    let repaired = repair_direct(&cursor, proof);
    cursor.transfer(proof).unwrap();
    let mut seen = 0;
    let Step::Found(witness) = cursor.inspect(b, 1, |i| {
        seen += 1;
        let row = after[i];
        if owed(row, AUTHORITY.actor) {
            Probe::Match(row.seq)
        } else {
            Probe::NoMatch
        }
    }) else {
        panic!("first owed source")
    };
    let direct = after
        .iter()
        .position(|s| owed(*s, AUTHORITY.actor))
        .unwrap();
    assert_eq!(
        (witness.scope, witness.slot, witness.evidence),
        (b, direct, after[direct].seq)
    );
    let suffix = after[repaired.position()..]
        .iter()
        .position(|s| owed(*s, AUTHORITY.actor))
        .unwrap();
    assert_eq!(suffix + 1, seen);
    // Publication authorization is a fresh host check; the search takes no
    // delivery action and changes no through-position.
    assert!(owed(after[witness.slot], AUTHORITY.actor));
    assert!(!owed(
        Source {
            directed: true,
            ..after[witness.slot]
        },
        AUTHORITY.actor
    ));
    println!(
        "room: snapshot order comparisons={}, prefix comparisons={checks}, resumed probes={seen}, fresh probes={}; direct suffix={}",
        after.len() - 1,
        direct + 1,
        suffix + 1
    );
}
