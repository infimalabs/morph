//! Small-ring referee. Each menu entry is one physical scan, not a class of
//! equivalent splits: its index can be the head for the next move.

pub fn arc(n: usize, width: usize, start: usize) -> u32 {
    (start..start + width).fold(0, |set, i| set | (1 << (i % n)))
}

pub fn probes(n: usize, widths: std::ops::RangeInclusive<usize>) -> Vec<u32> {
    widths
        .flat_map(|w| (0..n).map(move |start| arc(n, w, start)))
        .collect()
}

// -1 excludes a rank; zero still permits any number of truthful replies.
pub fn receive<const N: usize>(mut left: [i8; N], scan: u32, bit: bool) -> [i8; N] {
    for (rank, remaining) in left.iter_mut().enumerate() {
        if *remaining >= 0 && (scan & (1 << rank) != 0) != bit {
            *remaining -= 1;
        }
    }
    left
}

pub fn live<const N: usize>(left: [i8; N]) -> u32 {
    left.iter().enumerate().fold(0, |set, (rank, &remaining)| {
        set | (u32::from(remaining >= 0) << rank)
    })
}

pub enum Step {
    Stop,
    Read(usize),
}

// Stop at the caller's boundary (possibly disclosure, not a verdict).
// Otherwise choose once, before hearing either reply. None means no policy.
pub fn first<const N: usize>(
    left: [i8; N],
    head: usize,
    slots: u32,
    menu: &[u32],
    floor: u32,
    legal: &impl Fn(usize, usize) -> bool,
    stop: &impl Fn(usize, u32, [i8; N]) -> bool,
) -> Option<Step> {
    let ranks = live(left);
    if ranks == 0 {
        return Some(Step::Stop);
    }
    if ranks.count_ones() < floor {
        return None;
    }
    if stop(head, ranks, left) {
        return Some(Step::Stop);
    }
    if slots == 0 {
        return None;
    }
    for (i, &scan) in menu.iter().enumerate() {
        if legal(head, i)
            && [false, true].into_iter().all(|bit| {
                let next = receive(left, scan, bit);
                first(next, i, slots - 1, menu, floor, legal, stop).is_some()
            })
        {
            return Some(Step::Read(i));
        }
    }
    None
}

pub fn wins<const N: usize>(
    left: [i8; N],
    goal: u32,
    slots: u32,
    floor: u32,
    menu: &[u32],
) -> bool {
    first(left, 0, slots, menu, floor, &|_, _| true, &|_, ranks, _| {
        ranks & goal == 0 || ranks & !goal == 0
    })
    .is_some()
}
