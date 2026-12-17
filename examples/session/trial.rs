use super::*;
use std::time::Instant;

// Wire grammar: all records have a presence bit. The model stream additionally
// sends a change bit and a two-bit ID on change (0=literal); raw is i64, delta
// and model residual are signed zigzag+1 Elias gamma. No padded bits reused.
#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    n: usize,
}
impl Bits {
    fn put(&mut self, x: u128, n: usize) {
        for b in (0..n).rev() {
            if self.n.is_multiple_of(8) {
                self.bytes.push(0);
            }
            let last = self.bytes.last_mut().unwrap();
            *last |= (((x >> b) & 1) as u8) << (7 - self.n % 8);
            self.n += 1;
        }
    }
    fn signed(&mut self, x: i128) {
        let z = 2 * x.unsigned_abs() + 1 - u128::from(x < 0);
        let k = z.ilog2() as usize;
        self.put(0, k);
        self.put(z, k + 1);
    }
    fn get(&self, pos: &mut usize, n: usize) -> u128 {
        (0..n).fold(0, |a, _| {
            assert!(*pos < self.n);
            let b = (self.bytes[*pos / 8] >> (7 - *pos % 8)) & 1;
            *pos += 1;
            2 * a + u128::from(b)
        })
    }
    fn read_signed(&self, pos: &mut usize) -> i128 {
        let mut k = 0;
        while self.get(pos, 1) == 0 {
            k += 1;
        }
        let z = (1u128 << k) + self.get(pos, k) - 1;
        if z.is_multiple_of(2) {
            (z / 2) as i128
        } else {
            -((z / 2 + 1) as i128)
        }
    }
}
fn verify(stream: &Bits, data: &[Option<i64>], kind: usize) {
    let (mut pos, mut id) = (0, 0);
    let mut window = [0; 2];
    let mut len = 0;
    for &want in data {
        let present = stream.get(&mut pos, 1) != 0;
        if kind == 0 && stream.get(&mut pos, 1) != 0 {
            id = stream.get(&mut pos, 2) as usize;
        }
        let h = &window[2 - len..];
        let got = present.then(|| match kind {
            1 => stream.get(&mut pos, 64) as i64,
            _ => {
                let base = if kind == 2 {
                    h.last().copied().unwrap_or(0)
                } else {
                    id.checked_sub(1).map_or(0, |m| project(m, h).unwrap())
                };
                i64::try_from(i128::from(base) + stream.read_signed(&mut pos)).unwrap()
            }
        });
        assert_eq!(got, want);
        if let Some(v) = got {
            window = [window[1], v];
            len = (len + 1).min(2);
        } else {
            len = 0;
        }
    }
    assert_eq!(pos, stream.n);
}
#[derive(Debug, Default)]
pub(super) struct Score {
    loss: [u64; 3],
    abstain: [usize; 3],
    present: usize,
    bits: [usize; 3],
    lag: Vec<Option<usize>>,
}
#[path = "seattle.rs"]
pub(super) mod seattle;
impl Score {
    /// Bill for declining every scored target.
    fn withhold(&self) -> u64 {
        self.present as u64 * cost(None, 0)
    }
    /// Forecast skill and the coding verdict both beat every control. Skill must
    /// also beat declining every target; with no scored target it cannot.
    fn dual_win(&self) -> bool {
        self.loss[0] < self.loss[1].min(self.loss[2]).min(self.withhold())
            && self.bits[0] < self.bits[1].min(self.bits[2])
    }
}
pub(super) fn score(
    meter: Meter<'_>,
    data: &[Option<i64>],
    switches: &[(usize, usize)],
    print: bool,
) -> Score {
    score_observing(meter, data, switches, print, |_, _, _| {})
}

fn score_observing(
    meter: Meter<'_>,
    data: &[Option<i64>],
    switches: &[(usize, usize)],
    print: bool,
    mut observe: impl FnMut(&[Option<i64>], &Forecast, Option<i64>),
) -> Score {
    assert!(data.len() <= LIMIT);
    let mut s = Session::new(meter);
    let mut streams: [Bits; 3] = std::array::from_fn(|_| Bits::default());
    let mut bill = Score {
        lag: vec![None; switches.len()],
        ..Default::default()
    };
    let mut id = 0;
    for (i, &value) in data.iter().enumerate() {
        let f = s.forecast();
        observe(&data[..i], &f, value);
        let new = f.model.map_or(0, |m| m + 1);
        for bits in &mut streams {
            bits.put(u128::from(value.is_some()), 1);
        }
        streams[0].put(u128::from(new != id), 1);
        if new != id {
            streams[0].put(new as u128, 2);
            id = new;
        }
        if let Some(v) = value {
            streams[0].signed(i128::from(v) - i128::from(f.value.unwrap_or(0)));
            streams[1].put(v as u64 as u128, 64);
            streams[2].signed(i128::from(v) - i128::from(f.persistence.unwrap_or(0)));
            if i >= 16 {
                bill.present += 1;
                for (k, p) in [f.value, f.persistence, f.adaptive].into_iter().enumerate() {
                    bill.loss[k] += cost(p, v);
                    bill.abstain[k] += usize::from(p.is_none());
                }
            }
            for (k, &(start, law)) in switches.iter().enumerate() {
                if i >= start
                    && i < switches.get(k + 1).map_or(data.len(), |q| q.0)
                    && bill.lag[k].is_none()
                    && f.model == Some(law)
                    && f.value == Some(v)
                {
                    bill.lag[k] = Some(i - start);
                }
            }
        }
        s.push(Sample {
            meter,
            tick: i * meter.span,
            value,
        })
        .unwrap();
    }
    // Common envelope: format + mode (2 bytes), count and span (2 bytes each),
    // three u16-length-prefixed UTF-8 labels. Version fixes signed i64 quantum=1.
    let header = 12 + meter.source.len() + meter.unit.len() + meter.cadence.len();
    for (k, bits) in streams.iter().enumerate() {
        verify(bits, data, k);
        bill.bits[k] = 8 * (header + bits.bytes.len());
    }
    if print {
        let mut timer = Session::new(meter);
        let t = Instant::now();
        for (i, &value) in data.iter().enumerate() {
            std::hint::black_box(timer.forecast());
            timer
                .push(Sample {
                    meter,
                    tick: i * meter.span,
                    value,
                })
                .unwrap();
        }
        let elapsed = t.elapsed();
        println!(
            "{} span={} rows={} scored={} loss(M/persist/adapt)={:?} withhold={} abstentions={:?} coverage={}/{} bits(M/raw/delta)={:?} lag={:?} dual_win={} throughput={:.0} slots/s",
            meter.source,
            meter.span,
            data.len(),
            bill.present,
            bill.loss,
            bill.withhold(),
            bill.abstain,
            bill.present - bill.abstain[0],
            bill.present,
            bill.bits,
            bill.lag,
            bill.dual_win(),
            data.len() as f64 / elapsed.as_secs_f64()
        );
    }
    bill
}
fn measured(m: Meter<'_>, xs: &[i64], sw: &[(usize, usize)]) -> Score {
    score(
        m,
        &xs.iter().copied().map(Some).collect::<Vec<_>>(),
        sw,
        true,
    )
}
pub(super) fn run() {
    let meter = |source| Meter {
        source,
        unit: "counts",
        cadence: "slot",
        span: 1,
    };
    let alternating: Vec<_> = (0..96).map(|i| if i % 2 == 0 { 5 } else { -5 }).collect();
    measured(meter("alternating"), &alternating, &[]);
    let mut changed = alternating.clone();
    changed[32..64].fill(2);
    measured(meter("switch-return"), &changed, &[(32, 0), (64, 1)]);
    let off: Vec<_> = (0..96).map(|i| [3, -2, 8, 1, -1][i % 5]).collect();
    measured(meter("off-bank"), &off, &[]);
    let mut missing = vec![Some(0); 96];
    missing[35] = None;
    score(meter("gap"), &missing, &[], true);
    let mut wide = vec![Some(i64::MIN); 96];
    wide[20..23].copy_from_slice(&[Some(i64::MAX - 2), Some(i64::MAX - 1), Some(i64::MAX)]);
    score(meter("wide"), &wide, &[], true);
    let mut state = 17u64;
    let mut random = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state >> 32
    };
    let mut x = 0i64;
    let colored: Vec<_> = (0..96)
        .map(|_| {
            x = x / 2 + (random() % 17) as i64 - 8;
            x
        })
        .collect();
    measured(meter("colored"), &colored, &[]);
    let mut shuffled = alternating;
    for i in (1..shuffled.len()).rev() {
        shuffled.swap(i, random() as usize % (i + 1));
    }
    measured(meter("shuffle"), &shuffled, &[]);
    super::probe::replay();
    println!(
        "Memory per reader: {} inline bytes plus rank's fixed 3 laws (8 coefficients), 3x3 divisor table, 8-count window and 3 fit slots with vector overhead. Codec, fixtures and oracle are replay-only.",
        std::mem::size_of::<Session>()
    );
}

#[test]
fn periodic_suffixes_separate_phases_only_at_the_finer_stride() {
    let periodic = [[0, 0, 1, 1]];
    let constants = [[0; 4], [1; 4]];
    let count = |word: &[i64; 4], phase: usize, lag: usize| word[(phase + 4 - lag % 4) % 4];
    let candidates = |family: &[[i64; 4]], samples: &[i64], stride| {
        let mut mask = 0u8;
        for word in family {
            for phase in 0..4 {
                if samples
                    .iter()
                    .enumerate()
                    .all(|(j, &x)| count(word, phase, j * stride) == x)
                {
                    mask |= 1 << word[(phase + 1) % 4];
                }
            }
        }
        mask
    };
    for phase in 0..4 {
        for (stride, words) in [(1, 1), (1, 2), (2, 2), (2, 4), (4, 2), (4, 4)] {
            let samples: Vec<_> = (0..words)
                .map(|j| count(&periodic[0], phase, j * stride))
                .collect();
            let forecast = candidates(&periodic, &samples, stride);
            let next = periodic[0][(phase + 1) % 4];
            assert_eq!(
                forecast,
                if (stride, words) == (1, 2) {
                    1 << next
                } else {
                    0b11
                }
            );
        }
    }
    assert_eq!(candidates(&constants, &[], 1), 0b11);
    for level in [0, 1] {
        assert_eq!(candidates(&constants, &[level], 4), 1 << level);
    }
}

#[test]
fn branched_session_forecasts_before_each_receipt() {
    let prefix = [Some(1); 26]
        .into_iter()
        .chain([2, 2, 3, 3, 4, 4].map(Some));
    let suffixes = [
        [Some(4); 6],
        [5, 6, 7, 8, 9, 10].map(Some),
        [3, 2, 0, 0, 0, 0].map(Some),
        [None; 6],
        [None, None, Some(7), Some(8), Some(9), Some(10)],
    ];
    for span in [1, 2] {
        let meter = Meter {
            source: "branched demand",
            unit: "jobs",
            cadence: "tick",
            span,
        };
        let boundary = 32 / span;
        let mut issued_on_prefix = Vec::new();
        for (arm, suffix) in suffixes.into_iter().enumerate() {
            let primitive: Vec<_> = prefix.clone().chain(suffix).collect();
            let totals: Vec<_> = primitive
                .chunks_exact(span)
                .map(|chunk| chunk.iter().copied().sum::<Option<i64>>())
                .collect();
            let frozen = totals[boundary - 1];
            let mut loss = [0; 5];
            let mut measured = 0;
            score_observing(meter, &totals, &[], false, |past, issued, actual| {
                let i = past.len();
                if i <= boundary {
                    if arm == 0 {
                        issued_on_prefix.push(issued.clone());
                    } else {
                        assert_eq!(issued, &issued_on_prefix[i]);
                    }
                }
                if arm == 4 && i == boundary + 2 / span {
                    assert_eq!((issued.value, issued.persistence), (None, None));
                }
                if arm == 2 && i + 1 == totals.len() {
                    assert_eq!(issued.persistence, Some(0));
                }
                let Some(actual) = actual.filter(|_| i >= boundary) else {
                    return;
                };
                measured += 1;
                let fixed_mean = |width| {
                    let window = past.get(i.checked_sub(width)?..)?;
                    Some(window.iter().copied().sum::<Option<i64>>()? / width as i64)
                };
                for (bill, point) in loss.iter_mut().zip([
                    issued.persistence,
                    fixed_mean(2),
                    fixed_mean(4),
                    frozen,
                    None,
                ]) {
                    *bill += cost(point, actual);
                }
            });
            let expected = match (arm, span) {
                (0, 1) => [0, 0, 2, 0, 48],
                (0, 2) => [0, 1, 6, 0, 24],
                (1, 1) => [6, 11, 16, 21, 48],
                (1, 2) => [11, 16, 23, 21, 24],
                (2, 1) => [4, 5, 7, 19, 48],
                (2, 2) => [8, 10, 9, 19, 24],
                (3, _) => [0; 5],
                (4, 1) => [11, 20, 32, 18, 32],
                (4, 2) => [12, 16, 16, 18, 16],
                _ => unreachable!(),
            };
            assert_eq!(loss, expected);
            assert_eq!(measured, [6, 6, 6, 0, 4][arm] / span);
        }

        let mut old = Session::new(meter);
        old.push(Sample {
            meter,
            tick: 0,
            value: Some(0),
        })
        .unwrap();
        let changed = Meter {
            source: "replacement meter",
            ..meter
        };
        assert_eq!(
            old.push(Sample {
                meter: changed,
                tick: span,
                value: Some(4),
            }),
            Err("wrong source, units, scale or tick")
        );
        assert_eq!(old.forecast().persistence, Some(0));
        assert_eq!(Session::new(changed).forecast().persistence, None);
    }
}

#[test]
fn causal_codec_handles_extremes_and_return() {
    let m = Meter {
        source: "trial",
        unit: "count",
        cadence: "slot",
        span: 1,
    };
    let mut x = (0..96)
        .map(|i| Some(if i % 2 == 0 { 2 } else { -2 }))
        .collect::<Vec<_>>();
    x[32..64].fill(Some(9));
    let s = score(m, &x, &[(32, 0), (64, 1)], false);
    assert_eq!(s.lag, [Some(8), Some(8)]);
    assert!(s.bits[0] < s.bits[1]);
    x[3..8].copy_from_slice(&[
        Some(i64::MIN),
        Some(i64::MAX),
        None,
        Some(0),
        Some(i64::MIN),
    ]);
    let paid = score(m, &x, &[], false);
    assert_eq!(paid.present, 80);
}

#[test]
fn rank_counts_only_shared_targets_since_the_last_gap() {
    let meter = Meter {
        source: "rank",
        unit: "count",
        cadence: "slot",
        span: 1,
    };
    let mut s = Session::new(meter);
    assert_eq!(s.rank_history().0, 0);
    let observations = [Some(0); 9].into_iter().chain([None, Some(0)]);
    for (value, compared) in observations.zip([0, 0, 1, 2, 3, 4, 5, 6, 6, 0, 0]) {
        s.push(Sample {
            meter,
            tick: s.next,
            value,
        })
        .unwrap();
        assert_eq!(s.rank_history(), (compared, [(0, 0), (0, 1), (0, 2)]));
    }
}

#[test]
fn a_gap_restarts_forecasts_without_restarting_the_meter_or_bill() {
    let meter = Meter {
        source: "gap",
        unit: "count",
        cadence: "minute",
        span: 3,
    };
    let mut resumed = Session::new(meter);
    let mut rows = [Some(9); 19];
    rows[16..].copy_from_slice(&[Some(10), None, Some(0)]);
    let push = |s: &mut Session<'_>, value| {
        s.push(Sample {
            meter,
            tick: s.next,
            value,
        })
        .unwrap();
    };
    for &value in &rows[..17] {
        push(&mut resumed, value);
    }
    assert_eq!(resumed.forecast().persistence, Some(10));
    let mut other = Session::new(meter);
    for value in [None; 15].into_iter().chain([Some(20), Some(10)]) {
        push(&mut other, value);
    }
    let mut zero = Session::new(meter);
    for &value in &rows[..17] {
        push(&mut zero, value);
    }
    push(&mut other, Some(0));
    push(&mut zero, Some(0));
    assert_eq!(other.forecast().adaptive, Some(-10));
    assert_eq!(zero.forecast().adaptive, Some(0));
    push(&mut other, None);
    push(&mut zero, None);
    for value in [
        Some(1),
        Some(2),
        Some(4),
        Some(0),
        Some(i64::MIN),
        Some(i64::MAX),
        None,
        Some(5),
        Some(5),
        Some(5),
    ] {
        assert_eq!(other.next, zero.next);
        assert_eq!(other.forecast(), zero.forecast());
        assert_eq!(other.rank_history(), zero.rank_history());
        push(&mut other, value);
        push(&mut zero, value);
    }
    assert_eq!(other.forecast(), zero.forecast());

    push(&mut resumed, None);
    assert_eq!(resumed.next, 18 * meter.span);
    for (identity, tick) in [
        (meter, 17 * meter.span),
        (Meter { span: 1, ..meter }, 18 * meter.span),
    ] {
        assert_eq!(
            resumed.push(Sample {
                meter: identity,
                tick,
                value: Some(99),
            }),
            Err("wrong source, units, scale or tick")
        );
    }
    let mut fresh = Session::new(meter);
    assert_eq!(resumed.forecast(), fresh.forecast());
    for _ in 0..9 {
        push(&mut resumed, Some(0));
        push(&mut fresh, Some(0));
        assert_eq!(resumed.forecast(), fresh.forecast());
        assert_eq!(resumed.forecast().persistence, Some(0));
    }
    let before = score(meter, &rows[..17], &[], false);
    let after = score(meter, &rows, &[], false);
    assert_eq!(before.loss, [1; 3]);
    assert_eq!(after.loss, [9; 3]);
    assert_eq!((before.present, after.present), (1, 2));
}
#[test]
fn a_win_needs_issued_forecasts_that_beat_declining() {
    let m = Meter {
        source: "win",
        unit: "count",
        cadence: "slot",
        span: 1,
    };
    // Thue-Morse at height 17: no bank law fits, so the model declines every
    // target. Declining still undercuts persistence, and the literal residuals
    // code smaller than deltas.
    let declined: Vec<_> = (0..96u32)
        .map(|i| Some(17 * i64::from(i.count_ones() % 2)))
        .collect();
    let s = score(m, &declined, &[], false);
    assert_eq!(s.abstain[0], s.present);
    assert_eq!(s.loss[0], s.withhold());
    assert!(s.loss[0] < s.loss[1].min(s.loss[2]) && s.bits[0] < s.bits[1].min(s.bits[2]));
    assert!(!s.dual_win());
    let alternating: Vec<_> = (0..96)
        .map(|i| Some(if i % 2 == 0 { 5 } else { -5 }))
        .collect();
    let s = score(m, &alternating, &[], false);
    assert_eq!(s.abstain[0], 0);
    assert!(s.loss[0] < s.loss[1].min(s.loss[2]).min(s.withhold()));
    assert!(s.bits[0] < s.bits[1].min(s.bits[2]));
    assert!(s.dual_win());
}
