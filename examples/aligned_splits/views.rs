//! A view request gets receipts, never scorer-only event positions.
use super::read;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Window {
    sample: &'static str,
    origin: i64,
    sites: u64,
    direction: i8,
    address_unit: &'static str,
    count_unit: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ruler {
    name: &'static str,
    revision: u32,
    cut: u64, // represented local coordinate, not a floating-point share
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Publication {
    window: Window,
    ruler: Ruler,
    bins: [u64; 2],
}

struct Crossing {
    window: Window,
    rulers: [Ruler; 2], // increasing cuts; the same receipt works in either direction
    mass: u64,
}

impl Publication {
    fn view(
        &self,
        window: Window,
        target: Ruler,
        detail: Option<&Crossing>, // only detail still retained and released to this caller
    ) -> Result<Self, &'static str> {
        if self.window != window || target.cut == 0 || target.cut > window.sites {
            return Err("window, support or units do not match");
        }
        let [left, right] = self.bins;
        let cut = self.ruler.cut;
        let bins = if target.cut == window.sites {
            [left + right, 0] // coarsen to the entire support, with an empty suffix
        } else if target.cut == cut {
            self.bins
        } else {
            let shrinking = target.cut < cut;
            let (rulers, donor) = if shrinking {
                ([target, self.ruler], left)
            } else {
                ([self.ruler, target], right)
            };
            if donor == 0 {
                self.bins // every subinterval of an empty bin has zero events
            } else {
                let detail = detail.ok_or("crossing count not available to caller")?;
                if detail.window != window || detail.rulers != rulers || detail.mass > donor {
                    return Err("incompatible crossing receipt");
                }
                let n = detail.mass;
                if shrinking {
                    [left - n, right + n]
                } else {
                    [left + n, right - n]
                }
            }
        };
        Ok(Self {
            window,
            ruler: target,
            bins,
        })
    }
}

// Charge one acquisition for each histogram scan. Retained values and reads of
// the source are different units: rebinning takes no points and bills no scan.
#[derive(Default)]
struct Meter {
    scans: usize,
}

impl Meter {
    fn acquire<const N: usize>(&mut self, ends: &[u64; N], points: &[u64]) -> [u64; N] {
        self.scans += 1;
        read(ends, points)
    }

    fn publish(&mut self, points: &[u64], window: Window, ruler: Ruler) -> Publication {
        Publication {
            window,
            ruler,
            bins: self.acquire(&[ruler.cut, window.sites], points),
        }
    }
}

fn capture(
    meter: &mut Meter,
    points: &[u64],
    window: Window,
    lower: Ruler,
    upper: Ruler,
) -> (Publication, Crossing) {
    let [below, mass, above] = meter.acquire(&[lower.cut, upper.cut, window.sites], points);
    (
        Publication {
            window,
            ruler: upper,
            bins: [below + mass, above],
        },
        Crossing {
            window,
            rulers: [lower, upper],
            mass,
        },
    )
}

pub(super) fn witness([golden_cut, plastic_cut]: [u64; 2]) {
    assert_eq!([golden_cut, plastic_cut], [44, 41]);
    let window = Window {
        sample: "region-A/window-7",
        origin: 0,
        sites: 72,
        direction: 1,
        address_unit: "site",
        count_unit: "event",
    };
    let ruler = |name, cut| Ruler {
        name,
        revision: 1,
        cut,
    };
    let golden = ruler("golden", golden_cut);
    let plastic = ruler("plastic", plastic_cut);
    let unity = ruler("unity", 36);
    let whole = ruler("caller", 72);
    let fixture = [0, 40, 41, 41, 43, 44, 71];
    for i in 0..=window.sites {
        let points = if i == window.sites {
            fixture.as_slice()
        } else {
            std::slice::from_ref(&i)
        };
        let mut meter = Meter::default();
        let (source, crossing) = capture(&mut meter, points, window, plastic, golden);
        let setup = meter.scans;
        let converted = source.view(window, plastic, Some(&crossing)).unwrap();
        let back = converted.view(window, golden, Some(&crossing)).unwrap();
        let view_scans = meter.scans - setup;
        assert_eq!(back, source);
        assert_eq!(converted.bins.iter().sum::<u64>(), points.len() as u64);
        let before_direct = meter.scans;
        let direct = meter.publish(points, window, plastic);
        let direct_scans = meter.scans - before_direct;
        assert_eq!(converted, direct);
        assert_eq!(back, meter.publish(points, window, golden));
        if i == window.sites {
            println!(
                "golden {:?}, crossing {}, plastic {:?}; returned {:?}",
                source.bins, crossing.mass, converted.bins, back.bins
            );
            println!(
                "retained conversion: {setup} setup scan, {} source bins + 1 crossing count, {view_scans} new scans; direct plastic acquisition: {direct_scans} new scan, {} bins",
                source.bins.len(),
                direct.bins.len()
            );
        }
    }

    let mut meter = Meter::default();
    let (a, ca) = capture(&mut meter, &[40], window, plastic, golden);
    let (b, cb) = capture(&mut meter, &[41], window, plastic, golden);
    // Alternative histories of the same window, not receipts to mix together.
    assert_eq!(a, b);
    assert!(a.view(window, plastic, None).is_err()); // source alone, or crossing not entitled
    assert_eq!(a.view(window, plastic, Some(&ca)).unwrap().bins, [1, 0]);
    assert_eq!(b.view(window, plastic, Some(&cb)).unwrap().bins, [0, 1]);
    assert_eq!(a.view(window, whole, None).unwrap().bins, [1, 0]);
    let stale = Window {
        sample: "region-A/window-8",
        ..window
    };
    assert!(a.view(stale, plastic, Some(&ca)).is_err());
    let expired = Crossing {
        window: stale,
        ..ca
    };
    let bytes = Window {
        count_unit: "byte",
        ..window
    };
    let revised = Ruler {
        revision: 2,
        ..plastic
    };
    assert!(a.view(window, plastic, Some(&expired)).is_err());
    assert!(a.view(bytes, plastic, Some(&ca)).is_err());
    assert!(a.view(window, revised, Some(&ca)).is_err());
    // Publishing unity keeps both events on the right in these two histories.
    let (old, to_unity) = capture(&mut meter, &[40], window, unity, golden);
    let intermediate = old.view(window, unity, Some(&to_unity)).unwrap();
    assert_eq!(intermediate.bins, [0, 1]);
    assert!(intermediate.view(window, plastic, None).is_err());
    assert!(intermediate.view(window, plastic, Some(&ca)).is_err());
    let custom = Ruler { cut: 42, ..whole };
    let (old, to_custom) = capture(&mut meter, &fixture, window, custom, golden);
    assert_eq!(
        old.view(window, custom, Some(&to_custom)).unwrap(),
        meter.publish(&fixture, window, custom)
    );
    println!(
        "sites 40 and 41: same golden bins {:?}; plastic refuses without released crossing detail, answers [1, 0] vs [0, 1] with it; full-support total is 1",
        a.bins
    );
}
