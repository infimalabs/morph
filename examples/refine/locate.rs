//! Probe contiguous Morton ranges without giving a policy the raster or the scorer.
use super::{priced, summarize};
use crate::probe_share::{Costs, branch_masses, halving, share_rule};
use std::cmp::{Ordering, Reverse};
use std::ops::Range;

const SIDE: usize = 8;
const N: usize = SIDE * SIDE;
const MARK: u8 = 255;
const ENERGY: usize = MARK as usize * MARK as usize;
const PRICES: [usize; 3] = [0, 128, 1024];
const TARIFFS: [(usize, usize); 4] = [(1, 1), (1, 2), (2, 3), (1, 3)];

#[derive(Clone, Copy, Debug)]
enum Backend {
    Region,
    Scan,
}

struct Probe<'a> {
    pix: &'a [u8],
    backend: Backend,
    costs: Costs,
    credits: usize,
    points: usize,
}

impl Probe<'_> {
    fn point(&mut self, i: usize) -> u8 {
        self.points += 1;
        self.credits += 1;
        self.pix[i]
    }

    fn detail(&mut self, region: Range<usize>) -> bool {
        let found = match self.backend {
            // This arm assumes a sensor with a native region answer, not cheap software scanning.
            Backend::Region => self.pix[region].contains(&MARK),
            Backend::Scan => region.into_iter().any(|i| self.point(i) == MARK),
        };
        self.credits += if found {
            self.costs.dear
        } else {
            self.costs.cheap
        };
        found
    }

    fn max_points(&self, n: usize) -> usize {
        match self.backend {
            Backend::Region => 0,
            Backend::Scan => n,
        }
    }
}

fn cut(costs: Costs) -> impl Fn(usize) -> usize {
    let rounded = share_rule(branch_masses(costs));
    move |n| {
        if costs.cheap == costs.dear {
            halving(n)
        } else {
            rounded(n)
        }
    }
}

/// For one known mark, the conditional-mean reconstruction has error E(1−1/n).
/// A read guarantees a positive net one-step gain only if both possible answers pay.
fn locate(
    probe: &mut Probe<'_>,
    n: usize,
    price: usize,
    cheap_len: &impl Fn(usize) -> usize,
) -> Range<usize> {
    let mut region = 0..n;
    while region.len() > 1 {
        let n = region.len();
        let cheap = cheap_len(n);
        let scan = probe.max_points(n - cheap);
        let pays = |kept, tariff| ENERGY * (n - kept) > price * (tariff + scan) * n * kept;
        if !pays(cheap, probe.costs.cheap) || !pays(n - cheap, probe.costs.dear) {
            break;
        }
        let middle = region.start + cheap;
        if probe.detail(middle..region.end) {
            region.start = middle;
        } else {
            region.end = middle;
        }
    }
    region
}

/// Independent oracle: try every cut at every finite size, not just the root share.
fn minimax(costs: Costs) -> [usize; N + 1] {
    let mut worst = [0; N + 1];
    for n in 2..=N {
        worst[n] = (1..n)
            .map(|k| (costs.cheap + worst[k]).max(costs.dear + worst[n - k]))
            .min()
            .unwrap();
    }
    worst
}

fn exact_worst(n: usize, costs: Costs, cheap_len: &impl Fn(usize) -> usize) -> usize {
    (0..n)
        .map(|mark| {
            let mut pixels = [0; N];
            pixels[mark] = MARK;
            let mut p = Probe {
                pix: &pixels,
                backend: Backend::Region,
                costs,
                credits: 0,
                points: 0,
            };
            assert_eq!(locate(&mut p, n, 0, cheap_len), mark..mark + 1);
            p.credits
        })
        .max()
        .unwrap()
}

fn row_major(i: usize) -> usize {
    ((i & 1) | (i >> 1 & 2) | (i >> 2 & 4)) + SIDE * ((i >> 1 & 1) | (i >> 2 & 2) | (i >> 3 & 4))
}

#[derive(Default)]
struct Bill {
    credits: usize,
    points: usize,
    error: f64,
    worst_error: f64,
    total: f64,
    bits: u64,
}

impl Bill {
    fn record(&mut self, probe: &Probe<'_>, error: f64, price: usize, bits: u64) {
        self.credits = self.credits.max(probe.credits);
        self.points = self.points.max(probe.points);
        self.error += error;
        self.worst_error = self.worst_error.max(error);
        self.total = self.total.max(error + (price * probe.credits) as f64);
        self.bits = self.bits.max(bits);
    }
}

fn single(costs: Costs, backend: Backend, price: usize, share: &impl Fn(usize) -> usize) {
    let mut bills: [Bill; 4] = std::array::from_fn(|_| Bill::default());
    for mark in 0..N {
        let mut pixels = [0; N];
        pixels[mark] = MARK;
        let sensor = || Probe {
            pix: &pixels,
            backend,
            costs,
            credits: 0,
            points: 0,
        };
        let mut p = sensor();
        let found = locate(&mut p, N, price, share);
        assert!(found.contains(&mark));
        bills[0].record(
            &p,
            ENERGY as f64 * (1.0 - 1.0 / found.len() as f64),
            price,
            0,
        );
        let mut p = sensor();
        let found = locate(&mut p, N, price, &halving);
        assert!(found.contains(&mark));
        bills[1].record(
            &p,
            ENERGY as f64 * (1.0 - 1.0 / found.len() as f64),
            price,
            0,
        );
        let mut p = sensor();
        let mut raster = [0; N];
        for i in 0..N {
            raster[row_major(i)] = p.point(i);
        }
        // Same paid copy supplies both read-every-pixel arms; neither has prior pixels.
        let (cut, _) = priced::priced(&summarize(&raster, SIDE), price as u64, N);
        bills[2].record(&p, cut.distortion as f64, price, cut.bits);
        bills[3].record(&p, 0.0, price, (8 * N) as u64);
    }
    for (name, bill) in ["share", "halving", "priced quadrants", "full raster"]
        .into_iter()
        .zip(bills)
    {
        println!(
            "{backend:?} {}:{} price {price} {name}: maximum credits {} points {} distortion {:.1}, mean distortion {:.1}, maximum read-priced bill {:.1}; codec bits {}",
            costs.cheap,
            costs.dear,
            bill.credits,
            bill.points,
            bill.worst_error,
            bill.error / N as f64,
            bill.total,
            bill.bits
        );
    }
}

#[derive(Debug)]
struct Region {
    sites: Range<usize>,
    present: bool,
}

impl Region {
    fn offer(&self, probe: &Probe<'_>, share: &impl Fn(usize) -> usize) -> (usize, usize) {
        let n = self.sites.len();
        let query_len = if self.present { n - share(n) } else { n };
        (query_len, probe.max_points(query_len) + probe.costs.dear)
    }
}

/// Nonempty root; an unknown sibling has to earn its own probe. Zero-fill all unresolved sites.
fn explore(
    probe: &mut Probe<'_>,
    n: usize,
    cap: usize,
    price: usize,
    share: &impl Fn(usize) -> usize,
) -> (u64, Vec<Region>) {
    let mut paint = 0u64;
    let mut live = vec![Region {
        sites: 0..n,
        present: true,
    }];
    loop {
        // A positive singleton already certifies its pixel, without another acquisition.
        live.retain(|region| {
            if region.present && region.sites.len() == 1 {
                paint |= 1 << region.sites.start;
                false
            } else {
                true
            }
        });
        let choice = live
            .iter()
            .enumerate()
            .filter_map(|(i, region)| {
                let (n, cost) = region.offer(probe, share);
                let ceiling = n * ENERGY;
                (cost <= cap - probe.credits && price * cost < ceiling)
                    .then_some((i, ceiling, cost))
            })
            .max_by(|&(i, a, c), &(j, b, d)| {
                (a * d).cmp(&(b * c)).then_with(|| {
                    let key = |k: usize| (live[k].present, Reverse(live[k].sites.start));
                    key(i).cmp(&key(j))
                })
            });
        let Some((i, _, _)) = choice else { break };
        let Region { mut sites, present } = live.swap_remove(i);
        if present {
            let mid = sites.start + share(sites.len());
            let right = mid..sites.end;
            sites.end = mid;
            let found = probe.detail(right.clone());
            live.push(Region {
                sites,
                present: !found,
            });
            if found {
                live.push(Region {
                    sites: right,
                    present: true,
                });
            }
        } else if probe.detail(sites.clone()) {
            live.push(Region {
                sites,
                present: true,
            });
        }
    }
    (paint, live)
}

pub(super) fn run() {
    println!(
        "One known 255-valued mark, contiguous Morton ranges, one credit per pixel read. A region answer costs the declared tariff; scan adds every inspected pixel. No perimeter-only answers. Distortion is squared pixel error; encoding bits are separate."
    );
    for (cheap, dear) in TARIFFS {
        let costs = Costs { cheap, dear };
        let share = cut(costs);
        let oracle = minimax(costs);
        let mut excess = 0;
        for (n, &best) in oracle.iter().enumerate().skip(2) {
            excess = excess.max(exact_worst(n, costs, &share) - best);
        }
        println!(
            "{cheap}:{dear} cheap share {:.6}; worst excess over exact minimax, all positions at sizes 2..={N}: {excess}; at {N}: share {}, half {}, oracle {}",
            branch_masses(costs)[0],
            exact_worst(N, costs, &share),
            exact_worst(N, costs, &halving),
            oracle[N]
        );
        for backend in [Backend::Region, Backend::Scan] {
            for price in PRICES {
                single(costs, backend, price, &share);
            }
        }
    }
    let costs = Costs { cheap: 1, dear: 3 };
    let share = cut(costs);
    let mut pixels = [0; N];
    let planted = [3, 24, 25, 26, 59];
    for i in planted {
        pixels[i] = MARK;
    }
    for backend in [Backend::Region, Backend::Scan] {
        for (price, cap) in [(128, 24), (128, 128), (65536, 128)] {
            let mut p = Probe {
                pix: &pixels,
                backend,
                costs,
                credits: 0,
                points: 0,
            };
            let (paint, left) = explore(&mut p, N, cap, price, &share);
            let misses = |window: &Region| {
                planted
                    .into_iter()
                    .filter(|&i| window.sites.contains(&i))
                    .count()
            };
            let worst = left.iter().max_by(|a, b| match misses(a).cmp(&misses(b)) {
                Ordering::Equal => a.sites.len().cmp(&b.sites.len()),
                order => order,
            });
            println!(
                "siblings {backend:?}, price {price}, cap {cap}: credits {} point reads {} recovered {}/{} remaining regions {}, worst region {:?} missed {}",
                p.credits,
                p.points,
                paint.count_ones(),
                planted.len(),
                left.len(),
                worst.map(|r| r.sites.clone()),
                worst.map_or(0, misses)
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ideal_locator_matches_minimax_at_every_small_size_and_position() {
        for (cheap, dear) in TARIFFS {
            let costs = Costs { cheap, dear };
            let share = cut(costs);
            let oracle = minimax(costs);
            for (n, &best) in oracle.iter().enumerate().skip(2) {
                assert_eq!(exact_worst(n, costs, &share), best, "{cheap}:{dear}, n={n}");
                if cheap == dear {
                    assert_eq!(share(n), halving(n));
                }
            }
        }
    }

    #[test]
    fn an_empty_scan_pays_for_every_interior_pixel_and_ties_do_not_probe() {
        let costs = Costs { cheap: 1, dear: 3 };
        let mut pixels = [0; N];
        pixels[24] = MARK;
        let mut p = Probe {
            pix: &pixels,
            backend: Backend::Scan,
            costs,
            credits: 0,
            points: 0,
        };
        assert!(!p.detail(32..64));
        assert_eq!((p.points, p.credits), (32, 33));
        assert!(p.detail(16..32));
        assert_eq!((p.points, p.credits), (41, 45));
        let mut p = Probe {
            pix: &[0, MARK, 0, 0, 0],
            backend: Backend::Region,
            costs: Costs { cheap: 1, dear: 1 },
            credits: 0,
            points: 0,
        };
        assert_eq!(locate(&mut p, 5, 2 * ENERGY / 15, &halving), 0..5);
        assert_eq!(p.credits, 0);
    }

    #[test]
    fn exact_scan_can_cost_more_than_reading_every_pixel() {
        let costs = Costs { cheap: 1, dear: 3 };
        let mut pixels = [0; N];
        pixels[0] = MARK;
        let mut p = Probe {
            pix: &pixels,
            backend: Backend::Scan,
            costs,
            credits: 0,
            points: 0,
        };
        assert_eq!(locate(&mut p, N, 0, &cut(costs)), 0..1);
        assert_eq!(p.points, N - 1);
        assert!(p.credits > N);
    }

    #[test]
    fn sibling_probes_respect_the_shared_cap_and_never_paint_an_unproved_pixel() {
        let costs = Costs { cheap: 1, dear: 3 };
        let share = cut(costs);
        let mut pixels = [0; N];
        let marks = (1 << 3) | (1 << 26) | (1 << 59);
        for (i, v) in pixels.iter_mut().enumerate() {
            if marks & (1 << i) != 0 {
                *v = MARK;
            }
        }
        for backend in [Backend::Region, Backend::Scan] {
            for cap in [0, 24, 512] {
                let mut p = Probe {
                    pix: &pixels,
                    backend,
                    costs,
                    credits: 0,
                    points: 0,
                };
                let (paint, live) = explore(&mut p, N, cap, 0, &share);
                assert!(p.credits <= cap);
                assert_eq!(paint & !marks, 0);
                for i in 0..N {
                    if (marks & !paint) & (1 << i) != 0 {
                        assert_eq!(live.iter().filter(|r| r.sites.contains(&i)).count(), 1);
                    }
                }
                if cap == 512 {
                    assert_eq!(paint, marks);
                    assert!(live.is_empty());
                }
            }
        }
    }
}
