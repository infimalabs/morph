//! Follow the two shortest address steps, not the normal to a fitted sheet.

use super::{Cover, Point, deal, directions::nearest, local};
use crate::cover;
use std::{collections::BTreeMap, println, vec::Vec};

type Address = [i64; 2];

// A whole turn is invisible. Keep the coefficients of t and t², or the
// index lag by powers. Identify opposite steps, but not their multiples.
fn line(a: Address, b: Address) -> Address {
    let d = [b[0] - a[0], b[1] - a[1]];
    if d < [0, 0] { d.map(|v| -v) } else { d }
}

#[derive(Default)]
struct Family {
    first: usize,
    near: usize,
    cos: f64,
    sin: f64,
}

impl Family {
    fn add(&mut self, first: bool, p: Point, q: Point) {
        let [_, east, north] = local(p, q).unwrap();
        let pole = north * p[1].signum();
        let length2 = pole * pole + east * east;
        assert!(length2 > 0.);
        // Double the signed pitch from the poleward meridian so either
        // orientation of the same line makes the same contribution.
        self.cos += (pole * pole - east * east) / length2;
        self.sin += 2. * pole * east / length2;
        self.near += 1;
        self.first += usize::from(first);
    }

    fn pitch(&self) -> f64 {
        0.5 * self.sin.atan2(self.cos).to_degrees()
    }
}

#[derive(Default)]
struct Band {
    dots: usize,
    steps: BTreeMap<Address, Family>,
}

impl Band {
    fn observe(&mut self, cover: &Cover<'_>, at: usize, address: &impl Fn(usize) -> Address) {
        // At most two neighbours have any one step, one in each sense.
        let [a, b, c] = nearest::<3>(cover, at);
        let from = address(at);
        let step = |i| line(from, address(i));
        let second = if step(a) == step(b) { c } else { b };
        assert_ne!(step(a), step(second));
        for i in [a, second] {
            self.steps
                .entry(step(i))
                .or_default()
                .add(i == a, cover.points[at], cover.points[i]);
        }
        self.dots += 1;
    }

    fn print(&self, height: usize, previous: &mut Option<[Address; 2]>) {
        let (a, first) = self.steps.iter().max_by_key(|(_, f)| f.first).unwrap();
        let (b, next) = self
            .steps
            .iter()
            .filter(|(k, _)| *k != a)
            .max_by_key(|(_, f)| f.near)
            .unwrap();
        let pair = [*a, *b];
        let mut change = "-";
        let mut retained = 0;
        if let Some([old, other]) = previous.replace(pair) {
            retained = self.steps.get(&old).map_or(0, |f| f.near);
            change = if *a != old {
                if old == a.map(|x| 2 * x) {
                    "half"
                } else {
                    "new"
                }
            } else if *b != other {
                "second"
            } else {
                "same"
            };
        }
        let tied = self
            .steps
            .values()
            .filter(|f| f.first == first.first)
            .count()
            > 1;
        println!(
            "{height} {} {a:?} {:+.2} {} {b:?} {:+.2} {} {change} {retained} {tied}",
            self.dots,
            first.pitch(),
            first.first,
            next.pitch(),
            next.near
        );
    }
}

fn survey(name: &str, shares: &[Point], address: impl Fn(usize) -> Address) {
    let cover = Cover::new(shares);
    let mut bands: [[[Band; 29]; 2]; 2] = Default::default();
    for (i, &p) in cover.points.iter().enumerate() {
        let r = super::dot(p, p).sqrt();
        if r < 0.8 {
            continue;
        }
        let h = p[1].abs() / r;
        let band = if h < 0.9 {
            (10. * h) as usize
        } else {
            9 + ((h - 0.9) * 200.) as usize
        };
        bands[usize::from(p[1] > 0.)][usize::from(r >= 0.95)][band.min(28)]
            .observe(&cover, i, &address);
    }
    for (pole, halves) in ["south", "north"].into_iter().zip(bands) {
        for (belt, rows) in ["inner", "shell"].into_iter().zip(halves) {
            println!("# {} {name} {pole} {belt}", shares.len());
            let mut previous = None;
            for (k, band) in rows.iter().enumerate() {
                band.print(
                    if k < 9 { 100 * k } else { 900 + 5 * (k - 9) },
                    &mut previous,
                );
            }
        }
    }
}

fn strip(name: &str, dots: impl Iterator<Item = (Address, Point)>) {
    let (addresses, shares): (Vec<_>, Vec<_>) = dots.unzip();
    survey(name, &shares, |i| addresses[i]);
}

#[test]
#[ignore = "release survey of address steps from equator to pole"]
fn polar_steps_and_pitch() {
    println!("height/1000 dots first pitch votes other pitch votes change old-near tied-first");
    for n in [100_000, 1_048_576] {
        let fourteen = [1, -2, -1];
        let mut seven = cover::crystal(n);
        let mut other = cover::rests(cover::real_rests(fourteen).unwrap(), n).unwrap();
        strip(
            "7r",
            (0..n).map(|_| (seven.current_address(), seven.next().unwrap())),
        );
        strip(
            "14r",
            (0..n).map(|_| (other.current_address(), other.next().unwrap())),
        );
        for (name, law) in [("7p", [-1, -2, 1]), ("14p", fourteen)] {
            survey(name, &deal(Some(law), n), |i| [i as i64, 0]);
        }
    }
}
