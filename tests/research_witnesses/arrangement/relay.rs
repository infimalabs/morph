use super::*;

const ALL: u8 = (1 << N) - 1;
const SCORE_SCALE: i64 = 400; // Common denominator of the squared step sizes.
const PRICE: i64 = 1;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Base {
    edge_sq: i64,
    edge_abs: i64,
    legal: u8,
}

#[derive(Clone, Copy)]
struct Opening {
    here: i64,
    left: i64,
    right: i64,
    available: i64,
    cap: i64,
}

impl Opening {
    fn edge(self) -> i64 {
        (self.right - self.here).abs()
    }

    fn proposals(self, menu: u8) -> [Option<i64>; 2] {
        array::from_fn(|k| {
            if menu & (1 << k) == 0 {
                return None;
            }
            let (a, b) = MOVES[k].ratio();
            let left = a * (self.here - self.left);
            let right = a * (self.here - self.right);
            let next = self.here - (left + right) / b;
            (left % b == 0
                && right % b == 0
                && (left.max(0) + right.max(0)) / b <= self.available
                && next <= self.cap)
                .then_some(next)
        })
    }

    fn base(self, menu: u8) -> Base {
        let edge_abs = self.edge();
        Base {
            edge_sq: square(edge_abs),
            edge_abs,
            legal: mask(self.proposals(menu)),
        }
    }

    fn chord(self) -> i64 {
        square(self.left - self.right)
    }
}

fn mask(next: [Option<i64>; 2]) -> u8 {
    u8::from(next[0].is_some()) | (u8::from(next[1].is_some()) << 1)
}

fn openings(load: Loads, limits: Limits, order: [usize; N]) -> [Opening; N] {
    array::from_fn(|i| Opening {
        here: load[order[i]],
        left: load[order[(i + N - 1) % N]],
        right: load[order[(i + 1) % N]],
        available: limits.available[order[i]],
        cap: limits.cap[order[i]],
    })
}

#[derive(Clone, Copy)]
struct Packet<T> {
    scope: u32, // Supplied by the fixture; binds roster, topology, opening and menu.
    source: usize,
    value: T,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Traffic {
    sends: usize,
    words: usize,
}

// At round h a record has traveled h edges from its source. Each site enters
// its own measurement at h=0; that is not a transmission.
fn circulate<T: Copy>(
    scope: u32,
    local: [T; N],
    payload_words: usize,
    mut receive: impl FnMut(usize, Packet<T>),
) -> Traffic {
    let mut traffic = Traffic::default();
    for hop in 0..N {
        for (source, value) in local.into_iter().enumerate() {
            receive(
                (source + hop) % N,
                Packet {
                    scope,
                    source,
                    value,
                },
            );
            if hop != 0 {
                traffic.sends += 1;
                traffic.words += 2 + payload_words; // Scope and source tag.
            }
        }
    }
    traffic
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Book {
    scope: u32,
    base: Base,
    chord_sq: i64,
    seen_base: u8,
    seen_chord: u8,
}

impl Book {
    fn new(scope: u32, menu: u8) -> Self {
        Self {
            scope,
            base: Base {
                legal: menu,
                ..Base::default()
            },
            chord_sq: 0,
            seen_base: 0,
            seen_chord: 0,
        }
    }

    fn restore(saved: Self, scope: u32, menu: u8) -> Self {
        if saved.scope == scope {
            saved
        } else {
            Self::new(scope, menu)
        }
    }

    fn base(&mut self, report: Packet<Base>) {
        if mark(self.scope, &mut self.seen_base, report) {
            self.base.edge_sq += report.value.edge_sq;
            self.base.edge_abs += report.value.edge_abs;
            self.base.legal &= report.value.legal;
        }
    }

    fn chord(&mut self, report: Packet<i64>) {
        if mark(self.scope, &mut self.seen_chord, report) {
            self.chord_sq += report.value;
        }
    }

    fn advise(self, price: i64) -> Option<Step> {
        if self.seen_base != ALL {
            return None;
        }
        let upper = 4 * self.base.edge_sq - self.chord_sq;
        let lower = if self.seen_chord == ALL { upper } else { 0 };
        let best = |lap| {
            winner(
                self.base.legal,
                MOVES.map(|step| {
                    let (a, b) = step.ratio();
                    (SCORE_SCALE / square(b))
                        * (a * a * lap - 2 * a * b * self.base.edge_sq
                            + price * a * b * self.base.edge_abs)
                }),
            )
        };
        let at_lower = best(lower);
        (at_lower == best(upper)).then_some(at_lower)
    }
}

fn mark<T>(scope: u32, seen: &mut u8, packet: Packet<T>) -> bool {
    let bit = 1 << packet.source;
    if packet.scope != scope || *seen & bit != 0 {
        return false;
    }
    *seen |= bit;
    true
}

fn winner(legal: u8, scores: [i64; 2]) -> Step {
    let mut best = (0, Step::Hold);
    for (k, (step, score)) in MOVES.into_iter().zip(scores).enumerate() {
        if legal & (1 << k) != 0 && score < best.0 {
            best = (score, step);
        }
    }
    best.1
}

fn collect(
    scope: u32,
    local: [Opening; N],
    menu: u8,
    omit: Option<(usize, usize)>,
) -> ([Book; N], Option<Packet<i64>>, Traffic) {
    let mut books = [Book::new(scope, menu); N];
    let base = circulate(scope, local.map(|x| x.base(menu)), 3, |i, p| {
        books[i].base(p)
    });
    let mut delayed = None;
    let chord = circulate(scope, local.map(Opening::chord), 1, |i, p| {
        if omit == Some((i, p.source)) {
            delayed = Some(p);
        } else {
            books[i].chord(p);
        }
    });
    (
        books,
        delayed,
        Traffic {
            sends: base.sends + chord.sends,
            words: base.words + chord.words,
        },
    )
}

pub(super) fn summarize(load: Loads, lim: Limits, order: [usize; N], menu: u8, price: i64) -> Step {
    collect(0, openings(load, lim, order), menu, None).0[0]
        .advise(price)
        .unwrap()
}

#[derive(Clone, Copy)]
struct LocalTrial {
    cost: [i64; 2],
    legal: u8,
}

fn direct_reports(local: [Opening; N], menu: u8) -> ([Step; N], Traffic) {
    let local_trials = local.map(|x| {
        let next = x.proposals(menu);
        let cost = array::from_fn(|k| {
            next[k].map_or(0, |y| {
                let (a, b) = MOVES[k].ratio();
                norm_difference(y, x.here) + PRICE * a * x.edge() / b
            })
        });
        LocalTrial {
            cost,
            legal: mask(next),
        }
    });
    let mut totals = [LocalTrial {
        cost: [0; 2],
        legal: menu,
    }; N];
    let traffic = circulate(0, local_trials, 1 + menu.count_ones() as usize, |i, p| {
        totals[i].legal &= p.value.legal;
        for (total, delta) in totals[i].cost.iter_mut().zip(p.value.cost) {
            *total += delta;
        }
    });
    (totals.map(|x| winner(x.legal, x.cost)), traffic)
}

fn norm_difference(x: i64, y: i64) -> i64 {
    (x - y) * (x + y)
}

#[test]
fn one_unseen_report_changes_the_resumed_choice() {
    let [a, b] = [A, B].map(|load| openings(load, limits(load), ORDER));
    assert_eq!(a.map(|x| x.base(BOTH)), b.map(|x| x.base(BOTH)));
    assert_eq!(
        array::from_fn::<_, N, _>(|i| a[i].chord() - b[i].chord()),
        [0, 0, 0, 0, 0, 1_600],
    );
    let prefix = [A, B].map(|x| collect(7, openings(x, limits(x), ORDER), BOTH, Some((0, 5))));
    let saved = prefix[0].0[0];
    assert_eq!(saved, prefix[1].0[0]);
    assert_eq!(saved.advise(PRICE), None);
    let mut limited = limits(A);
    limited.cap[2] = 45;
    let early = collect(7, openings(A, limited, ORDER), BOTH, Some((0, 5))).0[0];
    assert_eq!(early.advise(PRICE), Some(Step::Small));
    for (load, (books, late, _)) in [A, B].into_iter().zip(prefix) {
        let mut uninterrupted = books[0];
        let mut restored = Book::restore(saved, 7, BOTH);
        uninterrupted.chord(late.unwrap());
        restored.chord(late.unwrap());
        restored.chord(late.unwrap()); // Delivery count is not coverage.
        assert_eq!(restored, uninterrupted);
        let (step, next) = direct(load, limits(load), ORDER, BOTH, PRICE);
        assert_eq!(restored.advise(PRICE), Some(step));
        assert!(books[1..].iter().all(|b| b.advise(PRICE) == Some(step)));
        let chosen = restored.advise(PRICE).unwrap();
        let after_restart = trial(load, limits(load), ORDER, chosen.ratio(), true)
            .unwrap()
            .0;
        assert_eq!(after_restart, next);
        assert_eq!(after_restart.iter().sum::<i64>(), load.iter().sum::<i64>());

        let expected_spread = if load == A { 4_496 } else { 5_048 };
        check_next_hold(after_restart, ORDER, expected_spread);
    }

    let old = collect(7, openings(A, limits(A), ORDER), BOTH, None).0[0];
    let mut changed = Book::restore(old, 8, BOTH);
    changed.chord(prefix[0].1.unwrap());
    assert_eq!(changed, Book::new(8, BOTH));
    assert_eq!(changed.advise(PRICE), None);
    let rewired = collect(8, openings(A, limits(A), REWIRED), BOTH, None).0;
    let (step, next) = direct(A, limits(A), REWIRED, BOTH, PRICE);
    assert_eq!(old.advise(PRICE), Some(Step::Large));
    assert_eq!(step, Step::Small);
    assert!(rewired.iter().all(|b| b.advise(PRICE) == Some(step)));
    let moved = trial(A, limits(A), REWIRED, step.ratio(), true).unwrap().0;
    assert_eq!(moved, next);
    assert_eq!(moved, [58, 41, 39, 57, 23, 42]);
    assert_eq!(moved.iter().sum::<i64>(), A.iter().sum::<i64>());
    check_next_hold(moved, REWIRED, 5_048);
}

fn check_next_hold(load: Loads, order: [usize; N], expected_spread: i64) {
    let follow = summarize(load, limits(load), order, BOTH, PRICE);
    let (step, next) = direct(load, limits(load), order, BOTH, PRICE);
    assert_eq!((follow, step), (Step::Hold, Step::Hold));
    assert_eq!(next, load);
    assert_eq!(moments(next)[0], expected_spread);
}

#[test]
fn direct_trials_win_on_a_quiet_menu() {
    let single = 1;
    for menu in [single, BOTH] {
        for load in [A, B, [40; N]] {
            let local = openings(load, limits(load), ORDER);
            let (books, _, summary) = collect(0, local, menu, None);
            let (baseline, direct_traffic) = direct_reports(local, menu);
            let (expected, _) = direct(load, limits(load), ORDER, menu, PRICE);
            assert!(
                books
                    .iter()
                    .all(|book| book.advise(PRICE) == Some(expected))
            );
            assert_eq!(baseline, [expected; N]);
            assert_eq!(
                summary,
                Traffic {
                    sends: 60,
                    words: 240
                }
            );
            assert_eq!(
                direct_traffic,
                Traffic {
                    sends: 30,
                    words: if menu == single { 120 } else { 150 }
                }
            );
        }
    }
}
