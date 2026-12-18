use super::*;

const TARGET: i32 = GOAL as i32;
const MOVE_FEE: usize = 2;
const TRAINING_CENTER: i32 = 70;
const MAX_CENTER: i32 = 80;

#[derive(Clone, Copy, Debug)]
pub(super) struct Window {
    center: i32,
    gain: i32,
    ticks: usize,
}

pub(super) fn parse(token: &str) -> Result<Window, &'static str> {
    const HELP: &str = "expected service-at-64:gain:ticks (64..80, -1/0/1, 1..240; negative gain requires center >=66)";
    let mut parts = token.split(':');
    let mut number = || parts.next().and_then(|s| s.parse::<i32>().ok()).ok_or(HELP);
    let (center, gain, ticks) = (number()?, number()?, number()?);
    if parts.next().is_some()
        || !(TARGET..=MAX_CENTER).contains(&center)
        || !(-1..=1).contains(&gain)
        || !(1..=super::super::TICKS as i32).contains(&ticks)
        // Even the lowest possible reading must admit a logarithm.
        || (gain < 0 && center - (CAP as i32 - TARGET) <= 1)
    {
        return Err(HELP);
    }
    Ok(Window {
        center,
        gain,
        ticks: ticks as usize,
    })
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Event {
    pub tick: usize,
    pub k: i32,
    pub active: i32,
    pub service: i32,
    pub delivered: Option<Reading>,
    pub requested: bool,
    pub decision: Decision,
    pub next: i32,
}

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Score {
    pub useful: usize,
    pub missed: usize,
    pub over: usize,
    pub reads: usize,
    pub moves: usize,
    pub trials: usize,
    pub recovery: Option<usize>,
}

impl Score {
    pub fn bill(&self) -> usize {
        self.missed + self.over + self.reads + MOVE_FEE * self.moves
    }

    fn add(&mut self, service: i32, read: bool, moved: bool) {
        self.useful += service.min(TARGET) as usize;
        self.missed += (TARGET - service).max(0) as usize;
        self.over += (service - TARGET).max(0) as usize;
        self.reads += usize::from(read);
        self.moves += usize::from(moved);
    }
}

// A common commissioned prefix returns to zero and drains before scoring.
// Fit one constant address using only these measurements, not plant gains.
pub(super) fn train() -> (Rule, Score) {
    let mut score = Score::default();
    let mut last = 0;
    let mut best = (i32::MAX, 0);
    for k in [0, -1, -2, -1, 0] {
        let (active, _) = partition(dial(k).level());
        let service = TRAINING_CENTER + active as i32 - TARGET;
        score.add(service, true, k != last);
        best = best.min(((service - TARGET).abs(), k));
        last = k;
    }
    (Rule::Fixed(best.1), score)
}

pub(super) fn play(rule: Rule, windows: &[Window], mut observe: impl FnMut(Event)) -> Vec<Score> {
    let mut control = Controller::new(rule);
    let mut pending = None;
    let mut tick = 0;
    let mut scores = Vec::with_capacity(windows.len());
    for (epoch, window) in windows.iter().enumerate() {
        let mut score = Score::default();
        let mut recovery = 0;
        for i in 0..window.ticks {
            let k = control.dial.k;
            let (active, _) = partition(control.dial.level());
            let active = active as i32;
            let service = window.center + window.gain * (active - TARGET);
            let noise = match tick % 6 {
                1 => 1,
                4 => -1,
                _ => 0,
            };
            let delivered = pending.take();
            let authorized = epoch + 1 < windows.len() || i + 1 < window.ticks;
            let decision = control.decide(tick, epoch, delivered, authorized);
            let next = control.dial.k;
            let requested = authorized && !matches!(rule, Rule::Hold | Rule::Fixed(_));
            if requested {
                pending = Some(Reading {
                    tick,
                    epoch,
                    active,
                    measured: service + noise,
                });
            }
            score.add(service, requested, next != k);
            score.trials += usize::from(decision == Decision::Trial);
            if (service - TARGET).abs() > 3 {
                recovery = i + 1;
            }
            observe(Event {
                tick,
                k,
                active,
                service,
                delivered,
                requested,
                decision,
                next,
            });
            tick += 1;
        }
        score.recovery = (window.ticks - recovery >= 3).then_some(recovery);
        scores.push(score);
    }
    scores
}

pub(crate) fn demo(args: impl Iterator<Item = String>) -> Result<(), &'static str> {
    let mut windows: Vec<_> = args.map(|s| parse(&s)).collect::<Result<_, _>>()?;
    if windows.is_empty() {
        for token in ["70:1:14", "70:-1:24", "70:1:22"] {
            windows.push(parse(token)?);
        }
    }
    let (fixed, setup) = train();
    println!(
        "common prefix {setup:?} bill={} trained {fixed:?}",
        setup.bill()
    );
    for rule in [
        Rule::Hold,
        Rule::Wait,
        fixed,
        Rule::Difference,
        Rule::Certified,
    ] {
        let scores = play(rule, &windows, |e| {
            if rule == Rule::Certified {
                println!(
                    "t={} k={} active={} service={} arrived={:?} read={} {:?} next={}",
                    e.tick, e.k, e.active, e.service, e.delivered, e.requested, e.decision, e.next
                );
            }
        });
        let mut total = setup.bill();
        for (epoch, score) in scores.iter().enumerate() {
            println!("{rule:?} epoch={epoch} {score:?} bill={}", score.bill());
            total += score.bill();
        }
        println!("{rule:?} total={total}");
    }
    Ok(())
}
