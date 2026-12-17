//! Allocate a whole-number change across a deadline. `pace [START END TICKS NOTCH]`.
#[path = "stations/grid.rs"]
mod grid;
use morph::{LogScale, cut::transport, split::Weights};
use std::error::Error;

#[derive(Clone, Copy)]
struct Dial(i8); // quarter octaves of the survival power; keep the address before rounding
impl Dial {
    fn shifted(self, delta: i8) -> Option<Self> {
        self.0
            .checked_add(delta)
            .filter(|k| (-24..=24).contains(k))
            .map(Self)
    }
    fn power(self) -> LogScale {
        LogScale::from_ln(f64::from(self.0) * (std::f64::consts::LN_2 / 4.0)).unwrap()
    }
}

#[derive(Clone, Copy)]
struct Epoch {
    start: u64,
    end: u64,
    ticks: u32,
}
impl Epoch {
    fn moved(self, units: u64) -> u64 {
        if self.end >= self.start {
            self.start + units
        } else {
            self.start - units
        }
    }
    fn curved(self, step: u32, power: LogScale) -> u64 {
        let x = f64::from(step) / f64::from(self.ticks);
        let p = transport(x, power).unwrap();
        let weights = [p, 1.0 - p];
        self.moved(
            Weights::of(&weights)
                .unwrap()
                .ends(self.start.abs_diff(self.end))
                .next()
                .unwrap(),
        )
    }
    fn linear(self, step: u32) -> u64 {
        let n = u128::from(self.start.abs_diff(self.end)) * u128::from(step);
        let d = u128::from(self.ticks);
        let q = n / d;
        let r = n % d;
        self.moved((q + u128::from(2 * r > d || (2 * r == d && q % 2 == 1))) as u64)
    }
}

#[derive(Clone, Copy)]
enum Policy {
    Dial(LogScale),
    Line,
    Percent,
    CatchUp,
}
struct Trial {
    epoch: Epoch,
    revision: Option<(u32, u64, u32)>,
    skip: std::ops::RangeInclusive<u32>,
}

fn replay(label: &str, arm: Policy, case: &Trial) {
    let mut epoch = case.epoch;
    let mut deadline = epoch.ticks;
    let mut size = epoch.start;
    let mut done = 0;
    let mut gap = false;
    let (mut peak, mut overshoot) = (0, 0);
    let mut t = 0;
    print!("{label:13} {size}");
    let mut percent_log = None;
    while t < deadline {
        t += 1;
        if case.skip.contains(&t) {
            gap = true;
        } else {
            if gap && matches!(arm, Policy::Dial(_)) {
                epoch = Epoch {
                    start: size,
                    end: epoch.end,
                    ticks: deadline - t + 1,
                };
                done = 0;
            }
            gap = false;
            done += 1;
            let before = size;
            size = match arm {
                Policy::Line => epoch.linear(done),
                Policy::CatchUp => Epoch {
                    start: size,
                    end: epoch.end,
                    ticks: deadline - t + 1,
                }
                .linear(1),
                Policy::Percent if epoch.start == epoch.end => epoch.start,
                Policy::Percent if epoch.start == 0 || epoch.end == 0 => {
                    println!("  unavailable: no positive finite constant size ratio to/from zero");
                    return;
                }
                Policy::Percent if done == epoch.ticks => epoch.end,
                Policy::Percent => {
                    let x = f64::from(done) / f64::from(epoch.ticks);
                    let log_ratio = *percent_log
                        .get_or_insert_with(|| (epoch.end as f64 / epoch.start as f64).ln());
                    (epoch.start as f64 * (log_ratio * x).exp()).round_ties_even() as u64
                }
                Policy::Dial(power) => {
                    // Commit forward only within this epoch; don't undo already issued work.
                    let wanted = epoch.curved(done, power);
                    if epoch.start <= epoch.end {
                        wanted.max(before)
                    } else {
                        wanted.min(before)
                    }
                }
            };
            peak = peak.max(before.abs_diff(size));
            overshoot = overshoot.max(if epoch.start <= epoch.end {
                size.saturating_sub(epoch.end)
            } else {
                epoch.end.saturating_sub(size)
            });
            if matches!(arm, Policy::Dial(_)) {
                if epoch.start <= epoch.end {
                    assert!((before..=epoch.end).contains(&size));
                } else {
                    assert!((epoch.end..=before).contains(&size));
                }
            }
        }
        print!(" {size}");
        if let Some((at, end, by)) = case.revision
            && t == at
        {
            deadline = by;
            epoch = Epoch {
                start: size,
                end,
                ticks: by - t,
            };
            done = 0;
            gap = false;
            percent_log = None;
        }
    }
    let miss = size.abs_diff(epoch.end);
    if matches!(arm, Policy::Dial(_) | Policy::CatchUp) {
        assert_eq!(miss, 0);
    }
    println!("   | max jump {peak}, overshoot {overshoot}, landing error {miss}");
}

fn run(name: &str, case: &Trial, dials: &[Dial]) {
    print!(
        "\n{name}: {} -> {} by tick {}",
        case.epoch.start, case.epoch.end, case.epoch.ticks
    );
    if let Some((at, end, by)) = case.revision {
        print!("; after tick {at} retarget to {end} by tick {by}");
    }
    if *case.skip.start() > 0 {
        print!(
            "; skip ticks {} through {}",
            case.skip.start(),
            case.skip.end()
        );
    }
    println!();
    for dial in dials {
        replay(
            &format!("notch {:+}", dial.0),
            Policy::Dial(dial.power()),
            case,
        );
    }
    for (s, p) in [
        ("straight", Policy::Line),
        ("fixed percent", Policy::Percent),
        ("catch-up line", Policy::CatchUp),
    ] {
        replay(s, p, case);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    if grid::run("pace halfway size (16 to 80, reciprocal powers)", |x, _| {
        let epoch = Epoch {
            start: 16,
            end: 80,
            ticks: 12,
        };
        let slow = LogScale::from_factor(x).unwrap();
        let fast = slow.inverse();
        assert_eq!((epoch.curved(12, slow), epoch.curved(12, fast)), (80, 80));
        format!("{}/{}", epoch.curved(6, slow), epoch.curved(6, fast))
    }) {
        return Ok(());
    }
    let mut args = std::env::args().skip(1);
    if let Some(start) = args.next() {
        let end = args.next().ok_or("expected END")?.parse()?;
        let ticks = args.next().ok_or("expected TICKS")?.parse()?;
        let dial = Dial(0)
            .shifted(args.next().ok_or("expected NOTCH")?.parse()?)
            .ok_or("use notch -24 through 24")?;
        if args.next().is_some() || !(1..=256).contains(&ticks) {
            return Err("usage: pace START END TICKS(1..256) NOTCH(-24..24)".into());
        }
        run(
            "custom",
            &Trial {
                epoch: Epoch {
                    start: start.parse()?,
                    end,
                    ticks,
                },
                revision: None,
                skip: 0..=0,
            },
            &[dial],
        );
    } else {
        let base = Epoch {
            start: 16,
            end: 80,
            ticks: 12,
        };
        let dials = [Dial(-4), Dial(0), Dial(4)];
        for (name, revision, skip) in [
            ("deadline", None, 0..=0),
            ("missed updates", None, 4..=6),
            ("turn back sooner", Some((4, 12, 10)), 5..=6),
        ] {
            run(
                name,
                &Trial {
                    epoch: base,
                    revision,
                    skip,
                },
                &dials,
            );
        }
    }
    let base = Epoch {
        start: 0,
        end: u64::MAX,
        ticks: 64,
    };
    for k in -24..24 {
        let dial = Dial(k);
        let restored = dial.shifted(1).unwrap().shifted(-1).unwrap();
        assert_eq!(dial.0, restored.0);
        for i in 0..=64 {
            assert_eq!(
                base.curved(i, dial.power()),
                base.curved(i, restored.power())
            );
        }
    }
    let early = base.curved(32, Dial(24).power());
    println!(
        "48 exact adjacent dial round trips. Notch +24 has already rounded to {early} of {} at half time; the allocation alone cannot undo the dial.",
        base.end
    );
    Ok(())
}
