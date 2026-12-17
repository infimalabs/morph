use super::{
    minus,
    restart::{Contrast, loss},
};
use crate::scene::stream::eisenstein::{conjugate, times};

pub(super) const STEPS: [Contrast; 3] = [[1, 0], [0, 1], [-1, -1]];

fn turn(a: Contrast, b: Contrast) -> i128 {
    times(conjugate(a), b)[1].signum()
}

#[derive(Default)]
pub(super) struct Turns {
    point: Option<Contrast>,
    steps: [Contrast; 2],
    prior: i128,
}

impl Turns {
    pub(super) fn forecast(&self) -> Option<Contrast> {
        let [a, b] = self.steps;
        let current = turn(a, b);
        if self.prior == 0 || current == 0 {
            return None;
        }
        let point = self.point?;
        Some(if current == self.prior {
            minus(minus(point, a), b)
        } else {
            [point[0] + a[0], point[1] + a[1]]
        })
    }

    pub(super) fn push(&mut self, row: Option<Contrast>) {
        if let Some((p, q)) = self.point.zip(row) {
            let [a, b] = self.steps;
            self.prior = turn(a, b);
            self.steps = [b, minus(q, p)];
        } else {
            *self = Self::default();
        }
        self.point = row;
    }
}

#[test]
fn reversing_or_stretching_the_next_step_is_invisible_until_receipt() {
    let [a, b, c] = STEPS;
    let run = |next: Contrast| {
        let mut reader = Turns::default();
        let mut p = [0; 2];
        reader.push(Some(p));
        let issued = [a, b, c, next].map(|step| {
            let forecast = reader.forecast();
            p = [p[0] + step[0], p[1] + step[1]];
            reader.push(Some(p));
            forecast
        });
        (issued, loss(p, issued[3].unwrap()))
    };
    let (prefix, cost) = run(a);
    assert_eq!(prefix, [None, None, None, Some(a)]);
    assert_eq!(cost, 0);
    assert_eq!(turn(c, b), -turn(c, a));
    assert_eq!(run(b), (prefix, 3));
    assert_eq!(turn(c, [2, 0]), turn(c, a));
    assert_eq!(run([2, 0]), (prefix, 1));
}

#[test]
fn zero_and_gap_break_the_turn_pattern() {
    let mut reader = Turns::default();
    for p in [[0, 0], [1, 0], [1, 1], [0, 0]] {
        reader.push(Some(p));
    }
    for cut in [Some([0, 0]), None] {
        assert_eq!(reader.forecast(), Some([1, 0]));
        reader.push(cut);
        assert_eq!(reader.forecast(), None);
        if cut.is_none() {
            reader.push(Some([0, 0]));
        }
        for p in [[1, 0], [1, 1], [0, 0]] {
            assert_eq!(reader.forecast(), None);
            reader.push(Some(p));
        }
    }
    assert_eq!(reader.forecast(), Some([1, 0]));
}
