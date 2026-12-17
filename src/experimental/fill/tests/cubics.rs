//! The laws `x³ + a·x² + b·x ± 1` with whole `a` and `b` in a box, on the
//! still ball. Each is dealt by the powers of its top rest and at its
//! three real rests, where the library reads it so, and read as
//! [`super::bands`] reads a cover.

use super::bands::{Reading, read};
use crate::cover;
use std::{
    format, println,
    string::String,
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread, vec,
    vec::Vec,
};

mod crowding;
mod poles;

/// Each of `a` and `b` runs from `-BOX` to `BOX`.
const BOX: i64 = 4;

/// The counts a law is dealt at.
const COUNTS: [u64; 4] = [4096, 16_384, 65_536, 262_144];

/// How many of [`COUNTS`] a law that factors is dealt at. Its dots fall on
/// lines and rays, which the cell reader is slow to read.
const FACTORED: usize = 2;

/// How many figures each list of the best holds.
const BEST: usize = 6;

/// A law's coefficients below its leading one, lowest first, as
/// [`cover::powers`] takes them: `[±1, b, a]`.
type Law = [i64; 3];

/// Every law of the box: `a`, `b`, its last term and the law.
fn laws() -> impl Iterator<Item = (i64, i64, i64, Law)> {
    [-1, 1].into_iter().flat_map(|last| {
        (-BOX..=BOX).flat_map(move |a| (-BOX..=BOX).map(move |b| (a, b, last, [last, b, a])))
    })
}

fn at(law: Law, x: f64) -> f64 {
    law.iter().rev().fold(1., |sum, &a| sum * x + a as f64)
}

fn discriminant(law: Law) -> i128 {
    crate::cubic::discriminant(law).expect("small survey coefficients")
}

/// The whole rest of a law that factors. A cubic factors only by a rest,
/// and a whole rest divides the last term, which is one or minus one.
fn whole_rest(law: Law) -> Option<i64> {
    [1, -1]
        .into_iter()
        .find(|&x| law.iter().rev().fold(1, |sum, &a| sum * x + a) == 0)
}

/// The real rests, greatest first, each as often as it is a rest.
fn rests(law: Law) -> Vec<f64> {
    let [d, c, b] = law.map(|a| a as f64);
    let mut rests = Vec::new();
    if let Some(whole) = whole_rest(law) {
        // The law is (x − whole)(x² + a·x + e).
        let whole = whole as f64;
        let (a, e) = (b + whole, -d * whole);
        let under = a * a - 4. * e;
        rests.push(whole);
        if under >= 0. {
            rests.extend([(-a + under.sqrt()) / 2., (-a - under.sqrt()) / 2.]);
        }
    } else {
        // No rest is repeated, so the law changes sign at each, and one
        // lies in each stretch between its turning points.
        let reach = 1. + law.iter().map(|a| a.unsigned_abs()).max().unwrap_or(0) as f64;
        let under = b * b - 3. * c;
        let mut ends = vec![-reach];
        if under > 0. {
            ends.extend([(-b - under.sqrt()) / 3., (-b + under.sqrt()) / 3.]);
        }
        ends.push(reach);
        for stretch in ends.windows(2) {
            let (mut low, mut high) = (stretch[0], stretch[1]);
            let rising = at(law, high) > 0.;
            if (at(law, low) > 0.) == rising {
                continue;
            }
            loop {
                let middle = low + (high - low) / 2.;
                if middle <= low || middle >= high {
                    break;
                }
                if (at(law, middle) > 0.) == rising {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            rests.push(high);
        }
    }
    rests.sort_by(|x, y| y.total_cmp(x));
    rests
}

/// How a cover's shares are dealt.
#[derive(Clone, Copy)]
enum Deal {
    Crystal,
    Powers(cover::Powers<3>),
    Rests([f64; 3]),
}

impl Deal {
    fn shares(self, count: u64) -> Option<Vec<[f64; 3]>> {
        match self {
            Self::Crystal => Some(cover::crystal(count).collect()),
            Self::Powers(turns) => Some((0..count).map(|dot| turns.dot(dot, count)).collect()),
            Self::Rests(rests) => cover::rests(rests, count).map(Iterator::collect),
        }
    }

    fn way(self) -> &'static str {
        match self {
            Self::Powers(_) => "by powers",
            Self::Crystal | Self::Rests(_) => "at rests",
        }
    }
}

/// One cover of the survey: a law under one reading.
struct Dealt {
    law: String,
    deal: Deal,
    factors: bool,
}

impl Dealt {
    /// How many of [`COUNTS`] the cover is dealt at.
    fn counts(&self) -> usize {
        if self.factors { FACTORED } else { COUNTS.len() }
    }
}

#[test]
fn every_law_in_the_box_has_the_rests_its_discriminant_counts() {
    for (.., law) in laws() {
        let found = rests(law);
        let real = if discriminant(law) < 0 { 1 } else { 3 };
        assert_eq!(found.len(), real, "{law:?}");
        assert!(
            found.iter().all(|&rest| at(law, rest).abs() < 1e-9),
            "{law:?}"
        );
        assert!(found.windows(2).all(|pair| pair[0] >= pair[1]), "{law:?}");
    }
    // `-2 -4 -1`: x³ − 2x² − 4x − 1 is (x + 1)(x² − 3x − 1).
    let law = [-1, -4, -2];
    let root = 13f64.sqrt();
    assert_eq!((discriminant(law), whole_rest(law)), (117, Some(-1)));
    assert_eq!(rests(law), [(3. + root) / 2., (3. - root) / 2., -1.]);
    // Plastic, supergolden, supersilver, crystal and the 14-gon do not factor.
    for (law, found) in [
        ([-1, -1, 0], -23),
        ([-1, 0, -1], -31),
        ([-1, 0, -2], -59),
        ([-1, -2, 1], 49),
        ([1, -2, -1], 49),
    ] {
        assert_eq!((discriminant(law), whole_rest(law)), (found, None));
    }
}

/// Replay: every law of the box on the still ball, by powers and at its
/// rests; then, among the laws that do not factor, the best figures of each
/// kind at each count and where the named covers stand.
/// `cargo test --release --features experimental --lib
/// every_cubic_in_the_box_prints_its_ball_cover -- --ignored --nocapture`
#[test]
#[ignore = "prints tables; judges nothing"]
fn every_cubic_in_the_box_prints_its_ball_cover() {
    let (covers, heads) = covers_in_box();
    let readings = read_covers(&covers);
    print_covers(&covers, &heads, &readings);
    print_rankings(&covers, &readings);
}

const CRYSTAL: &str = "1 -2 -1 (Lab crystal)";
type Heading = (String, Option<usize>, Option<usize>);
type CoverReadings = [Option<[Reading; 3]>; COUNTS.len()];

fn covers_in_box() -> (Vec<Dealt>, Vec<Heading>) {
    let mut covers = vec![Dealt {
        law: String::from(CRYSTAL),
        deal: Deal::Crystal,
        factors: false,
    }];
    // Each law: its heading, then its cover by powers and its cover at rests.
    let mut heads = Vec::new();
    for (a, b, last, law) in laws() {
        let name = format!("{a} {b} {last}");
        let found = rests(law);
        let factors = whole_rest(law).is_some();
        let mut cover = |deal| {
            covers.push(Dealt {
                law: name.clone(),
                deal,
                factors,
            });
            covers.len() - 1
        };
        let powers = cover::powers(law).map(|turns| cover(Deal::Powers(turns)));
        let d = discriminant(law);
        let apart = (d > 0).then(|| cover(Deal::Rests([found[0], found[1], found[2]])));
        let head = format!(
            "{name}: discriminant {d}, top rest {:.6}{}",
            found[0],
            if factors { ", factors" } else { "" }
        );
        heads.push((head, powers, apart));
    }
    (covers, heads)
}

fn read_covers(covers: &[Dealt]) -> Vec<CoverReadings> {
    // The largest counts first, so that the threads end together.
    let mut jobs = Vec::new();
    for count in (0..COUNTS.len()).rev() {
        jobs.extend(
            (0..covers.len())
                .filter(|&cover| count < covers[cover].counts())
                .map(|cover| (cover, count)),
        );
    }
    let next = AtomicUsize::new(0);
    let read_so_far = Mutex::new(vec![[None::<[Reading; 3]>; COUNTS.len()]; covers.len()]);
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                while let Some(&(cover, count)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let shares = covers[cover].deal.shares(COUNTS[count]);
                    let bands = shares.map(|shares| read(&shares));
                    read_so_far.lock().unwrap()[cover][count] = bands;
                }
            });
        }
    });
    read_so_far.into_inner().unwrap()
}

fn print_covers(covers: &[Dealt], heads: &[Heading], readings: &[CoverReadings]) {
    println!("a law is named a b c for x^3 + a x^2 + b x + c");
    println!(
        "each cover at each count, whole ball then body: closest pair, dots crowded, median neighbour, largest hole, sheet gap"
    );
    let figures = |band: &Reading| {
        let Reading {
            pair,
            crowded,
            near,
            hole,
            sheet,
            ..
        } = band;
        // No sheet gap where no dot read has neighbours that make a lattice.
        let sheet = if sheet.is_nan() {
            String::from("none")
        } else {
            format!("{sheet:.3}")
        };
        format!("{pair:.3} {crowded:>6} {near:.3} {hole:>6.3} {sheet}")
    };
    let table = |cover: usize| {
        for count in 0..covers[cover].counts() {
            match &readings[cover][count] {
                None => println!("    {:>7}  unread", COUNTS[count]),
                Some([whole, body, _]) => println!(
                    "    {:>7}  whole {}  body {}",
                    COUNTS[count],
                    figures(whole),
                    figures(body)
                ),
            }
        }
    };
    println!("{}", covers[0].law);
    table(0);
    for (head, powers, apart) in heads {
        println!("{head}");
        match powers {
            None => println!("  by powers: refused"),
            Some(cover) => {
                println!("  by powers");
                table(*cover);
            }
        }
        match apart {
            None => println!("  at rests: unread, without three real rests apart"),
            Some(cover) => {
                println!("  at rests");
                table(*cover);
            }
        }
    }
}

fn named_covers(covers: &[Dealt]) -> [(&'static str, &'static str, usize); 8] {
    [
        (CRYSTAL, "at rests", "reference"),
        ("0 -1 -1", "by powers", "plastic"),
        ("-1 0 -1", "by powers", "supergolden"),
        ("-2 0 -1", "by powers", "supersilver"),
        ("-1 -2 1", "by powers", "14-gon"),
        ("-1 -2 1", "at rests", "14-gon"),
        ("-2 -4 -1", "by powers", "factored"),
        ("-2 -4 -1", "at rests", "factored"),
    ]
    .map(|(law, way, name)| {
        let cover = covers
            .iter()
            .position(|cover| cover.law == law && cover.deal.way() == way)
            .expect("a cover of the box");
        (name, way, cover)
    })
}

fn print_rankings(covers: &[Dealt], readings: &[CoverReadings]) {
    let named = named_covers(covers);
    // A list: its title, the figure a band is ranked by, and −1 where the
    // greatest is best.
    type List = (&'static str, fn(&Reading) -> f64, f64);
    let lists: [List; 4] = [
        ("closest pair, greatest first", |band| band.pair, -1.),
        ("median neighbour, greatest first", |band| band.near, -1.),
        ("largest hole, least first", |band| band.hole, 1.),
        ("sheet gap, least first", |band| band.sheet, 1.),
    ];
    for (title, figure, sign) in lists {
        for (band, part) in ["whole ball", "body"].into_iter().enumerate() {
            println!(
                "{title}, {part}, among the laws that do not factor: the best {BEST} figures by powers and at rests with the laws that print each, then each named cover's figure and its place, one more than the distinct figures of both that print better"
            );
            for count in 0..COUNTS.len() {
                // A cover's figure as it prints, in thousandths, best least.
                let place = |cover: usize| {
                    let figure = figure(&readings[cover][count]?[band]);
                    figure
                        .is_finite()
                        .then(|| (sign * figure * 1000.).round() as i64)
                };
                let mut placed: Vec<(i64, usize)> = (0..covers.len())
                    .filter(|&cover| !covers[cover].factors)
                    .filter_map(|cover| Some((place(cover)?, cover)))
                    .collect();
                placed.sort_unstable();
                let mut distinct: Vec<i64> = placed.iter().map(|placed| placed.0).collect();
                distinct.dedup();
                println!(
                    "  {} dots, {} covers, {} distinct figures",
                    COUNTS[count],
                    placed.len(),
                    distinct.len()
                );
                for way in ["by powers", "at rests"] {
                    let dealt: Vec<(i64, usize)> = (placed.iter().copied())
                        .filter(|&(_, cover)| covers[cover].deal.way() == way)
                        .collect();
                    println!("    {way}, {} covers", dealt.len());
                    for tied in dealt.chunk_by(|a, b| a.0 == b.0).take(BEST) {
                        let laws: Vec<&str> =
                            tied.iter().map(|&(_, cover)| &*covers[cover].law).collect();
                        println!(
                            "      {:.3}  {}",
                            tied[0].0.abs() as f64 / 1000.,
                            laws.join("; ")
                        );
                    }
                }
                for (name, way, cover) in named {
                    let law = &covers[cover].law;
                    match place(cover) {
                        None => println!("    {law} {name} {way}: no figure"),
                        Some(own) => println!(
                            "    {law} {name} {way}: {:.3}, place {}",
                            own.abs() as f64 / 1000.,
                            1 + distinct.partition_point(|&other| other < own)
                        ),
                    }
                }
            }
        }
    }
}
