use super::{
    Binding, CaptureError, Ordered, Pair, Refusal, Row, Sealed, Stamp, Transitions, WINDOW, row,
};
use core::cmp::Ordering;

const MODES: [Pair; 3] = [(0, 0), (1, 0), (0, 1)];
const SWITCHES: [(usize, usize); 6] = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];

struct ModeBlock(Ordered);

// Only a block matching the complete manifest issues this optional evidence.
#[derive(Clone, Copy)]
struct FullWindow(Binding);

impl ModeBlock {
    fn capture(binding: Binding, rows: &[Row]) -> Result<Self, CaptureError<Refusal>> {
        let motion = Transitions::capture(binding.pairs(rows)?.map(|pair| {
            let pair = pair?;
            MODES
                .contains(&pair)
                .then_some(pair)
                .ok_or(Refusal::Misaligned)
        }))?;
        Ok(Self(Ordered { binding, motion }))
    }

    fn join(&self, next: &Self) -> Option<Self> {
        Some(Self(self.0.join(&next.0)?))
    }

    fn seal(self, window: Binding) -> Option<(SwitchArchive, FullWindow)> {
        self.0.read(Some(window))?;
        // The host assigns a distinct trace ID to each complete word. Keep
        // its verified length separately so a switch-only reader can drop it.
        let archive = SwitchArchive {
            stamp: window.stamp,
            first_tick: window.first_tick,
            motion: self.0.motion,
        };
        Some((archive, FullWindow(window)))
    }
}

struct SwitchArchive {
    stamp: Stamp,
    first_tick: usize,
    motion: Transitions,
}

impl SwitchArchive {
    fn read(&self, current: Option<Stamp>) -> Option<SwitchCounts> {
        if current != Some(self.stamp) {
            return None;
        }
        let ((bx0, cy0), (bx1, cy1)) = self.motion.endpoints()?;
        let touch_b = self.motion.project(1, 0)?;
        let touch_c = self.motion.project(0, 1)?;
        let touch_a = self.motion.project(1, 1)?;
        // Each projection counts at most one per edge of a usize-length word.
        let either = (touch_b + touch_c - touch_a) / 2;
        let bc = (either + self.motion.signed_sweep()) / 2;
        let cb = either - bc;
        let out_b = (touch_b + i128::from(bx0 - bx1)) / 2;
        let out_c = (touch_c + i128::from(cy0 - cy1)) / 2;
        let edges = [
            touch_b - out_b - cb,
            touch_c - out_c - bc,
            out_b - bc,
            bc,
            out_c - cb,
            cb,
        ];
        Some(SwitchCounts {
            stamp: self.stamp,
            first_tick: self.first_tick,
            last: (bx1, cy1),
            edges,
        })
    }
}

struct SwitchCounts {
    stamp: Stamp,
    first_tick: usize,
    last: Pair,
    edges: [i128; 6],
}

impl SwitchCounts {
    fn price(&self, fees: [i128; 6]) -> Option<i128> {
        price_counts(self.edges, fees)
    }

    fn uniform_holds(&self, count: Option<FullWindow>) -> Option<i128> {
        let n = self.window(count?)?.count as i128;
        Some(n - 1 - self.edges.iter().sum::<i128>())
    }

    fn mode_holds(&self, count: Option<FullWindow>, raw: Option<&Sealed>) -> Option<[i128; 3]> {
        let window = self.window(count?)?;
        let raw = raw.filter(|raw| raw.binding == window)?;
        let n = window.count as i128;
        let [ab, ac, ba, bc, ca, cb] = self.edges;
        let b = raw.gram.project(1, 0)?;
        let c = raw.gram.project(0, 1)?;
        // Each departure uses one visit, except for the final row.
        let [a_end, b_end, c_end] = MODES.map(|mode| i128::from(mode == self.last));
        Some([
            n - b - c - a_end - ab - ac,
            b - b_end - ba - bc,
            c - c_end - ca - cb,
        ])
    }

    fn window(&self, FullWindow(window): FullWindow) -> Option<Binding> {
        (window.stamp == self.stamp && window.first_tick == self.first_tick).then_some(window)
    }
}

fn price_counts<const N: usize>(counts: [i128; N], fees: [i128; N]) -> Option<i128> {
    counts
        .into_iter()
        .zip(fees)
        .try_fold(0i128, |sum, (count, fee)| {
            sum.checked_add(count.checked_mul(fee)?)
        })
}

fn successor_order([aa, ab, ac]: [i128; 3]) -> Option<[Ordering; 2]> {
    let nonzero = ab + ac;
    if aa + nonzero == 0 {
        return None;
    }
    let fitted = if ab > 0 && ac > 0 {
        Ordering::Less
    } else {
        Ordering::Equal
    };
    Some([aa.cmp(&(2 * nonzero)), fitted])
}

const FEES: [[i128; 3]; 3] = [[11, 2, 3], [5, 13, 7], [17, 19, 23]];

fn rows(word: &[usize]) -> Vec<Row> {
    word.iter()
        .enumerate()
        .map(|(tick, &mode)| row(tick, MODES[mode]))
        .collect()
}

fn binding(word: &[usize]) -> Binding {
    Binding {
        count: word.len(),
        ..WINDOW
    }
}

fn archive(word: &[usize]) -> (SwitchArchive, FullWindow) {
    let binding = binding(word);
    ModeBlock::capture(binding, &rows(word))
        .unwrap()
        .seal(binding)
        .unwrap()
}

fn read(archive: &SwitchArchive) -> SwitchCounts {
    archive.read(Some(archive.stamp)).unwrap()
}

fn check(archive: &SwitchArchive, binding: FullWindow, raw: &Sealed, word: &[usize]) {
    let mut table = [[0; 3]; 3];
    let mut switch_bill = 0;
    let mut uniform_bill = 0;
    let mut full_bill = 0;
    for edge in word.windows(2) {
        let (from, to) = (edge[0], edge[1]);
        table[from][to] += 1;
        full_bill += FEES[from][to];
        if from == to {
            uniform_bill += FEES[0][0];
        } else {
            switch_bill += FEES[from][to];
            uniform_bill += FEES[from][to];
        }
    }
    let known = read(archive);
    assert_eq!(known.edges, SWITCHES.map(|(i, j)| table[i][j]), "{word:?}");
    let bill = known.price(SWITCHES.map(|(i, j)| FEES[i][j])).unwrap();
    assert_eq!(bill, switch_bill);
    let uniform = known.uniform_holds(Some(binding)).unwrap();
    assert_eq!(
        bill.checked_add(price_counts([uniform], [FEES[0][0]]).unwrap()),
        Some(uniform_bill)
    );
    let holds = known.mode_holds(Some(binding), Some(raw)).unwrap();
    assert_eq!(holds, core::array::from_fn(|i| table[i][i]));
    assert_eq!(
        bill + (0..3).map(|i| holds[i] * FEES[i][i]).sum::<i128>(),
        full_bill
    );
    assert_eq!(
        successor_order([holds[0], known.edges[0], known.edges[1]]),
        direct_scores(word)
    );
}

fn direct_scores(word: &[usize]) -> Option<[Ordering; 2]> {
    let probes: Vec<_> = word
        .windows(2)
        .filter(|edge| edge[0] == 0)
        .map(|edge| {
            let (x, y) = MODES[edge[1]];
            (i128::from(x + y), i128::from(x - y))
        })
        .collect();
    if probes.is_empty() {
        return None;
    }
    let n = probes.len() as i128;
    let sum: i128 = probes.iter().map(|&(s, _)| s).sum();
    let diff: i128 = probes.iter().map(|&(_, d)| d).sum();
    let mut fixed = [0, 0];
    let mut fitted = [0, 0];
    for (s, d) in probes {
        fixed[0] += (3 * s - 2).pow(2);
        fixed[1] += (3 * d).pow(2);
        fitted[0] += (n * s - sum).pow(2);
        fitted[1] += (n * d - diff).pow(2);
    }
    Some([fixed[0].cmp(&fixed[1]), fitted[0].cmp(&fitted[1])])
}

#[test]
fn reprice_directed_switches_after_expiry() {
    const MAX_WORD: usize = 6;
    for n in 1..=MAX_WORD {
        for mut code in 0..3usize.pow(n as u32) {
            let mut word = [0; MAX_WORD];
            let word = &mut word[..n];
            for mode in &mut *word {
                *mode = code % 3;
                code /= 3;
            }
            let whole = binding(word);
            let rows = rows(word);
            let raw = Sealed::capture(whole, &rows).unwrap();
            let (archive, window) = ModeBlock::capture(whole, &rows)
                .unwrap()
                .seal(whole)
                .unwrap();
            check(&archive, window, &raw, word);
            // The exhaustive family includes the reversed word. Each split
            // must add exactly the seam of the original, unreversed word.
            for at in 1..n {
                let left = ModeBlock::capture(Binding { count: at, ..whole }, &rows[..at]).unwrap();
                let right = ModeBlock::capture(
                    Binding {
                        first_tick: at,
                        count: n - at,
                        ..whole
                    },
                    &rows[at..],
                )
                .unwrap();
                let (joined, window) = left.join(&right).unwrap().seal(whole).unwrap();
                check(&joined, window, &raw, word);
            }
        }
    }
}

#[test]
fn hold_prices_and_new_alphabets_need_more_evidence() {
    let (ab, short) = archive(&[0, 1]);
    let (aab, long) = archive(&[0, 0, 1]);
    assert_eq!(ab.motion, aab.motion);
    let known = read(&aab);
    let fees = SWITCHES.map(|(i, j)| FEES[i][j]);
    assert_eq!(read(&ab).price(fees), known.price(fees));
    assert_eq!(read(&ab).uniform_holds(Some(short)), Some(0));
    assert_eq!(known.uniform_holds(Some(long)), Some(1));
    assert_eq!(known.uniform_holds(None), None);
    assert_eq!(known.mode_holds(Some(long), None), None);

    let (aabc, same) = archive(&[0, 0, 1, 2]);
    let (abbc, other) = archive(&[0, 1, 1, 2]);
    assert_eq!(aabc.motion, abbc.motion);
    let a_raw = Sealed::capture(same.0, &rows(&[0, 0, 1, 2])).unwrap();
    let b_raw = Sealed::capture(other.0, &rows(&[0, 1, 1, 2])).unwrap();
    assert_eq!(
        read(&aabc).mode_holds(Some(same), Some(&a_raw)),
        Some([1, 0, 0])
    );
    assert_eq!(
        read(&abbc).mode_holds(Some(other), Some(&b_raw)),
        Some([0, 1, 0])
    );

    let (forward, _) = archive(&[0, 1, 2, 0]);
    let (reverse, _) = archive(&[0, 2, 1, 0]);
    assert_eq!(read(&forward).price(fees), Some(26));
    assert_eq!(read(&reverse).price(fees), Some(27));
    let (left, _) = archive(&[0, 1, 0, 2, 0]);
    let (right, _) = archive(&[0, 2, 0, 1, 0]);
    assert_eq!(read(&left).edges, read(&right).edges);

    let a = MODES[0];
    let b = MODES[1];
    let c = MODES[2];
    let d = (1, 1);
    let pairs = [[a, c, b, d, a], [a, d, b, c, a]];
    let bound = Binding {
        count: pairs[0].len(),
        ..WINDOW
    };
    let fourth = pairs.map(|word| core::array::from_fn::<_, 5, _>(|i| row(i, word[i])));
    let [x, y] = fourth
        .each_ref()
        .map(|rows| Ordered::capture(bound, rows).unwrap());
    assert_eq!(x.motion, y.motion);
    assert_eq!(
        Sealed::capture(bound, &fourth[0]).unwrap().gram,
        Sealed::capture(bound, &fourth[1]).unwrap().gram,
    );
    assert_eq!(
        pairs.map(|word| word.windows(2).filter(|edge| *edge == [b, c]).count()),
        [0, 1]
    );
    for rows in fourth {
        assert!(ModeBlock::capture(bound, &rows).is_err());
    }
}

#[test]
fn successor_scores_use_a_declared_reference() {
    use Ordering::{Equal, Greater, Less};
    let cases: &[(&[usize], Option<[Ordering; 2]>)] = &[
        (&[0, 0, 0, 0, 0, 0, 1, 0, 2], Some([Greater, Less])),
        (&[0, 0, 1, 1, 1, 1, 1, 0, 2], Some([Less, Less])),
        (&[0, 0, 0, 1], Some([Equal, Equal])),
        (&[1, 2], None),
    ];
    for &(word, expect) in cases {
        let (archive, bound) = archive(word);
        let raw = Sealed::capture(bound.0, &rows(word)).unwrap();
        let known = read(&archive);
        let holds = known.mode_holds(Some(bound), Some(&raw)).unwrap();
        assert_eq!(
            successor_order([holds[0], known.edges[0], known.edges[1]]),
            expect
        );
        assert_eq!(direct_scores(word), expect);
    }
}

#[test]
fn repricing_refuses_stale_or_unrepresentable_evidence() {
    let fees = SWITCHES.map(|(i, j)| FEES[i][j]);
    for (word, holds, bill) in [([0, 1, 0], [0, 0, 0], 7), ([0, 1, 1], [0, 1, 0], 2)] {
        let (full, window) = archive(&word);
        let rows = rows(&word);
        let prefix = binding(&word[..2]);
        let block = ModeBlock::capture(prefix, &rows[..2]).unwrap();
        let raw = Sealed::capture(prefix, &rows[..2]).unwrap();
        let rejected = block.seal(window.0).map(|(_, length)| length);
        let known = read(&full);
        assert_eq!(known.uniform_holds(rejected), None);
        assert_eq!(known.mode_holds(rejected, Some(&raw)), None);
        assert_eq!(known.mode_holds(Some(window), Some(&raw)), None);
        assert_eq!(known.price(fees), Some(bill));
        let raw = Sealed::capture(window.0, &rows).unwrap();
        assert_eq!(known.uniform_holds(Some(window)), Some(holds.iter().sum()));
        assert_eq!(known.mode_holds(Some(window), Some(&raw)), Some(holds));
    }

    let word = [0, 0, 0, 1, 0, 1];
    let (archive, window) = archive(&word);
    let bound = window.0;
    let stale = Binding {
        stamp: Stamp {
            trace: 2,
            ..bound.stamp
        },
        ..bound
    };
    let wrong_raw = Sealed::capture(stale, &rows(&word)).unwrap();
    let (empty, _) = self::archive(&[]);
    assert!(archive.read(None).is_none());
    assert!(archive.read(Some(stale.stamp)).is_none());
    assert!(empty.read(Some(empty.stamp)).is_none());
    let known = read(&archive);
    let (_, other) = ModeBlock::capture(stale, &rows(&word))
        .unwrap()
        .seal(stale)
        .unwrap();
    assert_eq!(known.uniform_holds(Some(other)), None);
    assert_eq!(known.mode_holds(Some(window), Some(&wrong_raw)), None);
    assert_eq!(known.price([i128::MAX, 0, 0, 0, 0, 0]), None);
    let uniform = known.uniform_holds(Some(window)).unwrap();
    assert_eq!(price_counts([uniform], [i128::MAX]), None);
    assert_eq!(known.price(fees), Some(9));

    let short = Binding { count: 1, ..bound };
    let late = Binding {
        first_tick: 2,
        count: 1,
        ..bound
    };
    let left = ModeBlock::capture(short, &[row(0, MODES[0])]).unwrap();
    let right = ModeBlock::capture(late, &[row(2, MODES[1])]).unwrap();
    assert!(left.join(&right).is_none());
    assert!(left.seal(bound).is_none());
    assert!(ModeBlock::capture(short, &[row(1, MODES[0])]).is_err());
    assert!(ModeBlock::capture(short, &[]).is_err());
}
