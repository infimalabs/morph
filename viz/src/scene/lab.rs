//! The lab: a source of turns per index, a chart the library lays them on,
//! a coloring and a morph, mixed freely.
//!
//! Plastic’s disk already has places. Other sources give turns per index
//! `i`. Each chart reads those turns as a place. The morph moves every
//! turn by the Steps chain, a `cut::Chain` under a fraction of its powers,
//! recomputed by the library at each share.

#[cfg(test)]
mod charts;
mod drawing;
pub mod gaps;
#[cfg(test)]
mod motions;
#[cfg(test)]
mod observer;
#[cfg(test)]
mod pmj;
#[cfg(test)]
mod poles;
pub mod registration;
pub mod ringdown;
mod spacing;
#[cfg(test)]
mod tests;
mod waypoints;
use spacing::Placement;
#[cfg(target_arch = "wasm32")]
pub(crate) use spacing::packed;
pub(crate) use spacing::{Spacing, Status};

use core::fmt::Write;
use std::sync::LazyLock;

use morph::cover;
use morph::cover::Volume;
use morph::cut::Chain;
use morph::experimental::arc;
use morph::experimental::bend;
use morph::experimental::fill;
use morph::experimental::quasicrystal::plastic_disk;
use morph::turn;

use super::direct::Frame;
use super::{
    Label, PALETTE, Params, Refusal, STRIDE, Scene, Side, Step, WHOLE, cells, fractions, len, push,
    put, ramp, shade,
};

/// Largest prefix for which the Lab reports the golden gap ratio.
const GAP_LIMIT: u64 = 1 << 20;

// Exact circular spacing in docs/proofs/turn.md. At x+y points there
// are x short and y long gaps. Each of the next y arrivals splits a
// different long gap into short and long-short. Skip whole rounds.
fn golden_gap_ratio(count: u64) -> Option<f64> {
    if !(2..=GAP_LIMIT).contains(&count) {
        return None;
    }
    let step = turn::golden(1);
    let (mut short, mut long) = (step.wrapping_neg(), step);
    let (mut x, mut y) = (1, 1);
    loop {
        let splits = count - (x + y);
        if splits < y {
            if splits > 0 {
                short = short.min(long - short);
            }
            return Some(long as f64 / short as f64);
        }
        long -= short;
        x += y;
        if long < short {
            (short, long, x, y) = (long, short, y, x);
        }
    }
}

/// The disk's and the sphere's largest holes use a hull of all the dots.
/// The ball needs no hull. See `viz/docs/lab.md` for spacing limits.
const HULL_AT_MOST: u64 = 1_572_864;

/// The square's and the cylinder's largest holes use the cells of all the
/// dots. Keep their limits in sync with `viz/docs/lab.md`.
const SQUARE_AT_MOST: u64 = 2_097_152;
const CYLINDER_AT_MOST: u64 = 1_572_864;

/// Crowding uses the same resting charts as spacing, but needs neither
/// cells nor a hull, so only the pair and hole stop at these limits.
fn spacing_limit(chart: bend::Chart) -> Option<u64> {
    Some(match chart {
        bend::Chart::Ball => u64::MAX,
        bend::Chart::Disk | bend::Chart::Sphere => HULL_AT_MOST,
        bend::Chart::Square => SQUARE_AT_MOST,
        bend::Chart::Cylinder => CYLINDER_AT_MOST,
        _ => return None,
    })
}

fn spacing_fits(chart: bend::Chart, count: u64) -> bool {
    spacing_limit(chart).is_some_and(|most| (2..=most).contains(&count))
}

/// The rests of golden's law with the factor `x + 1`,
/// `(x + 1)(x² − x − 1)`: `φ`, `−1/φ` and `−1`. A picture that reads a third
/// share deals golden from these.
const GOLDEN_RESTS: [f64; 3] = {
    let phi = core::f64::consts::GOLDEN_RATIO;
    [phi, -1.0 / phi, -1.0]
};

/// A position's share of the whole, on `[0, 1)`: its top 53 bits, the cut
/// `cover::Powers::dot` makes. `turn::rank` onto `2⁵³` units is that cut.
fn top_bits(position: u64) -> f64 {
    turn::rank(position, 1 << 53) as f64 / (1_u64 << 53) as f64
}

// A law's steps do not depend on the frame or dot count.
const SEVEN: [i64; 3] = [-1, -2, 1];
const FOURTEEN: [i64; 3] = [1, -2, -1];
static SEVEN_POWERS: LazyLock<cover::Powers<3>> =
    LazyLock::new(|| cover::powers(SEVEN).expect("the 7-gon has certified steps"));
static GOLDEN_POWERS: LazyLock<cover::Powers<2>> =
    LazyLock::new(|| cover::powers([-1, -1]).expect("golden has certified steps"));
static PLASTIC_POWERS: LazyLock<cover::Powers<3>> =
    LazyLock::new(|| cover::powers([-1, -1, 0]).expect("plastic has certified steps"));
static SUPERGOLDEN_POWERS: LazyLock<cover::Powers<3>> =
    LazyLock::new(|| cover::powers([-1, 0, -1]).expect("supergolden has certified steps"));
static SUPERSILVER_POWERS: LazyLock<cover::Powers<3>> =
    LazyLock::new(|| cover::powers([-1, 0, -2]).expect("supersilver has certified steps"));
static FOURTEEN_POWERS: LazyLock<cover::Powers<3>> =
    LazyLock::new(|| cover::powers(FOURTEEN).expect("the 14-gon has certified steps"));
/// The two turns of the 7-gon's ring that crowd least in the ball among
/// those `docs/research/phase/turn/pairs.md` searched, longitude first:
/// `α²` and `α − 4α²`, `α` one over the law's greatest rest.
const LEAST_CROWDED: [[i32; 2]; 2] = [[0, 1], [1, -4]];
static SEVEN_COMBINATIONS: LazyLock<cover::Powers<3>> = LazyLock::new(|| {
    cover::combinations(SEVEN, LEAST_CROWDED).expect("the 7-gon's turns have certified steps")
});

/// The turns behind each dot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    /// `cover::crystal`: a pair of whole numbers per
    /// dot, read as a turn, a height and an order.
    #[default]
    Crystal,
    /// The crystal's 7-gon law read by powers instead of at its rests.
    Seven,
    /// `cover::combinations` of the 7-gon's law at `LEAST_CROWDED`: two
    /// turns and the order.
    SevenCombinations,
    /// The 14-gon read at its three real rests, greatest first.
    FourteenRests,
    /// `cover::powers` of plastic: two turns and the order.
    Plastic,
    /// `cover::powers` of golden: one turn and the order. Where a third share
    /// is read, `cover::rests` at `GOLDEN_RESTS`: rays.
    Golden,
    /// `cover::powers` of supergolden: two turns and the order.
    Supergolden,
    /// `cover::powers` of supersilver: two turns and the order.
    Supersilver,
    /// First turns of seven and fourteen with a choice of volume share.
    Volume(Volume),
    /// `cover::powers` of the 14-gon: two turns and the order.
    Fourteen,
    /// Plastic's complex reading places a dot, its real reading orders it.
    PlasticDisk,
    /// A law from the address and its certified steps, or why it cannot be dealt.
    Cubic(Result<([i64; 3], cover::Powers<3>), Refusal>),
    /// A law from the address, read through `cover::rests` at its three
    /// real rests, greatest first, or why the field does not give one.
    Rests(Result<[i64; 3], Refusal>),
    /// Two whole steps on the `2⁶⁴` circle, given outright: dot `i` turns
    /// by `i` times each, cut to 53 bits, and its place gives its order. A
    /// research input: no address and no list names it.
    Steps([u64; 2]),
}

/// How the page names the call that deals a source's dots. The Source list,
/// its tooltip and the summary all read it here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Call {
    /// The Source list's entry: the law in full, each lower coefficient
    /// under its sign, then the source's name and the reading.
    pub label: &'static str,
    /// The call's path from the crate root.
    pub path: &'static str,
    /// The call's arguments and the dot it gives.
    dot: Dot,
    /// What the call reads for each dot.
    pub reads: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dot {
    Named(&'static str),
    Powers([i64; 3]),
    Combinations([i64; 3], [[i32; 2]; 2]),
    Rests([i64; 3]),
    Steps([u64; 2]),
}

impl core::fmt::Display for Dot {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Named(text) => f.write_str(text),
            Self::Powers(law) => write!(f, "({law:?}), dot(i, n)"),
            Self::Combinations(law, turns) => write!(f, "({law:?}, {turns:?}), dot(i, n)"),
            Self::Rests(law) => write!(f, "({}({law:?}), n), dot i", path!(cover::real_rests)),
            Self::Steps([first, second]) => {
                write!(f, "(i × step, 2⁵³) / 2⁵³ at steps {first} and {second}")
            }
        }
    }
}

impl Call {
    /// The Source list's tooltip: the call, then what it reads.
    pub fn tooltip(&self) -> String {
        format!("{}{}. {}", self.path, self.dot, self.reads)
    }
}

impl Source {
    /// The named sources, in the Source list's order.
    pub const ALL: [Self; 14] = [
        Self::Crystal,
        Self::Seven,
        Self::SevenCombinations,
        Self::FourteenRests,
        Self::Fourteen,
        Self::Plastic,
        Self::Golden,
        Self::Supergolden,
        Self::Supersilver,
        Self::PlasticDisk,
        Self::Volume(Volume::Order),
        Self::Volume(Volume::TwentyOne),
        Self::Volume(Volume::TwentyEight),
        Self::Volume(Volume::Accumulated),
    ];

    /// The call that deals this source's dots; `rays` where the picture
    /// reads more shares than the source's turns give.
    fn call(self, rays: bool) -> Call {
        match self {
            Self::Crystal => Call {
                label: "x³ + 1x² − 2x − 1 · 7-gon · at its rests",
                path: path!(cover::crystal),
                dot: Dot::Named("(n), dot i"),
                reads: "Each dot’s pair of whole numbers gives its turn and height. Its place in order of climb gives its order.",
            },
            Self::Seven => Call {
                label: "x³ + 1x² − 2x − 1 · 7-gon · by powers",
                path: path!(cover::powers),
                dot: Dot::Powers(SEVEN),
                reads: "The whole number i gives two turns. Its place among the n gives its order.",
            },
            Self::SevenCombinations => Call {
                label: "x³ + 1x² − 2x − 1 · 7-gon · by α² and α − 4α²",
                path: path!(cover::combinations),
                dot: Dot::Combinations(SEVEN, LEAST_CROWDED),
                reads: "The whole number i gives two turns: i times α² and i times α − 4α², where α is one over the law’s greatest rest. Its place among the n gives its order.",
            },
            Self::FourteenRests => Call {
                label: "x³ − 1x² − 2x + 1 · 14-gon · at its rests",
                path: path!(cover::rests),
                dot: Dot::Rests(FOURTEEN),
                reads: "The three rests give turn, height and climb. The dots come in order of climb.",
            },
            Self::Plastic => Call {
                label: "x³ + 0x² − 1x − 1 · plastic · by powers",
                path: path!(cover::powers),
                dot: Dot::Powers([-1, -1, 0]),
                reads: "The whole number i gives two turns. Its place among the n gives its order.",
            },
            Self::Golden if rays => Call {
                label: "x³ + 0x² − 2x − 1 · golden · at its rests",
                path: path!(cover::rests),
                dot: Dot::Named("([φ, −1/φ, −1], n), dot i"),
                reads: "A third share is read, so golden’s law x² − x − 1 takes the factor x + 1. Its rest −1 is a whole number, and the dots fall on rays.",
            },
            Self::Golden => Call {
                // A quadratic stands under the cubics' last three terms.
                label: "\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}x² − 1x − 1 · golden · by powers",
                path: path!(cover::powers),
                dot: Dot::Named("([-1, -1]), dot(i, n)"),
                reads: "The whole number i gives one turn. Its place among the n gives its order.",
            },
            Self::Supergolden => Call {
                label: "x³ − 1x² + 0x − 1 · supergolden · by powers",
                path: path!(cover::powers),
                dot: Dot::Powers([-1, 0, -1]),
                reads: "The whole number i gives two turns. Its place among the n gives its order.",
            },
            Self::Supersilver => Call {
                label: "x³ − 2x² + 0x − 1 · supersilver · by powers",
                path: path!(cover::powers),
                dot: Dot::Powers([-1, 0, -2]),
                reads: "The whole number i gives two turns. Its place among the n gives its order.",
            },
            Self::Volume(rule) => Self::volume_call(rule),
            Self::Fourteen => Call {
                label: "x³ − 1x² − 2x + 1 · 14-gon · by powers",
                path: path!(cover::powers),
                dot: Dot::Powers(FOURTEEN),
                reads: "The whole number i gives two turns. Its place among the n gives its order.",
            },
            Self::PlasticDisk => Call {
                label: "x³ + 0x² − 1x − 1 · plastic · fixed disk",
                path: path!(experimental::quasicrystal::plastic_disk),
                dot: Dot::Named("(n)"),
                reads: "The complex reading places each dot. The real reading orders them. Adding dots keeps every earlier place.",
            },
            Self::Cubic(_) | Self::Rests(_) | Self::Steps(_) => self.research_call(),
        }
    }

    fn volume_call(rule: Volume) -> Call {
        let (label, path, reads) = match rule {
            Volume::Order => (
                "7 + 14 rays · volume by order",
                path!(cover::Volume::Order),
                "Seven sets longitude and fourteen sets height. Volume is the midpoint of the dot’s slot.",
            ),
            Volume::TwentyOne => (
                "7 + 14 rays · volume by 21",
                path!(cover::Volume::TwentyOne),
                "Seven sets longitude and fourteen sets height. Volume is the first turn of the 21-gon.",
            ),
            Volume::TwentyEight => (
                "7 + 14 rays · volume by 28",
                path!(cover::Volume::TwentyEight),
                "Seven sets longitude and fourteen sets height. Volume is the first turn of the 28-gon.",
            ),
            Volume::Accumulated => (
                "7 + 14 rays · volume by running sum",
                path!(cover::Volume::Accumulated),
                "Seven sets longitude and fourteen sets height. Volume sums longitude minus height through this dot, modulo one.",
            ),
        };
        Call {
            label,
            path,
            dot: Dot::Named(".dot(i, n)"),
            reads,
        }
    }

    fn research_call(self) -> Call {
        match self {
            Self::Cubic(reading) => Call {
                label: "Powers of one reciprocal root",
                path: path!(cover::powers),
                dot: match reading {
                    Ok((law, _)) => Dot::Powers(law),
                    Err(_) => Dot::Named("([c, b, a])"),
                },
                reads: "Turns use powers of the reciprocal of the largest real root above 1. Enter a, b, c; the call takes them in reverse order.",
            },
            Self::Rests(law) => Call {
                label: "Three distinct real roots",
                path: path!(cover::rests),
                dot: match law {
                    Ok(law) => Dot::Rests(law),
                    Err(_) => Dot::Named(path!("(", [cover::real_rests], "([c, b, a]), n), dot i")),
                },
                reads: "Evaluate each candidate’s integer polynomial at the three roots, greatest first. Order candidates by the last value minus the first, before wrapping. Enter a, b, c; the call takes them in reverse order.",
            },
            Self::Steps(steps) => Call {
                label: "two whole steps · research input",
                path: path!(turn::rank),
                dot: Dot::Steps(steps),
                reads: "The whole number i gives two turns: i times each step on the 2⁶⁴ circle, cut to 53 bits. Its place among the n gives its order.",
            },
            _ => unreachable!("only address-defined sources have research calls"),
        }
    }

    /// The law `[c, b, a]` the coefficients field gives: whole `a` and `b`,
    /// then a unit `c`.
    fn law(text: &str) -> Result<[i64; 3], Refusal> {
        let mut fields = text.split_whitespace().map(str::parse::<i64>);
        let (Some(Ok(a)), Some(Ok(b)), Some(Ok(c @ (-1 | 1))), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(Refusal::Cubic);
        };
        Ok([c, b, a])
    }

    /// A monic cubic with unit constant factors over the rationals
    /// exactly when 1 or −1 is a root. Certify the steps once per law.
    fn cubic(text: &str) -> Result<([i64; 3], cover::Powers<3>), Refusal> {
        let law = Self::law(text)?;
        let [c, b, a] = law.map(i128::from);
        if a + c == 1 + b || a + c == -1 - b {
            return Err(Refusal::Factored);
        }
        Ok((law, cover::powers(law).ok_or(Refusal::Powers)?))
    }

    /// The rests `cover::rests` reads this source at, where its dots come
    /// from rests: golden on `rays`, and a law read at its own.
    fn rests(self, rays: bool) -> Option<Result<[f64; 3], Refusal>> {
        let law = match self {
            Self::Golden if rays => return Some(Ok(GOLDEN_RESTS)),
            Self::FourteenRests => Ok(FOURTEEN),
            Self::Rests(law) => law,
            _ => return None,
        };
        Some(law.and_then(|law| cover::real_rests(law).ok_or(Refusal::Rests)))
    }

    /// Only the custom sources read the coefficients field.
    pub fn parse(name: &str, coefficients: &str) -> Option<Self> {
        Some(match name {
            "golden" => Self::Golden,
            "plastic" => Self::Plastic,
            "crystal" => Self::Crystal,
            "seven" => Self::Seven,
            "seven-combinations" => Self::SevenCombinations,
            "fourteen-rests" => Self::FourteenRests,
            "supergolden" => Self::Supergolden,
            "supersilver" => Self::Supersilver,
            "volume-order" => Self::Volume(Volume::Order),
            "volume-21" => Self::Volume(Volume::TwentyOne),
            "volume-28" => Self::Volume(Volume::TwentyEight),
            "volume-sum" => Self::Volume(Volume::Accumulated),
            "fourteen" => Self::Fourteen,
            "plastic-disk" => Self::PlasticDisk,
            "cubic" => Self::Cubic(Self::cubic(coefficients)),
            "cubic-rests" => Self::Rests(Self::law(coefficients)),
            _ => return None,
        })
    }

    /// Shares each index yields beside its last: the clocks' second is the
    /// height.
    fn width(self) -> usize {
        match self {
            Self::Golden => 1,
            _ => 2,
        }
    }

    /// The two turn steps of a source dealt by a cubic's clock.
    fn pair(self) -> Option<cover::Powers<3>> {
        match self {
            Self::Seven => Some(*SEVEN_POWERS),
            Self::SevenCombinations => Some(*SEVEN_COMBINATIONS),
            Self::Plastic => Some(*PLASTIC_POWERS),
            Self::Supergolden => Some(*SUPERGOLDEN_POWERS),
            Self::Supersilver => Some(*SUPERSILVER_POWERS),
            Self::Fourteen => Some(*FOURTEEN_POWERS),
            Self::Cubic(reading) => reading.ok().map(|(_, steps)| steps),
            Self::Crystal
            | Self::FourteenRests
            | Self::Golden
            | Self::PlasticDisk
            | Self::Volume(_)
            | Self::Rests(_)
            | Self::Steps(_) => None,
        }
    }

    /// Whether a route reading `reads` shares asks for more than this
    /// source's turns give: golden where a third share is read.
    fn lacks(self, reads: usize) -> bool {
        reads > self.width() + 1
    }

    /// Index `i`'s turns as positions on the 2^64 circle; a second turn
    /// golden lacks is 0, and a source read at its rests deals its own
    /// shares.
    fn turns(self, i: u64) -> [u64; 2] {
        match (self, self.pair()) {
            (Self::Steps(steps), _) => steps.map(|s| i.wrapping_mul(s)),
            (_, Some(clock)) => {
                let steps = clock.steps();
                [steps[0], steps[1]].map(|s| i.wrapping_mul(s))
            }
            (Self::Golden, None) => [turn::golden(i), 0],
            (Self::Volume(_), None) => Volume::turns(i),
            (_, None) => [0, 0],
        }
    }

    /// The chart this source starts on; `chart=auto` in an address resolves to it.
    pub fn chart(self) -> Chart {
        match self {
            Self::Golden | Self::PlasticDisk => Chart::Disk,
            Self::Plastic | Self::Supergolden | Self::Supersilver | Self::Steps(_) => Chart::Square,
            Self::Crystal
            | Self::Seven
            | Self::SevenCombinations
            | Self::FourteenRests
            | Self::Fourteen
            | Self::Volume(_)
            | Self::Cubic(_)
            | Self::Rests(_) => Chart::Ball,
        }
    }
}

/// The colors of the crowded coloring: a dot with room, then a crowded one.
const CROWDING: [[f32; 3]; 2] = [[0.27, 0.33, 0.42], PALETTE[3]];

/// The chart a dot's shares are laid on, by its name in the Lab. The
/// library places every dot: `routed` gives the `bend::Chart` each stands
/// for, in the library's own layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chart {
    /// The first share round a circle.
    Circle,
    /// The library's cylinder: with the order as height, its dots wind a
    /// helix.
    Cylinder,
    /// The first share round a disk, the next as area from its center.
    Disk,
    /// The library's bowl: the next share as area from its foot.
    Bowl,
    /// The first share as longitude, the next as area-true latitude.
    Sphere,
    /// The sphere filled: the third share as volume from its center.
    Ball,
    /// The library's horn torus.
    Torus,
    /// The first share across, the next up.
    Square,
    /// Three shares across, up and deep.
    Cube,
    /// The first share across.
    Line,
}

impl Chart {
    /// The chart named by a control value.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "circle" => Self::Circle,
            "cylinder" => Self::Cylinder,
            "disk" => Self::Disk,
            "bowl" => Self::Bowl,
            "sphere" => Self::Sphere,
            "ball" => Self::Ball,
            "torus" => Self::Torus,
            "square" => Self::Square,
            "cube" => Self::Cube,
            "line" => Self::Line,
            _ => return None,
        })
    }

    /// The library chart's name in the summary and in the page's lists.
    pub fn name(self) -> &'static str {
        chart_name(routed(self))
    }
}

/// How a dot is colored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Paint {
    /// Turn order: indigo, through magenta, to yellow.
    Arrival,
    /// The partition cell owning the first turn's rank.
    #[default]
    Owner,
    /// The cells owning the first two turns' ranks: hue, then shade.
    Pair,
    /// The cell owning the first turn's rank, then the cell owning its
    /// offset inside that cell scaled back to the whole: the partition cut
    /// again inside each of its own cells. Hue, then shade.
    Nested,
    /// Dots with another nearer than `spacing::CROWDED` spacings stand
    /// out from the rest on a chart with known spacing.
    Crowded,
    /// Squared distance from the world Z axis, before cuts or projection.
    Spin,
}

impl Paint {
    /// The coloring named by a control value.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "arrival" => Self::Arrival,
            "owner" => Self::Owner,
            "pair" => Self::Pair,
            "nested" => Self::Nested,
            "crowded" => Self::Crowded,
            "spin" => Self::Spin,
            _ => return None,
        })
    }
}

/// How the dots leave the Chart, after the Steps chain and the warp have
/// moved their turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bends {
    /// They stay on it.
    Stay,
    /// The disk of centred mass r^2.5, with the Bend share moving strength
    /// from its first mirror to its second.
    Mirrors,
    /// On the shells of `experimental::bend::cantor`, a round set of
    /// dimension 2½. No bend reaches it: the dots are placed there outright.
    Cantor,
    /// Laid out by `experimental::bend` along the library's shortest route
    /// of bends from the Chart to this one, at progress t: every frame is
    /// one bend's placement, with every share held or, on a bend that
    /// thickens, the fraction of the next chart it has filled stated.
    Route(Chart),
    /// One direct sweep of the retained shares, without intermediate charts.
    Together(Chart),
    /// Constant-speed tracks between the same labels in a common frame.
    Straight(Chart),
    /// Straight legs through the user's ordered intermediate charts.
    Via(waypoints::Waypoints),
}

/// As on the page, take the shortest tracks to the sphere.
impl Default for Bends {
    fn default() -> Self {
        Self::Straight(Chart::Sphere)
    }
}

impl Bends {
    /// The To and Path controls; `none` stays on the Chart.
    pub fn parse(to: &str, path: &str) -> Option<Self> {
        if to == "none" {
            return Some(Self::Stay);
        }
        if to == "mirrors" {
            return Some(Self::Mirrors);
        }
        if to == "cantor" {
            return Some(Self::Cantor);
        }
        let to = Chart::parse(to)?;
        match path {
            "straight" => Some(Self::Straight(to)),
            "1" => Some(Self::Together(to)),
            "0" => Some(Self::Route(to)),
            _ => None,
        }
    }
}

/// The warp's strength w at the Warp share t: `2t − 1`, none at ½. The
/// library holds it as the pair `(1 + w, 1 − w)`,
/// `experimental::arc::ProjectiveWarp`, whose two ends `(0, 1)` and
/// `(1, 0)` are ordinary pairs: there every turn gathers onto ½ or onto 0.
pub fn warp_at(t: f64) -> f64 {
    2.0f64.mul_add(t.clamp(0.0, 1.0), -1.0)
}

/// The clock mixer: how many times a turn's position winds around the turn,
/// in 2^-32ths, before it is ranked. `turn::golden` is this clock at the
/// golden multiplier, so the far end of Mix is the library's own hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Winding {
    whole: u64,
    part: u32,
}

impl Winding {
    /// `G^mix` windings for the golden multiplier `G = turn::golden(1)`:
    /// equal steps of Mix multiply the winding by equal factors, from 1 at
    /// 0 to `G` at 1.
    pub fn at(mix: f64) -> Self {
        let golden = turn::golden(1);
        if mix >= 1.0 {
            return Self {
                whole: golden,
                part: 0,
            };
        }
        let factor = (golden as f64).powf(mix.max(0.0));
        let whole = factor.floor();
        Self {
            whole: whole as u64,
            part: ((factor - whole) * 2f64.powi(32)) as u32,
        }
    }

    /// The position wound around the turn: `position × winding` mod 2^64.
    pub fn wind(self, position: u64) -> u64 {
        let part = (u128::from(position) * u128::from(self.part)) >> 32;
        position.wrapping_mul(self.whole).wrapping_add(part as u64)
    }

    /// The number of windings.
    pub fn factor(self) -> f64 {
        self.whole as f64 + f64::from(self.part) / 2f64.powi(32)
    }

    /// Whether this is `turn::golden` itself.
    pub fn is_golden(self) -> bool {
        self == Self::at(1.0)
    }
}

/// The library chart a lab chart is on a route.
pub(super) fn routed(chart: Chart) -> bend::Chart {
    match chart {
        Chart::Line => bend::Chart::Line,
        Chart::Circle => bend::Chart::Circle,
        Chart::Square => bend::Chart::Square,
        Chart::Cylinder => bend::Chart::Cylinder,
        Chart::Torus => bend::Chart::Torus,
        Chart::Disk => bend::Chart::Disk,
        Chart::Bowl => bend::Chart::Bowl,
        Chart::Sphere => bend::Chart::Sphere,
        Chart::Cube => bend::Chart::Cube,
        Chart::Ball => bend::Chart::Ball,
    }
}

/// A library chart's name in the summary.
fn chart_name(chart: bend::Chart) -> &'static str {
    match chart {
        bend::Chart::Line => "line",
        bend::Chart::Circle => "circle",
        bend::Chart::Square => "square",
        bend::Chart::Cylinder => "cylinder",
        bend::Chart::Torus => "torus",
        bend::Chart::Disk => "disk",
        bend::Chart::Bowl => "bowl",
        bend::Chart::Sphere => "sphere",
        bend::Chart::Cube => "cube",
        bend::Chart::Ball => "ball",
        bend::Chart::Shadow => "4-ball shadow",
    }
}

/// The Lab's words for the two shares of a chart that reads two, first
/// then second; none for a chart that reads one or three.
fn inputs(chart: bend::Chart) -> Option<[&'static str; 2]> {
    Some(match chart {
        bend::Chart::Square => ["across", "up"],
        bend::Chart::Cylinder => ["round", "up"],
        bend::Chart::Torus => ["round the tube", "round the hole"],
        bend::Chart::Disk => ["angle", "area"],
        bend::Chart::Bowl | bend::Chart::Sphere => ["longitude", "area below"],
        bend::Chart::Line
        | bend::Chart::Circle
        | bend::Chart::Cube
        | bend::Chart::Ball
        | bend::Chart::Shadow => return None,
    })
}

/// Cached shares for a walk at rests, or places on the fixed plastic disk.
#[derive(Debug, Default)]
pub(super) struct Walked {
    of: Option<(Source, u64)>,
    dots: Vec<[f64; 3]>,
}

/// The lab's choices. Golden and plastic step by `cover::powers` where
/// their turns suffice. The three morphs act together on every frame: the Steps
/// chain carries each turn, the warp moves the carried turn, and the bends
/// lay the result out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lab {
    pub source: Source,
    pub chart: Chart,
    pub paint: Paint,
    /// The share t of each Steps power that `cut::transport` moves every
    /// turn by, on `[0, 1]`, a reflected run acting on one minus the turn:
    /// each in-between frame is the library's answer at share t.
    pub transport: f64,
    /// The Warp share, on `[0, 1]`: each first turn the chain carried is
    /// moved by `experimental::arc::ProjectiveWarp::turn`, the circle's
    /// change of angle fixing turn 0 and ½, at the strength [`warp_at`]
    /// gives the share. ½ is no warp.
    pub warp: f64,
    pub bends: Bends,
    /// On direct cube–ball sweeps, hold axis width 2 instead of volume 8.
    pub fixed_width: bool,
    /// The bends' progress, on `[0, 1]`.
    pub share: f64,
    /// How finely ownership is mixed, 0 to 1: the clock mixer winds a turn's
    /// position `Winding::at(mix)` times around the turn before it is
    /// ranked. 0 ranks the position itself, contiguous cells; 1 ranks
    /// `turn::golden(position)`, the golden multiplicative hash.
    pub mix: f64,
    /// How many levels cells inside cells reads, 1 to `DEEPEST`: level 1
    /// is the owning cell, and each further level locates the last level's
    /// offset, scaled back to the whole, again.
    pub depth: u32,
}

/// The lab as the page opens it: the whole Steps chain, no warp, and the
/// bends at their start.
impl Default for Lab {
    fn default() -> Self {
        Self {
            source: Source::default(),
            chart: Chart::Ball,
            paint: Paint::default(),
            transport: 1.0,
            warp: 0.5,
            bends: Bends::default(),
            fixed_width: false,
            share: 0.0,
            mix: 0.0,
            depth: 0,
        }
    }
}

/// The deepest cells inside cells reads.
pub const DEEPEST: usize = 6;

impl Lab {
    pub(crate) fn shell_pair(&self) -> bool {
        matches!(
            (self.chart, self.bends),
            (Chart::Cube, Bends::Together(Chart::Ball))
                | (Chart::Ball, Bends::Together(Chart::Cube))
        )
    }

    /// The equal parts of the bends' progress and what one is called: the
    /// legs of a route run in turn, else the one sweep.
    pub fn parts(&self) -> (usize, &'static str) {
        match self.bends {
            Bends::Route(_) => (self.active().0.legs().len().max(1), "leg"),
            Bends::Via(path) => (path.ends().len(), "leg"),
            _ => (1, "sweep"),
        }
    }

    pub(crate) fn progress_moves(&self) -> bool {
        match self.bends {
            Bends::Stay | Bends::Cantor => false,
            Bends::Straight(to) | Bends::Route(to) | Bends::Together(to) => to != self.chart,
            Bends::Via(path) => path.ends().iter().any(|&to| to != self.chart),
            Bends::Mirrors => true,
        }
    }

    /// The chosen coloring. Golden has no second turn for a pair of
    /// owners, so it draws the first owner alone.
    pub fn painted(&self) -> Paint {
        match self.paint {
            Paint::Pair if self.source == Source::Golden => Paint::Owner,
            paint => paint,
        }
    }

    /// Only the current leg drives placement. Its endpoints alone cannot
    /// tell us how many shares the entire chain needs.
    fn active(&self) -> (bend::Route, usize, f64) {
        let share = self.share.clamp(0., 1.);
        let from = match self.bends {
            Bends::Mirrors => bend::Chart::Disk,
            // The shells read the ball's three shares.
            Bends::Cantor => bend::Chart::Ball,
            _ => routed(self.chart),
        };
        let to = match self.bends {
            Bends::Via(path) => return path.at(self.chart, share),
            Bends::Straight(to) | Bends::Route(to) | Bends::Together(to) => routed(to),
            Bends::Stay | Bends::Mirrors | Bends::Cantor => from,
        };
        (from.route(to), 0, share)
    }

    fn reads(&self) -> usize {
        match self.bends {
            Bends::Via(path) => path
                .charts(self.chart)
                .map(bend::Chart::reads)
                .max()
                .unwrap(),
            _ => self.active().0.reads(),
        }
    }

    /// Whether the picture reads a third share, which one golden turn
    /// cannot give: golden is then dealt from `GOLDEN_RESTS`, on rays.
    pub fn rays(&self) -> bool {
        self.source.lacks(self.reads())
    }

    /// The selected source, including a law supplied in the address.
    pub fn tooltip(&self) -> String {
        self.source.call(self.rays()).tooltip()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn layout_label(&self) -> &'static str {
        self.source.call(self.rays()).label
    }

    /// Each named source's call on this chart and route, in list order.
    pub fn calls(&self) -> [(Source, Call); Source::ALL.len()] {
        let reads = self.reads();
        Source::ALL.map(|source| (source, source.call(source.lacks(reads))))
    }

    /// The share t of each run's power that moves a turn.
    pub fn elapsed(&self) -> f64 {
        self.transport.clamp(0.0, 1.0)
    }

    /// The Steps chain as `cut::Chain` holds it: consecutive steps on the
    /// same side composed into one power g, of which the fraction g^t moves
    /// every turn.
    pub fn transport(&self, steps: &Result<Vec<Step>, Refusal>) -> Result<Chain, Refusal> {
        let steps = steps.as_deref().map_err(|refusal| *refusal)?;
        let steps = steps
            .iter()
            .map(|step| (step.cubic.scale(), step.reflected));
        Chain::new(steps, self.elapsed()).ok_or(Refusal::Steps)
    }
}

impl Scene {
    #[inline(never)]
    pub(super) fn lab(&mut self, params: &Params) -> Result<(), Refusal> {
        drawing::draw(self, params)
    }

    /// Zero-based arrivals marked by the Crowded paint, in drawing order.
    /// The count is absent for other paints, which may use the same colors.
    pub fn crowded_arrivals(&self) -> impl Iterator<Item = usize> + '_ {
        self.points
            .chunks_exact(STRIDE)
            .enumerate()
            .filter_map(|(i, dot)| (dot[3..] == CROWDING[1]).then_some(i))
            .take(self.crowded.unwrap_or(0))
    }

    /// The uncut picture's spacing line, including a pending or refused read.
    /// Charts and counts without a reading have no line.
    pub fn spacing_line(&self) -> Option<impl core::fmt::Display + '_> {
        self.spacing.as_ref()
    }

    /// Read the closest pair and largest hole for the settled placement, on
    /// from where the last call stopped until `pause`, asked as the hole is
    /// read, says to stop. Whether nothing is left to read.
    pub fn read_spacing(&mut self, pause: impl FnMut() -> bool) -> bool {
        self.spacing
            .as_mut()
            .is_none_or(|reading| reading.read(&self.points, pause))
    }

    /// [`Self::read_spacing`] to its end. Reading again without changing the
    /// placement reuses the result.
    pub fn measure_spacing(&mut self) -> Option<[f64; 2]> {
        self.read_spacing(|| false);
        match self.spacing.as_ref()?.status {
            Status::Done(result) => result,
            _ => None,
        }
    }
}

/// Each level's palette color at half the weight of the level above it, so
/// the first level sets the hue and deeper levels tint it.
fn blend(path: &[usize]) -> [f32; 3] {
    let (mut color, mut weight, mut sum) = ([0.0_f32; 3], 1.0, 0.0);
    for &cell in path {
        for (channel, palette) in color.iter_mut().zip(PALETTE[cell]) {
            *channel += weight * palette;
        }
        sum += weight;
        weight *= 0.5;
    }
    color.map(|channel| channel / sum)
}
