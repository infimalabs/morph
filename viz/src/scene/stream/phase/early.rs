//! Ask for the next word rather than the shift. Only the real Stream can
//! start a search. No shadow issue or receipt enters its forecast ledger.
use super::super::{Abstain, Settings, Stream, Verdict};
use super::Phase;

#[derive(Debug, Default)]
struct Score {
    // Zero-based indices of the words being forecast, not the issue times.
    first: Option<(usize, i64)>,
    withheld: usize,
    streak: usize,
    sustained: Option<usize>,
    kept: usize,
    missed: usize,
    wrong: Option<(usize, i64, i64)>,
}

impl Score {
    // Count only extra calls on silent slots. Measure sustained recovery
    // on the combined sequence, including ordinary Stream calls.
    fn receive(&mut self, i: usize, actual: i64, live: Option<i64>, extra: Option<i64>, q: usize) {
        if live.is_none() {
            if let Some(expected) = extra {
                self.first.get_or_insert((i, expected));
                if actual == expected {
                    self.kept += 1;
                } else {
                    self.missed += 1;
                    self.wrong.get_or_insert((i, expected, actual));
                }
            } else {
                self.withheld += 1;
            }
        }
        if live.or(extra) == Some(actual) {
            self.streak += 1;
            if self.streak == q {
                self.sustained.get_or_insert(i + 1 - q);
            }
        } else {
            self.streak = 0;
        }
    }
}

#[derive(Default)]
struct Shadow {
    phase: Phase,
    pending: Option<i64>,
    guarded: Option<i64>,
    unique: Option<usize>,
}

impl Shadow {
    fn push(&mut self, s: &mut Stream, word: i64) {
        let i = s.words.len();
        self.pending = None;
        self.guarded = None;
        // Stream starts a search on a missed call unless it was bridging,
        // and discards it at once when no rotation holds the missed word.
        let missed = s.phase.attempt.is_none().then_some(s.pending).flatten();
        s.push(word);
        if let Some((law, value)) = missed
            && value != word
        {
            self.phase.start(law, &s.laws[law], i);
        }
        if self.phase.attempt.is_none() {
            return;
        }
        if s.pending.is_some() || !matches!(s.marks[i].verdict, Verdict::Abstain(Abstain::TooFew)) {
            self.phase.stop();
            return;
        }
        // Offset q stands for the substitution and ignores only the first
        // word; Phase::observe filters it exactly like shift zero thereafter.
        let Some((_, tail, seen)) = self.phase.observe(&s.words, &s.laws, true) else {
            return;
        };
        let q = tail.len();
        let all = &self.phase.shifts;
        let rotations = &all[..all.len() - usize::from(all.last() == Some(&q))];
        let agree = |offsets: &[usize]| {
            let expected = tail[(offsets.first()? + seen) % q];
            offsets
                .iter()
                .all(|&d| tail[(d + seen) % q] == expected)
                .then_some(expected)
        };
        if rotations.len() == 1 {
            self.unique.get_or_insert(i + 1);
        }
        self.pending = agree(rotations);
        // A disagreement produces no call. Only a subsequent real receipt
        // can remove the dissenting offsets before the next decision.
        self.guarded = agree(all);
    }

    fn gap(&mut self, s: &mut Stream) {
        s.miss();
        self.phase.stop();
        self.pending = None;
        self.guarded = None;
    }
}

#[derive(Debug, Default)]
struct Trial {
    live: Score,
    immediate: Score,
    guarded: Score,
    unique: Option<usize>,
    control: Option<usize>,
}

fn replay(name: &str, words: &[i64], error: u64, gap: Option<usize>) -> Trial {
    let settings = Settings {
        error,
        ..Settings::default()
    };
    let mut s = Stream::new(&settings, &[1.0], 1).unwrap();
    let mut shadow = Shadow::default();
    let mut result = Trial::default();
    let mut period = None;
    for (i, &word) in words.iter().enumerate() {
        if gap == Some(i) {
            shadow.gap(&mut s);
        }
        if let Some(q) = period {
            let live = s.pending.map(|(_, value)| value);
            if live.is_some() {
                result.control.get_or_insert(i);
            }
            result.live.receive(i, word, live, None, q);
            result.immediate.receive(i, word, live, shadow.pending, q);
            result.guarded.receive(i, word, live, shadow.guarded, q);
        }
        shadow.push(&mut s, word);
        if let Some((law, _)) = shadow.phase.attempt {
            period.get_or_insert(s.laws[law].len() - 1);
        }
    }
    result.unique = shadow.unique;
    println!("{name}: {result:?}");
    result
}

pub(in super::super) fn compare(mut mains: Vec<i64>, quiet: &[i64]) {
    // One bad reading impersonates the first word after the deletion.
    let at = 1000;
    mains[at] = mains[at + 1];
    let changed = replay("replacement", &mains, 0, None);
    mains.remove(at);
    let dropped = replay("deletion", &mains, 0, None);
    let gap = replay("marked gap after miss", &mains, 0, Some(at + 1));
    assert_eq!(
        (dropped.immediate.first, dropped.unique, dropped.control),
        (Some((1001, 80)), Some(1001), Some(1050))
    );
    assert_eq!((dropped.immediate.kept, dropped.immediate.missed), (49, 0));
    assert_eq!(
        (changed.immediate.first, changed.unique),
        (dropped.immediate.first, dropped.unique)
    );
    assert_eq!(changed.control, Some(1105));
    assert_eq!(changed.immediate.wrong, Some((1001, 80, 52)));
    assert_eq!((changed.immediate.kept, changed.immediate.missed), (0, 1));
    for trial in [&changed, &dropped] {
        assert_eq!(trial.guarded.first.map(|(at, _)| at), Some(1002));
        assert_eq!(trial.guarded.missed, 0);
        assert_eq!(
            trial.guarded.withheld + trial.guarded.kept,
            trial.live.withheld
        );
    }
    assert_eq!(dropped.guarded.sustained, Some(1002));
    // The reader leaves TooFew after only 49 extra hits on substitution.
    assert_eq!(changed.guarded.sustained, Some(1105));
    assert_eq!((dropped.guarded.kept, changed.guarded.kept), (48, 49));
    assert_eq!(gap.guarded.first, None);
    assert_eq!(gap.immediate.first, None);
    assert_eq!(gap.guarded.sustained, gap.live.sustained);

    let golden = replay("golden", quiet, 1, None);
    assert_eq!(
        (golden.immediate.first, golden.unique, golden.control),
        (Some((87, 0)), Some(87), Some(108))
    );
    assert_eq!(golden.immediate.wrong, Some((87, 0, 10)));
    assert_eq!((golden.immediate.kept, golden.immediate.missed), (0, 38));
    // Off-cycle misses keep the substitution alone; Stream had dropped them.
    assert_eq!((golden.guarded.kept, golden.guarded.missed), (8, 52));
    assert_eq!(golden.guarded.wrong, Some((88, -7, -8)));
    assert_eq!(golden.guarded.sustained, None);
}

fn start(cycle: &[i64]) -> Stream {
    let mut delay = vec![0; cycle.len() + 1];
    delay[0] = -1;
    delay[cycle.len()] = 1;
    let settings = Settings {
        laws: Ok(vec![delay]),
        learn: false,
        ..Settings::default()
    };
    let mut s = Stream::new(&settings, &[1.0], 1).unwrap();
    for &word in cycle.iter().chain(cycle) {
        s.push(word);
    }
    s
}

#[test]
fn agreement_can_last_one_word_or_repeat_without_end() {
    // Shifts one and three are the same infinite word, since their
    // difference is a period. Check the entire rotation, including wrap.
    let mut s = start(&[1, 3, 1, 3]);
    let mut shadow = Shadow::default();
    for word in [3, 1, 3, 1] {
        shadow.push(&mut s, word);
        assert!(shadow.phase.shifts.starts_with(&[1, 3]));
        assert_eq!(shadow.pending, Some(4 - word));
        assert_eq!(shadow.unique, None);
        if s.words.len() > 9 {
            assert_eq!(shadow.guarded, shadow.pending);
        }
    }
    shadow.gap(&mut s);
    shadow.push(&mut s, 3);
    assert_eq!(shadow.pending, None);
    assert_eq!(shadow.guarded, None);

    let mut s = start(&[4, 2, 3, 5, 2, 3]);
    let mut shadow = Shadow::default();
    shadow.push(&mut s, 2);
    assert_eq!(shadow.pending, Some(3));
    assert_eq!(shadow.guarded, None);
    shadow.push(&mut s, 3);
    assert_eq!(shadow.phase.shifts, [1, 4]);
    assert_eq!(shadow.pending, None); // 5 or 4
    shadow.push(&mut s, 4);
    assert_eq!(shadow.unique, Some(15));
    assert_eq!(shadow.pending, Some(2));
    assert_eq!(shadow.guarded, Some(2));
}

#[test]
fn a_later_receipt_separates_the_two_futures_without_changing_the_first_call() {
    for (next, expected) in [(3, 4), (2, 3)] {
        let mut s = start(&[1, 2, 3, 4]);
        let mut shadow = Shadow::default();
        shadow.push(&mut s, 2);
        assert_eq!((shadow.pending, shadow.guarded), (Some(3), None));
        shadow.push(&mut s, next);
        assert_eq!(shadow.guarded, Some(expected));
        shadow.gap(&mut s);
        assert_eq!((shadow.pending, shadow.guarded), (None, None));
    }
}

#[test]
fn a_substitution_outside_every_rotation_still_resumes_the_old_cycle() {
    let mut s = start(&[1, 2, 3, 4]);
    let mut shadow = Shadow::default();
    shadow.push(&mut s, 9);
    // Stream has already discarded its search; only the substitution holds.
    assert_eq!(s.phase.attempt, None);
    assert_eq!(shadow.phase.shifts, [4]);
    assert_eq!((shadow.pending, shadow.guarded), (None, Some(2)));
    shadow.push(&mut s, 2);
    assert_eq!((shadow.pending, shadow.guarded), (None, Some(3)));
    shadow.push(&mut s, 4);
    assert_eq!((shadow.pending, shadow.guarded), (None, None));
    assert_eq!(shadow.phase.attempt, None);
}
