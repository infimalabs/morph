//! One exposure tape for all actions. Neither reader sees the action.
use super::{Receipt, levels, predictions, receipts};
use morph::experimental::stream::lead;

// The law, unlike the outcome, was known before the current word arrived.
fn warn(law: Option<usize>, upper: Option<i64>) -> bool {
    law.is_some() && upper == Some(1)
}

#[derive(Debug, PartialEq, Eq)]
struct Tick {
    event: Receipt,
    warning: bool,
    active: bool,
    next: bool,
}

#[derive(Debug, Default)]
struct Gated {
    saved: usize,
    forfeited: usize,
    // First tick under the new decision, even if no warning comes then.
    withdrew: Option<usize>,
    enabled: Option<usize>,
}

#[derive(Debug, Default)]
struct Price {
    silent: usize,
    misses: usize,
    hits: usize,
    saved: usize,
    forfeited: usize,
    // First saved miss after the final wrong action, relative to this block.
    settled: Option<usize>,
    gated: Gated,
}

impl Price {
    // One unit per forwarded miss or suppressed hit. The two charges stay
    // separate so a caller can price either differently without a new fit.
    fn loss(&self) -> [usize; 3] {
        [
            self.misses,
            self.hits,
            self.misses - self.saved + self.forfeited,
        ]
    }

    fn gated_loss(&self) -> usize {
        self.misses - self.gated.saved + self.gated.forfeited
    }
}

fn price(name: &str, ticks: impl Iterator<Item = Tick>) -> Price {
    let mut p = Price::default();
    for (t, tick) in ticks.enumerate() {
        let Tick {
            event,
            warning: suppress,
            active,
            next,
        } = tick;
        match (active, next) {
            (true, false) => {
                p.gated.withdrew.get_or_insert(t + 1);
            }
            (false, true) => {
                p.gated.enabled.get_or_insert(t + 1);
            }
            _ => {}
        }
        match event.outcome {
            0 => {
                assert!(!suppress);
                p.silent += 1;
            }
            1 => {
                p.misses += 1;
                if suppress {
                    p.saved += 1;
                    p.gated.saved += usize::from(active);
                    p.settled.get_or_insert(t);
                } else {
                    p.settled = None;
                }
            }
            2 => {
                p.hits += 1;
                if suppress {
                    p.forfeited += 1;
                    p.gated.forfeited += usize::from(active);
                    p.settled = None;
                }
            }
            _ => unreachable!(),
        }
    }
    println!(
        "{name}: {p:?} forward/suppress/warn {:?}, gated {}",
        p.loss(),
        p.gated_loss()
    );
    p
}

fn shadow(events: &[Option<Receipt>]) -> impl Iterator<Item = Tick> + '_ {
    // Last two actionable warnings. Forward wins a tie, so one false
    // warning can withdraw authority even after a long run of successes.
    let mut active = false;
    let mut previous = [0; 2];
    predictions(events)
        .zip(events)
        .map(move |([upper, _, _], event)| {
            let event = event.unwrap();
            let warning = warn(event.law, upper);
            let issued = active;
            if warning {
                // Settle both actions even when forwarding. No silent ticks
                // or unopposed forecasts can erase this evidence.
                let costs = [1, 2].map(|outcome| u128::from(event.outcome == outcome));
                let scores = [0, 1].map(|i| Some((previous[i] + costs[i], 0)));
                active = lead(scores).unwrap().0 == 1;
                previous = costs;
            }
            Tick {
                event,
                warning,
                active: issued,
                next: active,
            }
        })
}

pub(super) fn alternating(events: &[Option<Receipt>]) {
    let p = price("turn and noise", shadow(events).skip(events.len() / 2));
    assert_eq!(p.loss(), [6, 240, 0]);
    assert_eq!(p.settled, Some(48));
}

#[test]
fn one_late_step_forfeits_a_hit_under_the_same_advance_warning() {
    let mut words = levels();
    let start = words.len() / 2;
    let regular = receipts(words.iter().copied().map(Some));
    // Delay just this boundary by one word, then return to the old clock.
    words[start] = words[start - 1];
    let jitter = receipts(words.into_iter().map(Some));
    let mut before = shadow(&regular);
    let mut after = shadow(&jitter);
    assert!(before.by_ref().take(start).eq(after.by_ref().take(start)));
    let saved = before.next().unwrap();
    let lost = after.next().unwrap();
    assert!(saved.warning && lost.warning);
    assert!(saved.active && lost.active);
    assert_eq!((saved.event.outcome, lost.event.outcome), (1, 2));
    assert!(saved.next && !lost.next);
    let steady = price("seven", shadow(&regular).skip(start));
    assert_eq!((steady.silent, steady.loss()), (112, [56, 224, 0]));
    assert_eq!(steady.gated_loss(), 0);
    let late = price("late", shadow(&jitter).skip(start));
    assert_eq!(
        (late.saved, late.forfeited, late.settled),
        (52, 1, Some(28))
    );
    assert_eq!(late.loss(), [56, 224, 5]);
    assert_eq!((late.gated.saved, late.gated.forfeited), (50, 1));
    assert_eq!(
        (late.gated.withdrew, late.gated.enabled),
        (Some(1), Some(36))
    );
    assert_eq!(late.gated_loss(), 7);
}

#[test]
fn warnings_cost_more_than_forwarding_until_the_old_clock_returns() {
    // Equal scoring spans contain 18 seven-tick or 14 nine-tick holds.
    let events = receipts(super::draws().take(104).enumerate().flat_map(|(i, level)| {
        std::iter::repeat_n(Some(level), if (72..86).contains(&i) { 9 } else { 7 })
    }));
    let mut held = shadow(&events).skip(378);
    let before = price("before", held.by_ref().take(126));
    let longer = price("longer", held.by_ref().take(126));
    let back = price("back", held);
    assert_eq!(before.loss(), [18, 72, 0]);
    assert_eq!(before.settled, Some(0));
    assert_eq!(longer.loss(), [14, 84, 27]);
    assert_eq!(
        (longer.saved, longer.forfeited, longer.settled),
        (1, 14, None)
    );
    assert_eq!(back.loss(), [18, 72, 1]);
    assert_eq!(back.settled, Some(7));
    assert_eq!((before.gated.saved, before.gated.forfeited), (18, 0));
    assert_eq!(before.gated.withdrew, None);
    assert_eq!((longer.gated.saved, longer.gated.forfeited), (1, 1));
    assert_eq!(
        (longer.gated.withdrew, longer.gated.enabled),
        (Some(8), None)
    );
    assert_eq!((back.gated.saved, back.gated.forfeited), (15, 0));
    assert_eq!((back.gated.withdrew, back.gated.enabled), (None, Some(15)));
    assert_eq!([before, longer, back].map(|p| p.gated_loss()), [0, 14, 3]);
}

#[test]
fn silence_is_not_a_warning() {
    assert!(!warn(None, Some(1)));
    assert!(!warn(Some(0), Some(0)));
    assert!(!warn(Some(0), None));
    assert!(warn(Some(0), Some(1)));
}
