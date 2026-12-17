use morph::split::Weights;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rule {
    Dial,
    Rounded,
    Carry,
    First,
    Equal,
}

/// Stable order. Inputs here are small nonnegative slot demands; at least one
/// is positive if this fork gets slots. Zero budget includes empty subtrees.
pub fn divide<const N: usize>(w: [f64; N], slots: u64, rule: Rule) -> [u64; N] {
    if slots == 0 {
        return [0; N];
    }
    if rule == Rule::First {
        let mut left = slots;
        let grants = w.map(|v| {
            let take = left.min(v.ceil() as u64);
            left -= take;
            take
        });
        assert_eq!(left, 0);
        return grants;
    }
    let w = if rule == Rule::Equal {
        w.map(|v| f64::from(v > 0.0))
    } else {
        w
    };
    let mut ends = Weights::of(&w).unwrap().ends(slots);
    let mut prev = 0;
    std::array::from_fn(|_| {
        let end = ends.next().unwrap();
        let width = end - prev;
        prev = end;
        width
    })
}

pub fn issue(w: [f64; 4], slots: u64, tree: bool, rule: Rule) -> [u64; 4] {
    if !tree {
        return divide(w, slots, rule);
    }
    let [a, b, c, d] = w;
    let [left, right] = divide([a + b, c + d], slots, rule);
    let [a, b] = divide([a, b], left, rule);
    let [c, d] = divide([c, d], right, rule);
    [a, b, c, d]
}

/// Same branch labels before and after; include openings and releases once.
/// In the dense row, a rank is reusable only inside the intersection of two
/// ranges of the same owner. Free placement need only retain the smaller count.
pub fn movement<const N: usize>(old: [u64; N], new: [u64; N]) -> (u64, u64) {
    let (mut o, mut n, mut stay_row, mut stay_free) = (0, 0, 0, 0);
    for (a, b) in old.into_iter().zip(new) {
        stay_row += (o + a).min(n + b).saturating_sub(o.max(n));
        stay_free += a.min(b);
        o += a;
        n += b;
    }
    (o.max(n) - stay_row, o.max(n) - stay_free)
}
