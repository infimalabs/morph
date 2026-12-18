use morph::{LogScale, cut::transport, split::Weights};

pub const WINDOW: usize = 8;
pub const MAX: usize = 24;
pub const START: usize = 4;

#[derive(Clone, Copy, Debug)]
pub enum Arm {
    Fixed,
    AddHalve,
    AddOne,
    GatedHalve,
    Proportional,
    Paced,
}
pub const ARMS: [(Arm, &str); 6] = [
    (Arm::Fixed, "Fixed"),
    (Arm::AddHalve, "AddHalve"),
    (Arm::AddOne, "AddOne"),
    (Arm::GatedHalve, "GatedHalve"),
    (Arm::Proportional, "Proportional"),
    (Arm::Paced, "Paced"),
];

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signal {
    pub waste: u64,
    pub waits: usize,
}

pub(super) fn add_one(from: usize, signal: Signal) -> usize {
    if signal.waits != 0 {
        from.saturating_sub(1).max(1)
    } else {
        (from + usize::from(signal.waste != 0)).min(MAX)
    }
}

#[derive(Clone)]
pub struct Control {
    pub arm: Arm,
    from: usize,
    to: usize,
    age: usize,
    power: LogScale,
    peak_waste: u64,
}
impl Control {
    pub fn new(arm: Arm, start: usize) -> Self {
        Self {
            arm,
            from: start,
            to: start,
            age: WINDOW,
            power: LogScale::from_factor(2.0).unwrap(),
            peak_waste: 0,
        }
    }

    // Normalize waste by the largest complete window observed so far.
    pub fn observe(&mut self, s: Signal) {
        self.peak_waste = self.peak_waste.max(s.waste);
        self.from = self.to;
        self.to = match self.arm {
            Arm::Fixed => self.from,
            Arm::GatedHalve if self.peak_waste == 0 => self.from,
            Arm::AddHalve | Arm::GatedHalve if s.waits != 0 => (self.from / 2).max(1),
            Arm::AddOne => add_one(self.from, s),
            Arm::AddHalve | Arm::GatedHalve => (self.from + usize::from(s.waste != 0)).min(MAX),
            Arm::Proportional | Arm::Paced => {
                let growth = self.from as f64 * s.waste as f64 / self.peak_waste.max(1) as f64;
                let step = (growth - s.waits as f64 / WINDOW as f64).round();
                (self.from as f64 + step).clamp(1.0, MAX as f64) as usize
            }
        };
        self.age = 0;
    }

    pub fn target(&mut self) -> usize {
        self.age = (self.age + 1).min(WINDOW);
        if !matches!(self.arm, Arm::Paced) || self.from == self.to {
            return self.to;
        }
        let p = transport(self.age as f64 / WINDOW as f64, self.power).unwrap();
        let weights = [p, 1.0 - p];
        let moved = Weights::of(&weights)
            .unwrap()
            .ends(self.from.abs_diff(self.to) as u64)
            .next()
            .unwrap() as usize;
        // Integer rounding can otherwise finish even a one-notch move early.
        let moved = moved.min(self.from.abs_diff(self.to) - usize::from(self.age < WINDOW));
        if self.to >= self.from {
            self.from + moved
        } else {
            self.from - moved
        }
    }
}
