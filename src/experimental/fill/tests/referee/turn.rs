//! Measured replay: the turn of three sites read as two piles.
//!
//! The turn of `p`, `q` and `r` is the sign of
//! `q₀r₁ + r₀p₁ + p₀q₁ − q₁r₀ − r₁p₀ − p₁q₀`: six products of two
//! coordinates, each counted for or against by its place and its factors'
//! signs. Nothing is subtracted, so the sign is which pile is larger. It
//! is read here three ways, beside the referee's whole numbers and the
//! flat reader's rounded cross product:
//!
//! - on whole-number addresses, each pile one unsigned number of 128 bits;
//! - on the dots as given, each product a whole count below `2¹⁰⁶` and a
//!   power of two, the piles lined up and compared 120 bits at a time
//!   from the top;
//! - as two rounded piles, the sign called only where they stand further
//!   apart than they round.
//!
//! `docs/research/orientation.md` says what the printed figures show.

use super::super::centers;
use super::super::curved::crowded;
use super::{Sum, Whole, parts};
use crate::experimental::fill::disk::reader_turn as reader;
use crate::experimental::fill::hull::Neighbours;
use crate::experimental::fill::hull::turn::{as_given, products};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::hint::black_box;
use std::process::Command;
use std::string::String;
use std::{println, vec::Vec};

type Site = [f64; 2];

/// The referee's sign, another way: the sites in whole steps of the
/// finest among them, the rises of `q` and `r` from `p` as sums that only
/// grow, and one comparison of their two products.
fn judged([p, q, r]: [Site; 3]) -> Ordering {
    let split = [p, q, r].map(|site| site.map(|x| parts(x).expect("a finite site")));
    let step = (split.iter().flatten())
        .filter(|part| part.1 != 0)
        .map(|part| part.2)
        .min()
        .unwrap_or(0);
    let whole = |(negative, count, power): (bool, u64, i64)| {
        Sum::of(
            negative,
            Whole::of(count).raised((power - step).max(0) as u64),
        )
    };
    let [p, q, r] = split.map(|site| site.map(whole));
    let rise = |a: &[Sum; 2]| [a[0].less(&p[0]), a[1].less(&p[1])];
    let (u, v) = (rise(&q), rise(&r));
    u[0].times(&v[1]).against(&u[1].times(&v[0]))
}

/// Steps to one on the grid of whole-number addresses.
const STEPS: f64 = (1_u64 << 62) as f64;

/// The site's address in whole steps, where the grid holds it: no
/// coordinate over one and a half in size.
fn placed(site: Site) -> Option<[i64; 2]> {
    (site.iter().all(|x| x.abs() <= 1.5)).then(|| site.map(|x| (x * STEPS).round() as i64))
}

/// The turn on whole-number addresses. A coordinate is at most `1.5 × 2⁶²`
/// steps, a product at most `2.25 × 2¹²⁴`, and six of them are below
/// `2¹²⁸`: each pile is one number and the sign one comparison.
fn on_grid(p: [i64; 2], q: [i64; 2], r: [i64; 2]) -> Ordering {
    let mut piles = [0_u128; 2];
    for (against, [a, b]) in products(p, q, r) {
        let pile = usize::from(((a < 0) != (b < 0)) != against);
        piles[pile] += u128::from(a.unsigned_abs()) * u128::from(b.unsigned_abs());
    }
    piles[0].cmp(&piles[1])
}

/// The turn as two rounded piles, where they stand further apart than
/// they round. A product strays by `2⁻⁵³` of itself, or by half the least
/// step where it is too small to be a normal float. There are six
/// products, at most five additions to a pile, so to first order each
/// pile is within six such parts of itself and the two together within
/// three least steps. Eight parts of their total and eight least steps
/// cover that, the higher orders, and the rounding of the difference and
/// of the total. A product too large to be a float settles nothing.
fn rounded(p: Site, q: Site, r: Site) -> Option<Ordering> {
    let mut piles = [0.0_f64; 2];
    for (against, [a, b]) in products(p, q, r) {
        let product = a * b;
        piles[usize::from((product < 0.0) != against)] += product.abs();
    }
    let apart = piles[0] - piles[1];
    let rounding = 4.0 * f64::EPSILON * (piles[0] + piles[1]) + f64::from_bits(8);
    (apart.abs() > rounding).then_some(if apart > 0.0 { Greater } else { Less })
}

/// What the readings of many turns came to.
#[derive(Default)]
struct Tally {
    turns: usize,
    zeros: usize,
    /// Turns the dots as given settled in no window, one, two, and three
    /// or more.
    windows: [usize; 4],
    /// Exact zeros found past the first window.
    deep: usize,
    /// Turns the grid holds, and those whose sign there is not the sign of
    /// the dots as given.
    placed: usize,
    moved: usize,
    /// Signs the two rounded piles called, and those called wrongly.
    piles: [usize; 2],
    /// Signs the reader's first try took, those taken wrongly, and those
    /// it handed on that were the referee's already.
    reader: [usize; 3],
    sign_only: usize,
}

impl Tally {
    /// The referee's sign of three distinct sites, and its sign of their
    /// places on the grid where the grid holds them.
    fn referee(sites: [Site; 3]) -> Option<(Ordering, Option<Ordering>)> {
        let [a, b, c] = sites;
        if a == b || b == c || c == a {
            return None;
        }
        let exact = judged(sites);
        let grid = match sites.map(placed) {
            [Some(a), Some(b), Some(c)] => {
                let back = [a, b, c].map(|site| site.map(|steps| steps as f64 / STEPS));
                Some(if back == sites { exact } else { judged(back) })
            }
            _ => None,
        };
        Some((exact, grid))
    }

    /// Reads the turn about the first of three sites every way, holding
    /// each exact form to the referee and counting what the rounded ones
    /// call.
    fn turn(&mut self, [p, q, r]: [Site; 3], (exact, grid): (Ordering, Option<Ordering>)) {
        self.turns += 1;
        self.zeros += usize::from(exact == Equal);
        let (given, windows) = as_given(p, q, r);
        assert_eq!(given, exact, "{p:?} {q:?} {r:?} as given");
        self.windows[(windows as usize).min(3)] += 1;
        self.deep += usize::from(given == Equal && windows > 1);
        if let Some(grid) = grid {
            let [p, q, r] = [p, q, r].map(|site| placed(site).expect("held by the grid"));
            assert_eq!(on_grid(p, q, r), grid, "{p:?} {q:?} {r:?} on the grid");
            self.placed += 1;
            self.moved += usize::from(grid != exact);
        }
        if let Some(sign) = rounded(p, q, r) {
            self.piles[0] += 1;
            self.piles[1] += usize::from(sign != exact);
        }
        let (sign, taken) = reader(p, q, r);
        self.reader[usize::from(!taken) * 2] += usize::from(taken || sign == exact);
        self.reader[1] += usize::from(taken && sign != exact);
        if let Some(s) = crate::experimental::fill::hull::bounded_flat_turn([p, q, r]) {
            assert_eq!(
                s.partial_cmp(&0.),
                Some(exact),
                "sign-only {p:?} {q:?} {r:?}"
            );
            self.sign_only += 1;
        }
    }

    /// The turn about each of three sites.
    fn every(&mut self, sites: [Site; 3]) {
        if let Some(signs) = Self::referee(sites) {
            for [p, q, r] in [[0, 1, 2], [1, 2, 0], [2, 0, 1]] {
                self.turn([sites[p], sites[q], sites[r]], signs);
            }
        }
    }

    /// Every three sites of a layout.
    fn layout(&mut self, sites: &[Site]) {
        triples(sites, |sites| self.every(sites));
    }

    fn print(&self, what: &str) {
        let Self {
            turns,
            zeros,
            windows,
            deep,
            placed,
            moved,
            piles,
            reader,
            sign_only,
        } = self;
        println!("{what}: {turns} turns of three distinct sites, {zeros} exactly none");
        println!(
            "  the dots as given: every sign the referee's; {} need no window, {} one, {} two, {} three or more; {deep} exact zeros found past the first",
            windows[0], windows[1], windows[2], windows[3]
        );
        println!(
            "  whole-number addresses, 2^62 steps to one: {placed} turns held, every sign the referee's of the placed sites, {moved} not the sign of the dots as given"
        );
        println!(
            "  two rounded piles: {} settled, {} handed on, {} settled wrongly",
            piles[0],
            turns - piles[0],
            piles[1]
        );
        println!(
            "  the reader's rounded cross product: {} settled, {} handed on, {} settled wrongly; {} of those handed on had the referee's sign already",
            reader[0],
            turns - reader[0],
            reader[1],
            reader[2]
        );
        println!(
            "  with a sign-only bound: {} handed on, against {} with the quotient bound",
            turns - sign_only,
            turns - reader[0]
        );
    }
}

/// Gives `see` every three sites of a layout.
fn triples(sites: &[Site], mut see: impl FnMut([Site; 3])) {
    for (i, &a) in sites.iter().enumerate() {
        for (j, &b) in sites.iter().enumerate().skip(i + 1) {
            for &c in &sites[j + 1..] {
                see([a, b, c]);
            }
        }
    }
}

/// Gives `see` each of `count` seeded layouts of three sites at scattered
/// scales: on one line through the centre at three heights, the same with
/// one coordinate a float's step off, six unrelated coordinates, and
/// small whole numbers at one height.
fn scattered(count: usize, mut see: impl FnMut([Site; 3])) {
    let mut state = 0xD1B5_4A32_D192_ED03_u64;
    let mut word = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..count {
        let kind = word() % 4;
        let height =
            |word: u64, most: u64| 2.0_f64.powi((word % (2 * most + 1)) as i32 - most as i32);
        let mut sites = [[0.0; 2]; 3];
        if kind < 2 {
            let along = [0, 1].map(|_| ((word() >> 44) as f64 - 524_288.0) * 2.0 + 1.0);
            for site in &mut sites {
                let far = ((word() >> 35 | 1) as f64) * height(word(), 400);
                *site = along.map(|part| part * far);
            }
            if kind == 1 {
                let pick = word();
                let part = &mut sites[(pick % 3) as usize][(pick >> 2 & 1) as usize];
                *part = f64::from_bits(part.to_bits() ^ 1);
            }
        } else if kind == 2 {
            for part in sites.iter_mut().flatten() {
                let size = ((word() >> 11) as f64) * height(word(), 400);
                *part = if word() & 1 == 0 { size } else { -size };
            }
        } else {
            let unit = height(word(), 900);
            for part in sites.iter_mut().flatten() {
                *part = ((word() % 17) as f64 - 8.0) * unit;
            }
        }
        see(sites);
    }
}

/// 100,000 dealt golden dots and, if `twins`, beside every tenth a twin
/// one float's step along the first axis; with each dot's turns, one for
/// each face it closes with a neighbour and the next.
fn dealt(twins: bool) -> (Vec<Site>, Vec<[usize; 3]>) {
    let mut dots = centers(100_000);
    if twins {
        for i in (0..dots.len()).step_by(10) {
            let [x, y] = dots[i];
            dots.push([f64::from_bits(x.to_bits() + 1), y]);
        }
    }
    let near = Neighbours::flat(&dots);
    let mut turns = Vec::new();
    for i in 0..dots.len() {
        let (ring, lower) = near.fan(i);
        for (k, &q) in ring.iter().enumerate() {
            if lower[k] {
                turns.push([i, q, ring[(k + 1) % ring.len()]]);
            }
        }
    }
    (dots, turns)
}

fn strip_turns() -> Tally {
    let mut tally = Tally::default();
    for mut layout in super::super::four_site_strips() {
        for _ in 0..4 {
            tally.layout(&layout);
            layout = layout.map(|[x, y]| [-y, x]);
        }
    }
    tally
}

#[test]
fn four_site_strips_lose_half_the_turn_signs_on_the_grid() {
    let tally = strip_turns();
    assert_eq!((tally.turns, tally.zeros), (96, 12));
    assert_eq!((tally.placed, tally.moved), (96, 48));
    assert_eq!((tally.piles[1], tally.reader[1]), (0, 0));
}

/// Compare turns on the original dots and their grid addresses against
/// the referee. Count what the rounded piles and cross product settle.
#[test]
#[ignore = "measured: cargo test --release --features experimental --lib turns_read_as_two_piles -- --ignored --nocapture"]
fn turns_read_as_two_piles() {
    let mut wrong = 0;
    let mut close = |tally: Tally, what: &str| {
        tally.print(what);
        wrong += tally.piles[1];
    };

    let mut tally = Tally::default();
    crowded(600_000, |_, dots| tally.layout(dots));
    close(
        tally,
        "600,000 seeded crowded layouts of one to nine dots (6,936,588 quotient hand-offs at 3ed315e8)",
    );

    close(strip_turns(), "two four-site strips in four frames");

    let mut tally = Tally::default();
    scattered(400_000, |sites| tally.every(sites));
    close(
        tally,
        "400,000 seeded layouts of three sites at scattered scales",
    );

    for twins in [false, true] {
        let (dots, turns) = dealt(twins);
        let mut tally = Tally::default();
        for turn in turns {
            let sites = turn.map(|i| dots[i]);
            if let Some(signs) = Tally::referee(sites) {
                tally.turn(sites, signs);
            }
        }
        let what = if twins {
            "the same with 10,000 twins a float's step away, each dot's faces"
        } else {
            "100,000 dealt golden dots, each dot's faces"
        };
        close(tally, what);
    }
    assert_eq!(wrong, 0, "signs the two rounded piles called wrongly");
}

/// Reads each turn sixteen times, for counting what it costs beside the
/// pass that reads nothing.
fn sixteen<T: Copy>(turns: &[T], read: impl Fn(T) -> Option<Ordering>) {
    let mut sum = 0_i64;
    for _ in 0..16 {
        for &turn in turns {
            sum += match read(black_box(turn)) {
                Some(Greater) => 1,
                Some(Less) => -1,
                Some(Equal) | None => 0,
            };
        }
    }
    println!(
        "{} turns sixteen times, signs summing to {sum}",
        turns.len()
    );
}

/// One pass of a way of reading the dealt dots' turns with twins.
fn cost(read: impl Fn([Site; 3], [[i64; 2]; 3]) -> Option<Ordering>) {
    let (dots, turns) = dealt(true);
    let grid: Vec<[i64; 2]> = (dots.iter())
        .map(|&dot| placed(dot).expect("in the disk"))
        .collect();
    sixteen(&turns, |turn| {
        read(turn.map(|i| dots[i]), turn.map(|i| grid[i]))
    });
}

/// The turns of three distinct sites, about each, of the seeded crowded
/// layouts and those at scattered scales that the dots as given settle in
/// two windows, and in three or more: the turns a rounded first try is
/// most likely to hand on.
fn windowed() -> [Vec<[Site; 3]>; 2] {
    let mut sets = [Vec::new(), Vec::new()];
    let mut see = |[a, b, c]: [Site; 3]| {
        if a == b || b == c || c == a {
            return;
        }
        for turn @ [p, q, r] in [[a, b, c], [b, c, a], [c, a, b]] {
            let windows = as_given(p, q, r).1;
            if windows > 1 {
                sets[usize::from(windows > 2)].push(turn);
            }
        }
    };
    crowded(600_000, |_, dots| triples(dots, &mut see));
    scattered(400_000, see);
    sets
}

/// One pass of a way of reading the turns that need two windows, or with
/// `more` three or more.
fn windowed_cost(more: bool, read: impl Fn([Site; 3]) -> Option<Ordering>) {
    sixteen(&windowed()[usize::from(more)], read);
}

#[test]
#[ignore = "measured by turns_cost: reading no turn"]
fn turns_cost_none() {
    cost(|_, _| None);
}

#[test]
#[ignore = "measured by turns_cost: the reader's rounded cross product"]
fn turns_cost_reader() {
    cost(|[p, q, r], _| {
        let (sign, taken) = reader(p, q, r);
        taken.then_some(sign)
    });
}

#[test]
#[ignore = "measured by turns_cost: two rounded piles"]
fn turns_cost_rounded() {
    cost(|[p, q, r], _| rounded(p, q, r));
}

#[test]
#[ignore = "measured by turns_cost: two piles on whole-number addresses"]
fn turns_cost_on_grid() {
    cost(|_, [p, q, r]| Some(on_grid(p, q, r)));
}

#[test]
#[ignore = "measured by turns_cost: two piles on the dots as given"]
fn turns_cost_as_given() {
    cost(|[p, q, r], _| Some(as_given(p, q, r).0));
}

#[test]
#[ignore = "measured by turns_cost: reading no turn of two windows"]
fn turns_cost_two_none() {
    windowed_cost(false, |_| None);
}

#[test]
#[ignore = "measured by turns_cost: turns of two windows on the dots as given"]
fn turns_cost_two_as_given() {
    windowed_cost(false, |[p, q, r]| Some(as_given(p, q, r).0));
}

#[test]
#[ignore = "measured by turns_cost: reading no turn of three or more windows"]
fn turns_cost_three_none() {
    windowed_cost(true, |_| None);
}

#[test]
#[ignore = "measured by turns_cost: turns of three or more windows on the dots as given"]
fn turns_cost_three_as_given() {
    windowed_cost(true, |[p, q, r]| Some(as_given(p, q, r).0));
}

fn whole_turn(sites: [Site; 3]) -> Option<Ordering> {
    crate::experimental::fill::hull::whole_flat_turn(sites).partial_cmp(&0.)
}

#[test]
#[ignore = "measured by turns_cost: exact denominator sign only"]
fn turns_cost_whole() {
    cost(|sites, _| whole_turn(sites));
}

#[test]
#[ignore = "measured by turns_cost: exact denominator sign in two windows"]
fn turns_cost_two_whole() {
    windowed_cost(false, whole_turn);
}

#[test]
#[ignore = "measured by turns_cost: exact denominator sign in three or more windows"]
fn turns_cost_three_whole() {
    windowed_cost(true, whole_turn);
}

/// Prints the instructions one turn costs each way, on the dealt dots
/// with twins, and on the dots as given for the seeded turns that need two
/// windows and three or more: what `/usr/bin/time -l` counts for this test
/// binary run on each pass alone, less the pass that reads nothing on the
/// same turns, over the turns read. Where that count is not reported it
/// says so.
#[test]
#[ignore = "measured, requires /usr/bin/time -l: cargo test --release --features experimental --lib -- --ignored --exact experimental::fill::tests::referee::turn::turns_cost --nocapture"]
fn turns_cost() {
    let binary = std::env::current_exe().unwrap();
    let here = module_path!().split_once("::").unwrap().1;
    let instructions = |pass: &str| -> Option<f64> {
        let name = std::format!("{here}::turns_cost_{pass}");
        let run = Command::new("/usr/bin/time")
            .arg("-l")
            .arg(&binary)
            .args(["--ignored", "--exact", &name])
            .output()
            .ok()?;
        let report = String::from_utf8(run.stderr).ok()?;
        let line = report
            .lines()
            .find(|line| line.contains("instructions retired"))?;
        line.split_whitespace().next()?.parse().ok()
    };
    let read = 16.0 * dealt(true).1.len() as f64;
    let Some(none) = instructions("none") else {
        println!("this system's /usr/bin/time does not report instructions");
        return;
    };
    println!("instructions for one turn, on 100,000 dealt dots with 10,000 twins");
    for (pass, name) in [
        (
            "reader",
            "the reader's rounded cross product with its bound",
        ),
        ("rounded", "two rounded piles with their bound"),
        ("on_grid", "two piles on whole-number addresses"),
        ("as_given", "two piles on the dots as given"),
        ("whole", "sign of the reader's whole denominator"),
    ] {
        let count = instructions(pass).expect("the same report for every pass");
        println!("  {name}: {:.0}", (count - none) / read);
    }
    let sets = windowed();
    println!("on the dots as given, for the seeded turns that need more than one window");
    for (more, set, name) in [
        (false, "two", "two windows"),
        (true, "three", "three or more"),
    ] {
        let [none, read, whole] = ["none", "as_given", "whole"]
            .map(|pass| instructions(&std::format!("{set}_{pass}")).expect("the same report"));
        let turns = sets[usize::from(more)].len();
        println!(
            "  {name}, {turns} turns: {:.0} windows, {:.0} whole",
            (read - none) / (16.0 * turns as f64),
            (whole - none) / (16.0 * turns as f64)
        );
    }
}

/// Equal sampling budgets per source and window depth. Sample only when
/// the face's ordinary sign bound hands on the orientation.
fn uncertain_turns() -> [Vec<[Site; 3]>; 3] {
    use crate::experimental::fill::hull::turn::uncertain;
    let mut sets = [Vec::new(), Vec::new(), Vec::new()];
    for crowded_source in [true, false] {
        let mut counts = [0; 3];
        let mut sample = |sites: [Site; 3], scale: f64| {
            let [p, q, r] = sites.map(|site| site.map(|x| x * scale));
            if p == q || q == r || r == p || !uncertain([p, q, r]) {
                return;
            }
            let depth = as_given(p, q, r).1.min(3);
            if depth != 0 {
                let i = depth as usize - 1;
                if counts[i] < 256 {
                    sets[i].push([p, q, r]);
                    counts[i] += 1;
                }
            }
        };
        if crowded_source {
            crowded(8192, |_, sites| {
                let scale = crate::experimental::fill::hull::address_scale(sites.iter().copied());
                triples(sites, |t| sample(t, scale));
            });
        } else {
            scattered(8192, |sites| {
                let scale = crate::experimental::fill::hull::address_scale(sites.into_iter());
                sample(sites, scale);
            });
        }
    }
    sets
}

#[test]
#[ignore = "release comparison of the former and current hull orientation on the same uncertain turns"]
fn price_uncertain_orientations() {
    use crate::experimental::fill::hull::turn::compare;
    const PASSES: usize = 128;
    let sets = uncertain_turns();
    if let Ok(which) = std::env::var("TURN_PASS") {
        let (k, path) = which.split_once(':').unwrap();
        let turns = &sets[k.parse::<usize>().unwrap()];
        compare(turns, |scaled, current| {
            let blank = |_: usize| 0.;
            let read = match path {
                "scaled" => scaled,
                "current" => current,
                "none" => &blank,
                _ => panic!("unknown orientation pass"),
            };
            for _ in 0..PASSES {
                for i in 0..turns.len() {
                    black_box(read(black_box(i)));
                }
            }
        });
        return;
    }
    for (k, turns) in sets.iter().enumerate() {
        assert!(!turns.is_empty());
        compare(turns, |scaled, current| {
            for (i, &sites) in turns.iter().enumerate() {
                let want = Some(judged(sites));
                assert_eq!(scaled(i).partial_cmp(&0.), want, "scaled {sites:?}");
                assert_eq!(current(i).partial_cmp(&0.), want, "current {sites:?}");
            }
        });
        if !cfg!(target_os = "macos") {
            println!(
                "{} windows: {} signs agree; instruction count unavailable",
                k + 1,
                turns.len()
            );
            continue;
        }
        let name = module_path!().split_once("::").unwrap().1;
        let [none, old, new] = ["none", "scaled", "current"].map(|path| {
            let run = Command::new("/usr/bin/time")
                .arg("-l")
                .arg(std::env::current_exe().unwrap())
                .args([
                    "--ignored",
                    "--exact",
                    &std::format!("{name}::price_uncertain_orientations"),
                ])
                .env("TURN_PASS", std::format!("{k}:{path}"))
                .output()
                .unwrap();
            assert!(run.status.success(), "{run:?}");
            assert!(String::from_utf8_lossy(&run.stdout).contains("1 passed"));
            String::from_utf8(run.stderr)
                .unwrap()
                .lines()
                .find(|s| s.contains("instructions retired"))
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse::<u64>()
                .unwrap()
        });
        let calls = (PASSES * turns.len()) as f64;
        println!(
            "{} windows{}: {} uncertain signs agree; {:.0} scaled, {:.0} current instructions/turn",
            k + 1,
            if k == 2 { " or more" } else { "" },
            turns.len(),
            (old - none) as f64 / calls,
            (new - none) as f64 / calls
        );
    }
}
