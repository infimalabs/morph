use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Question {
    X,
    Y,
}

const QUESTIONS: [Question; 2] = [Question::X, Question::Y];
// The single-use example uses the first five IDs; refresh adds a second 01.
const ANSWERS: [[bool; 2]; 6] = [
    [false, false],
    [false, true],
    [true, false],
    [true, true],
    [false, false],
    [false, true],
];
const BITS: [bool; 2] = [false, true];
const FIRST: usize = 0;
const EXTRA_00: usize = 4;
const EXTRA_01: usize = 5;
const FLOOR: u32 = 2;
type Ids = u8;
const FIVE: Ids = (1 << EXTRA_01) - 1;
const SIX: Ids = (1 << ANSWERS.len()) - 1;

fn ids(set: Ids) -> impl Iterator<Item = usize> {
    (0..ANSWERS.len()).filter(move |&id| set & (1 << id) != 0)
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Probe {
    Y,
    XExcept(usize),
    NativeX,
}

const MENU: &[Probe] = &[Probe::Y, Probe::XExcept(FIRST), Probe::XExcept(EXTRA_00)];
const NATIVE_MENU: &[Probe] = &[Probe::Y, Probe::NativeX];

impl Probe {
    fn read(self, id: usize) -> bool {
        let [x, y] = ANSWERS[id];
        match self {
            Self::Y => y,
            Self::XExcept(exception) => x ^ (id == exception),
            Self::NativeX => x,
        }
    }
}

#[derive(Clone, Copy)]
enum Secret {
    Id,
    AnswerPair,
}

const SECRETS: [Secret; 2] = [Secret::Id, Secret::AnswerPair];

impl Secret {
    fn value(self, id: usize) -> usize {
        match self {
            Self::Id => id,
            Self::AnswerPair => {
                let [x, y] = ANSWERS[id];
                (usize::from(x) << 1) | usize::from(y)
            }
        }
    }

    fn distinct(self, set: Ids) -> u32 {
        ids(set)
            .fold(0u8, |keys, id| keys | (1 << self.value(id)))
            .count_ones()
    }
}

#[derive(Clone, Copy)]
enum Action {
    Known(bool),
    Read(Probe, [bool; 2]),
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Readout {
    read: Option<(Probe, bool)>,
    answer: bool,
}

impl Action {
    fn settle(self, id: usize) -> Readout {
        match self {
            Self::Known(answer) => Readout { read: None, answer },
            Self::Read(probe, decoder) => {
                let bit = probe.read(id);
                Readout {
                    read: Some((probe, bit)),
                    answer: decoder[usize::from(bit)],
                }
            }
        }
    }
}

fn decision(set: Ids, question: Question, secret: Secret) -> Option<bool> {
    let mut members = ids(set);
    let answer = ANSWERS[members.next()?][question as usize];
    (secret.distinct(set) >= FLOOR && members.all(|id| ANSWERS[id][question as usize] == answer))
        .then_some(answer)
}

fn compile(set: Ids, menu: &[Probe], secret: Secret, question: Question) -> Option<Action> {
    if let Some(answer) = decision(set, question, secret) {
        return Some(Action::Known(answer));
    }
    for &probe in menu {
        let yes = ids(set)
            .filter(|&id| probe.read(id))
            .fold(0, |mask, id| mask | (1 << id));
        let no = set ^ yes;
        // A constant probe cannot improve on no probe.
        if let (Some(no), Some(yes)) = (
            decision(no, question, secret),
            decision(yes, question, secret),
        ) {
            return Some(Action::Read(probe, [no, yes]));
        }
    }
    None
}

// Independent referee: try literal answer maps and group complete public
// transcripts. It does not use the compiler's answer or support splits.
fn literal_safe(set: Ids, action: Action, question: Question, secret: Secret) -> bool {
    let mut observed = BTreeMap::<_, BTreeSet<_>>::new();
    for id in ids(set) {
        let path = action.settle(id);
        if path.answer != ANSWERS[id][question as usize] {
            return false;
        }
        observed.entry(path).or_default().insert(secret.value(id));
    }
    observed.values().all(|keys| keys.len() as u32 >= FLOOR)
}

fn literal_actions(menu: &[Probe]) -> impl Iterator<Item = Action> + '_ {
    BITS.into_iter()
        .map(Action::Known)
        .chain(menu.iter().flat_map(|&probe| {
            BITS.into_iter()
                .flat_map(move |no| BITS.map(|yes| Action::Read(probe, [no, yes])))
        }))
}

// Every sender mapping up to renaming labels: append an ID to any existing
// label, or open one new label. Check the resulting literal label supports.
fn has_mapping(unassigned: Ids, groups: &mut [Ids], admitted: &[bool]) -> bool {
    if unassigned == 0 {
        return groups.iter().all(|&set| admitted[usize::from(set)]);
    }
    let id = 1 << unassigned.trailing_zeros();
    let remaining = unassigned ^ id;
    let open = groups.iter().position(|&set| set == 0).unwrap();
    for index in 0..=open {
        groups[index] |= id;
        let works = has_mapping(remaining, groups, admitted);
        groups[index] ^= id;
        if works {
            return true;
        }
    }
    false
}

fn admitted_supports<const N: usize>(menu: &[Probe], secret: Secret) -> [bool; N] {
    std::array::from_fn(|set| {
        let set = set as Ids;
        set == 0
            || QUESTIONS
                .map(|question| {
                    let literal = literal_actions(menu)
                        .any(|action| literal_safe(set, action, question, secret));
                    let compiled = compile(set, menu, secret, question);
                    assert_eq!(
                        compiled.is_some(),
                        literal,
                        "support {set:05b}, {question:?}"
                    );
                    if let Some(action) = compiled {
                        assert!(literal_safe(set, action, question, secret));
                    }
                    literal
                })
                .into_iter()
                .all(|admitted| admitted)
    })
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Label {
    Left,
    Right,
}

impl Label {
    const fn support(self) -> Ids {
        match self {
            Self::Left => FIVE ^ (1 << EXTRA_00),
            Self::Right => FIVE ^ (1 << FIRST),
        }
    }
}

#[test]
fn meter_disclosure_cover_beats_every_sender_mapping() {
    for secret in SECRETS {
        let admitted = admitted_supports::<{ FIVE as usize + 1 }>(MENU, secret);
        for opening in 1..=FIVE {
            let covered = (1..=opening)
                .filter(|&set| set & opening == set && admitted[usize::from(set)])
                .fold(0, |union, set| union | set)
                == opening;
            let partition = has_mapping(opening, &mut [0; ANSWERS.len()], &admitted);
            if opening == FIVE {
                assert!(covered && !partition);
            } else {
                assert_eq!(covered, partition, "smaller opening {opening:05b}");
            }
        }
        assert!(!admitted[usize::from(FIVE)]);
        for label in [Label::Left, Label::Right] {
            assert!(admitted[usize::from(label.support())]);
        }
        let native = admitted_supports::<{ FIVE as usize + 1 }>(NATIVE_MENU, secret);
        assert!(native[usize::from(FIVE)]);
        assert!(has_mapping(FIVE, &mut [0; ANSWERS.len()], &native));
    }
}

// The private coin is enumerated, not sampled. Both choices have positive
// probability independently of the ID; at a one-label ID either coin gives it.
fn emit(id: usize, coin: Label) -> Label {
    match id {
        FIRST => Label::Left,
        EXTRA_00 => Label::Right,
        _ => coin,
    }
}

type Trace = (Label, Question, Readout);

fn reply(id: usize, label: Label, question: Question, secret: Secret) -> Trace {
    let action = compile(label.support(), MENU, secret, question).unwrap();
    (label, question, action.settle(id))
}

fn compatible<T: Eq>(paths: impl IntoIterator<Item = (usize, T)>, observed: T) -> Ids {
    paths
        .into_iter()
        .filter(|(_, trace)| *trace == observed)
        .fold(0, |set, (id, _)| set | (1 << id))
}

const COINS: [Label; 2] = [Label::Left, Label::Right];

fn histories() -> impl Iterator<Item = (usize, Label)> {
    ids(FIVE).flat_map(|id| COINS.map(|coin| (id, coin)))
}

#[test]
fn meter_disclosure_public_seed_and_second_reply_change_support() {
    for secret in SECRETS {
        for question in QUESTIONS {
            let once = |id, coin| reply(id, emit(id, coin), question, secret);
            let hidden = || histories().map(|(id, coin)| (id, once(id, coin)));
            let public = || histories().map(|(id, coin)| (id, (coin, once(id, coin))));
            for (id, trace) in hidden() {
                assert_eq!(trace.2.answer, ANSWERS[id][question as usize]);
                assert_eq!(secret.distinct(compatible(hidden(), trace)), FLOOR);
            }
            let minority = once(EXTRA_00, Label::Left);
            assert_eq!(compatible(public(), (Label::Left, minority)), 1 << EXTRA_00);
        }
        let first = |id, coin| reply(id, emit(id, coin), Question::X, secret);
        let again = || histories().map(|(id, coin)| (id, [first(id, coin); 2]));
        for (_, trace) in again() {
            assert_eq!(secret.distinct(compatible(again(), trace)), FLOOR);
        }
        let fresh = || {
            histories().flat_map(|(id, coin)| {
                COINS.map(move |second| (id, [first(id, coin), first(id, second)]))
            })
        };
        let answer_01 = 1;
        let joint = COINS.map(|coin| first(answer_01, coin));
        assert_eq!(joint[0].2.read, Some((Probe::XExcept(EXTRA_00), false)));
        assert_eq!(joint[1].2.read, Some((Probe::XExcept(FIRST), false)));
        assert_eq!(compatible(fresh(), joint), 1 << answer_01);
        let two_questions = || {
            histories().map(|(id, coin)| {
                let label = emit(id, coin);
                (
                    id,
                    QUESTIONS.map(|question| reply(id, label, question, secret)),
                )
            })
        };
        for (id, trace) in two_questions() {
            assert_eq!(compatible(two_questions(), trace), 1 << id);
        }
    }
}

fn refresh(id: usize, coin: Label, question: Question) -> Trace {
    let label = match id {
        EXTRA_00 => Label::Right,
        EXTRA_01 => Label::Left,
        _ => coin,
    };
    let probe = match (question, label) {
        (Question::Y, _) => Probe::Y,
        (Question::X, Label::Left) => Probe::XExcept(EXTRA_00),
        (Question::X, Label::Right) => Probe::XExcept(EXTRA_01),
    };
    (label, question, Action::Read(probe, BITS).settle(id))
}

#[test]
fn meter_disclosure_refresh_keeps_each_fixed_question_ambiguous() {
    let menu = [Probe::Y, Probe::XExcept(EXTRA_00), Probe::XExcept(EXTRA_01)];
    let admitted = admitted_supports::<{ SIX as usize + 1 }>(&menu, Secret::Id);
    assert!(!has_mapping(SIX, &mut [0; ANSWERS.len()], &admitted));

    for question in QUESTIONS {
        // Each additional publication repeats one of these two label paths.
        // Both orders and both constant words exhaust their intersections.
        let paths = || {
            ids(SIX).flat_map(|id| {
                COINS.into_iter().flat_map(move |a| {
                    COINS.map(move |b| (id, [a, b].map(|coin| refresh(id, coin, question))))
                })
            })
        };
        for (id, trace) in paths() {
            for (_, _, output) in trace {
                assert_eq!(output.answer, ANSWERS[id][question as usize]);
            }
            let survivors = compatible(paths(), trace);
            assert!(survivors.count_ones() >= FLOOR);
            if trace[0].0 != trace[1].0 {
                assert_eq!(survivors.count_ones(), FLOOR);
                assert_eq!(survivors & ((1 << EXTRA_00) | (1 << EXTRA_01)), 0);
            } else {
                let cached = ids(SIX)
                    .flat_map(|i| COINS.map(move |coin| (i, [refresh(i, coin, question); 2])));
                assert_eq!(compatible(cached, trace), survivors);
            }
        }
        let leaked = ids(SIX).map(|id| (id, refresh(id, Label::Right, question)));
        let left = refresh(EXTRA_01, Label::Right, question);
        assert_eq!(compatible(leaked, left), 1 << EXTRA_01);
    }
}

#[test]
fn meter_disclosure_refresh_does_not_protect_changed_questions() {
    let changed = |id, a, b| [refresh(id, a, Question::X), refresh(id, b, Question::Y)];
    let paths = ids(SIX).flat_map(|id| {
        COINS
            .into_iter()
            .flat_map(move |a| COINS.map(move |b| (id, changed(id, a, b))))
    });
    let trace = changed(1, Label::Left, Label::Right);
    assert_eq!(compatible(paths, trace), 1 << 1);
}

// Count equally likely private draws for each ID and multiply by its
// prior weight. The common denominator cancels in posterior comparisons.
fn posterior_mass<const N: usize, const M: usize, T: Eq>(
    prior: [u64; N],
    draws: &[[T; M]; N],
    seen: &[T],
    cached: bool,
) -> [u64; N] {
    std::array::from_fn(|id| {
        let choices = &draws[id];
        let ways = if cached {
            choices
                .iter()
                .filter(|&x| seen.iter().all(|y| x == y))
                .count() as u64
        } else {
            seen.iter()
                .map(|x| choices.iter().filter(|&y| x == y).count() as u64)
                .product()
        };
        prior[id] * ways
    })
}

fn exceeds(mass: &[u64], numerator: u64, denominator: u64) -> bool {
    let total = mass.iter().sum::<u64>();
    mass.iter().any(|&w| w * denominator > total * numerator)
}

#[test]
fn meter_disclosure_counts_lose_order_under_stationary_refresh() {
    // One uniform starting phase per ID, not a fresh phase per label.
    let draws = [*b"LLRR", *b"LRLR"].map(|cycle| {
        [0, 1, 2, 3].map(|phase| {
            let mut word = cycle;
            word.rotate_left(phase);
            word
        })
    });
    let counts = draws.map(|row| row.map(|word| word.iter().filter(|&&b| b == b'L').count()));
    assert_eq!(posterior_mass([1, 1], &counts, &[2], false), [4, 4]);
    for (row, expected) in draws.iter().zip([[1, 0], [0, 2]]) {
        for &word in row {
            assert_eq!(posterior_mass([1, 1], &draws, &[word], false), expected);
        }
    }
}

#[test]
fn meter_disclosure_posterior_nonuniform_prior_and_finite_violation() {
    let prior = [2, 1, 2];
    let draws = [[0, 0, 0, 1], [0, 0, 0, 1], [0, 1, 1, 1]];
    for symbol in [0, 1] {
        let once = posterior_mass(prior, &draws, &[symbol], false);
        assert!(!exceeds(&once, 2, 3));
    }
    assert_eq!(posterior_mass(prior, &draws, &[1], false), [2, 1, 6]);
    let twice = posterior_mass(prior, &draws, &[1, 1], false);
    assert_eq!(twice, [2, 1, 18]);
    assert!(exceeds(&twice, 2, 3));

    // An impossible symbol for the rival law eliminates it in one draw.
    // The remaining full-law class has prior weights 2:1, exactly at 2/3.
    let disjoint = [[0], [0], [1]];
    let separated = posterior_mass(prior, &disjoint, &[0], false);
    assert_eq!(separated, [2, 1, 0]);
    assert!(!exceeds(&separated, 2, 3));
    assert!(exceeds(&separated, 3, 5));
}

#[test]
fn meter_disclosure_posterior_caching_passes_but_refresh_does_not() {
    let prior = [1; ANSWERS.len()];
    for q in QUESTIONS {
        let draws: [[Trace; 2]; ANSWERS.len()] =
            std::array::from_fn(|id| COINS.map(|coin| refresh(id, coin, q)));
        for trace in draws.iter().flatten().copied() {
            // With a cached draw, a feasible trace word is constant, so
            // this exhausts the posterior classes at every positive length.
            let cached = posterior_mass(prior, &draws, &[trace; 3], true);
            assert!(!exceeds(&cached, 1, 2));
            assert_eq!(cached, posterior_mass(prior, &draws, &[trace], false));
        }
        let seen = refresh(EXTRA_01, Label::Left, q);
        let fresh = posterior_mass(prior, &draws, &[seen; 2], false);
        assert_eq!(fresh[EXTRA_01], 4);
        assert_eq!(fresh.iter().sum::<u64>(), 6);
        assert!(exceeds(&fresh, 1, 2));

        let public_seed = std::array::from_fn(|id| [refresh(id, Label::Right, q)]);
        let revealed = posterior_mass(prior, &public_seed, &[seen], true);
        assert_eq!(revealed[EXTRA_01], 1);
        assert_eq!(revealed.iter().sum::<u64>(), 1);
    }

    // Keep the same seed across two different questions, rather than
    // feeding their traces into the stationary fixed-question model.
    let changed = std::array::from_fn(|id| {
        COINS.map(|coin| {
            [
                refresh(id, coin, Question::X),
                refresh(id, coin, Question::Y),
            ]
        })
    });
    let core = QUESTIONS.map(|q| refresh(0, Label::Left, q));
    let mass = posterior_mass(prior, &changed, &[core], true);
    assert_eq!(mass, [1, 0, 0, 0, 0, 0]);
}

// Weight each private coin path, not each distinct trace: a forced label
// has both paths. The denominator cancels within one public history.
fn peak_after<const N: usize>(
    left: [u64; 4],
    scale: u64,
    include: impl Fn(&[Trace; N]) -> bool,
) -> (u64, u64) {
    let mut peak = (0, 1);
    for q in QUESTIONS {
        let mut histories = BTreeMap::new();
        for id in ids(SIX) {
            let weight = left.get(id).copied().unwrap_or(0);
            let paths = COINS.map(|coin| {
                let count = if coin == Label::Left {
                    weight
                } else {
                    scale - weight
                };
                (refresh(id, coin, q), count)
            });
            for word in 0..1 << N {
                let mut mass = 1;
                let trace = std::array::from_fn(|i| {
                    let (trace, weight) = paths[(word >> i) & 1];
                    mass *= weight;
                    trace
                });
                if mass != 0 && include(&trace) {
                    histories.entry(trace).or_insert([0; ANSWERS.len()])[id] += mass;
                }
            }
        }
        for mass in histories.values() {
            let high = *mass.iter().max().unwrap();
            let total = mass.iter().sum::<u64>();
            if high * peak.1 > total * peak.0 {
                peak = (high, total);
            }
        }
    }
    peak
}

#[test]
fn meter_disclosure_tuning_cannot_save_the_second_draw() {
    let (high, total) = peak_after::<2>([1; 4], 2, |_| true);
    assert_eq!(3 * high, 2 * total);
    // Opposite deterministic corners balance x=0 but expose a singleton at y.
    let (high, total) = peak_after::<2>([0, 2, 1, 1], 2, |_| true);
    assert_eq!(high, total);
    for (p, q, below_crossing) in [(33_u64, 25_u64, true), (4, 3, false)] {
        let scale = p * (p + q);
        let a = q * q;
        let c = p * q;
        let (high, total) = peak_after::<2>([a, scale - a, c, scale - c], scale, |_| true);
        // Below the crossing the forced extra dominates. Above it the
        // worst transcript instead has two core weights in ratio r².
        let extra = scale * scale;
        let core = a * a + (scale - a).pow(2);
        if below_crossing {
            assert!(extra * q * q > core * p * p);
            assert_eq!(high * (extra + core), total * extra);
        } else {
            assert!(extra * q * q < core * p * p);
            assert_eq!(high * (p * p + q * q), total * p * p);
        }
    }
}

#[test]
fn meter_disclosure_mixed_word_binds_at_four_not_three() {
    // r=7/5: the pure-word tuning is above the n=3 crossing and
    // attains r^3/(1+r^3) against every word, not just pure words.
    let (high, total) = peak_after::<3>([25, 59, 35, 49], 84, |_| true);
    assert_eq!(high * (343 + 125), total * 343);

    // r=3/2 at n=4: use the old s=4/15 and the same c=2/5.
    let old = [4, 11, 6, 9];
    let (high, total) = peak_after::<4>(old, 15, |word| {
        word.iter().all(|event| event.0 == word[0].0)
    });
    assert_eq!(high * 97, total * 81);
    let mixed = [Label::Left, Label::Left, Label::Left, Label::Right];
    for labels in [mixed, [mixed[3], mixed[2], mixed[1], mixed[0]]] {
        let (high, total) = peak_after::<4>(old, 15, |word| {
            word.map(|event| event.0) == labels && word[0].1 == Question::X && !word[0].2.answer
        });
        assert_eq!(high * 137, total * 121);
    }

    // s=4/13 with c=2/5 fits the same cap on all four-draw words.
    let (high, total) = peak_after::<4>([20, 45, 26, 39], 65, |_| true);
    assert_eq!(high * 97, total * 81);
}
