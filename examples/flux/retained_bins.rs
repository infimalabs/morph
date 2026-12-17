//! Post-expiry queries on one sealed 256-tick epoch. No raw samples in either reader.
const N: usize = 256;

#[derive(Default)]
struct Bounds {
    peak: [usize; 2],
    sum: [usize; 2],
    reads: usize,
}

impl Bounds {
    fn part(&mut self, len: usize, take: usize, lo: u8, hi: u8, sum: Option<usize>) {
        let (lo, hi) = (lo as usize, hi as usize);
        let (mut min, mut max) = (take * lo, take * hi);
        if let Some(s) = sum {
            min = min.max(s.saturating_sub((len - take) * hi));
            max = max.min(s - (len - take) * lo);
        }
        self.sum[0] += min;
        self.sum[1] += max;
        self.peak[0] = self.peak[0].max(if take == len { hi } else { min.div_ceil(take) });
        self.peak[1] = self.peak[1].max(hi.min(max - (take - 1) * lo));
    }
}

// Four header bytes: little-endian epoch ID, layout (0=equal,1=double,
// 2..6=delay,7=pyramid), record count. All other coordinates are implicit
// except each nonuniform bin's exclusive end. These are actual payload bytes.
fn seal(samples: &[u8; N], layout: u8, cap: usize) -> (Vec<u8>, usize) {
    let mut bytes = vec![0, 0, layout, 0];
    let mut updates = 0;
    if layout == 7 {
        let nodes = ((cap - 4) / 2 - 1) | 1; // largest complete sibling pairs fitting the cap
        bytes[3] = nodes as u8;
        for _ in 0..nodes {
            bytes.extend([u8::MAX, 0]);
        }
        for (t, &v) in samples.iter().enumerate() {
            let (mut idx, mut a, mut b) = (0, 0, N);
            loop {
                let k = 4 + 2 * idx;
                bytes[k] = bytes[k].min(v);
                bytes[k + 1] = bytes[k + 1].max(v);
                updates += 1;
                if 2 * idx + 1 >= nodes {
                    break;
                }
                let mid = (a + b) / 2;
                idx = 2 * idx + 1 + usize::from(t >= mid);
                if t < mid {
                    b = mid;
                } else {
                    a = mid;
                }
            }
        }
    } else {
        let bins = (cap - 4) / 6;
        bytes[3] = bins as u8;
        let mut weights = vec![1; bins]; // youngest first; initial m weights are one
        for i in 1..bins {
            weights[i] = match layout {
                0 => 1,
                1 => 2 * weights[i - 1],
                m if i >= m as usize => weights[i - 1] + weights[i - m as usize],
                _ => 1,
            };
        }
        let total: usize = weights.iter().sum();
        let (mut prefix, mut start) = (0, 0);
        for (i, w) in weights.into_iter().rev().enumerate() {
            prefix += w;
            let end = i + 1 + (N - bins) * prefix / total; // one tick minimum plus proportional shares
            let (mut sum, mut lo, mut hi) = (0u16, u8::MAX, 0);
            for &v in &samples[start..end] {
                sum += u16::from(v);
                lo = lo.min(v);
                hi = hi.max(v);
                updates += 1;
            }
            bytes.extend((end as u16).to_le_bytes());
            bytes.extend(sum.to_le_bytes());
            bytes.extend([lo, hi]);
            start = end;
        }
    }
    assert!(bytes.len() <= cap);
    (bytes, updates)
}

fn read(bytes: &[u8], q: (usize, usize)) -> Bounds {
    fn visit(bytes: &[u8], idx: usize, a: usize, b: usize, q: (usize, usize), out: &mut Bounds) {
        let take = b.min(q.1).saturating_sub(a.max(q.0));
        if take == 0 {
            return;
        }
        let k = 4 + 2 * idx;
        let (lo, hi) = (bytes[k], bytes[k + 1]);
        out.reads += 1;
        if lo == hi || 2 * idx + 1 >= usize::from(bytes[3]) {
            out.part(b - a, take, lo, hi, None);
        } else {
            let mid = (a + b) / 2;
            visit(bytes, 2 * idx + 1, a, mid, q, out);
            visit(bytes, 2 * idx + 2, mid, b, q, out);
        }
    }
    let mut out = Bounds::default();
    if bytes[2] == 7 {
        visit(bytes, 0, 0, N, q, &mut out);
    } else {
        let mut a = 0;
        for record in bytes[4..].chunks_exact(6) {
            out.reads += 1;
            let b = u16::from_le_bytes([record[0], record[1]]) as usize;
            let take = b.min(q.1).saturating_sub(a.max(q.0));
            if take > 0 {
                out.part(
                    b - a,
                    take,
                    record[4],
                    record[5],
                    Some(u16::from_le_bytes([record[2], record[3]]) as usize),
                );
            }
            if b >= q.1 {
                break;
            }
            a = b;
        }
    }
    out
}

#[test]
fn retained_peaks_and_rates() {
    for cap in [52, 100] {
        for layout in 0..=7 {
            let (mut resolved, mut reads, mut updates) = ([0; 2], 0, 0);
            for field in 0..3 {
                let samples = std::array::from_fn(|t| match field {
                    0 => 4,
                    1 if (76..119).contains(&t) => 12,
                    2 if t == 99 => 144,
                    _ => 2,
                });
                let (bytes, work) = seal(&samples, layout, cap);
                updates += work;
                for (a, b) in [
                    (0, 64),
                    (64, 128),
                    (96, 112),
                    (96, 99),
                    (99, 100),
                    (115, 131),
                    (91, 107),
                    (120, 136),
                    (192, 256),
                ] {
                    let bounds = read(&bytes, (a, b));
                    reads += bounds.reads;
                    let slice = &samples[a..b]; // independent raw scorer only
                    let truth = [
                        usize::from(*slice.iter().max().unwrap()),
                        slice.iter().map(|&v| usize::from(v)).sum(),
                    ];
                    for (i, (range, cut)) in [(bounds.peak, 8), (bounds.sum, 6 * (b - a))]
                        .into_iter()
                        .enumerate()
                    {
                        assert!(range[0] <= truth[i] && truth[i] <= range[1]);
                        if range[0] > cut || range[1] <= cut {
                            assert_eq!(range[0] > cut, truth[i] > cut);
                            resolved[i] += 1;
                        }
                    }
                }
            }
            println!(
                "cap {cap} layout {layout}: peak {}/27 rate {}/27, updates {updates}, reads {reads}",
                resolved[0], resolved[1]
            );
        }
    }
}
