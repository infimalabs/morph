use super::super::{Forecast, Session};

pub(super) const NAMES: [&str; 8] = [
    "zero", "persist", "lag-two", "trend", "bank", "hot", "restart", "salvage",
];

// Word-slots count distinct prior sample slots retained by the rule, not RAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Choice {
    pub point: Option<i64>,
    pub words: usize,
    pub rule: Option<usize>,
}

impl Choice {
    fn new(point: Option<i64>, words: usize, rule: usize) -> Self {
        Self {
            point,
            words,
            rule: point.map(|_| rule),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Cache {
    Hot,
    Restart,
    Salvage,
}

// All three switch between persistence and lag-two on a scored miss. Only
// the words surviving the transition differ. An erasure breaks both clocks.
pub(super) struct Hedge {
    cache: Cache,
    lag: bool,
    last: Option<i64>,
    older: Option<i64>,
}

impl Hedge {
    pub fn new(cache: Cache) -> Self {
        Self {
            cache,
            lag: false,
            last: None,
            older: None,
        }
    }

    fn choice(&self) -> Choice {
        let lag = self.older.filter(|_| self.lag);
        Choice::new(
            lag.or(self.last),
            usize::from(self.last.is_some()) + usize::from(self.older.is_some()),
            usize::from(lag.is_some()),
        )
    }

    pub fn observe(&mut self, value: Option<i64>, late: bool, issued: Choice) {
        let Some(v) = value else {
            *self = Self::new(self.cache);
            return;
        };
        let was_active = self.lag;
        if !late && issued.point.is_some_and(|p| p != v) {
            self.lag = !self.lag;
        }
        self.older = match self.cache {
            Cache::Hot => self.last,
            Cache::Salvage if self.lag => self.last,
            Cache::Restart if self.lag && was_active => self.last,
            _ => None,
        };
        self.last = value;
    }
}

pub(super) fn choices(session: &Session<'_>, hedges: &[Hedge; 3]) -> [Choice; 8] {
    let n = session.len;
    let h = &session.history[..n];
    let Forecast {
        model,
        value,
        persistence,
        adaptive,
        ..
    } = session.forecast();
    let trend =
        matches!(h, [.., a,b,c] if i128::from(*b)-i128::from(*a) == i128::from(*c)-i128::from(*b));
    [
        Choice::new(Some(0), 0, 0),
        Choice::new(persistence, n.min(1), 0),
        Choice::new(super::super::project(1, h), n.min(2), 1),
        Choice::new(adaptive, n.min(3), usize::from(trend)),
        Choice {
            point: value,
            words: n,
            rule: model,
        },
        hedges[0].choice(),
        hedges[1].choice(),
        hedges[2].choice(),
    ]
}

#[test]
fn restart_uses_persistence_until_the_lag_word_is_available() {
    for cache in [Cache::Restart, Cache::Salvage] {
        let mut h = Hedge::new(cache);
        for value in [4, 12] {
            h.observe(Some(value), false, h.choice());
        }
        let expected = match cache {
            Cache::Restart => Choice::new(Some(12), 1, 0),
            _ => Choice::new(Some(4), 2, 1),
        };
        assert_eq!(h.choice(), expected);
    }
}
